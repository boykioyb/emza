#![forbid(unsafe_code)]

mod pty;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use emza_p09_pty::{
    ErrorCode, REQUEST_LIMIT, RESPONSE_LIMIT, Request, Response, read_frame, write_frame,
};
use nix::unistd::geteuid;
use pty::{Size, Terminal};
use tokio::net::{UnixListener, UnixStream};
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::Mutex;
use tokio::task::JoinSet;
use tokio::time::{MissedTickBehavior, interval, sleep, timeout};

const MAX_TABS: usize = 4;
const MAX_CLIENTS: usize = 4;
const FRAME_DEADLINE: Duration = Duration::from_secs(5);
const RUN_DEADLINE: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, PartialEq, Eq)]
struct Lease {
    client: u64,
    token: u64,
}

struct Tab {
    terminal: Terminal,
    lease: Option<Lease>,
}

#[derive(Default)]
struct Daemon {
    tabs: BTreeMap<u64, Tab>,
    next_id: u64,
}

impl Daemon {
    fn next_id(&mut self) -> Result<u64, ErrorCode> {
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or(ErrorCode::PtyUnavailable)?;
        Ok(self.next_id)
    }

    fn handle(&mut self, client: u64, request: Request, dir: &Path) -> Result<Response, ErrorCode> {
        use Request::*;
        let tab = match request {
            Open { fixture } => {
                if self.tabs.len() >= MAX_TABS {
                    return Err(ErrorCode::TabLimit);
                }
                let tab = self.next_id()?;
                let terminal =
                    Terminal::spawn(fixture, dir).map_err(|_| ErrorCode::PtyUnavailable)?;
                let Some(pid) = terminal.child.process_id() else {
                    terminal.shutdown().map_err(|_| ErrorCode::PtyUnavailable)?;
                    return Err(ErrorCode::PtyUnavailable);
                };
                self.tabs.insert(
                    tab,
                    Tab {
                        terminal,
                        lease: None,
                    },
                );
                return Ok(Response::Opened { tab, pid });
            }
            Snapshot { tab }
            | Acquire { tab }
            | Release { tab, .. }
            | Input { tab, .. }
            | Resize { tab, .. } => tab,
        };

        if let Acquire { .. } = request {
            let current = self.tabs.get(&tab).ok_or(ErrorCode::UnknownTab)?.lease;
            if let Some(current) = current {
                return if current.client == client {
                    Ok(Response::Acquired {
                        lease: current.token,
                    })
                } else {
                    Err(ErrorCode::LeaseBusy)
                };
            }
            let lease = self.next_id()?;
            self.tab(tab)?.lease = Some(Lease {
                client,
                token: lease,
            });
            return Ok(Response::Acquired { lease });
        }

        let tab = self.tab(tab)?;
        match request {
            Snapshot { .. } => tab.terminal.snapshot(),
            Release { lease, .. } | Input { lease, .. } | Resize { lease, .. } => {
                if tab.lease
                    != Some(Lease {
                        client,
                        token: lease,
                    })
                {
                    return Err(ErrorCode::LeaseRequired);
                }
                match request {
                    Release { .. } => {
                        tab.lease = None;
                        Ok(Response::Ok)
                    }
                    Input { bytes, .. } => tab.terminal.write(&bytes),
                    Resize { rows, cols, .. } => tab.terminal.resize(Size::new(rows, cols)?),
                    _ => Err(ErrorCode::PtyUnavailable),
                }
            }
            _ => Err(ErrorCode::PtyUnavailable),
        }
    }

    fn tab(&mut self, id: u64) -> Result<&mut Tab, ErrorCode> {
        self.tabs.get_mut(&id).ok_or(ErrorCode::UnknownTab)
    }

    fn detach(&mut self, client: u64) {
        for tab in self.tabs.values_mut() {
            if tab.lease.is_some_and(|lease| lease.client == client) {
                tab.lease = None;
            }
        }
    }
}

async fn serve(mut socket: UnixStream, client: u64, daemon: &Mutex<Daemon>, dir: &Path) {
    while let Ok(Ok(request)) =
        timeout(FRAME_DEADLINE, read_frame(&mut socket, REQUEST_LIMIT)).await
    {
        let result = daemon.lock().await.handle(client, request, dir);
        let response = result.unwrap_or_else(Response::from);
        if !matches!(
            timeout(
                FRAME_DEADLINE,
                write_frame(&mut socket, &response, RESPONSE_LIMIT)
            )
            .await,
            Ok(Ok(()))
        ) {
            break;
        }
    }
    daemon.lock().await.detach(client);
}

async fn run(
    listener: &UnixListener,
    daemon: &Arc<Mutex<Daemon>>,
    dir: &Path,
    mut sigterm: tokio::signal::unix::Signal,
) -> io::Result<()> {
    let uid = geteuid().as_raw();
    let mut clients = JoinSet::new();
    let deadline = sleep(RUN_DEADLINE);
    tokio::pin!(deadline);
    let mut tick = interval(Duration::from_millis(5));
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

    let result = loop {
        tokio::select! {
            _ = &mut deadline => break Ok(()),
            _ = sigterm.recv() => break Ok(()),
            _ = tick.tick() => {
                for tab in daemon.lock().await.tabs.values_mut() {
                    tab.terminal.pump();
                }
            }
            joined = clients.join_next(), if !clients.is_empty() => {
                if let Some(Err(err)) = joined {
                    break Err(io::Error::other(err));
                }
            }
            incoming = listener.accept(), if clients.len() < MAX_CLIENTS => {
                let (socket, _) = match incoming {
                    Ok(connection) => connection,
                    Err(err) => break Err(err),
                };
                if !matches!(socket.peer_cred(), Ok(peer) if peer.uid() == uid) {
                    continue;
                }
                let Ok(client) = daemon.lock().await.next_id() else {
                    break Err(io::Error::other("Connection identifier exhausted"));
                };
                let daemon = Arc::clone(daemon);
                let dir = dir.to_path_buf();
                clients.spawn(async move { serve(socket, client, &daemon, &dir).await });
            }
        }
    };
    clients.shutdown().await;
    result
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> io::Result<()> {
    let socket = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Provide a socket path in a private fixture directory",
            )
        })?;
    let dir = socket.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let meta = fs::symlink_metadata(dir)?;
    if !meta.is_dir() || meta.mode() & 0o777 != 0o700 || meta.uid() != geteuid().as_raw() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Fixture directory must be owned by the daemon with mode 0700",
        ));
    }
    // Register termination handling before making the socket visible.
    let sigterm = signal(SignalKind::terminate())?;
    let listener = UnixListener::bind(&socket)?;
    let daemon = Arc::new(Mutex::new(Daemon::default()));

    let result = match fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)) {
        Ok(()) => run(&listener, &daemon, dir, sigterm).await,
        Err(err) => Err(err),
    };
    drop(listener);
    let unlink = fs::remove_file(socket);
    let mut cleanup = Ok(());
    for (_, tab) in std::mem::take(&mut daemon.lock().await.tabs) {
        if let Err(err) = tab.terminal.shutdown() {
            cleanup = Err(err);
        }
    }
    result.and(unlink).and(cleanup)
}
