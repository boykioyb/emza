use p15::gc;
use p15::queue::{BoundedQueue, LruCache, Policy, Push};
use p15::session::{Supervisor, sweep_orphans};
use p15::sys;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const WORKER: &str = env!("CARGO_BIN_EXE_p15-worker");
const CLI: &str = env!("CARGO_BIN_EXE_p15");

struct Tmp(PathBuf);
impl Tmp {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "p15-{tag}-{}-{}",
            std::process::id(),
            Instant::now().elapsed().as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Tmp(p)
    }
}
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn wait_until(secs: u64, f: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    f()
}

#[test]
fn idle_session_is_suspended_rss_drops_and_state_resumes() {
    let t = Tmp::new("idle");
    let mut s = Supervisor::new(&t.0, Path::new(WORKER), 64);
    let t0 = Instant::now();
    s.open("a", t0).unwrap();
    s.open("b", t0).unwrap();
    for _ in 0..3 {
        s.call("a", "inc", t0).unwrap();
    }
    let (pa, pb) = (s.pid("a").unwrap(), s.pid("b").unwrap());
    let before = sys::rss_kb(pa).unwrap();
    println!(
        "RSS before suspend: worker a = {before} KiB, supervisor(test) = {} KiB",
        sys::self_rss_kb()
    );
    assert!(
        before > 60_000,
        "worker should hold ~64 MiB resident, got {before} KiB"
    );
    // b is used at +10 min; a is idle since t0
    s.call("b", "inc", t0 + Duration::from_secs(600)).unwrap();
    assert!(
        s.tick(t0 + Duration::from_secs(14 * 60)).is_empty(),
        "14 min idle must not suspend"
    );
    assert!(sys::alive(pa));
    let suspended = s.tick(t0 + Duration::from_secs(16 * 60));
    assert_eq!(
        suspended,
        vec!["a".to_string()],
        "only the session idle >15 min is suspended"
    );
    assert!(
        wait_until(3, || !sys::alive(pa)),
        "suspended worker process must be gone"
    );
    println!(
        "RSS after suspend: worker a = {:?} (process exited), worker b still {} KiB",
        sys::rss_kb(pa),
        sys::rss_kb(pb).unwrap()
    );
    assert!(s.is_suspended("a") && !s.is_suspended("b") && sys::alive(pb));
    assert!(s.state_file("a").unwrap().exists());
    // resume: new process, counter continues from the snapshot
    let r = s
        .call("a", "inc", t0 + Duration::from_secs(17 * 60))
        .unwrap();
    assert_eq!(r, "4", "state must survive suspend/resume");
    assert_ne!(s.pid("a").unwrap(), pa);
    s.shutdown();
    assert!(wait_until(3, || !sys::alive(pb)));
}

fn spawn_sup(dir: &Path, ignore_eof: bool) -> (std::process::Child, u32) {
    let mut c = Command::new(CLI)
        .args([
            "sup",
            dir.to_str().unwrap(),
            WORKER,
            "w1",
            "8",
            if ignore_eof { "1" } else { "0" },
        ])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut l = String::new();
    BufReader::new(c.stdout.as_mut().unwrap())
        .read_line(&mut l)
        .unwrap();
    let pid: u32 = l.trim().strip_prefix("worker=").expect(&l).parse().unwrap();
    (c, pid)
}

#[test]
fn orphan_worker_exits_when_supervisor_is_killed() {
    let t = Tmp::new("orph1");
    let (mut sup, w) = spawn_sup(&t.0, false);
    assert!(sys::alive(w));
    sup.kill().unwrap();
    sup.wait().unwrap();
    assert!(
        wait_until(5, || !sys::alive(w)),
        "worker must exit by itself on stdin EOF"
    );
}

