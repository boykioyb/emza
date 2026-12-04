//! Simulated UI client process. usage: p10-ui <dir> <uds|mtls> <after_cursor> <start_key|-> <ticks> <interval_ms>
//! Prints "EV <cursor>" per event (flushed) so the harness knows the last cursor even after SIGKILL.
use p10_daemon_ipc::client::*;
use p10_daemon_ipc::proto::*;
use std::io::Write;
#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[1]);
    let t = if a[2] == "uds" {
        Target::Uds(dir.join("daemon.sock"))
    } else {
        let port = std::fs::read_to_string(dir.join("tcp.port")).unwrap();
        let id = p10_daemon_ipc::tls::read_ident(&dir, "client");
        Target::Mtls {
            addr: format!("127.0.0.1:{port}"),
            ca: std::fs::read(dir.join("ca.der")).unwrap(),
            client: Some((id.cert, id.key)),
        }
    };
    let after: u64 = a[3].parse().unwrap();
    if a[4] != "-" {
        let (mut c, _, _) = connect(&t).await.unwrap();
        let r = rpc(
            &mut c,
            &Req::StartJob {
                key: a[4].clone(),
                ticks: a[5].parse().unwrap(),
                interval_ms: a[6].parse().unwrap(),
            },
        )
        .await
        .unwrap();
        println!("START {r:?}");
    }
    let mut led = Ledger {
        last: after,
        ..Default::default()
    };
    let mut out = std::io::stdout();
    let r = stream_once(&t, &mut led, &Stop::JobDone, &mut |e| {
        println!("EV {}", e.cursor);
        let _ = out.flush();
    })
    .await;
    println!("END {r:?}");
}
