//! UDS JSON-lines server (P10 framing: one JSON object per line, 64 KiB per frame).
//!
//! Std threads, no async runtime: one thread per connection, each loops "read with 10 ms timeout →
//! handle frames → poll subscribed runs". Subscriptions are cursors (`seq` already sent), so a
//! reconnecting client that resubscribes with `since_seq` neither loses nor repeats events.

use crate::backend::{Backend, Level, Log, RunEnd, ThreadFeedScope};
use crate::wire::{self, Request, SystemCommand, ThreadCommand};
use emza_protocol::{
    ACCOUNT_LIST_DEFAULT_LIMIT, ACCOUNT_LIST_MAX_LIMIT, ACCOUNT_MODEL_LIST_DEFAULT_LIMIT,
    ACCOUNT_MODEL_LIST_MAX_LIMIT, ATTACHMENT_CHUNK_MAX_BYTES, AccountModelPage, AccountPage,
    AccountResult, AckResult, Command, ErrorBody, Event, GROUP_LIST_DEFAULT_LIMIT,
    GROUP_LIST_MAX_LIMIT, HISTORY_DEFAULT_LIMIT, HISTORY_MAX_LIMIT, INVALID_LIST_REQUEST,
    INVALID_UPLOAD_DATA, LeaderResult, MAX_FRAME_BYTES, PACKAGE_LIST_DEFAULT_LIMIT,
    PACKAGE_LIST_MAX_LIMIT, PROJECT_LIST_DEFAULT_LIMIT, PROJECT_LIST_MAX_LIMIT, PackagePage,
    PackageResult, THREAD_FEED_DEFAULT_LIMIT, THREAD_FEED_MAX_LIMIT, THREAD_LIST_DEFAULT_LIMIT,
    THREAD_LIST_MAX_LIMIT, ThreadListKind, error_code,
};
use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

mod history;
mod paging;
mod peer;

/// Concurrent connections allowed; the next one gets an error frame and is closed.
pub const MAX_CONNECTIONS: usize = 64;
/// Runs one connection may follow at once (PROVISIONAL, run 2 plan section 10). A subscription is
/// dropped after its run's last event, so only a client that follows this many unfinished runs
/// (or never reads) reaches it; past it `run.start` and `run.subscribe` get a retryable
/// `queue_full` and nothing is started.
pub const MAX_SUBSCRIPTIONS_PER_CONNECTION: usize = 32;
/// Connections kept for `system.health` only, on top of [`MAX_CONNECTIONS`] (ADR-0019). A supervisor
/// whose probe is refused because 64 ordinary connections are open would take a daemon that is
/// merely busy (or attacked by a client of the same uid) for a hung one and kill it; so when the
/// ordinary slots are taken, the next connections are served as health-only: they answer
/// `system.health`, then close. Anything else on them is refused as "too many connections".
pub const HEALTH_RESERVED_CONNECTIONS: usize = 2;
/// A health-only connection lives at most this long, whatever it does (a client that connects and
/// says nothing must not keep the reserved slot).
const HEALTH_ONLY_LIFETIME: Duration = Duration::from_secs(5);
/// Events sent per run per poll round, so one busy run cannot starve the others.
const PAGE: usize = 256;
const READ_TICK: Duration = Duration::from_millis(10);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub enum BindError {
    /// Another daemon answers on this socket.
    AlreadyRunning(PathBuf),
    /// Something that is not a socket sits at the path; never deleted.
    NotASocket(PathBuf),
    /// Parent directory is accessible by group/other.
    InsecureDir(PathBuf, u32),
    Io(PathBuf, std::io::Error),
}

impl fmt::Display for BindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BindError::AlreadyRunning(p) => {
                write!(f, "another daemon is listening on {}", p.display())
            }
            BindError::NotASocket(p) => write!(f, "{} exists and is not a socket", p.display()),
            BindError::InsecureDir(p, m) => {
                write!(
                    f,
                    "directory {} has mode {m:o}; group/other access not allowed",
                    p.display()
                )
            }
            BindError::Io(p, e) => write!(f, "{}: {e}", p.display()),
        }
    }
}

impl std::error::Error for BindError {}

/// Cloneable handle that stops the accept loop and every connection thread.
#[derive(Debug, Clone)]
pub struct StopHandle(Arc<AtomicBool>);

