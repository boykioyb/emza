//! usage: p10-daemon <dir> [retention] ; <dir> must contain ca.der, server.der, server.key.der
#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let dir = std::path::PathBuf::from(&a[1]);
    let retention = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(100_000);
    if let Err(e) = p10_daemon_ipc::server::run(p10_daemon_ipc::server::Config {
        dir,
        retention,
        tcp_addr: "127.0.0.1:0".into(),
    })
    .await
    {
        eprintln!("daemon error: {e}");
        std::process::exit(1);
    }
}
