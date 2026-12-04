//! P11 local scope: real control-plane + node PROCESSES on one machine, mTLS loopback. PROVISIONAL.
use p10_daemon_ipc::frame::Framed;
use p11_multinode::TempDir;
use p11_multinode::pki::{self, Ident, now_ns};
use p11_multinode::proto::*;
use std::collections::BTreeMap;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const HB_MS: u64 = 100;
const TIMEOUT_MS: u64 = 700; // PROVISIONAL threshold

struct Cp {
    dir: TempDir,
    child: Child,
}
impl Cp {
    fn start(tag: &str) -> Cp {
        let dir = TempDir::new(tag);
        let child = Command::new(env!("CARGO_BIN_EXE_p11-cp"))
            .arg(&dir.0)
            .arg(TIMEOUT_MS.to_string())
            .spawn()
            .unwrap();
        let t0 = Instant::now();
        while !dir.0.join("ready").exists() {
            assert!(t0.elapsed() < Duration::from_secs(10), "cp not ready");
            std::thread::sleep(Duration::from_millis(20));
        }
        Cp { dir, child }
    }
    fn port(&self, f: &str) -> String {
        format!(
            "127.0.0.1:{}",
            std::fs::read_to_string(self.dir.0.join(f)).unwrap().trim()
        )
    }
    fn ca(&self) -> Vec<u8> {
        std::fs::read(self.dir.0.join("ca.der")).unwrap()
    }
    async fn admin(&self, r: AdminReq) -> AdminResp {
        let s = tokio::net::UnixStream::connect(self.dir.0.join("admin.sock"))
            .await
            .unwrap();
        let mut f = Framed::new(s);
        f.send(&r).await.unwrap();
        f.recv().await.unwrap()
    }
    async fn status(&self) -> StatusInfo {
        match self.admin(AdminReq::Status).await {
            AdminResp::Status(s) => *s,
            o => panic!("{o:?}"),
        }
    }
    async fn token(&self, ttl_ms: u64) -> String {
        match self.admin(AdminReq::IssueToken { ttl_ms }).await {
            AdminResp::Token { token } => token,
            o => panic!("{o:?}"),
        }
    }
    async fn assign(&self, id: &str, requires: &[&str], units: u64, account: &str) -> AdminResp {
        self.admin(AdminReq::AssignJob {
            job: JobSpec {
                id: id.into(),
                requires: requires.iter().map(|s| s.to_string()).collect(),
                work_ms: 50,
                units,
                account: account.into(),
            },
        })
        .await
    }
    /// Spawn a node process; returns its handle.
    fn node(&self, id: &str, caps: &str, token: Option<&str>, dir: &TempDir) -> Child {
        let mut c = Command::new(env!("CARGO_BIN_EXE_p11-node"));
        c.arg(&dir.0)
            .arg(id)
            .arg(caps)
            .arg(self.dir.0.join("ca.der"))
            .arg(self.port("enroll.port"))
            .arg(self.port("node.port"))
            .arg(HB_MS.to_string())
            .stderr(Stdio::null());
        if let Some(t) = token {
            c.arg(t);
        }
        c.spawn().unwrap()
    }
    async fn wait_status(&self, what: &str, f: impl Fn(&StatusInfo) -> bool) -> StatusInfo {
        let t0 = Instant::now();
        loop {
            let s = self.status().await;
            if f(&s) {
                return s;
            }
            assert!(
                t0.elapsed() < Duration::from_secs(10),
                "timeout waiting: {what}: {s:?}"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}
impl Drop for Cp {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
fn kill(c: &mut Child) {
    let _ = c.kill();
    let _ = c.wait();
}
fn jobs_log(d: &TempDir) -> Vec<String> {
    std::fs::read_to_string(d.0.join("jobs.log"))
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect()
}
fn node_state<'a>(s: &'a StatusInfo, id: &str) -> &'a NodeInfo {
    s.nodes.iter().find(|n| n.id == id).unwrap()
}

/// Enroll nodes a (mac,claude) and b (mac,gpu) and wait until both are online.
async fn two_nodes(cp: &Cp) -> (Child, Child, TempDir, TempDir) {
    let (da, db) = (TempDir::new("na"), TempDir::new("nb"));
    let (ta, tb) = (cp.token(10_000).await, cp.token(10_000).await);
    let a = cp.node("node-a", "mac,claude", Some(&ta), &da);
    let b = cp.node("node-b", "mac,gpu", Some(&tb), &db);
    cp.wait_status("both online", |s| {
        s.nodes.len() == 2
            && s.nodes
                .iter()
                .all(|n| n.state == "online" && n.hb_count >= 2)
    })
    .await;
    (a, b, da, db)
}

#[tokio::test(flavor = "multi_thread")]
async fn enrollment_token_rules_and_two_nodes_register() {
    let cp = Cp::start("enroll");
    // wrong token: process exits 65, nothing registered
    let d0 = TempDir::new("bad");
    let mut bad = cp.node("node-x", "mac", Some("tok-nope"), &d0);
    assert_eq!(bad.wait().unwrap().code(), Some(65), "wrong token");
    // expired token
    let t = cp.token(1).await;
    tokio::time::sleep(Duration::from_millis(50)).await;
    let d1 = TempDir::new("exp");
    let mut exp = cp.node("node-x", "mac", Some(&t), &d1);
    assert_eq!(exp.wait().unwrap().code(), Some(65), "expired token");
    assert_eq!(cp.status().await.nodes.len(), 0);
    // valid: two nodes
    let (mut a, mut b, _da, _db) = two_nodes(&cp).await;
    let s = cp.status().await;
    assert_eq!(s.enroll_ok, 2);
    assert_eq!(s.enroll_rejected, 2);
    // single use: reuse of a consumed token (node-c with a token already spent by node-a)
    let used = cp.token(10_000).await;
    let dc = TempDir::new("nc");
    let mut c1 = cp.node("node-c", "mac", Some(&used), &dc);
    cp.wait_status("c online", |s| s.nodes.len() == 3).await;
    kill(&mut c1);
    let dd = TempDir::new("nd");
    let mut c2 = cp.node("node-d", "mac", Some(&used), &dd);
    assert_eq!(c2.wait().unwrap().code(), Some(65), "reused token");
    let s = cp.status().await;
    assert_eq!(s.enroll_ok, 3);
    assert_eq!(s.enroll_rejected, 3);
    println!(
        "enroll: ok={} rejected={} nodes={:?}",
        s.enroll_ok,
        s.enroll_rejected,
        s.nodes.iter().map(|n| &n.id).collect::<Vec<_>>()
    );
    kill(&mut a);
    kill(&mut b);
}

#[tokio::test(flavor = "multi_thread")]
async fn capability_scheduling_delivery_and_quota_aggregation() {
    let cp = Cp::start("sched");
    let (mut a, mut b, da, db) = two_nodes(&cp).await;
    let r = |x: AdminResp| match x {
        AdminResp::Assigned { node, .. } => node,
        o => format!("{o:?}"),
    };
    assert_eq!(
        r(cp.assign("j-gpu", &["gpu"], 30, "acct-1").await),
        "node-b"
    );
    assert_eq!(
        r(cp.assign("j-claude", &["claude"], 12, "acct-1").await),
        "node-a"
    );
    let none = cp.assign("j-tpu", &["tpu"], 1, "acct-1").await;
    assert_eq!(
        none,
        AdminResp::NoNode {
            reason: "no_node_with_capability".into()
        }
    );
    // idempotent re-assign
    assert_eq!(
        cp.assign("j-gpu", &["gpu"], 30, "acct-1").await,
        AdminResp::Assigned {
            node: "node-b".into(),
            created: false
        }
    );
    cp.wait_status("jobs done", |s| {
        s.jobs.len() == 2 && s.jobs.iter().all(|j| j.state == "done")
    })
    .await;
    // right node ran each job, exactly once
    assert_eq!(jobs_log(&db), vec!["j-gpu"]);
    assert_eq!(jobs_log(&da), vec!["j-claude"]);
    // quota = 30 (node-b) + 12 (node-a), settles at 42 and does not double with more heartbeats
    let s = cp
        .wait_status("quota 42", |s| s.quota.get("acct-1") == Some(&42))
        .await;
    tokio::time::sleep(Duration::from_millis(HB_MS * 5)).await;
    let s2 = cp.status().await;
    assert_eq!(s2.quota, BTreeMap::from([("acct-1".to_string(), 42)]));
    println!(
        "quota={:?} jobs={:?} hb={:?}",
        s2.quota,
        s.jobs,
        s2.nodes.iter().map(|n| n.hb_count).collect::<Vec<_>>()
    );
    // least-loaded spread for a job both can run
    let n1 = r(cp.assign("m1", &["mac"], 1, "acct-2").await);
    let n2 = r(cp.assign("m2", &["mac"], 1, "acct-2").await);
    assert_ne!(n1, n2, "least-loaded should spread");
    kill(&mut a);
    kill(&mut b);
}

#[tokio::test(flavor = "multi_thread")]
async fn dead_node_detected_unavailable_and_not_scheduled() {
    let cp = Cp::start("dead");
    let (mut a, mut b, _da, _db) = two_nodes(&cp).await;
    let mut detect = vec![];
    // job in flight on node-b (long work so it is orphaned by the kill)
    let long = cp
        .admin(AdminReq::AssignJob {
            job: JobSpec {
                id: "long".into(),
                requires: vec!["gpu".into()],
                work_ms: 60_000,
                units: 1,
                account: "acct-1".into(),
            },
        })
        .await;
    assert_eq!(
        long,
        AdminResp::Assigned {
            node: "node-b".into(),
            created: true
        }
    );
    tokio::time::sleep(Duration::from_millis(HB_MS * 4)).await;
    let t_kill = Instant::now();
    kill(&mut b); // SIGKILL
    let s = cp
        .wait_status("node-b unavailable", |s| {
            node_state(s, "node-b").state == "unavailable"
        })
        .await;
    detect.push(t_kill.elapsed().as_millis());
    assert_eq!(node_state(&s, "node-a").state, "online");
    // job in flight is reported orphaned (visible, not silently lost, not rescheduled — P12 scope)
    assert!(
        s.jobs
            .iter()
            .any(|j| j.id == "long" && j.state == "orphaned"),
        "{:?}",
        s.jobs
    );
    // a job needing node-b's capability is refused with a clear reason; a mac job goes to node-a
    assert_eq!(
        cp.assign("g2", &["gpu"], 1, "acct-1").await,
        AdminResp::NoNode {
            reason: "matching_node_unavailable".into()
        }
    );
    assert_eq!(
        cp.assign("m", &["mac"], 1, "acct-1").await,
        AdminResp::Assigned {
            node: "node-a".into(),
            created: true
        }
    );
    println!(
        "kill -> unavailable detected in {detect:?} ms (timeout={TIMEOUT_MS}ms, hb={HB_MS}ms)"
    );
    assert!(
        detect[0] as u64 <= TIMEOUT_MS + 500,
        "detection too slow: {detect:?}"
    );
    kill(&mut a);
}

async fn probe(cp: &Cp, id: Option<&Ident>) -> Result<NodeResp, String> {
    let tcp = tokio::net::TcpStream::connect(cp.port("node.port"))
        .await
        .unwrap();
    let tls = pki::connector(&cp.ca(), id)
        .connect(pki::server_name(), tcp)
        .await
        .map_err(|e| format!("connect: {e}"))?;
    let mut f = Framed::new(tls);
    f.send(&NodeReq::Heartbeat {
        ver: PROTO_VER,
        seq: 1,
        usage: BTreeMap::new(),
        known_jobs: vec![],
        finished_jobs: vec![],
    })
    .await
    .map_err(|e| format!("send: {e:?}"))?;
    f.recv::<NodeResp>()
        .await
        .map_err(|e| format!("recv: {e:?}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn tc_t06_01_mtls_reject_and_revoke() {
    let cp = Cp::start("revoke");
    let (mut a, mut b, _da, db) = two_nodes(&cp).await;
    // (1) no cert / rogue-CA cert: rejected at the handshake, never reach the application layer
    let before = cp.status().await.requests_total;
    let r1 = probe(&cp, None).await;
    let rogue = pki::rogue_client("node-b");
    let r2 = probe(&cp, Some(&rogue)).await;
    println!("no cert -> {r1:?}\nrogue CA -> {r2:?}");
    assert!(r1.is_err() && r2.is_err());
    let s = cp.status().await;
    assert_eq!(
        s.requests_total, before,
        "no app request may be served to them"
    );
    assert!(s.handshake_rejected >= 2);
    // (2) valid node-b identity works, then revoke
    let ident = Ident {
        cert: std::fs::read(db.0.join("node.der")).unwrap(),
        key: std::fs::read(db.0.join("node.key.der")).unwrap(),
    };
    assert!(matches!(
        probe(&cp, Some(&ident)).await,
        Ok(NodeResp::HbOk { .. })
    ));
    // open a long-lived connection BEFORE the revoke, to test the already-established case too
    let tcp = tokio::net::TcpStream::connect(cp.port("node.port"))
        .await
        .unwrap();
    let tls = pki::connector(&cp.ca(), Some(&ident))
        .connect(pki::server_name(), tcp)
        .await
        .unwrap();
    let mut old = Framed::new(tls);
    let hb = NodeReq::Heartbeat {
        ver: PROTO_VER,
        seq: 1,
        usage: BTreeMap::new(),
        known_jobs: vec![],
        finished_jobs: vec![],
    };
    old.send(&hb).await.unwrap();
    assert!(matches!(
        old.recv::<NodeResp>().await,
        Ok(NodeResp::HbOk { .. })
    ));

    let AdminResp::Revoked { revoke_ts_ns } = cp
        .admin(AdminReq::Revoke {
            node_id: "node-b".into(),
        })
        .await
    else {
        panic!()
    };
    let t_rev = now_ns();
    // (a) already-open connection: next heartbeat refused with revoked
    old.send(&hb).await.unwrap();
    let ro = old.recv::<NodeResp>().await;
    // (b) brand-new handshake with the revoked cert: refused in the handshake
    let rn = probe(&cp, Some(&ident)).await;
    let t_rej = now_ns();
    println!("revoked: existing conn -> {ro:?}; new handshake -> {rn:?}");
    assert!(matches!(ro, Ok(NodeResp::Error { ref code }) if code == "revoked"));
    assert!(
        rn.is_err(),
        "revoked cert must not complete a heartbeat: {rn:?}"
    );
    // the node process itself learns and exits with 77 (clear failure path)
    let code = b.wait().unwrap().code();
    println!("node-b exit code {code:?}");
    assert_eq!(code, Some(77), "node-b exit");
    // evidence: revoke command vs first rejected request, as recorded by the control plane
    let s = cp.status().await;
    assert_eq!(s.revoke_ts_ns, revoke_ts_ns);
    assert!(s.first_reject_after_revoke_ns >= revoke_ts_ns);
    let delta_ms = (s.first_reject_after_revoke_ns - revoke_ts_ns) as f64 / 1e6;
    println!(
        "TC-T06-01: revoke_ts={revoke_ts_ns} first_reject={} delta={delta_ms:.2}ms (cp-recorded); harness saw reject {:.2}ms after revoke returned",
        s.first_reject_after_revoke_ns,
        (t_rej - t_rev) as f64 / 1e6
    );
    assert!(delta_ms < 1000.0);
    assert_eq!(node_state(&s, "node-b").state, "revoked");
    // revoked node: not schedulable, cannot re-enroll under same id
    assert_eq!(
        cp.assign("g", &["gpu"], 1, "acct-1").await,
        AdminResp::NoNode {
            reason: "matching_node_unavailable".into()
        }
    );
    let t = cp.token(10_000).await;
    let dn = TempDir::new("re");
    let mut re = cp.node("node-b", "mac,gpu", Some(&t), &dn);
    assert_eq!(
        re.wait().unwrap().code(),
        Some(65),
        "re-enroll under revoked id"
    );
    // node-a unaffected
    assert_eq!(node_state(&s, "node-a").state, "online");
    kill(&mut a);
}

fn wait_exit(c: &mut Child, within: Duration, what: &str) -> Option<i32> {
    let t0 = Instant::now();
    loop {
        if let Some(st) = c.try_wait().unwrap() {
            return st.code();
        }
        if t0.elapsed() > within {
            let _ = c.kill();
            let _ = c.wait();
            panic!("{what}: node still running after {within:?} (must exit, not retry forever)");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Spawn a node by hand with arbitrary addresses (used where there is no live control plane).
fn raw_node(dir: &TempDir, ca: &str, enroll: &str, mtls: &str, token: Option<&str>) -> Child {
    let mut c = Command::new(env!("CARGO_BIN_EXE_p11-node"));
    c.arg(&dir.0)
        .arg("node-x")
        .arg("mac")
        .arg(ca)
        .arg(enroll)
        .arg(mtls)
        .arg(HB_MS.to_string())
        .stderr(Stdio::null());
    if let Some(t) = token {
        c.arg(t);
    }
    c.spawn().unwrap()
}

/// A node that was revoked and is then started again must exit 77 and stop; it must not reconnect forever.
#[tokio::test(flavor = "multi_thread")]
async fn revoked_node_restart_exits_77_and_does_not_reconnect() {
    let cp = Cp::start("revoked-restart");
    let (mut a, mut b, _da, db) = two_nodes(&cp).await;
    assert!(matches!(
        cp.admin(AdminReq::Revoke {
            node_id: "node-b".into()
        })
        .await,
        AdminResp::Revoked { .. }
    ));
    assert_eq!(
        wait_exit(&mut b, Duration::from_secs(10), "first run"),
        Some(77)
    );
    // restart on the same state dir: identity is on disk, handshake is refused with the revoked alert
    let t0 = Instant::now();
    let mut again = cp.node("node-b", "mac,gpu", None, &db);
    let code = wait_exit(&mut again, Duration::from_secs(10), "restart");
    println!(
        "restart after revoke: exit {code:?} after {:?}",
        t0.elapsed()
    );
    assert_eq!(code, Some(77), "revoked node restarted");
    // and the process is really gone: the control plane sees no further handshake attempts from it
    let n1 = cp.status().await.handshake_rejected;
    tokio::time::sleep(Duration::from_millis(600)).await;
    let n2 = cp.status().await.handshake_rejected;
    assert_eq!(n1, n2, "a revoked node must not keep reconnecting");
    kill(&mut a);
}

/// TCP forwarder in front of the enrollment port that can be "down" (accept + close) or "up" (forward).
fn flaky_forwarder(target: String) -> (String, Arc<AtomicBool>) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    let up = Arc::new(AtomicBool::new(false));
    let up2 = up.clone();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            if !up2.load(Ordering::SeqCst) {
                drop(s); // control plane "dies" mid-exchange: accepted, then closed with no answer
                continue;
            }
            let Ok(t) = std::net::TcpStream::connect(&target) else {
                continue; // real control plane gone: connection refused behind the forwarder
            };
            for (mut a, mut b) in [(s.try_clone().unwrap(), t.try_clone().unwrap()), (t, s)] {
                std::thread::spawn(move || {
                    let _ = std::io::copy(&mut a, &mut b);
                    let _ = b.shutdown(std::net::Shutdown::Both);
                });
            }
        }
    });
    (addr, up)
}

/// The control plane dies during enrollment (connection dropped, then refused): the node does NOT exit
/// (TL's decision: transient = retry with backoff), stores nothing, and enrolls once the control plane is back.
#[tokio::test(flavor = "multi_thread")]
async fn enroll_survives_control_plane_dying_mid_enroll() {
    let mut cp = Cp::start("enroll-die");
    let ca_file = cp.dir.0.join("ca.der");
    let ca = ca_file.to_str().unwrap().to_string();
    let mtls_addr = cp.port("node.port");
    let tok = cp.token(10_000).await;
    let (fwd, up) = flaky_forwarder(cp.port("enroll.port"));

    // (a) the peer drops every connection: node keeps retrying, is still alive after several attempts, wrote nothing
    let da = TempDir::new("die-a");
    let mut n = raw_node(&da, &ca, &fwd, &mtls_addr, Some(&tok));
    std::thread::sleep(Duration::from_millis(2500)); // > 5 attempts at 200ms..2s backoff
    assert!(
        n.try_wait().unwrap().is_none(),
        "node must not exit while the control plane is down"
    );
    assert!(!da.0.join("node.der").exists() && !da.0.join("node.key.der").exists());
    assert_eq!(cp.status().await.enroll_ok, 0);

    // (b) control plane comes back (forwarder up): the SAME node process enrolls with the SAME token
    up.store(true, Ordering::SeqCst);
    let st = cp
        .wait_status("node-x online after recovery", |s| {
            s.nodes.len() == 1 && s.nodes[0].state == "online" && s.nodes[0].hb_count >= 1
        })
        .await;
    assert_eq!(st.enroll_ok, 1);
    assert!(da.0.join("node.der").exists());
    kill(&mut n);

    // (c) control plane process really killed: refused connections, node still retries, no exit, no files
    let _ = cp.child.kill();
    let _ = cp.child.wait();
    let db = TempDir::new("die-b");
    let tok2 = "tok-never-issued";
    let mut n = raw_node(&db, &ca, &fwd, &mtls_addr, Some(tok2));
    std::thread::sleep(Duration::from_millis(2500));
    assert!(
        n.try_wait().unwrap().is_none(),
        "node must not exit while the control plane is dead"
    );
    assert!(!db.0.join("node.der").exists() && !db.0.join("node.key.der").exists());
    kill(&mut n);
    println!(
        "enroll: node survives CP drop + kill (no exit, no stored state), enrolls on recovery"
    );
}

/// The exit-code contract for the remaining codes: 64 usage, 76 protocol mismatch, 78 broken config.
#[tokio::test(flavor = "multi_thread")]
async fn node_exit_code_contract_64_76_78() {
    let cp = Cp::start("exit-codes");
    let (ca_file, e, m) = (
        cp.dir.0.join("ca.der"),
        cp.port("enroll.port"),
        cp.port("node.port"),
    );
    let ca = ca_file.to_str().unwrap();
    let w = Duration::from_secs(10);
    // 64: wrong number of arguments / non-numeric hb
    let mut c = Command::new(env!("CARGO_BIN_EXE_p11-node"))
        .arg("only-one")
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    assert_eq!(wait_exit(&mut c, w, "usage"), Some(64));
    let d0 = TempDir::new("ec0");
    let mut c = Command::new(env!("CARGO_BIN_EXE_p11-node"))
        .args([d0.0.to_str().unwrap(), "n", "mac", ca, &e, &m, "abc"])
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    assert_eq!(wait_exit(&mut c, w, "usage hb"), Some(64));
    // 76: node speaks another wire version -> enrolment refused as proto_mismatch (token not burnt)
    let d1 = TempDir::new("ec1");
    let tok = cp.token(10_000).await;
    let mut c = Command::new(env!("CARGO_BIN_EXE_p11-node"))
        .args([d1.0.to_str().unwrap(), "n1", "mac", ca, &e, &m, "100", &tok])
        .env("P11_TEST_PROTO_VER", "999")
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    assert_eq!(wait_exit(&mut c, w, "proto"), Some(76));
    assert!(!d1.0.join("node.der").exists());
    let mut c = cp.node("n1", "mac", Some(&tok), &d1); // same token, right version: still valid
    cp.wait_status("n1 online", |s| {
        s.nodes.iter().any(|n| n.id == "n1" && n.state == "online")
    })
    .await;
    kill(&mut c);
    // 78: no identity and no token; one identity file only; garbage identity; missing/garbage CA
    let d2 = TempDir::new("ec2");
    let mut c = raw_node(&d2, ca, &e, &m, None);
    assert_eq!(wait_exit(&mut c, w, "no token"), Some(78));
    let mut c = raw_node(&d2, ca, &e, &m, Some(""));
    assert_eq!(wait_exit(&mut c, w, "empty token"), Some(78));
    let d3 = TempDir::new("ec3");
    std::fs::write(d3.0.join("node.der"), b"not a cert").unwrap();
    let mut c = raw_node(&d3, ca, &e, &m, None);
    assert_eq!(wait_exit(&mut c, w, "half identity"), Some(78));
    std::fs::write(d3.0.join("node.key.der"), b"not a key").unwrap();
    let mut c = raw_node(&d3, ca, &e, &m, None);
    assert_eq!(wait_exit(&mut c, w, "garbage identity"), Some(78));
    let junk = d3.0.join("junk.der");
    std::fs::write(&junk, b"junk").unwrap();
    let mut c = raw_node(&d2, junk.to_str().unwrap(), &e, &m, Some(&tok));
    assert_eq!(wait_exit(&mut c, w, "garbage ca"), Some(78));
    let mut c = raw_node(&d2, "/nonexistent/ca.der", &e, &m, Some(&tok));
    assert_eq!(wait_exit(&mut c, w, "missing ca"), Some(78));
}
