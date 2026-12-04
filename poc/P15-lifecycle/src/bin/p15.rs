//! p15 CLI. Exit: 0 ok, 1 operation failed / refused, 64 bad arguments.
//!   p15 sup   <dir> <worker-bin> <name> <mem_mb> [ignore_eof]   start a session, print "worker=<pid>", then wait (kill -9 me to orphan it)
//!   p15 sweep <dir>                                              kill workers whose supervisor is dead
//!   p15 gc-plan  <repo> <wt_root> <leases> <base>                dry run
//!   p15 gc-apply <repo> <wt_root> <leases> <base> <plan_id>      apply an authorized plan
use p15::{gc, session};
use std::path::Path;
use std::time::Instant;

fn usage() -> ! {
    eprintln!("usage: p15 sup|sweep|gc-plan|gc-apply ... (see src/bin/p15.rs)");
    std::process::exit(64)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = |i: usize| a.get(i).map(String::as_str).unwrap_or_else(|| usage());
    match g(1) {
        "sup" => {
            let mut s = session::Supervisor::new(
                Path::new(g(2)),
                Path::new(g(3)),
                g(5).parse().unwrap_or_else(|_| usage()),
            );
            s.ignore_eof = a.get(6).is_some_and(|v| v == "1");
            match s.open(g(4), Instant::now()) {
                Ok(pid) => println!("worker={pid}"),
                Err(e) => {
                    eprintln!("{e:?}");
                    std::process::exit(1)
                }
            }
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
        }
        "sweep" => {
            let k = session::sweep_orphans(Path::new(g(2)));
            println!("killed={k:?}");
        }
        "gc-plan" => match gc::plan(Path::new(g(2)), Path::new(g(3)), Path::new(g(4)), g(5)) {
            Ok(p) => {
                println!("plan_id={}", p.id);
                p.collect
                    .iter()
                    .for_each(|i| println!("collect {}", i.name));
                p.keep.iter().for_each(|(n, r)| println!("keep {n} {r}"));
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        },
        "gc-apply" => match gc::apply(
            Path::new(g(2)),
            Path::new(g(3)),
            Path::new(g(4)),
            g(5),
            g(6),
        ) {
            Ok(r) => {
                println!("removed={:?} verified={}", r.removed, r.verified);
                std::process::exit(if r.verified { 0 } else { 1 })
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        },
        _ => usage(),
    }
}