impl StopHandle {
    pub fn stop(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

pub struct Server {
    listener: UnixListener,
    path: PathBuf,
    backend: Arc<dyn Backend>,
    log: Arc<dyn Log>,
    stop: Arc<AtomicBool>,
    conns: Arc<AtomicUsize>,
    /// Health-only connections open now (the reserved ones).
    health_conns: Arc<AtomicUsize>,
    /// Only this effective uid may talk to the daemon (T08a). Defaults to the daemon's own.
    peer_uid: u32,
}

impl fmt::Debug for Server {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Server")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

/// Binds the socket: parent dir `0700`, stale socket replaced only if nobody answers, socket `0600`.
pub fn bind(
    path: &Path,
    backend: Arc<dyn Backend>,
    log: Arc<dyn Log>,
) -> Result<Server, BindError> {
    let io = |e| BindError::Io(path.to_path_buf(), e);
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        if !dir.exists() {
            std::fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)
                .map_err(io)?;
        }
        let mode = std::fs::metadata(dir).map_err(io)?.permissions().mode() & 0o777;
        if mode & 0o077 != 0 {
            return Err(BindError::InsecureDir(dir.to_path_buf(), mode));
        }
    }
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_socket() => match UnixStream::connect(path) {
            Ok(_) => return Err(BindError::AlreadyRunning(path.to_path_buf())),
            Err(_) => std::fs::remove_file(path).map_err(io)?,
        },
        Ok(_) => return Err(BindError::NotASocket(path.to_path_buf())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(io(e)),
    }
    let listener = UnixListener::bind(path).map_err(io)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(io)?;
    let peer_uid = peer::socket_owner(path).map_err(io)?;
    listener.set_nonblocking(true).map_err(io)?;
    log.log(
        Level::Info,
        "listening",
        &[("socket", path.display().to_string())],
    );
    Ok(Server {
        listener,
        path: path.to_path_buf(),
        backend,
        log,
        stop: Arc::new(AtomicBool::new(false)),
        conns: Arc::new(AtomicUsize::new(0)),
        health_conns: Arc::new(AtomicUsize::new(0)),
        peer_uid,
    })
}

impl Server {
    /// Admits peers of `uid` instead of the daemon's own uid. Meant for tests: a different-uid
    /// peer cannot be made without privileges, so they bind "someone else's" uid instead.
    #[must_use]
    pub fn with_peer_uid(mut self, uid: u32) -> Self {
        self.peer_uid = uid;
        self
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn stop_handle(&self) -> StopHandle {
        StopHandle(Arc::clone(&self.stop))
    }

    /// Accept loop; returns after `StopHandle::stop`. Removes the socket file on the way out.
    pub fn serve(&self) -> std::io::Result<()> {
        let mut next_id = 0u64;
        while !self.stop.load(Ordering::SeqCst) {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    next_id += 1;
                    // The 0700 directory is the first fence; this one covers a socket that was
                    // reached some other way (inherited fd, a mode changed by mistake). Closes
                    // without a reply: a stranger learns nothing about the protocol.
                    if !peer::is_allowed(&stream, self.peer_uid) {
                        self.log
                            .log(Level::Warn, "connection refused: peer uid", &[]);
                        continue;
                    }
                    let health_only = self.conns.load(Ordering::SeqCst) >= MAX_CONNECTIONS;
                    if health_only
                        && self.health_conns.load(Ordering::SeqCst) >= HEALTH_RESERVED_CONNECTIONS
                    {
                        let _ = reject_busy(stream);
                        self.log.log(Level::Warn, "connection refused: limit", &[]);
                        continue;
                    }
                    let counter = if health_only {
                        Arc::clone(&self.health_conns)
                    } else {
                        Arc::clone(&self.conns)
                    };
                    counter.fetch_add(1, Ordering::SeqCst);
                    let c = Conn {
                        id: next_id,
                        backend: Arc::clone(&self.backend),
                        log: Arc::clone(&self.log),
                        stop: Arc::clone(&self.stop),
                        health_only,
                    };
                    std::thread::spawn(move || {
                        c.run(stream);
                        counter.fetch_sub(1, Ordering::SeqCst);
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn reject_busy(mut s: UnixStream) -> std::io::Result<()> {
    let e = ErrorBody {
        code: error_code::INTERNAL.to_owned(),
        message: "too many connections".to_owned(),
        retryable: true,
    };
    write_frame(&mut s, &wire::error_frame(None, &e))
}

fn write_frame<T: serde::Serialize>(s: &mut UnixStream, v: &T) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(v).map_err(std::io::Error::other)?;
    line.push(b'\n');
    s.write_all(&line)
}

struct Sub {
    sent: u64,
    request_id: String,
}

struct Conn {
    id: u64,
    backend: Arc<dyn Backend>,
    log: Arc<dyn Log>,
    stop: Arc<AtomicBool>,
    /// A reserved connection: answers `system.health` once, refuses everything else.
    health_only: bool,
}

enum Flow {
    Continue,
    Close,
}

impl Conn {
    fn run(&self, mut stream: UnixStream) {
        // BSD/macOS accepted sockets inherit the listener's O_NONBLOCK; with an 8 KiB socket
        // buffer a large frame (a history page, a 64 KiB event) then fails with WouldBlock
        // mid-write and the connection drops. Writes block up to WRITE_TIMEOUT instead.
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(READ_TICK));
        let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));
        let conn = self.id.to_string();
        self.log
            .log(Level::Debug, "connected", &[("conn", conn.clone())]);
        let mut buf: Vec<u8> = Vec::new();
        let mut subs: BTreeMap<String, Sub> = BTreeMap::new();
        let mut chunk = [0u8; 8192];
        let expires = self
            .health_only
            .then(|| Instant::now() + HEALTH_ONLY_LIFETIME);
        'conn: while !self.stop.load(Ordering::SeqCst) {
            if expires.is_some_and(|at| Instant::now() >= at) {
                break;
            }
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(_) => break,
            }
            loop {
                let Some(pos) = buf.iter().position(|b| *b == b'\n') else {
                    if buf.len() > MAX_FRAME_BYTES {
                        self.too_large(&mut stream, &conn, buf.len());
                        break 'conn;
                    }
                    break;
                };
                let line: Vec<u8> = buf.drain(..=pos).collect();
                let body = &line[..line.len() - 1];
                if body.len() > MAX_FRAME_BYTES {
                    self.too_large(&mut stream, &conn, body.len());
                    break 'conn;
                }
                if body.iter().all(u8::is_ascii_whitespace) {
                    continue;
                }
                if let Flow::Close = self.handle(body, &mut stream, &mut subs, &conn) {
                    break 'conn;
                }
            }
            if self.pump(&mut stream, &mut subs).is_err() {
                break;
            }
        }
        self.log
            .log(Level::Debug, "disconnected", &[("conn", conn)]);
    }

