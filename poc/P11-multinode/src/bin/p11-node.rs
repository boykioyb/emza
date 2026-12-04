use p11_multinode::node::{EXIT_CONFIG, EXIT_USAGE, NodeConfig, run};
use p11_multinode::proto::PROTO_VER;

const USAGE: &str = "usage: p11-node <dir> <id> <caps,csv> <ca.der> <enroll_addr> <mtls_addr> <hb_ms> [token]\n\
     token may also come from P11_ENROLL_TOKEN (preferred: keeps it out of the process list)";

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 8 || a.len() > 9 {
        eprintln!("{USAGE}");
        std::process::exit(EXIT_USAGE);
    }
    let Ok(hb_ms) = a[7].parse::<u64>() else {
        eprintln!("p11-node: hb_ms must be a number\n{USAGE}");
        std::process::exit(EXIT_USAGE);
    };
    if hb_ms == 0 || a[2].is_empty() {
        eprintln!("p11-node: hb_ms and id must be non-empty/non-zero\n{USAGE}");
        std::process::exit(EXIT_USAGE);
    }
    let ca = match std::fs::read(&a[4]) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("p11-node: cannot read CA file {}: {e}", a[4]);
            std::process::exit(EXIT_CONFIG);
        }
    };
    // P11_TEST_PROTO_VER: test hook to speak a different wire version (exit 76 case).
    let proto_ver = std::env::var("P11_TEST_PROTO_VER")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(PROTO_VER);
    let cfg = NodeConfig {
        dir: a[1].clone().into(),
        id: a[2].clone(),
        caps: a[3]
            .split(',')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect(),
        ca,
        enroll_addr: a[5].clone(),
        mtls_addr: a[6].clone(),
        hb_ms,
        token: a
            .get(8)
            .cloned()
            .or_else(|| std::env::var("P11_ENROLL_TOKEN").ok()),
        proto_ver,
    };
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    std::process::exit(rt.block_on(run(cfg)));
}
