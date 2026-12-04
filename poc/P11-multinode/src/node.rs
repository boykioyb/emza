//! Node agent: enroll once with a token (or reuse stored identity), heartbeat over mTLS, run assigned jobs.
//!
//! Exit-code contract (the process exit code is the only supported machine-readable outcome):
//! 0 never (runs until killed), 64 bad arguments, 65 enrollment refused by the control plane,
//! 76 protocol version mismatch, 77 revoked, 78 broken configuration / stored identity / untrusted CA.
//! A control plane that is merely unreachable is NOT an exit: the node retries with capped backoff.
use crate::pki::{self, Ident};
use crate::proto::*;
use p10_daemon_ipc::frame::{FrameError, Framed};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

pub struct NodeConfig {
    pub dir: PathBuf,
    pub id: String,
    pub caps: Vec<String>,
    pub ca: Vec<u8>,
    pub enroll_addr: String,
    pub mtls_addr: String,
    pub token: Option<String>,
    pub hb_ms: u64,
    /// Wire version this node speaks (`PROTO_VER`; tests override it to exercise exit 76).
    pub proto_ver: u32,
}

pub const EXIT_USAGE: i32 = 64;
pub const EXIT_ENROLL_REJECTED: i32 = 65;
pub const EXIT_PROTO_MISMATCH: i32 = 76;
pub const EXIT_REVOKED: i32 = 77;
pub const EXIT_CONFIG: i32 = 78;

const ENROLL_ATTEMPT_TIMEOUT: Duration = Duration::from_secs(3);
const BACKOFF_START: Duration = Duration::from_millis(200);
const BACKOFF_CAP: Duration = Duration::from_secs(2);

enum EnrollErr {
    /// The control plane answered and said no (definitive -> 65, or 76 for a version mismatch).
    Refused(String),
    /// The control plane's certificate does not chain to our CA file: configuration, not transient (-> 78).
    CaMismatch(String),
    /// No usable answer: refused connection, EOF mid-exchange, timeout. Retried with backoff, no exit.
    Transport(String),
}

fn cert_error(e: &std::io::Error) -> bool {
    matches!(
        e.get_ref().and_then(|i| i.downcast_ref::<rustls::Error>()),
        Some(rustls::Error::InvalidCertificate(_))
    )
}

async fn enroll_once(cfg: &NodeConfig, token: &str) -> Result<Ident, EnrollErr> {
    let t = |e: String| EnrollErr::Transport(e);
    let conn = pki::try_connector(&cfg.ca, None).map_err(EnrollErr::CaMismatch)?;
    let tcp = tokio::net::TcpStream::connect(&cfg.enroll_addr)
        .await
        .map_err(|e| t(e.to_string()))?;
    let tls = match conn.connect(pki::server_name(), tcp).await {
        Ok(s) => s,
        Err(e) if cert_error(&e) => return Err(EnrollErr::CaMismatch(e.to_string())),
        Err(e) => return Err(t(format!("tls: {e}"))),
    };
    let mut f = Framed::new(tls);
    f.send(&EnrollReq {
        ver: cfg.proto_ver,
        token: token.to_string(),
        node_id: cfg.id.clone(),
        caps: cfg.caps.clone(),
    })
    .await
    .map_err(|e| t(format!("send: {e:?}")))?;
    match f.recv::<EnrollResp>().await {
        Ok(EnrollResp::Ok { cert, key }) => Ok(Ident { cert, key }),
        Ok(EnrollResp::Error { code }) => Err(EnrollErr::Refused(code)),
        Err(e) => Err(t(format!("recv: {e:?}"))),
    }
}