    /// `thread.list` in its three kinds (contract 10). The shape of the request is checked here, for
    /// every backend: `all` takes an optional group and no parent, `roots` a group and no parent,
    /// `children` a parent and optionally the parent's group. Anything else, an unknown `kind`
    /// included, is the one [`INVALID_LIST_REQUEST`]. `all` answers as it always did (no card
    /// fields, no `list_kind`); the other two echo their kind.
    fn list_threads(
        &self,
        rid: &str,
        group_id: Option<&str>,
        parent_id: Option<&str>,
        kind: ThreadListKind,
        before: Option<&str>,
        limit: Option<u32>,
    ) -> Result<AckResult, ErrorBody> {
        let scope = match (kind, group_id, parent_id) {
            (ThreadListKind::All, _, None) => None,
            (ThreadListKind::Roots, Some(group_id), None) => {
                Some(ThreadFeedScope::Roots { group_id })
            }
            (ThreadListKind::Children, group_id, Some(parent_id)) => {
                Some(ThreadFeedScope::Children {
                    parent_id,
                    group_id,
                })
            }
            _ => {
                return Err(ErrorBody {
                    code: error_code::INVALID_REQUEST.to_owned(),
                    message: INVALID_LIST_REQUEST.to_owned(),
                    retryable: false,
                });
            }
        };
        let (page, list_kind) = match scope {
            None => {
                let cap = limit
                    .unwrap_or(THREAD_LIST_DEFAULT_LIMIT)
                    .clamp(1, THREAD_LIST_MAX_LIMIT) as usize;
                (self.backend.thread_list(group_id, before, cap)?, None)
            }
            Some(scope) => {
                let cap = limit
                    .unwrap_or(THREAD_FEED_DEFAULT_LIMIT)
                    .clamp(1, THREAD_FEED_MAX_LIMIT) as usize;
                (self.backend.thread_feed(scope, before, cap)?, Some(kind))
            }
        };
        let entries = page.entries.into_iter().map(|e| (e.thread, e.next_before));
        let (threads, next_before) =
            paging::fit(rid, entries.collect(), page.more, |threads, next_before| {
                AckResult {
                    threads: Some(threads),
                    next_before,
                    list_kind,
                    ..AckResult::default()
                }
            })?;
        Ok(AckResult {
            threads: Some(threads),
            next_before,
            list_kind,
            ..AckResult::default()
        })
    }

