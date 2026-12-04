use p14::*;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

fn main() -> Res<()> {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        // worker: p14 worker <db> <start_n> <count> <pending_at|-1>
        // in "COMMITTED n" sau mỗi commit; tại pending_at ghi dở, in "PENDING n" rồi ngủ chờ bị kill -9.
        Some("worker") => {
            let mut c = open(&PathBuf::from(&a[2]))?;
            let start: i64 = a[3].parse()?;
            let count: i64 = a[4].parse()?;
            let pend: i64 = a[5].parse()?;
            let out = std::io::stdout();
            for n in start..start + count {
                if n == pend {
                    let _tx = pending_event(&mut c, n)?;
                    writeln!(out.lock(), "PENDING {n}")?;
                    out.lock().flush()?;
                    std::thread::sleep(std::time::Duration::from_secs(600));
                }
                commit_event(&mut c, n)?;
                writeln!(out.lock(), "COMMITTED {n}")?;
                out.lock().flush()?;
            }
        }
        // demo: tạo artefact để grep secret giả: p14 demo <dir>
        Some("demo") => {
            let dir = PathBuf::from(&a[2]);
            std::fs::create_dir_all(&dir)?;
            let db = dir.join("p14.db");
            let mut c = open(&db)?;
            migrate_to(&mut c, 2)?;
            seed(&mut c, &["vA", "vB"], 2, 20)?;
            let ks = FakeKeystore::new(&dir.join("keystore"))?;
            let mut log = Log::new(&dir.join("p14.log"))?;
            vault_put(
                &c,
                &ks,
                &mut log,
                "vA",
                "ref-1",
                "fake-provider-token",
                FAKE_SECRET,
            )?;
            assert_eq!(ks.get("ref-1")?, FAKE_SECRET);
            backup_to(&c, &dir.join("backup.db"))?;
            // KHÔNG checkpoint/đóng: để cả file -wal còn nguyên cho lần grep
            std::mem::forget(c);
            println!("demo ok {}", dir.display());
        }
        // bench: p14 bench <dir>
        Some("bench") => {
            let dir = PathBuf::from(&a[2]);
            std::fs::create_dir_all(&dir)?;
            let db = dir.join("bench.db");
            let _ = std::fs::remove_file(&db);
            let mut c = open(&db)?;
            migrate_to(&mut c, 1)?;
            let t = Instant::now();
            seed(&mut c, &["v1", "v2", "v3", "v4"], 5, 1000)?; // 20k docs
            println!("seed 20000 docs: {:?}", t.elapsed());
            let t = Instant::now();
            migrate_to(&mut c, 2)?;
            println!("migrate 1->2 (20k rows): {:?}", t.elapsed());
            let t = Instant::now();
            migrate_to(&mut c, 1)?;
            println!("migrate 2->1 (20k rows): {:?}", t.elapsed());
            migrate_to(&mut c, 2)?;
            let scope = Scope {
                vault_id: "v1".into(),
                project_id: None,
            };
            let mut lat = vec![];
            for i in 0..300 {
                let q = format!("alpha{} roadmap", i % 7);
                let t = Instant::now();
                let r = search(&c, &scope, &q, 20)?;
                lat.push(t.elapsed().as_micros());
                assert!(!r.is_empty());
            }
            lat.sort();
            println!(
                "scoped FTS (20k docs, 300 queries): p50={}us p95={}us max={}us",
                lat[150], lat[285], lat[299]
            );
            let t = Instant::now();
            backup_to(&c, &dir.join("bench-backup.db"))?;
            println!("backup 20k docs: {:?}", t.elapsed());
            let size = std::fs::metadata(&db)?.len();
            println!("db size bytes: {size}");
        }
        _ => eprintln!("usage: p14 worker|demo|bench"),
    }
    Ok(())
}
