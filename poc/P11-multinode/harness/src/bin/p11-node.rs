//! Node process: enrolls with a token once, then heartbeats over mTLS, runs assigned (mock) jobs.
//! Exit codes: 3 = revoked by control plane, 4 = enrollment rejected, 5 = setup error.
use p11_harness::pki::{self, Ident};
use p11_harness::proto::*;
use p11_harness::util::*;
use serde_json::Value;
use std::io::Write;
use std::path::PathBuf;
use tokio::io::BufReader;
use tokio::net::TcpStream;

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter()
        .position(|a| a == k)
        .and_then(|i| args.get(i + 1))
        .cloned()
}
fn say(name: &str, m: &str) {
    eprintln!("{} node={name} {m}", now_ms());
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(arg(&a, "--dir").expect("--dir"));
    let ctl = PathBuf::from(arg(&a, "--ctl-dir").expect("--ctl-dir"));
    let name = arg(&a, "--name").expect("--name");
    let caps: Vec<String> = arg(&a, "--caps")
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    let account = arg(&a, "--account").unwrap_or_else(|| "acct-test".into());
    let used0: u64 = arg(&a, "--used").map_or(0, |v| v.parse().unwrap());
    let hb_ms: u64 = arg(&a, "--hb-ms").map_or(500, |v| v.parse().unwrap());
    mkdir_private(&dir).unwrap();

    let ca = std::fs::read(ctl.join("ca.der")).unwrap_or_else(|_| {
        say(&name, "no ca.der");
        std::process::exit(5)
    });
    let ports: Value = serde_json::from_slice(
        &std::fs::read(ctl.join("ports.json")).unwrap_or_else(|_| std::process::exit(5)),
    )
    .unwrap();
    let (p_enroll, p_mtls) = (
        ports["enroll"].as_u64().unwrap() as u16,
        ports["mtls"].as_u64().unwrap() as u16,
    );

    let (cp, kp) = (dir.join("node.der"), dir.join("node.key.der"));
    if !cp.exists() {
        let token = arg(&a, "--token").unwrap_or_else(|| {
            say(&name, "no cert and no --token");
            std::process::exit(5)
        });
        let c = pki::connector(&ca, None);
        let tcp = TcpStream::connect(("127.0.0.1", p_enroll)).await.unwrap();
        let tls = c.connect(pki::server_name(), tcp).await.unwrap();
        let (rd, mut wr) = tokio::io::split(tls);
        write_frame(
            &mut wr,
            &EnrollReq::Enroll {
                token,
                name: name.clone(),
                caps,
            },
        )
        .await
        .unwrap();
        let line = read_frame(&mut BufReader::new(rd))
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
        match serde_json::from_str::<EnrollResp>(&line) {
            Ok(EnrollResp::EnrollOk { cert_hex, key_hex }) => {
                std::fs::write(&cp, unhex(&cert_hex).unwrap()).unwrap();
                write_secret(&kp, &unhex(&key_hex).unwrap()).unwrap();
                say(&name, "ENROLLED");
            }
            Ok(EnrollResp::Error { code }) => {
                say(&name, &format!("ENROLL REJECTED {code}"));
                std::process::exit(4)
            }
            Err(_) => {
                say(&name, "ENROLL bad response");
                std::process::exit(4)
            }
        }
    }
    let ident = Ident {
        cert: std::fs::read(&cp).unwrap(),
        key: std::fs::read(&kp).unwrap(),
    };
    let conn = pki::connector(&ca, Some(&ident));
    let mut done: Vec<String> = vec![];
    say(&name, &format!("RUNNING pid={}", std::process::id()));
    loop {
        let Ok(tcp) = TcpStream::connect(("127.0.0.1", p_mtls)).await else {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            continue;
        };
        let Ok(tls) = conn.connect(pki::server_name(), tcp).await else {
            say(&name, "tls connect failed");
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            continue;
        };
        let (rd, mut wr) = tokio::io::split(tls);
        let mut rd = BufReader::new(rd);
        loop {
            let used = std::fs::read_to_string(dir.join("used"))
                .ok()
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(used0);
            let req = NodeReq::Heartbeat {
                account: account.clone(),
                used,
                done_jobs: std::mem::take(&mut done),
            };
            if write_frame(&mut wr, &req).await.is_err() {
                break;
            }
            match read_frame(&mut rd).await {
                Ok(Some(l)) => match serde_json::from_str::<NodeResp>(&l) {
                    Ok(NodeResp::HbOk { jobs }) => {
                        for j in jobs {
                            let mut f = std::fs::OpenOptions::new()
                                .create(true)
                                .append(true)
                                .open(dir.join("jobs.log"))
                                .unwrap();
                            writeln!(f, "{} {}", now_ms(), j.id).unwrap();
                            say(&name, &format!("JOB {} need={:?}", j.id, j.need));
                            done.push(j.id);
                        }
                    }
                    Ok(NodeResp::Error { code }) if code == "revoked" => {
                        say(&name, "REVOKED by control plane, exiting 3");
                        std::process::exit(3)
                    }
                    _ => break,
                },
                _ => break,
            }
            tokio::time::sleep(std::time::Duration::from_millis(hb_ms)).await;
        }
        // connection lost: if the control plane closed because of revoke we reconnect once and get "revoked"
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
}
