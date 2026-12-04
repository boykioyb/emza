//! Control plane: enrollment (token), mTLS heartbeat, capability scheduler, liveness sweep,
//! revoke, per-account quota aggregation. Admin over a 0600 UDS in --dir.
use p11_harness::pki::{self, Ca};
use p11_harness::proto::*;
use p11_harness::util::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream, UnixListener, UnixStream};
use tokio::sync::Notify;
use tokio_rustls::TlsAcceptor;

struct Node {
    cert: Vec<u8>,
    caps: Vec<String>,
    trusted: bool,
    available: bool,
    enrolled_ms: u64,
    last_hb_ms: Option<u64>,
    unavailable_at_ms: Option<u64>,
    last_accepted_ms: Option<u64>,
    revoke_ms: Option<u64>,
    first_rejected_ms: Option<u64>,
    rejected_after_revoke: u64,
    account: String,
    used: u64,
    pending: Vec<Job>,
    assigned_total: u64,
    delivered: Vec<String>,
    done: Vec<String>,
    hb_count: u64,
}

#[derive(Default)]
struct Counters {
    enroll_ok: u64,
    enroll_rejected: u64,
    tls_rejected: u64,
    unknown_cert_rejected: u64,
    app_requests: u64,
}

struct State {
    nodes: BTreeMap<String, Node>,
    tokens: HashMap<String, (u64, bool)>, // token -> (expires_ms, used)
    c: Counters,
    hb_timeout_ms: u64,
    log: std::fs::File,
}

fn logline(s: &mut State, msg: &str) {
    use std::io::Write;
    let _ = writeln!(s.log, "{} {msg}", now_ms());
}

type Shared = Arc<Mutex<State>>;

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter()
        .position(|a| a == k)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(arg(&args, "--dir").expect("--dir"));
    let hb_timeout_ms: u64 = arg(&args, "--hb-timeout-ms").map_or(3000, |v| v.parse().unwrap());
    let sweep_ms: u64 = arg(&args, "--sweep-ms").map_or(100, |v| v.parse().unwrap());
    mkdir_private(&dir).unwrap();

    let ca = Arc::new(Ca::new("emza-p11-test-ca"));
    let server = pki::server_ident(&ca);
    std::fs::write(dir.join("ca.der"), &ca.cert_der).unwrap(); // public cert only
    let acc_mtls = pki::acceptor_mtls(&ca.cert_der, &server);
    let acc_enroll = pki::acceptor_enroll(&server);

    let l_enroll = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let l_mtls = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let ports = json!({"enroll": l_enroll.local_addr().unwrap().port(), "mtls": l_mtls.local_addr().unwrap().port()});
    std::fs::write(dir.join("ports.json"), ports.to_string()).unwrap();

    let sock = dir.join("admin.sock");
    let _ = std::fs::remove_file(&sock);
    let l_admin = UnixListener::bind(&sock).unwrap();

    let st: Shared = Arc::new(Mutex::new(State {
        nodes: BTreeMap::new(),
        tokens: HashMap::new(),
        c: Counters::default(),
        hb_timeout_ms,
        log: std::fs::File::create(dir.join("control.log")).unwrap(),
    }));
    logline(
        &mut st.lock().unwrap(),
        &format!("control up hb_timeout_ms={hb_timeout_ms} sweep_ms={sweep_ms} ports={ports}"),
    );
    let stop = Arc::new(Notify::new());

    // liveness sweep
    {
        let st = st.clone();
        tokio::spawn(async move {
            let mut t = tokio::time::interval(std::time::Duration::from_millis(sweep_ms));
            loop {
                t.tick().await;
                let now = now_ms();
                let mut s = st.lock().unwrap();
                let to = s.hb_timeout_ms;
                let mut dead = vec![];
                for (name, n) in s.nodes.iter_mut() {
                    if n.trusted
                        && n.available
                        && let Some(l) = n.last_hb_ms
                        && now.saturating_sub(l) > to
                    {
                        n.available = false;
                        n.unavailable_at_ms = Some(now);
                        dead.push((name.clone(), l));
                    }
                }
                for (name, l) in dead {
                    logline(
                        &mut s,
                        &format!("node {name} UNAVAILABLE last_hb_age_ms={}", now - l),
                    );
                }
            }
        });
    }
    {
        let (st, acc) = (st.clone(), acc_enroll);
        tokio::spawn(async move {
            loop {
                if let Ok((tcp, _)) = l_enroll.accept().await {
                    tokio::spawn(enroll_conn(tcp, acc.clone(), st.clone(), ca.clone()));
                }
            }
        });
    }
    {
        let (st, acc) = (st.clone(), acc_mtls);
        tokio::spawn(async move {
            loop {
                if let Ok((tcp, _)) = l_mtls.accept().await {
                    tokio::spawn(mtls_conn(tcp, acc.clone(), st.clone()));
                }
            }
        });
    }
    {
        let (st, stop) = (st.clone(), stop.clone());
        tokio::spawn(async move {
            loop {
                if let Ok((u, _)) = l_admin.accept().await {
                    tokio::spawn(admin_conn(u, st.clone(), stop.clone()));
                }
            }
        });
    }
    let mut term =
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).unwrap();
    tokio::select! { _ = stop.notified() => {}, _ = term.recv() => {} }
    logline(&mut st.lock().unwrap(), "control down");
    let _ = std::fs::remove_file(&sock);
}