#[test]
fn leaked_worker_is_killed_by_registry_sweep_but_pid_reuse_is_guarded() {
    let t = Tmp::new("orph2");
    let (mut sup, w) = spawn_sup(&t.0, true); // worker ignores EOF: simulates a leak
    sup.kill().unwrap();
    sup.wait().unwrap();
    std::thread::sleep(Duration::from_millis(500));
    assert!(
        sys::alive(w),
        "precondition: leaked worker outlives its supervisor"
    );
    // an unrelated live process with a stale registry entry (wrong start time) must NOT be killed
    let mut innocent = Command::new("sleep").arg("30").spawn().unwrap();
    let mut dead = Command::new("true").spawn().unwrap();
    dead.wait().unwrap();
    std::fs::write(
        t.0.join("registry/innocent.json"),
        format!("{{\"name\":\"innocent\",\"worker\":{},\"supervisor\":{},\"lstart\":\"Thu Jan  1 00:00:00 1970\"}}", innocent.id(), dead.id()),
    )
    .unwrap();
    let o = Command::new(CLI)
        .args(["sweep", t.0.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    assert!(
        wait_until(3, || !sys::alive(w)),
        "sweep must kill the leaked worker: {}",
        String::from_utf8_lossy(&o.stdout)
    );
    assert!(
        sys::alive(innocent.id()),
        "recycled-pid guard: unrelated process survives"
    );
    assert!(!t.0.join("registry/innocent.json").exists() && !t.0.join("registry/w1.json").exists());
    assert!(sweep_orphans(&t.0).is_empty(), "second sweep finds nothing");
    innocent.kill().unwrap();
    innocent.wait().unwrap();
}

fn git(repo: &Path, args: &[&str]) {
    let o = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
}
fn add_wt(repo: &Path, root: &Path, name: &str) -> PathBuf {
    let p = root.join(name);
    git(
        repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &format!("br-{name}"),
            p.to_str().unwrap(),
            "main",
        ],
    );
    p
}

#[test]
fn worktree_gc_dry_run_authorize_verify_and_never_deletes_protected() {
    let t = Tmp::new("gc");
    let (repo, root, leases) = (t.0.join("repo"), t.0.join("wt"), t.0.join("leases"));
    for d in [&repo, &root, &leases] {
        std::fs::create_dir_all(d).unwrap();
    }
    git(&repo, &["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("f.txt"), "x").unwrap();
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    for n in ["orphan", "stale", "leased", "dep", "dirty", "unmerged"] {
        add_wt(&repo, &root, n);
    }
    std::fs::write(root.join("dirty/new.txt"), "wip").unwrap();
    std::fs::write(root.join("unmerged/c.txt"), "c").unwrap();
    git(&root.join("unmerged"), &["add", "."]);
    git(&root.join("unmerged"), &["commit", "-q", "-m", "wip"]);
    let mut dead = Command::new("true").spawn().unwrap();
    dead.wait().unwrap();
    std::fs::write(leases.join("stale.lease"), format!("pid={}\n", dead.id())).unwrap(); // dead owner = no lease
    std::fs::write(
        leases.join("leased.lease"),
        format!("pid={}\ndepends=dep\n", std::process::id()),
    )
    .unwrap();

    let p = gc::plan(&repo, &root, &leases, "main").unwrap();
    let names: Vec<_> = p.collect.iter().map(|i| i.name.as_str()).collect();
    println!("plan {} collect={names:?} keep={:?}", p.id, p.keep);
    assert_eq!(names, ["orphan", "stale"]);
    let keep: std::collections::BTreeMap<_, _> = p.keep.iter().cloned().collect();
    assert_eq!(keep["leased"], "live_lease");
    assert_eq!(keep["dep"], "dependency_of:leased");
    assert_eq!(keep["dirty"], "dirty");
    assert_eq!(keep["unmerged"], "unmerged_commits");
    assert!(
        ["orphan", "stale", "leased", "dep", "dirty", "unmerged"]
            .iter()
            .all(|n| root.join(n).exists()),
        "dry run must not delete"
    );

    // wrong / stale authorization is refused and deletes nothing
    assert!(gc::apply(&repo, &root, &leases, "main", "deadbeef").is_err());
    assert!(root.join("orphan").exists());
    // state changes between dry run and apply (a lease appears on a candidate): refused, nothing deleted
    std::fs::write(
        leases.join("orphan.lease"),
        format!("pid={}\n", std::process::id()),
    )
    .unwrap();
    let e = gc::apply(&repo, &root, &leases, "main", &p.id).unwrap_err();
    println!("refused: {e}");
    assert!(root.join("orphan").exists() && root.join("stale").exists());
    std::fs::remove_file(leases.join("orphan.lease")).unwrap();
    // CLI: wrong id exits 1, right id exits 0
    let cli = |id: &str| {
        Command::new(CLI)
            .args([
                "gc-apply",
                repo.to_str().unwrap(),
                root.to_str().unwrap(),
                leases.to_str().unwrap(),
                "main",
                id,
            ])
            .output()
            .unwrap()
    };
    assert_eq!(cli("0000").status.code(), Some(1));
    let r = cli(&p.id);
    assert_eq!(
        r.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&r.stderr)
    );
    assert!(!root.join("orphan").exists() && !root.join("stale").exists());
    for n in ["leased", "dep", "dirty", "unmerged"] {
        assert!(root.join(n).exists(), "{n} must survive");
    }
    assert!(
        root.join("dirty/new.txt").exists() && root.join("unmerged/c.txt").exists(),
        "work content untouched"
    );
    let br = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["branch", "--list", "br-orphan", "br-stale"])
        .output()
        .unwrap();
    assert!(br.stdout.is_empty(), "collected branches deleted");
    assert!(
        gc::plan(&repo, &root, &leases, "main")
            .unwrap()
            .collect
            .is_empty(),
        "idempotent: nothing left to collect"
    );
}

#[test]
fn bounded_queue_rejects_or_evicts_and_memory_stays_flat() {
    let mut q = BoundedQueue::new(1000, 1 << 20, Policy::Reject);
    let base = sys::self_rss_kb();
    let (mut ok, mut rej) = (0u64, 0u64);
    for _ in 0..2_000_000 {
        match q.push(vec![7u8; 1024]) {
            Push::Accepted => ok += 1,
            Push::Rejected => rej += 1,
            Push::Evicted(_) => unreachable!(),
        }
    }
    println!(
        "Reject policy: accepted={ok} rejected={rej} len={} bytes={} rss_growth={} KiB",
        q.len(),
        q.bytes(),
        sys::self_rss_kb().saturating_sub(base)
    );
    assert_eq!(ok, 1000);
    assert_eq!(rej, 2_000_000 - 1000);
    assert!(q.len() <= 1000 && q.bytes() <= 1 << 20);
    assert_eq!(
        q.push(vec![0; (1 << 20) + 1]),
        Push::Rejected,
        "item larger than the byte cap can never fit"
    );

    let mut d = BoundedQueue::new(100, 64 * 1024, Policy::DropOldest);
    for i in 0..1_000_000u32 {
        let mut v = vec![0u8; 1024];
        v[..4].copy_from_slice(&i.to_le_bytes());
        d.push(v);
        assert!(d.len() <= 100 && d.bytes() <= 64 * 1024);
    }
    let first = u32::from_le_bytes(d.pop().unwrap()[..4].try_into().unwrap());
    println!(
        "DropOldest: len={} evicted={} oldest kept={first}",
        d.len() + 1,
        d.evicted
    );
    assert_eq!(
        first,
        1_000_000 - 64,
        "newest 64 KiB (64 items) kept, oldest evicted"
    );
    assert!(
        sys::self_rss_kb().saturating_sub(base) < 100_000,
        "RSS growth must stay far below the 2 GiB offered"
    );
}

#[test]
fn lru_cache_respects_byte_limit_and_keeps_recently_used() {
    let mut c = LruCache::new(8 << 20);
    let base = sys::self_rss_kb();
    c.put("hot", vec![1; 1024]);
    for i in 0..200_000 {
        c.put(&format!("k{i}"), vec![2; 1024]);
        if i % 100 == 0 {
            assert!(
                c.get("hot").is_some(),
                "recently used key must survive eviction"
            );
        }
        assert!(c.bytes() <= 8 << 20);
    }
    println!(
        "LRU: len={} bytes={} evicted={} rss_growth={} KiB",
        c.len(),
        c.bytes(),
        c.evicted,
        sys::self_rss_kb().saturating_sub(base)
    );
    assert!(c.evicted > 190_000);
    assert!(c.get("k0").is_none() && c.get("k199999").is_some());
    assert!(
        !c.put("huge", vec![0; (8 << 20) + 1]),
        "value above the limit is refused, cache untouched"
    );
    assert!(c.bytes() <= 8 << 20);
}
