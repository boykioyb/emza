//! Admin / probe client. Prints one JSON line. Exit 0 = ok (probes: rejected as expected), 1 = unexpected.
use p11_harness::pki;
use p11_harness::proto::*;
use p11_harness::util::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use tokio::io::{AsyncWriteExt, BufReader};
use tokio::net::{TcpStream, UnixStream};

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter()
        .position(|a| a == k)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

async fn admin(dir: &std::path::Path, req: Value) -> Value {
    let u = UnixStream::connect(dir.join("admin.sock"))
        .await
        .expect("admin.sock");
    let (rd, mut wr) = tokio::io::split(u);
    write_frame(&mut wr, &req).await.unwrap();
    let l = read_frame(&mut BufReader::new(rd)).await.unwrap().unwrap();
    serde_json::from_str(&l).unwrap()
}

#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cmd = a.get(1).cloned().unwrap_or_default();
    let dir = PathBuf::from(arg(&a, "--dir").expect("--dir"));
    let out: Value = match cmd.as_str() {
        "mint" => admin(&dir, json!({"c":"mint","ttl_ms": arg(&a,"--ttl-ms").map_or(60000, |v| v.parse::<u64>().unwrap())})).await,
        "status" => admin(&dir, json!({"c":"status"})).await,
        "revoke" => admin(&dir, json!({"c":"revoke","name": arg(&a,"--name")})).await,
        "assign" => admin(&dir, json!({"c":"assign","id": arg(&a,"--id"),
            "need": arg(&a,"--need").unwrap_or_default().split(',').filter(|s| !s.is_empty()).collect::<Vec<_>>()})).await,
        "shutdown" => admin(&dir, json!({"c":"shutdown"})).await,
        "enroll-raw" => {
            // Enrollment attempt without starting a node (negative token tests). Never keeps the key.
            let ca = std::fs::read(dir.join("ca.der")).unwrap();
            let ports: Value = serde_json::from_slice(&std::fs::read(dir.join("ports.json")).unwrap()).unwrap();
            let tcp = TcpStream::connect(("127.0.0.1", ports["enroll"].as_u64().unwrap() as u16)).await.unwrap();
            let tls = pki::connector(&ca, None).connect(pki::server_name(), tcp).await.unwrap();
            let (rd, mut wr) = tokio::io::split(tls);
            write_frame(&mut wr, &EnrollReq::Enroll { token: arg(&a, "--token").unwrap_or_default(), name: arg(&a, "--name").unwrap(), caps: vec![] }).await.unwrap();
            let l = read_frame(&mut BufReader::new(rd)).await.ok().flatten().unwrap_or_default();
            match serde_json::from_str::<EnrollResp>(&l) {
                Ok(EnrollResp::Error { code }) => json!({"enroll": "rejected", "code": code}),
                Ok(EnrollResp::EnrollOk { .. }) => json!({"enroll": "ok"}),
                Err(_) => json!({"enroll": "no_response"}),
            }
        }
        "probe-nocert" | "probe-rogue" => {
            // mTLS probe: must fail at handshake (or before any application response); an app reply = FAIL.
            let ca = std::fs::read(dir.join("ca.der")).unwrap();
            let ports: Value = serde_json::from_slice(&std::fs::read(dir.join("ports.json")).unwrap()).unwrap();
            let rogue = pki::rogue_ident();
            let id = if cmd == "probe-rogue" { Some(&rogue) } else { None };
            let tcp = TcpStream::connect(("127.0.0.1", ports["mtls"].as_u64().unwrap() as u16)).await.unwrap();
            let r: Result<String, String> = async {
                let tls = pki::connector(&ca, id).connect(pki::server_name(), tcp).await.map_err(|e| format!("connect: {e}"))?;
                let (rd, mut wr) = tokio::io::split(tls);
                let req = NodeReq::Heartbeat { account: "probe".into(), used: 0, done_jobs: vec![] };
                write_frame(&mut wr, &req).await.map_err(|e| format!("write: {e}"))?;
                let _ = wr.flush().await;
                match read_frame(&mut BufReader::new(rd)).await {
                    Ok(Some(l)) => Ok(l),
                    Ok(None) => Err("eof_no_app_response".into()),
                    Err(e) => Err(format!("read: {e}")),
                }
            }.await;
            match r {
                Err(e) => json!({"probe": cmd, "result": "rejected", "detail": e}),
                Ok(l) => { println!("{}", json!({"probe": cmd, "result": "ACCEPTED", "app_response": l})); std::process::exit(1) }
            }
        }
        _ => { eprintln!("usage: p11-ctl mint|status|revoke|assign|shutdown|enroll-raw|probe-nocert|probe-rogue --dir D"); std::process::exit(2) }
    };
    println!("{out}");
}
