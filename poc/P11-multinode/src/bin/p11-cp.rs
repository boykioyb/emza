use p11_multinode::cp::{Config, run};
use std::time::Duration;
#[tokio::main]
async fn main() {
    let a: Vec<String> = std::env::args().collect();
    let Some(dir) = a.get(1).map(std::path::PathBuf::from) else {
        eprintln!("usage: p11-cp <dir> [hb_timeout_ms]");
        std::process::exit(64);
    };
    let ms: u64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1500);
    if let Err(e) = run(Config {
        dir,
        hb_timeout: Duration::from_millis(ms),
    })
    .await
    {
        eprintln!("p11-cp: {e}");
        std::process::exit(1);
    }
}
