use crate::frame::{FrameError, Framed};
use crate::proto::*;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, UnixListener};
use tokio::sync::watch;

pub struct Config {
    pub dir: PathBuf,
    pub retention: usize,
    pub tcp_addr: String,
}

struct Log {
    events: VecDeque<Event>,
    next: u64, // next cursor to assign (cursors start at 1)
    jobs: HashMap<String, JobInfo>,
    order: Vec<String>,
}

pub struct Shared {
    log: Mutex<Log>,
    latest_tx: watch::Sender<u64>,
    pub epoch: u64,
    retention: usize,
    side_effects: PathBuf,
    requests: AtomicU64,
    tls_rejected: AtomicU64,
}

impl Shared {
    pub fn new(cfg: &Config) -> Arc<Self> {
        let epoch = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;
        Arc::new(Shared {
            log: Mutex::new(Log {
                events: VecDeque::new(),
                next: 1,
                jobs: HashMap::new(),
                order: vec![],
            }),
            latest_tx: watch::channel(0).0,
            epoch,
            retention: cfg.retention,
            side_effects: cfg.dir.join("side-effects.log"),
            requests: AtomicU64::new(0),
            tls_rejected: AtomicU64::new(0),
        })
    }

    fn push(&self, job: &str, kind: &str, tick: u64) {
        let mut l = self.log.lock().unwrap();
        let cursor = l.next;
        l.next += 1;
        l.events.push_back(Event {
            cursor,
            job: job.into(),
            kind: kind.into(),
            tick,
        });
        while l.events.len() > self.retention {
            l.events.pop_front();
        }
        if let Some(j) = l.jobs.get_mut(job) {
            if kind == "tick" {
                j.ticks_done = tick;
            } else {
                j.done = true;
            }
        }
        drop(l);
        self.latest_tx.send_replace(cursor);
    }

    /// Returns true if a new job was created (idempotent on key).
    fn start_job(self: &Arc<Self>, key: &str, ticks: u64, interval_ms: u64) -> bool {
        {
            let mut l = self.log.lock().unwrap();
            if l.jobs.contains_key(key) {
                return false;
            }
            l.jobs.insert(
                key.into(),
                JobInfo {
                    key: key.into(),
                    ticks_done: 0,
                    ticks_total: ticks,
                    done: false,
                },
            );
            l.order.push(key.into());
        }
        let me = self.clone();
        let key = key.to_string();
        // The job is owned by the daemon runtime, never by a connection: a client going away cannot cancel it.
        tokio::spawn(async move {
            for t in 1..=ticks {
                if interval_ms > 0 {
                    tokio::time::sleep(std::time::Duration::from_millis(interval_ms)).await;
                }
                // side effect: exactly one line per executed tick (evidence for "no duplicate job work")
                use std::io::Write;
                if let Ok(mut f) = std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&me.side_effects)
                {
                    let _ = writeln!(f, "{key} {t}");
                }
                me.push(&key, "tick", t);
            }
            me.push(&key, "done", ticks);
        });
        true
    }

    fn snapshot(&self) -> Resp {
        let l = self.log.lock().unwrap();
        Resp::Status {
            epoch: self.epoch,
            latest: l.next - 1,
            oldest: l.events.front().map(|e| e.cursor).unwrap_or(l.next),
            jobs: l.order.iter().map(|k| l.jobs[k].clone()).collect(),
            requests_total: self.requests.load(Ordering::Relaxed),
            tls_rejected: self.tls_rejected.load(Ordering::Relaxed),
        }
    }

    /// Events with cursor > after, up to `max`; Err(gap) if `after` is older than the retained log, Err(future) if newer than `latest`.
    fn read_after(&self, after: u64, max: usize) -> Result<Vec<Event>, Resp> {
        let l = self.log.lock().unwrap();
        let latest = l.next - 1;
        let oldest = l.events.front().map(|e| e.cursor).unwrap_or(l.next);
        if after > latest {
            return Err(Resp::FutureCursor {
                requested_after: after,
                latest,
                epoch: self.epoch,
            });
        }
        if after + 1 < oldest {
            return Err(Resp::Gap {
                requested_after: after,
                oldest,
                latest,
            });
        }
        Ok(l.events
            .iter()
            .filter(|e| e.cursor > after)
            .take(max)
            .cloned()
            .collect())
    }
}