    /// One `settings.*` command. The actor is the uid of the process on this connection, read from the socket: a
    /// connection whose uid the system cannot tell is refused (fail closed), and nothing in the request is the
    /// actor. A reply that would not fit a frame is refused whole, never cut.
    fn settings(
        &self,
        stream: &UnixStream,
        command: &wire::SettingsCommand,
    ) -> Result<AckResult, ErrorBody> {
        let Some(uid) = peer::uid_of(stream) else {
            return Err(ErrorBody {
                code: error_code::INTERNAL.to_owned(),
                message: "caller could not be identified".to_owned(),
                retryable: false,
            });
        };
        let setting = self.backend.settings(&format!("uid:{uid}"), command)?;
        let result = AckResult {
            setting: Some(setting),
            ..AckResult::default()
        };
        let fits = serde_json::to_vec(&wire::ack(command.request_id(), result.clone()))
            .is_ok_and(|frame| frame.len() < MAX_FRAME_BYTES);
        if fits {
            Ok(result)
        } else {
            Err(ErrorBody {
                code: emza_protocol::setting_error::INTERNAL.to_owned(),
                message: "setting is too large for one reply".to_owned(),
                retryable: false,
            })
        }
    }

    /// One `package.*` command. The actor is the uid of the process on this connection, read from the socket: a
    /// connection whose uid the system cannot tell is refused (fail closed), and nothing in the request is the
    /// actor. A page is cut to what one frame holds (the cursor is the id of the last package kept).
    fn package(
        &self,
        stream: &UnixStream,
        rid: &str,
        command: &wire::PackageCommand,
    ) -> Result<AckResult, ErrorBody> {
        let Some(uid) = peer::uid_of(stream) else {
            return Err(ErrorBody {
                code: error_code::INTERNAL.to_owned(),
                message: "caller could not be identified".to_owned(),
                retryable: false,
            });
        };
        // The backend gets the limit already clamped, so a page never exceeds the published cap.
        let command = match command {
            wire::PackageCommand::List {
                request_id,
                after,
                limit,
            } => wire::PackageCommand::List {
                request_id: request_id.clone(),
                after: after.clone(),
                limit: Some(
                    limit
                        .unwrap_or(PACKAGE_LIST_DEFAULT_LIMIT)
                        .clamp(1, PACKAGE_LIST_MAX_LIMIT),
                ),
            },
            other => other.clone(),
        };
        match self.backend.package(&format!("uid:{uid}"), &command)? {
            PackageResult::Page { items, more } => {
                let entries: Vec<_> = items
                    .into_iter()
                    .map(|item| {
                        let cursor = item.id.clone();
                        (item, cursor)
                    })
                    .collect();
                let ack = |items, next_after| AckResult {
                    packages: Some(PackagePage { items, next_after }),
                    ..AckResult::default()
                };
                let (items, next_after) = paging::fit(rid, entries, more, ack)?;
                Ok(ack(items, next_after))
            }
            PackageResult::One(package) => Ok(AckResult {
                package: Some(*package),
                ..AckResult::default()
            }),
            PackageResult::Removed(id) => Ok(AckResult {
                package_removed: Some(id),
                ..AckResult::default()
            }),
        }
    }