async fn enroll_conn(tcp: TcpStream, acc: TlsAcceptor, st: Shared, ca: Arc<Ca>) {
    let Ok(tls) = acc.accept(tcp).await else {
        return;
    };
    let (rd, mut wr) = tokio::io::split(tls);
    let mut rd = BufReader::new(rd);
    let Ok(Some(line)) = read_frame(&mut rd).await else {
        return;
    };
    let resp = match serde_json::from_str::<EnrollReq>(&line) {
        Err(_) => EnrollResp::Error {
            code: "bad_frame".into(),
        },
        Ok(EnrollReq::Enroll { token, name, caps }) => {
            let now = now_ms();
            let verdict: Result<(), &str> = {
                let mut s = st.lock().unwrap();
                let taken = s.nodes.contains_key(&name);
                let v = match s.tokens.get_mut(&token) {
                    None => Err("token_invalid"),
                    Some((_, true)) => Err("token_used"),
                    Some((exp, _)) if now > *exp => Err("token_expired"),
                    Some(t) => {
                        if taken {
                            Err("name_taken")
                        } else {
                            t.1 = true;
                            Ok(())
                        }
                    }
                };
                if let Err(why) = v {
                    s.c.enroll_rejected += 1;
                    logline(
                        &mut s,
                        &format!("enroll REJECTED name={name} reason={}", why),
                    );
                }
                v
            };
            match verdict {
                Err(code) => EnrollResp::Error { code: code.into() },
                Ok(()) => {
                    let id = pki::node_ident(&ca, &name);
                    let mut s = st.lock().unwrap();
                    s.c.enroll_ok += 1;
                    s.nodes.insert(
                        name.clone(),
                        Node {
                            cert: id.cert.clone(),
                            caps,
                            trusted: true,
                            available: false,
                            enrolled_ms: now,
                            last_hb_ms: None,
                            unavailable_at_ms: None,
                            last_accepted_ms: None,
                            revoke_ms: None,
                            first_rejected_ms: None,
                            rejected_after_revoke: 0,
                            account: String::new(),
                            used: 0,
                            pending: vec![],
                            assigned_total: 0,
                            delivered: vec![],
                            done: vec![],
                            hb_count: 0,
                        },
                    );
                    logline(&mut s, &format!("enroll OK name={name}"));
                    EnrollResp::EnrollOk {
                        cert_hex: hex(&id.cert),
                        key_hex: hex(&id.key),
                    }
                }
            }
        }
    };
    let _ = write_frame(&mut wr, &resp).await;
    let _ = wr.shutdown().await;
}

fn reject_revoked(s: &mut State, name: &str, now: u64, why: &str) {
    s.c.unknown_cert_rejected += 0;
    let n = s.nodes.get_mut(name).unwrap();
    n.rejected_after_revoke += 1;
    if n.first_rejected_ms.is_none() {
        n.first_rejected_ms = Some(now);
    }
    let rev = n.revoke_ms;
    logline(
        s,
        &format!("node {name} REJECTED ({why}) revoke_ms={rev:?}"),
    );
}

async fn mtls_conn(tcp: TcpStream, acc: TlsAcceptor, st: Shared) {
    let tls = match acc.accept(tcp).await {
        Ok(t) => t,
        Err(e) => {
            let mut s = st.lock().unwrap();
            s.c.tls_rejected += 1;
            logline(&mut s, &format!("mtls handshake REJECTED: {e}"));
            return;
        }
    };
    let cert = tls
        .get_ref()
        .1
        .peer_certificates()
        .and_then(|c| c.first())
        .map(|c| c.as_ref().to_vec());
    let name = {
        let mut s = st.lock().unwrap();
        let found = cert.and_then(|c| {
            s.nodes
                .iter()
                .find(|(_, n)| n.cert == c)
                .map(|(k, _)| k.clone())
        });
        match found {
            None => {
                s.c.unknown_cert_rejected += 1;
                logline(&mut s, "mtls connection REJECTED: cert not enrolled");
                return;
            }
            Some(n) => n,
        }
    };
    // trusted check before any application frame is read
    {
        let mut s = st.lock().unwrap();
        if !s.nodes[&name].trusted {
            reject_revoked(&mut s, &name, now_ms(), "connection, before first frame");
            return;
        }
    }
    let (rd, mut wr) = tokio::io::split(tls);
    let mut rd = BufReader::new(rd);
    loop {
        let Ok(Some(line)) = read_frame(&mut rd).await else {
            return;
        };
        let now = now_ms();
        let resp = {
            let mut s = st.lock().unwrap();
            if !s.nodes[&name].trusted {
                reject_revoked(&mut s, &name, now, "request");
                NodeResp::Error {
                    code: "revoked".into(),
                }
            } else {
                match serde_json::from_str::<NodeReq>(&line) {
                    Err(_) => NodeResp::Error {
                        code: "bad_frame".into(),
                    },
                    Ok(NodeReq::Heartbeat {
                        account,
                        used,
                        done_jobs,
                    }) => {
                        s.c.app_requests += 1;
                        let n = s.nodes.get_mut(&name).unwrap();
                        let was_down = !n.available;
                        n.last_hb_ms = Some(now);
                        n.last_accepted_ms = Some(now);
                        n.available = true;
                        n.unavailable_at_ms = None;
                        n.hb_count += 1;
                        n.account = account;
                        n.used = used;
                        n.done.extend(done_jobs);
                        let jobs: Vec<Job> = std::mem::take(&mut n.pending);
                        n.delivered.extend(jobs.iter().map(|j| j.id.clone()));
                        if was_down {
                            logline(&mut s, &format!("node {name} AVAILABLE"));
                        }
                        NodeResp::HbOk { jobs }
                    }
                }
            }
        };
        let fatal = matches!(&resp, NodeResp::Error { code } if code == "revoked");
        if write_frame(&mut wr, &resp).await.is_err() || fatal {
            return;
        }
    }
}