pub async fn serve_conn<S: AsyncRead + AsyncWrite + Unpin + Send>(
    s: S,
    sh: Arc<Shared>,
    principal: String,
) {
    let mut f = Framed::new(s);
    let mut hello = false;
    loop {
        let req: Req = match f.recv().await {
            Ok(r) => r,
            Err(FrameError::TooLarge) => {
                let _ = f
                    .send(&Resp::Error {
                        code: "frame_too_large".into(),
                    })
                    .await;
                return;
            }
            Err(FrameError::Bad(_)) => {
                let _ = f
                    .send(&Resp::Error {
                        code: "bad_frame".into(),
                    })
                    .await;
                return;
            }
            Err(_) => return,
        };
        sh.requests.fetch_add(1, Ordering::Relaxed);
        let ok = match req {
            Req::Hello { min, max } => {
                if min <= PROTO_VERSION && PROTO_VERSION <= max {
                    hello = true;
                    f.send(&Resp::HelloOk {
                        version: PROTO_VERSION,
                        epoch: sh.epoch,
                        principal: principal.clone(),
                    })
                    .await
                    .is_ok()
                } else {
                    let _ = f
                        .send(&Resp::Error {
                            code: "version_unsupported".into(),
                        })
                        .await;
                    return;
                }
            }
            _ if !hello => {
                let _ = f
                    .send(&Resp::Error {
                        code: "handshake_required".into(),
                    })
                    .await;
                return;
            }
            Req::StartJob {
                key,
                ticks,
                interval_ms,
            } => {
                let created = sh.start_job(&key, ticks, interval_ms);
                f.send(&Resp::JobStarted { key, created }).await.is_ok()
            }
            Req::Status => f.send(&sh.snapshot()).await.is_ok(),
            Req::Ping { n } => f.send(&Resp::Pong { n }).await.is_ok(),
            Req::Subscribe { after } => {
                // Pull-based stream: a slow reader only delays itself; the job and other clients are never blocked.
                let mut cur = after;
                let mut rx = sh.latest_tx.subscribe();
                loop {
                    match sh.read_after(cur, 256) {
                        Err(gap) => {
                            let _ = f.send(&gap).await;
                            break;
                        }
                        Ok(batch) if batch.is_empty() => {
                            if f.send(&Resp::CaughtUp { cursor: cur }).await.is_err() {
                                return;
                            }
                            // wait for new events; also notice client EOF is handled by the write failing next time
                            if rx.changed().await.is_err() {
                                return;
                            }
                        }
                        Ok(batch) => {
                            for e in batch {
                                cur = e.cursor;
                                if f.send(&Resp::Event(e)).await.is_err() {
                                    return;
                                }
                            }
                        }
                    }
                }
                return;
            }
        };
        if !ok {
            return;
        }
    }
}

pub async fn run(cfg: Config) -> std::io::Result<()> {
    let sh = Shared::new(&cfg);
    // --- UDS: stale socket removed, mode 0600, same-uid peers only ---
    let sock = cfg.dir.join("daemon.sock");
    let _ = std::fs::remove_file(&sock);
    let uds = UnixListener::bind(&sock)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&sock, std::fs::Permissions::from_mode(0o600))?;
    }
    let my_uid = own_uid(&cfg.dir);
    let sh_u = sh.clone();
    tokio::spawn(async move {
        loop {
            let Ok((s, _)) = uds.accept().await else {
                continue;
            };
            let sh = sh_u.clone();
            tokio::spawn(async move {
                match s.peer_cred() {
                    Ok(c) if Some(c.uid()) == my_uid => {
                        serve_conn(s, sh, format!("uds:uid={}", c.uid())).await
                    }
                    _ => {} // peer uid differs (or unknown): dropped before any application byte is read
                }
            });
        }
    });
    // --- mTLS over TCP loopback ---
    let ca = std::fs::read(cfg.dir.join("ca.der"))?;
    let id = crate::tls::read_ident(&cfg.dir, "server");
    let acc = crate::tls::acceptor(&ca, &id);
    let tcp = TcpListener::bind(&cfg.tcp_addr).await?;
    let port = tcp.local_addr()?.port();
    std::fs::write(cfg.dir.join("tcp.port"), port.to_string())?;
    std::fs::write(cfg.dir.join("ready"), "1")?; // written last: readiness marker
    loop {
        let (s, _) = tcp.accept().await?;
        let (acc, sh) = (acc.clone(), sh.clone());
        tokio::spawn(async move {
            match tokio::time::timeout(std::time::Duration::from_secs(5), acc.accept(s)).await {
                Ok(Ok(tls)) => serve_conn(tls, sh, "mtls:verified-client-cert".into()).await,
                _ => {
                    sh.tls_rejected.fetch_add(1, Ordering::Relaxed);
                }
            }
        });
    }
}

/// Our effective uid without libc/unsafe: owner of a file this process just created.
fn own_uid(dir: &std::path::Path) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    let p = dir.join(".uid-probe");
    std::fs::write(&p, b"").ok()?;
    let uid = std::fs::metadata(&p).ok()?.uid();
    let _ = std::fs::remove_file(&p);
    Some(uid)
}