    /// One `account.*` command. The actor is the connection peer uid, never a request field. Pages
    /// are cut to what one frame holds, like the other list commands.
    fn account(
        &self,
        stream: &UnixStream,
        rid: &str,
        command: &wire::AccountCommand,
    ) -> Result<AckResult, ErrorBody> {
        let Some(uid) = peer::uid_of(stream) else {
            return Err(ErrorBody {
                code: error_code::INTERNAL.to_owned(),
                message: "caller could not be identified".to_owned(),
                retryable: false,
            });
        };
        let command = match command {
            wire::AccountCommand::List {
                request_id,
                after,
                limit,
            } => wire::AccountCommand::List {
                request_id: request_id.clone(),
                after: after.clone(),
                limit: Some(
                    limit
                        .unwrap_or(ACCOUNT_LIST_DEFAULT_LIMIT)
                        .clamp(1, ACCOUNT_LIST_MAX_LIMIT),
                ),
            },
            wire::AccountCommand::Models {
                request_id,
                account_id,
                refresh,
                after,
                limit,
            } => wire::AccountCommand::Models {
                request_id: request_id.clone(),
                account_id: account_id.clone(),
                refresh: *refresh,
                after: after.clone(),
                limit: Some(
                    limit
                        .unwrap_or(ACCOUNT_MODEL_LIST_DEFAULT_LIMIT)
                        .clamp(1, ACCOUNT_MODEL_LIST_MAX_LIMIT),
                ),
            },
            other => other.clone(),
        };
        match self.backend.account(&format!("uid:{uid}"), &command)? {
            AccountResult::Page(page) => {
                let entries: Vec<_> = page
                    .items
                    .into_iter()
                    .map(|item| {
                        let cursor = item.id.clone();
                        (item, cursor)
                    })
                    .collect();
                let ack = |items, next_after| AckResult {
                    accounts: Some(AccountPage { items, next_after }),
                    ..AckResult::default()
                };
                let (items, next_after) =
                    paging::fit(rid, entries, page.next_after.is_some(), ack)?;
                Ok(ack(items, next_after))
            }
            AccountResult::One(account) => Ok(AckResult {
                account: Some(account),
                ..AckResult::default()
            }),
            AccountResult::Removed(id) => Ok(AckResult {
                account_removed: Some(id),
                ..AckResult::default()
            }),
            AccountResult::Models(page) => {
                let account_id = page.account_id.clone();
                let refreshed = page.refreshed;
                let entries: Vec<_> = page
                    .items
                    .into_iter()
                    .map(|item| {
                        let cursor = item.model_id.clone();
                        (item, cursor)
                    })
                    .collect();
                let ack = |items, next_after| AckResult {
                    account_models: Some(AccountModelPage {
                        account_id: account_id.clone(),
                        refreshed,
                        items,
                        next_after,
                    }),
                    ..AckResult::default()
                };
                let (items, next_after) =
                    paging::fit(rid, entries, page.next_after.is_some(), ack)?;
                Ok(ack(items, next_after))
            }
        }
    }

    /// One `leader.*` command. Its answer is bounded by the field limits of the protocol, so it is
    /// sent whole or refused by the backend; there is no page to cut.
    fn leader(
        &self,
        stream: &UnixStream,
        command: &wire::LeaderCommand,
    ) -> Result<AckResult, ErrorBody> {
        let Some(uid) = peer::uid_of(stream) else {
            return Err(ErrorBody {
                code: error_code::INTERNAL.to_owned(),
                message: "caller could not be identified".to_owned(),
                retryable: false,
            });
        };
        match self.backend.leader(&format!("uid:{uid}"), command)? {
            LeaderResult::State(answer) => Ok(AckResult {
                leader: Some(answer),
                ..AckResult::default()
            }),
        }
    }

    fn too_large(&self, stream: &mut UnixStream, conn: &str, len: usize) {
        self.log.log(
            Level::Warn,
            "frame too large, closing",
            &[
                ("conn", conn.to_owned()),
                ("bytes", len.to_string()),
                ("max", MAX_FRAME_BYTES.to_string()),
            ],
        );
        let _ = write_frame(
            stream,
            &wire::error_frame(None, &wire::frame_too_large(MAX_FRAME_BYTES)),
        );
    }

