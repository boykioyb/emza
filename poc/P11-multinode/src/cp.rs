//! Control plane: enrollment (short-lived single-use token), node registry, capability scheduler,
//! heartbeat liveness, quota aggregation, revocation. PROVISIONAL: in-RAM state, 1 machine.
use crate::pki::{self, Ca, Ident, Revocation, now_ns};
use crate::proto::*;
use p10_daemon_ipc::frame::Framed;
use rcgen::ExtendedKeyUsagePurpose;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, UnixListener};

#[derive(Clone)]
pub struct Config {
    pub dir: PathBuf,
    /// PROVISIONAL threshold: no heartbeat for this long => node "unavailable".
    pub hb_timeout: Duration,
}

struct NodeRec {
    cert: Vec<u8>,
    caps: Vec<String>,
    last_hb: Instant,
    hb_count: u64,
    revoked: bool,
    unavailable_at_ns: Option<u64>,
    usage: BTreeMap<String, u64>,
}
struct JobRec {
    spec: JobSpec,
    node: String,
    done: bool,
}
struct Token {
    expires: Instant,
    used: bool,
}
#[derive(Default)]
struct State {
    nodes: HashMap<String, NodeRec>,
    jobs: Vec<JobRec>,
    tokens: HashMap<String, Token>,
    token_seq: u64,
}

pub struct Cp {
    cfg: Config,
    ca: Ca,
    st: Mutex<State>,
    pub rev: Arc<Revocation>,
    enroll_ok: AtomicU64,
    enroll_rejected: AtomicU64,
    requests: AtomicU64,
}

fn is_avail(n: &NodeRec, timeout: Duration) -> bool {
    !n.revoked && n.last_hb.elapsed() <= timeout
}

impl Cp {
    fn token(&self, ttl: Duration) -> String {
        let mut s = self.st.lock().unwrap();
        s.token_seq += 1;
        // 128-bit random from /dev/urandom; single use, short-lived
        let t = format!("tok-{}", pki::rand_hex(16));
        s.tokens.insert(
            t.clone(),
            Token {
                expires: Instant::now() + ttl,
                used: false,
            },
        );
        t
    }

    fn enroll(&self, req: EnrollReq, ca: &Ca) -> EnrollResp {
        if req.ver != PROTO_VER {
            // refused before the token is looked at, so a version mismatch does not burn the token
            self.enroll_rejected.fetch_add(1, Ordering::Relaxed);
            return EnrollResp::Error {
                code: "proto_mismatch".into(),
            };
        }
        let mut s = self.st.lock().unwrap();
        let code = match s.tokens.get_mut(&req.token) {
            None => Some("token_invalid"),
            Some(t) if t.used => Some("token_used"),
            Some(t) if Instant::now() > t.expires => Some("token_expired"),
            _ => None,
        };
        if let Some(c) = code {
            self.enroll_rejected.fetch_add(1, Ordering::Relaxed);
            return EnrollResp::Error { code: c.into() };
        }
        if req.node_id.is_empty() || req.node_id.len() > 64 || s.nodes.contains_key(&req.node_id) {
            self.enroll_rejected.fetch_add(1, Ordering::Relaxed);
            return EnrollResp::Error {
                code: "node_id_invalid_or_taken".into(),
            };
        }
        s.tokens.get_mut(&req.token).unwrap().used = true; // single use
        let id = ca.issue(&req.node_id, vec![], ExtendedKeyUsagePurpose::ClientAuth);
        s.nodes.insert(
            req.node_id,
            NodeRec {
                cert: id.cert.clone(),
                caps: req.caps,
                last_hb: Instant::now(),
                hb_count: 0,
                revoked: false,
                unavailable_at_ns: None,
                usage: BTreeMap::new(),
            },
        );
        self.enroll_ok.fetch_add(1, Ordering::Relaxed);
        EnrollResp::Ok {
            cert: id.cert,
            key: id.key,
        }
    }

    fn assign(&self, job: JobSpec) -> AdminResp {
        let mut s = self.st.lock().unwrap();
        if let Some(j) = s.jobs.iter().find(|j| j.spec.id == job.id) {
            return AdminResp::Assigned {
                node: j.node.clone(),
                created: false,
            };
        }
        let t = self.cfg.hb_timeout;
        let load = |s: &State, id: &str| s.jobs.iter().filter(|j| j.node == id && !j.done).count();
        let mut cands: Vec<(&String, usize)> = s
            .nodes
            .iter()
            .filter(|(_, n)| is_avail(n, t) && job.requires.iter().all(|r| n.caps.contains(r)))
            .map(|(id, _)| (id, load(&s, id)))
            .collect();
        cands.sort_by(|a, b| (a.1, a.0).cmp(&(b.1, b.0)));
        let Some(node) = cands.first().map(|c| c.0.clone()) else {
            let any_cap = s
                .nodes
                .values()
                .any(|n| job.requires.iter().all(|r| n.caps.contains(r)));
            let reason = if any_cap {
                "matching_node_unavailable"
            } else {
                "no_node_with_capability"
            };
            return AdminResp::NoNode {
                reason: reason.into(),
            };
        };
        s.jobs.push(JobRec {
            spec: job,
            node: node.clone(),
            done: false,
        });
        AdminResp::Assigned {
            node,
            created: true,
        }
    }