/// Retries transport failures forever with capped exponential backoff (the control plane may simply be
/// restarting); only a definitive answer ends it. Nothing is written to disk unless enrollment succeeded.
async fn enroll(cfg: &NodeConfig) -> Result<Ident, i32> {
    let Some(token) = cfg.token.clone().filter(|t| !t.is_empty()) else {
        eprintln!(
            "node {}: no stored identity and no enrollment token (set P11_ENROLL_TOKEN)",
            cfg.id
        );
        return Err(EXIT_CONFIG);
    };
    let mut backoff = BACKOFF_START;
    let mut attempt = 0u64;
    loop {
        attempt += 1;
        match tokio::time::timeout(ENROLL_ATTEMPT_TIMEOUT, enroll_once(cfg, &token)).await {
            Ok(Ok(i)) => return Ok(i),
            Ok(Err(EnrollErr::Refused(code))) => {
                eprintln!("node {}: enrollment refused: {code}", cfg.id);
                return Err(if code == "proto_mismatch" {
                    EXIT_PROTO_MISMATCH
                } else {
                    EXIT_ENROLL_REJECTED
                });
            }
            Ok(Err(EnrollErr::CaMismatch(e))) => {
                eprintln!(
                    "node {}: control plane certificate not trusted by CA file: {e}",
                    cfg.id
                );
                return Err(EXIT_CONFIG);
            }
            Ok(Err(EnrollErr::Transport(e))) => {
                eprintln!(
                    "node {}: enroll attempt {attempt} failed: {e}; retry in {backoff:?}",
                    cfg.id
                )
            }
            Err(_) => eprintln!(
                "node {}: enroll attempt {attempt} timed out; retry in {backoff:?}",
                cfg.id
            ),
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(BACKOFF_CAP);
    }
}

fn write_secret(p: &std::path::Path, b: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(p)?;
    f.write_all(b)
}

/// Stored identity: both files present and usable -> Some; neither -> None (needs enrollment);
/// anything else (one file, unreadable, not a cert/key pair) -> Err(EXIT_CONFIG).
fn load_identity(cfg: &NodeConfig) -> Result<Option<Ident>, i32> {
    let (cp_, kp) = (cfg.dir.join("node.der"), cfg.dir.join("node.key.der"));
    match (std::fs::read(&cp_), std::fs::read(&kp)) {
        (Err(a), Err(b))
            if a.kind() == std::io::ErrorKind::NotFound
                && b.kind() == std::io::ErrorKind::NotFound =>
        {
            Ok(None)
        }
        (Ok(cert), Ok(key)) => {
            let id = Ident { cert, key };
            match pki::try_connector(&cfg.ca, Some(&id)) {
                Ok(_) => Ok(Some(id)),
                Err(e) => {
                    eprintln!("node {}: stored identity unusable: {e}", cfg.id);
                    Err(EXIT_CONFIG)
                }
            }
        }
        _ => {
            eprintln!(
                "node {}: stored identity incomplete or unreadable in {}",
                cfg.id,
                cfg.dir.display()
            );
            Err(EXIT_CONFIG)
        }
    }
}

fn revoked_err(e: &FrameError) -> bool {
    matches!(e, FrameError::Io(io) if pki::is_revoked_alert(io))
}

/// Returns a process exit code (see module docs). Never returns 0: runs until killed.
pub async fn run(cfg: NodeConfig) -> i32 {
    if let Err(e) = pki::try_connector(&cfg.ca, None) {
        eprintln!("node {}: bad CA file: {e}", cfg.id);
        return EXIT_CONFIG;
    }
    if !cfg.dir.is_dir() {
        eprintln!("node {}: state dir {} missing", cfg.id, cfg.dir.display());
        return EXIT_CONFIG;
    }
    let ident = match load_identity(&cfg) {
        Err(c) => return c,
        Ok(Some(i)) => i,
        Ok(None) => match enroll(&cfg).await {
            Ok(i) => {
                let w = std::fs::write(cfg.dir.join("node.der"), &i.cert)
                    .and_then(|_| write_secret(&cfg.dir.join("node.key.der"), &i.key));
                if let Err(e) = w {
                    eprintln!("node {}: cannot store identity: {e}", cfg.id);
                    return EXIT_CONFIG;
                }
                eprintln!("node {}: enrolled", cfg.id);
                i
            }
            Err(c) => return c,
        },
    };
    let conn = match pki::try_connector(&cfg.ca, Some(&ident)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("node {}: {e}", cfg.id);
            return EXIT_CONFIG;
        }
    };
    let mut usage: BTreeMap<String, u64> = BTreeMap::new();
    let mut known: BTreeSet<String> = BTreeSet::new();
    let finished = std::sync::Arc::new(std::sync::Mutex::new(BTreeSet::<String>::new()));
    let usage_shared = std::sync::Arc::new(std::sync::Mutex::new(BTreeMap::<String, u64>::new()));
    let mut seq = 0u64;
    loop {
        // (re)connect with a bounded backoff. With TLS 1.3 a rejected client cert surfaces on the first
        // read as an alert, handled below (revoked alert -> exit 77, no endless reconnect).
        let mut f = loop {
            let attempt = async {
                let tcp = tokio::net::TcpStream::connect(&cfg.mtls_addr).await.ok()?;
                let tls = conn.connect(pki::server_name(), tcp).await.ok()?;
                Some(Framed::new(tls))
            };
            match tokio::time::timeout(Duration::from_secs(3), attempt).await {
                Ok(Some(f)) => break f,
                _ => tokio::time::sleep(Duration::from_millis(cfg.hb_ms.max(50))).await,
            }
        };
        loop {
            seq += 1;
            usage.clone_from(&usage_shared.lock().unwrap());
            let req = NodeReq::Heartbeat {
                ver: cfg.proto_ver,
                seq,
                usage: usage.clone(),
                known_jobs: known.iter().cloned().collect(),
                finished_jobs: finished.lock().unwrap().iter().cloned().collect(),
            };
            let res = tokio::time::timeout(Duration::from_secs(3), async {
                f.send(&req).await?;
                f.recv::<NodeResp>().await
            })
            .await;
            match res {
                Ok(Ok(NodeResp::HbOk { assign })) => {
                    for j in assign {
                        if !known.insert(j.id.clone()) {
                            continue; // at-least-once delivery, run at most once
                        }
                        let (fin, us, dir) =
                            (finished.clone(), usage_shared.clone(), cfg.dir.clone());
                        tokio::spawn(async move {
                            tokio::time::sleep(Duration::from_millis(j.work_ms)).await;
                            use std::io::Write;
                            if let Ok(mut l) = std::fs::OpenOptions::new()
                                .create(true)
                                .append(true)
                                .open(dir.join("jobs.log"))
                            {
                                let _ = writeln!(l, "{}", j.id);
                            }
                            *us.lock().unwrap().entry(j.account.clone()).or_default() += j.units;
                            fin.lock().unwrap().insert(j.id);
                        });
                    }
                }
                Ok(Ok(NodeResp::Error { code })) if code == "revoked" => {
                    eprintln!("node {}: revoked by control plane", cfg.id);
                    return EXIT_REVOKED;
                }
                Ok(Ok(NodeResp::Error { code })) if code == "proto_mismatch" => {
                    eprintln!("node {}: protocol version mismatch", cfg.id);
                    return EXIT_PROTO_MISMATCH;
                }
                Ok(Ok(NodeResp::Error { code })) => {
                    eprintln!("node {}: cp error {code}", cfg.id);
                    break;
                }
                Ok(Err(e)) if revoked_err(&e) => {
                    eprintln!("node {}: handshake refused: certificate revoked", cfg.id);
                    return EXIT_REVOKED;
                }
                _ => break, // connection lost / other rejection: reconnect loop
            }
            tokio::time::sleep(Duration::from_millis(cfg.hb_ms)).await;
        }
        tokio::time::sleep(Duration::from_millis(cfg.hb_ms.max(50))).await;
    }
}