    fn handle(
        &self,
        body: &[u8],
        stream: &mut UnixStream,
        subs: &mut BTreeMap<String, Sub>,
        conn: &str,
    ) -> Flow {
        let req = match wire::parse_request(body) {
            Ok(r) => r,
            Err((rid, e)) => {
                self.log.log(
                    Level::Debug,
                    "bad frame",
                    &[("conn", conn.to_owned()), ("code", e.code.clone())],
                );
                return send(stream, &wire::error_frame(rid.as_deref(), &e));
            }
        };
        let rid = req.request_id().to_owned();
        if self.health_only && !matches!(req, Request::System(SystemCommand::Health { .. })) {
            // The reserved connection is for health and nothing else.
            let busy = ErrorBody {
                code: error_code::INTERNAL.to_owned(),
                message: "too many connections".to_owned(),
                retryable: true,
            };
            let _ = send(stream, &wire::error_frame(Some(&rid), &busy));
            return Flow::Close;
        }
        self.log.log(
            Level::Debug,
            "request",
            &[
                ("conn", conn.to_owned()),
                ("kind", req.kind().to_owned()),
                ("request_id", rid.clone()),
            ],
        );
        let reply: Result<AckResult, ErrorBody> = match req {
            Request::Thread(ThreadCommand::List {
                group_id,
                before,
                limit,
                kind,
                parent_id,
                ..
            }) => self.list_threads(
                &rid,
                group_id.as_deref(),
                parent_id.as_deref(),
                kind.unwrap_or(ThreadListKind::All),
                before.as_deref(),
                limit,
            ),
            Request::Thread(ThreadCommand::GroupList {
                before,
                limit,
                project_id,
                ..
            }) => {
                let limit = limit
                    .unwrap_or(GROUP_LIST_DEFAULT_LIMIT)
                    .clamp(1, GROUP_LIST_MAX_LIMIT) as usize;
                self.backend
                    .group_list(project_id.as_deref(), before.as_deref(), limit)
                    .and_then(|page| {
                        let served = page.project_id.clone();
                        let entries = page.entries.into_iter().map(|e| (e.group, e.next_before));
                        let ack = |groups, next_before| AckResult {
                            groups: Some(groups),
                            next_before,
                            project_id: served.clone(),
                            ..AckResult::default()
                        };
                        let (groups, next_before) =
                            paging::fit(&rid, entries.collect(), page.more, ack)?;
                        Ok(ack(groups, next_before))
                    })
            }
            Request::Thread(ThreadCommand::GroupCreate {
                title, project_id, ..
            }) => self
                .backend
                .group_create(project_id.as_deref(), &title)
                .map(|made| AckResult {
                    group: Some(made.group),
                    project_id: made.project_id,
                    ..AckResult::default()
                }),
            Request::Thread(ThreadCommand::ProjectList { before, limit, .. }) => {
                let limit = limit
                    .unwrap_or(PROJECT_LIST_DEFAULT_LIMIT)
                    .clamp(1, PROJECT_LIST_MAX_LIMIT) as usize;
                self.backend
                    .project_list(before.as_deref(), limit)
                    .and_then(|page| {
                        let entries = page.entries.into_iter().map(|e| (e.project, e.next_before));
                        let ack = |projects, next_before| AckResult {
                            projects: Some(projects),
                            next_before,
                            ..AckResult::default()
                        };
                        let (projects, next_before) =
                            paging::fit(&rid, entries.collect(), page.more, ack)?;
                        Ok(ack(projects, next_before))
                    })
            }
            Request::Thread(ThreadCommand::ProjectCreate { title, .. }) => self
                .backend
                .project_create(&title)
                .map(|project| AckResult {
                    project: Some(project),
                    ..AckResult::default()
                }),
            Request::Thread(ThreadCommand::ProjectRename {
                project_id, title, ..
            }) => self
                .backend
                .project_rename(&project_id, &title)
                .map(|project| AckResult {
                    project: Some(project),
                    ..AckResult::default()
                }),
            Request::Thread(ThreadCommand::Create {
                group_id,
                title,
                parent_id,
                ..
            }) => self
                .backend
                .thread_create(&group_id, parent_id.as_deref(), &title)
                .map(|t| AckResult {
                    thread: Some(t),
                    ..AckResult::default()
                }),
            Request::Thread(ThreadCommand::History {
                thread_id,
                before,
                limit,
                ..
            }) => {
                let limit = limit
                    .unwrap_or(HISTORY_DEFAULT_LIMIT)
                    .clamp(1, HISTORY_MAX_LIMIT) as usize;
                self.backend
                    .thread_history(&thread_id, before.as_deref(), limit)
                    .and_then(|page| history::fit(&rid, page))
                    .map(|history| AckResult {
                        history: Some(history),
                        ..AckResult::default()
                    })
            }
            Request::Settings(command) => self.settings(stream, &command),
            Request::Package(command) => self.package(stream, &rid, &command),
            Request::Account(command) => self.account(stream, &rid, &command),
            Request::Leader(command) => self.leader(stream, &command),
            Request::System(SystemCommand::Health { .. }) => Ok(AckResult {
                health: Some(self.backend.health()),
                ..AckResult::default()
            }),
            Request::Thread(ThreadCommand::AttachmentLimits { .. }) => {
                self.backend.attachment_limits().map(|limits| AckResult {
                    attachment_limits: Some(limits),
                    ..AckResult::default()
                })
            }
            Request::Thread(ThreadCommand::AttachmentBegin {
                name,
                size,
                media_type,
                ..
            }) => self
                .backend
                .attachment_begin(&name, size, media_type.as_deref())
                .map(|ticket| AckResult {
                    upload: Some(ticket),
                    ..AckResult::default()
                }),
            Request::Thread(ThreadCommand::AttachmentChunk {
                upload_id,
                offset,
                data,
                ..
            }) => {
                // The frame fits; the bytes it carries must also be base64 of a sane length. One
                // sentence for every way the data can be wrong, whatever the upload is.
                match emza_protocol::decode_chunk(&data) {
                    Some(bytes)
                        if !bytes.is_empty() && bytes.len() <= ATTACHMENT_CHUNK_MAX_BYTES =>
                    {
                        self.backend
                            .attachment_chunk(&upload_id, offset, &bytes)
                            .map(|received| AckResult {
                                received: Some(received),
                                ..AckResult::default()
                            })
                    }
                    _ => Err(ErrorBody {
                        code: error_code::INVALID_REQUEST.to_owned(),
                        message: INVALID_UPLOAD_DATA.to_owned(),
                        retryable: false,
                    }),
                }
            }
            Request::Thread(ThreadCommand::AttachmentFinish {
                upload_id, sha256, ..
            }) => self
                .backend
                .attachment_finish(&upload_id, &sha256)
                .map(|attachment| AckResult {
                    attachment: Some(attachment),
                    ..AckResult::default()
                }),
            Request::Thread(ThreadCommand::AttachmentCancel { upload_id, .. }) => self
                .backend
                .attachment_cancel(&upload_id)
                .map(|()| AckResult::default()),
            // Refused before the backend is asked: a run that started could not be followed.
            Request::Run(Command::RunStart { .. })
                if subs.len() >= MAX_SUBSCRIPTIONS_PER_CONNECTION =>
            {
                Err(too_many_subscriptions())
            }
            Request::Run(Command::RunStart {
                thread_id,
                text,
                attachment_ids,
                ..
            }) if !attachment_ids.is_empty() => self
                .backend
                .run_start_attached(&thread_id, &text, &attachment_ids)
                .map(|started| {
                    subs.insert(
                        started.run_id.clone(),
                        Sub {
                            sent: 0,
                            request_id: rid.clone(),
                        },
                    );
                    AckResult {
                        run_id: Some(started.run_id),
                        attachments: Some(started.attachments),
                        ..AckResult::default()
                    }
                }),
            Request::Run(Command::RunStart {
                thread_id, text, ..
            }) => self.backend.run_start(&thread_id, &text).map(|run_id| {
                subs.insert(
                    run_id.clone(),
                    Sub {
                        sent: 0,
                        request_id: rid.clone(),
                    },
                );
                AckResult {
                    run_id: Some(run_id),
                    ..AckResult::default()
                }
            }),
            Request::Run(Command::RunInterrupt { run_id, .. }) => self
                .backend
                .run_interrupt(&run_id)
                .map(|()| AckResult::default()),
            Request::Run(Command::RunSubscribe {
                run_id, since_seq, ..
            }) => self.subscribe(&run_id, since_seq, &rid, subs),
        };
        let flow = match reply {
            Ok(result) => send(stream, &wire::ack(&rid, result)),
            Err(e) => send(stream, &wire::error_frame(Some(&rid), &e)),
        };
        if self.health_only { Flow::Close } else { flow }
    }

