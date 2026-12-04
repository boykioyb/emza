//! Operator / probe client for the control plane admin socket. One JSON line on stdout.
//! Exit: 0 ok, 1 the control plane answered with an error (or a probe result differs from --expect),
//! 64 bad arguments, 69 control plane not reachable.
//!   p11-ctl token  <dir> [ttl_ms]                      -> {"token":"tok-..."}
//!   p11-ctl status <dir>                               -> StatusInfo JSON
//!   p11-ctl assign <dir> <job_id> <requires,csv> [work_ms units account]
//!   p11-ctl revoke <dir> <node_id>
//!   p11-ctl enroll-raw <dir> <token> <node_id>         -> enrollment attempt without a node process; key is discarded
//!   p11-ctl probe  <dir> none|rogue                    -> mTLS handshake+heartbeat with no cert / a cert from an untrusted CA
use p10_daemon_ipc::frame::Framed;
use p11_multinode::pki;
use p11_multinode::proto::*;
use std::path::PathBuf;

fn usage() -> ! {
    eprintln!(
        "{}",
        include_str!("p11-ctl.rs")
            .lines()
            .take(9)
            .skip(3)
            .collect::<Vec<_>>()
            .join("\n")
    );
    std::process::exit(64)
}

async fn admin(dir: &std::path::Path, r: AdminReq) -> AdminResp {
    let s = match tokio::net::UnixStream::connect(dir.join("admin.sock")).await {
        Ok(s) => s,
        Err(e) => {
            eprintln!("p11-ctl: admin.sock: {e}");
            std::process::exit(69)
        }
    };
    let mut f = Framed::new(s);
    f.send(&r).await.unwrap_or_else(|_| std::process::exit(69));
    f.recv().await.unwrap_or_else(|_| std::process::exit(69))
}

fn port(dir: &std::path::Path, f: &str) -> String {
    let p = std::fs::read_to_string(dir.join(f)).unwrap_or_else(|_| std::process::exit(69));
    format!("127.0.0.1:{}", p.trim())
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        usage();
    }
    let dir = PathBuf::from(&a[2]);
    let (out, ok) = match a[1].as_str() {
        "token" => {
            let ttl = a
                .get(3)
                .map_or(60_000, |v| v.parse().unwrap_or_else(|_| usage()));
            let r = admin(&dir, AdminReq::IssueToken { ttl_ms: ttl }).await;
            let ok = matches!(r, AdminResp::Token { .. });
            (serde_json::to_string(&r).unwrap(), ok)
        }
        "status" => {
            let r = admin(&dir, AdminReq::Status).await;
            let ok = matches!(r, AdminResp::Status(_));
            (serde_json::to_string(&r).unwrap(), ok)
        }
        "assign" => {
            if a.len() < 5 {
                usage();
            }
            let n = |i: usize, d: u64| {
                a.get(i)
                    .map_or(d, |v| v.parse().unwrap_or_else(|_| usage()))
            };
            let r = admin(
                &dir,
                AdminReq::AssignJob {
                    job: JobSpec {
                        id: a[3].clone(),
                        requires: a[4]
                            .split(',')
                            .filter(|s| !s.is_empty())
                            .map(String::from)
                            .collect(),
                        work_ms: n(5, 50),
                        units: n(6, 1),
                        account: a.get(7).cloned().unwrap_or_else(|| "acct".into()),
                    },
                },
            )
            .await;
            let ok = matches!(r, AdminResp::Assigned { .. });
            (serde_json::to_string(&r).unwrap(), ok)
        }
        "revoke" => {
            if a.len() < 4 {
                usage();
            }
            let r = admin(
                &dir,
                AdminReq::Revoke {
                    node_id: a[3].clone(),
                },
            )
            .await;
            let ok = matches!(r, AdminResp::Revoked { .. });
            (serde_json::to_string(&r).unwrap(), ok)
        }
        "enroll-raw" => {
            if a.len() < 5 {
                usage();
            }
            let ca = std::fs::read(dir.join("ca.der")).unwrap_or_else(|_| std::process::exit(69));
            let tcp = tokio::net::TcpStream::connect(port(&dir, "enroll.port"))
                .await
                .unwrap_or_else(|_| std::process::exit(69));
            let tls = pki::connector(&ca, None)
                .connect(pki::server_name(), tcp)
                .await
                .unwrap_or_else(|_| std::process::exit(69));
            let mut f = Framed::new(tls);
            f.send(&EnrollReq {
                ver: PROTO_VER,
                token: a[3].clone(),
                node_id: a[4].clone(),
                caps: vec![],
            })
            .await
            .unwrap_or_else(|_| std::process::exit(69));
            match f.recv::<EnrollResp>().await {
                Ok(EnrollResp::Ok { .. }) => (r#"{"enroll":"ok"}"#.into(), true),
                Ok(EnrollResp::Error { code }) => {
                    (format!(r#"{{"enroll":"rejected","code":"{code}"}}"#), false)
                }
                Err(e) => (format!(r#"{{"enroll":"error","detail":"{e:?}"}}"#), false),
            }
        }
        "probe" => {
            let mode = a.get(3).map(String::as_str).unwrap_or_else(|| usage());
            let ca = std::fs::read(dir.join("ca.der")).unwrap_or_else(|_| std::process::exit(69));
            let rogue = pki::rogue_client("probe");
            let id = match mode {
                "none" => None,
                "rogue" => Some(&rogue),
                _ => usage(),
            };
            let tcp = tokio::net::TcpStream::connect(port(&dir, "node.port"))
                .await
                .unwrap_or_else(|_| std::process::exit(69));
            // exit 0 = rejected as required; exit 1 = the control plane served a heartbeat (a defect)
            let r: Result<NodeResp, String> = async {
                let tls = pki::connector(&ca, id)
                    .connect(pki::server_name(), tcp)
                    .await
                    .map_err(|e| e.to_string())?;
                let mut f = Framed::new(tls);
                f.send(&NodeReq::Heartbeat {
                    ver: PROTO_VER,
                    seq: 1,
                    usage: Default::default(),
                    known_jobs: vec![],
                    finished_jobs: vec![],
                })
                .await
                .map_err(|e| format!("{e:?}"))?;
                f.recv::<NodeResp>().await.map_err(|e| format!("{e:?}"))
            }
            .await;
            match r {
                Err(e) => (
                    format!(
                        r#"{{"probe":"{mode}","result":"rejected","detail":{}}}"#,
                        serde_json::to_string(&e).unwrap()
                    ),
                    true,
                ),
                Ok(resp) => (
                    format!(
                        r#"{{"probe":"{mode}","result":"SERVED","resp":{}}}"#,
                        serde_json::to_string(&resp).unwrap()
                    ),
                    false,
                ),
            }
        }
        _ => usage(),
    };
    println!("{out}");
    std::process::exit(if ok { 0 } else { 1 });
}