    fn revoke(&self, id: &str) -> AdminResp {
        let mut s = self.st.lock().unwrap();
        let Some(n) = s.nodes.get_mut(id) else {
            return AdminResp::Error {
                code: "unknown_node".into(),
            };
        };
        n.revoked = true;
        let ts = self.rev.revoke(&n.cert); // same critical section: no heartbeat is accepted after this returns
        AdminResp::Revoked { revoke_ts_ns: ts }
    }

    fn heartbeat(&self, cert: &[u8], req: NodeReq) -> NodeResp {
        let NodeReq::Heartbeat {
            ver,
            usage,
            known_jobs,
            finished_jobs,
            ..
        } = req;
        if ver != PROTO_VER {
            return NodeResp::Error {
                code: "proto_mismatch".into(),
            };
        }
        let mut s = self.st.lock().unwrap();
        let Some(id) = s
            .nodes
            .iter()
            .find(|(_, n)| n.cert == cert)
            .map(|(i, _)| i.clone())
        else {
            return NodeResp::Error {
                code: "unknown_node".into(),
            };
        };
        if s.nodes[&id].revoked || self.rev.is_revoked(cert) {
            self.rev.note_reject();
            return NodeResp::Error {
                code: "revoked".into(),
            };
        }
        let n = s.nodes.get_mut(&id).unwrap();
        n.last_hb = Instant::now();
        n.hb_count += 1;
        n.unavailable_at_ns = None;
        n.usage = usage; // replace, not add: duplicate/retried heartbeats cannot double-count
        for j in s.jobs.iter_mut().filter(|j| j.node == id) {
            if finished_jobs.contains(&j.spec.id) {
                j.done = true;
            }
        }
        // at-least-once delivery: anything assigned to this node that it does not know yet
        let assign = s
            .jobs
            .iter()
            .filter(|j| j.node == id && !j.done && !known_jobs.contains(&j.spec.id))
            .map(|j| j.spec.clone())
            .collect();
        NodeResp::HbOk { assign }
    }

    fn sweep(&self) {
        let mut s = self.st.lock().unwrap();
        let t = self.cfg.hb_timeout;
        let mut dead = vec![];
        for (id, n) in s.nodes.iter_mut() {
            if !n.revoked && n.last_hb.elapsed() > t && n.unavailable_at_ns.is_none() {
                n.unavailable_at_ns = Some(now_ns());
                dead.push(id.clone());
            }
        }
        let _ = dead;
    }

    fn status(&self) -> StatusInfo {
        let s = self.st.lock().unwrap();
        let t = self.cfg.hb_timeout;
        let mut nodes: Vec<NodeInfo> = s
            .nodes
            .iter()
            .map(|(id, n)| NodeInfo {
                id: id.clone(),
                state: if n.revoked {
                    "revoked"
                } else if is_avail(n, t) {
                    "online"
                } else {
                    "unavailable"
                }
                .into(),
                caps: n.caps.clone(),
                hb_count: n.hb_count,
                last_hb_age_ms: n.last_hb.elapsed().as_millis() as u64,
                unavailable_at_ns: n.unavailable_at_ns,
            })
            .collect();
        nodes.sort_by(|a, b| a.id.cmp(&b.id));
        let jobs = s
            .jobs
            .iter()
            .map(|j| {
                let alive = s
                    .nodes
                    .get(&j.node)
                    .map(|n| is_avail(n, t))
                    .unwrap_or(false);
                JobInfo {
                    id: j.spec.id.clone(),
                    node: j.node.clone(),
                    state: if j.done {
                        "done"
                    } else if alive {
                        "assigned"
                    } else {
                        "orphaned"
                    }
                    .into(),
                }
            })
            .collect();
        let mut quota: BTreeMap<String, u64> = BTreeMap::new();
        for n in s.nodes.values() {
            for (a, u) in &n.usage {
                *quota.entry(a.clone()).or_default() += u;
            }
        }
        StatusInfo {
            nodes,
            jobs,
            quota,
            enroll_ok: self.enroll_ok.load(Ordering::Relaxed),
            enroll_rejected: self.enroll_rejected.load(Ordering::Relaxed),
            handshake_rejected: self.rev.handshake_rejected.load(Ordering::Relaxed),
            requests_total: self.requests.load(Ordering::Relaxed),
            revoke_ts_ns: self.rev.revoke_ts_ns.load(Ordering::SeqCst),
            first_reject_after_revoke_ns: self.rev.first_reject_ns.load(Ordering::SeqCst),
        }
    }
}