    /// Cursor is exclusive. A cursor beyond what the run has is an error, never "caught up".
    fn subscribe(
        &self,
        run_id: &str,
        since: Option<u64>,
        rid: &str,
        subs: &mut BTreeMap<String, Sub>,
    ) -> Result<AckResult, ErrorBody> {
        if !subs.contains_key(run_id) && subs.len() >= MAX_SUBSCRIPTIONS_PER_CONNECTION {
            return Err(too_many_subscriptions());
        }
        let last = self.backend.run_last_seq(run_id)?;
        let from = since.unwrap_or(0);
        if from > last {
            return Err(ErrorBody {
                code: error_code::INVALID_REQUEST.to_owned(),
                message: format!("cursor in the future: since_seq {from} > last_seq {last}"),
                retryable: false,
            });
        }
        subs.insert(
            run_id.to_owned(),
            Sub {
                sent: from,
                request_id: rid.to_owned(),
            },
        );
        Ok(AckResult::default())
    }

    /// Sends new events of every subscribed run; drops a subscription after its terminal event.
    fn pump(
        &self,
        stream: &mut UnixStream,
        subs: &mut BTreeMap<String, Sub>,
    ) -> std::io::Result<()> {
        let mut done: Vec<String> = Vec::new();
        for (run_id, sub) in subs.iter_mut() {
            match self.backend.run_events(run_id, Some(sub.sent), PAGE) {
                Ok(page) => {
                    for env in page.events {
                        if env.seq <= sub.sent {
                            continue; // backend returned something already sent; never repeat
                        }
                        // T02-F02: the same checks the client applies, on the way out, so a
                        // backend bug cannot put a frame on the wire that peers must drop.
                        if let Err(reason) = env.validate() {
                            self.log.log(
                                Level::Error,
                                "backend produced an invalid event",
                                &[("reason", format!("{reason:?}"))],
                            );
                            let e = ErrorBody {
                                code: error_code::INTERNAL.to_owned(),
                                message: "run event failed validation".to_owned(),
                                retryable: false,
                            };
                            write_frame(stream, &wire::error_frame(Some(&sub.request_id), &e))?;
                            done.push(run_id.clone());
                            break;
                        }
                        let v = serde_json::to_value(&env).map_err(std::io::Error::other)?;
                        write_frame(stream, &v)?;
                        sub.sent = env.seq;
                        if matches!(
                            env.event,
                            Event::RunCompleted | Event::RunFailed { .. } | Event::RunInterrupted
                        ) {
                            done.push(run_id.clone());
                        }
                    }
                    // Caught up with a finished run whose log has no terminal event we could
                    // send: say so with an error reply (not an invented event) and stop polling.
                    if !done.contains(run_id) && sub.sent >= page.last_seq {
                        match page.end {
                            RunEnd::Running => {}
                            RunEnd::Ended => done.push(run_id.clone()),
                            RunEnd::Lost => {
                                let e = ErrorBody {
                                    code: error_code::REPLAY_UNAVAILABLE.to_owned(),
                                    message: "run was lost: the daemon stopped before it ended"
                                        .to_owned(),
                                    retryable: false,
                                };
                                write_frame(stream, &wire::error_frame(Some(&sub.request_id), &e))?;
                                done.push(run_id.clone());
                            }
                        }
                    }
                }
                // A temporary failure (queue full, timeout) must not end the subscription.
                Err(e) if e.retryable => {}
                Err(e) => {
                    write_frame(stream, &wire::error_frame(Some(&sub.request_id), &e))?;
                    done.push(run_id.clone());
                }
            }
        }
        for r in done {
            subs.remove(&r);
        }
        Ok(())
    }
}

fn too_many_subscriptions() -> ErrorBody {
    ErrorBody {
        code: error_code::QUEUE_FULL.to_owned(),
        message: "too many runs followed on this connection".to_owned(),
        retryable: true,
    }
}

fn send<T: serde::Serialize>(stream: &mut UnixStream, v: &T) -> Flow {
    match write_frame(stream, v) {
        Ok(()) => Flow::Continue,
        Err(_) => Flow::Close,
    }
}