fn status(s: &State) -> Value {
    let now = now_ms();
    let mut acct: BTreeMap<String, u64> = BTreeMap::new();
    let mut nodes = serde_json::Map::new();
    for (name, n) in &s.nodes {
        if n.trusted {
            *acct.entry(n.account.clone()).or_default() += n.used;
        }
        nodes.insert(name.clone(), json!({
            "trusted": n.trusted, "available": n.available, "caps": n.caps, "account": n.account, "used": n.used,
            "enrolled_ms": n.enrolled_ms, "last_hb_ms": n.last_hb_ms, "last_hb_age_ms": n.last_hb_ms.map(|l| now.saturating_sub(l)),
            "unavailable_at_ms": n.unavailable_at_ms, "hb_count": n.hb_count,
            "revoke_ms": n.revoke_ms, "first_rejected_ms": n.first_rejected_ms, "last_accepted_ms": n.last_accepted_ms,
            "rejected_after_revoke": n.rejected_after_revoke,
            "assigned_total": n.assigned_total, "delivered": n.delivered, "done": n.done,
        }));
    }
    json!({"now_ms": now, "hb_timeout_ms": s.hb_timeout_ms, "nodes": nodes, "quota_by_account": acct,
        "counters": {"enroll_ok": s.c.enroll_ok, "enroll_rejected": s.c.enroll_rejected, "tls_rejected": s.c.tls_rejected,
            "unknown_cert_rejected": s.c.unknown_cert_rejected, "app_requests": s.c.app_requests}})
}

async fn admin_conn(u: UnixStream, st: Shared, stop: Arc<Notify>) {
    let (rd, mut wr) = tokio::io::split(u);
    let mut rd = BufReader::new(rd);
    while let Ok(Some(line)) = read_frame(&mut rd).await {
        let v: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let now = now_ms();
        let out = {
            let mut s = st.lock().unwrap();
            match v["c"].as_str().unwrap_or("") {
                "mint" => {
                    let ttl = v["ttl_ms"].as_u64().unwrap_or(60_000);
                    let tok = rand_hex(16);
                    s.tokens.insert(tok.clone(), (now + ttl, false));
                    logline(&mut s, &format!("token minted ttl_ms={ttl}"));
                    json!({"token": tok, "expires_ms": now + ttl})
                }
                "revoke" => {
                    let name = v["name"].as_str().unwrap_or("").to_string();
                    match s.nodes.get_mut(&name) {
                        None => json!({"error": "no_such_node"}),
                        Some(n) => {
                            n.trusted = false;
                            n.available = false;
                            n.revoke_ms = Some(now);
                            n.pending.clear();
                            logline(&mut s, &format!("REVOKE {name}"));
                            json!({"revoked": name, "revoke_ms": now})
                        }
                    }
                }
                "assign" => {
                    let id = v["id"].as_str().unwrap_or("").to_string();
                    let need: Vec<String> = v["need"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default();
                    let pick = s
                        .nodes
                        .iter()
                        .filter(|(_, n)| {
                            n.trusted && n.available && need.iter().all(|c| n.caps.contains(c))
                        })
                        .min_by_key(|(name, n)| (n.assigned_total, (*name).clone()))
                        .map(|(k, _)| k.clone());
                    match pick {
                        None => {
                            logline(&mut s, &format!("assign {id} need={need:?} -> NO_NODE"));
                            json!({"node": null})
                        }
                        Some(k) => {
                            let n = s.nodes.get_mut(&k).unwrap();
                            n.assigned_total += 1;
                            n.pending.push(Job {
                                id: id.clone(),
                                need: need.clone(),
                            });
                            logline(&mut s, &format!("assign {id} need={need:?} -> {k}"));
                            json!({"node": k})
                        }
                    }
                }
                "status" => status(&s),
                "shutdown" => {
                    stop.notify_one();
                    json!({"ok": true})
                }
                _ => json!({"error": "unknown_command"}),
            }
        };
        if write_frame(&mut wr, &out).await.is_err() {
            return;
        }
    }
}