async fn serve_enroll<S: AsyncRead + AsyncWrite + Unpin>(s: S, cp: Arc<Cp>) {
    let mut f = Framed::new(s);
    if let Ok(req) = f.recv::<EnrollReq>().await {
        let r = cp.enroll(req, &cp.ca);
        let _ = f.send(&r).await;
    }
}

async fn serve_node<S: AsyncRead + AsyncWrite + Unpin>(s: S, cp: Arc<Cp>, cert: Vec<u8>) {
    let mut f = Framed::new(s);
    while let Ok(req) = f.recv::<NodeReq>().await {
        cp.requests.fetch_add(1, Ordering::Relaxed);
        let r = cp.heartbeat(&cert, req);
        let stop = matches!(r, NodeResp::Error { .. });
        if f.send(&r).await.is_err() || stop {
            return;
        }
    }
}

async fn serve_admin<S: AsyncRead + AsyncWrite + Unpin>(s: S, cp: Arc<Cp>) {
    let mut f = Framed::new(s);
    while let Ok(req) = f.recv::<AdminReq>().await {
        let r = match req {
            AdminReq::IssueToken { ttl_ms } => AdminResp::Token {
                token: cp.token(Duration::from_millis(ttl_ms)),
            },
            AdminReq::AssignJob { job } => cp.assign(job),
            AdminReq::Revoke { node_id } => cp.revoke(&node_id),
            AdminReq::Status => AdminResp::Status(Box::new(cp.status())),
        };
        if f.send(&r).await.is_err() {
            return;
        }
    }
}

pub async fn run(cfg: Config) -> std::io::Result<()> {
    let ca = Ca::generate();
    let server: Ident = ca.issue(
        "p11-control-plane",
        vec!["localhost".into(), "127.0.0.1".into()],
        ExtendedKeyUsagePurpose::ServerAuth,
    );
    std::fs::write(cfg.dir.join("ca.der"), &ca.cert_der)?; // public part only; CA key never leaves RAM
    let rev = Arc::new(Revocation::default());
    let node_acc = pki::node_acceptor(&ca.cert_der, &server, rev.clone());
    let enroll_acc = pki::enroll_acceptor(&server);
    let cp = Arc::new(Cp {
        cfg: cfg.clone(),
        ca,
        st: Mutex::new(State::default()),
        rev: rev.clone(),
        enroll_ok: 0.into(),
        enroll_rejected: 0.into(),
        requests: 0.into(),
    });

    // admin UDS 0600
    let sock = cfg.dir.join("admin.sock");
    let _ = std::fs::remove_file(&sock);
    let uds = UnixListener::bind(&sock)?;
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&sock, std::fs::Permissions::from_mode(0o600))?;
    }
    let c = cp.clone();
    tokio::spawn(async move {
        while let Ok((s, _)) = uds.accept().await {
            tokio::spawn(serve_admin(s, c.clone()));
        }
    });
    // liveness sweeper
    let c = cp.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(25)).await;
            c.sweep();
        }
    });
    // enrollment listener
    let el = TcpListener::bind("127.0.0.1:0").await?;
    std::fs::write(
        cfg.dir.join("enroll.port"),
        el.local_addr()?.port().to_string(),
    )?;
    let c = cp.clone();
    tokio::spawn(async move {
        while let Ok((s, _)) = el.accept().await {
            let (acc, c) = (enroll_acc.clone(), c.clone());
            tokio::spawn(async move {
                if let Ok(Ok(t)) = tokio::time::timeout(Duration::from_secs(5), acc.accept(s)).await
                {
                    serve_enroll(t, c).await;
                }
            });
        }
    });
    // node mTLS listener
    let nl = TcpListener::bind("127.0.0.1:0").await?;
    std::fs::write(
        cfg.dir.join("node.port"),
        nl.local_addr()?.port().to_string(),
    )?;
    std::fs::write(cfg.dir.join("ready"), "1")?;
    loop {
        let (s, _) = nl.accept().await?;
        let (acc, c) = (node_acc.clone(), cp.clone());
        tokio::spawn(async move {
            match tokio::time::timeout(Duration::from_secs(5), acc.accept(s)).await {
                Ok(Ok(t)) => {
                    let cert = t
                        .get_ref()
                        .1
                        .peer_certificates()
                        .and_then(|c| c.first())
                        .map(|c| c.as_ref().to_vec());
                    if let Some(cert) = cert {
                        serve_node(t, c, cert).await;
                    }
                }
                _ => {
                    c.rev.handshake_rejected.fetch_add(1, Ordering::Relaxed);
                }
            }
        });
    }
}
