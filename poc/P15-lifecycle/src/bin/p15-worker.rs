//! Session worker: holds `P15_MEM_MB` MiB of touched memory and a counter. Exits when stdin closes (supervisor died),
//! unless P15_IGNORE_EOF=1 (test hook that simulates a worker which leaks past its supervisor).
use std::io::{BufRead, Write};

fn main() {
    let state = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: p15-worker <state-file>");
        std::process::exit(64)
    });
    let mb: usize = std::env::var("P15_MEM_MB")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(32);
    let mut ballast = vec![0u8; mb << 20];
    for (i, b) in ballast.iter_mut().enumerate().step_by(4096) {
        *b = (i >> 12) as u8; // touch every page so it is resident
    }
    let mut counter: u64 = std::fs::read_to_string(&state)
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0);
    let ignore = std::env::var("P15_IGNORE_EOF").as_deref() == Ok("1");
    let out = std::io::stdout();
    writeln!(out.lock(), "READY").unwrap();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        match line.trim() {
            "inc" => {
                counter += 1;
                std::hint::black_box(&ballast);
                writeln!(out.lock(), "{counter}").unwrap();
            }
            "snapshot" => {
                std::fs::write(&state, counter.to_string()).unwrap();
                writeln!(out.lock(), "saved").unwrap();
                std::process::exit(0);
            }
            _ => writeln!(out.lock(), "?").unwrap(),
        }
    }
    if ignore {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
}
