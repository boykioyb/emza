use p14::*;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("p14-{}-{}", name, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
const V1_DOCS: &[&str] = &[
    "id",
    "vault_id",
    "project_id",
    "title",
    "body",
    "created_ms",
];

#[test]
fn migration_up_down_idempotent_with_checksum() {
    let d = tmp("mig");
    let mut c = open(&d.join("a.db")).unwrap();
    migrate_to(&mut c, 1).unwrap();
    seed(&mut c, &["vA", "vB"], 3, 50).unwrap();
    let before = table_checksum(&c, "docs", V1_DOCS, "id").unwrap();
    assert_eq!(before.0, 300);
    // bản sao trước khi chạy migration (đường lùi)
    backup_to(&c, &d.join("pre-mig.db")).unwrap();

    migrate_to(&mut c, 2).unwrap();
    migrate_to(&mut c, 2).unwrap(); // chạy lại: no-op
    assert_eq!(user_version(&c).unwrap(), 2);
    assert_eq!(
        table_checksum(&c, "docs", V1_DOCS, "id").unwrap(),
        before,
        "up làm đổi dữ liệu v1"
    );
    // cột mới có default, FTS vẫn dùng được
    let tags: String = c
        .query_row("SELECT tags FROM docs WHERE id=1", [], |r| r.get(0))
        .unwrap();
    assert_eq!(tags, "");
    fts_integrity(&c).unwrap();

    migrate_to(&mut c, 1).unwrap(); // down
    assert_eq!(
        table_checksum(&c, "docs", V1_DOCS, "id").unwrap(),
        before,
        "down làm đổi dữ liệu"
    );
    assert_eq!(integrity(&c).unwrap(), "ok");
    // down về 0 rồi lên lại
    migrate_to(&mut c, 0).unwrap();
    let n: i64 = c
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE name NOT LIKE 'sqlite_%'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(n, 0, "down về 0 còn object sót");
    migrate_to(&mut c, 2).unwrap();
    // bản sao pre-mig còn nguyên và khớp checksum
    let p = open(&d.join("pre-mig.db")).unwrap();
    assert_eq!(table_checksum(&p, "docs", V1_DOCS, "id").unwrap(), before);
}

#[test]
fn migration_failure_rolls_back() {
    let d = tmp("migfail");
    let mut c = open(&d.join("a.db")).unwrap();
    migrate_to(&mut c, 1).unwrap();
    seed(&mut c, &["vA"], 1, 10).unwrap();
    let bad = [
        Migration {
            version: 1,
            up: "",
            down: "",
        },
        Migration {
            version: 2,
            up: "ALTER TABLE docs ADD COLUMN x TEXT; CREATE TABLE docs(id);",
            down: "",
        }, // lỗi ở câu 2
    ];
    assert!(migrate_with(&mut c, 2, &bad).is_err());
    assert_eq!(user_version(&c).unwrap(), 1);
    let cols: i64 = c
        .query_row(
            "SELECT count(*) FROM pragma_table_info('docs') WHERE name='x'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(
        cols, 0,
        "câu lệnh đầu của migration lỗi không được rollback"
    );
}

#[test]
fn backup_restore_matches_and_works() {
    let d = tmp("bak");
    let mut c = open(&d.join("a.db")).unwrap();
    migrate_to(&mut c, 2).unwrap();
    seed(&mut c, &["vA", "vB"], 2, 100).unwrap();
    // dữ liệu mới nhất còn nằm trong WAL (chưa checkpoint) vẫn phải có trong backup
    c.execute("INSERT INTO docs(vault_id,project_id,title,body,created_ms) VALUES('vA','p0','last','wal-only-token',1)", []).unwrap();
    let cols = [
        "id",
        "vault_id",
        "project_id",
        "title",
        "body",
        "created_ms",
        "tags",
    ];
    let src = table_checksum(&c, "docs", &cols, "id").unwrap();
    backup_to(&c, &d.join("b.db")).unwrap();
    // restore = copy file backup sang vị trí mới rồi mở
    std::fs::copy(d.join("b.db"), d.join("restored.db")).unwrap();
    let r = open(&d.join("restored.db")).unwrap();
    assert_eq!(table_checksum(&r, "docs", &cols, "id").unwrap(), src);
    assert_eq!(integrity(&r).unwrap(), "ok");
    fts_integrity(&r).unwrap();
    assert_eq!(user_version(&r).unwrap(), 2);
    let hits = search(
        &r,
        &Scope {
            vault_id: "vA".into(),
            project_id: None,
        },
        "wal-only-token",
        10,
    )
    .unwrap();
    assert_eq!(
        hits.len(),
        1,
        "FTS sau restore không tìm thấy dòng ghi cuối"
    );
}

#[test]
fn fts_scope_no_cross_vault_leak() {
    let d = tmp("fts");
    let mut c = open(&d.join("a.db")).unwrap();
    migrate_to(&mut c, 2).unwrap();
    seed(&mut c, &["vA", "vB"], 2, 30).unwrap();
    let a = Scope {
        vault_id: "vA".into(),
        project_id: None,
    };
    let a_p0 = Scope {
        vault_id: "vA".into(),
        project_id: Some("p0".into()),
    };
    // từ khoá riêng của vB: từ scope A phải rỗng
    assert!(search(&c, &a, "marker-vB", 100).unwrap().is_empty());
    assert!(search(&c, &a, "proj-vB-p0", 100).unwrap().is_empty());
    // từ khoá chung: chỉ trả dòng của A; đếm khớp đúng 60 (2 proj x 30)
    let all = search(&c, &a, "roadmap", 1000).unwrap();
    assert_eq!(all.len(), 60);
    for (id, _) in &all {
        let v: String = c
            .query_row("SELECT vault_id FROM docs WHERE id=?", [id], |r| r.get(0))
            .unwrap();
        assert_eq!(v, "vA");
    }
    // scope project: không trả project khác trong cùng vault
    let p0 = search(&c, &a_p0, "roadmap", 1000).unwrap();
    assert_eq!(p0.len(), 30);
    assert!(search(&c, &a_p0, "proj-vA-p1", 100).unwrap().is_empty());
    // tấn công cú pháp FTS: column filter / toán tử / prefix / NEAR / OR không được vượt scope
    for q in [
        "vault_id:vB",
        "marker-vB OR roadmap",
        "\"vB\" *",
        "marker-vB*",
        "NEAR(marker-vB roadmap)",
        "roadmap\" OR \"marker-vB",
        "vault_id:vB OR 1",
    ] {
        for (id, _) in search(&c, &a, q, 1000).unwrap() {
            let v: String = c
                .query_row("SELECT vault_id FROM docs WHERE id=?", [id], |r| r.get(0))
                .unwrap();
            assert_eq!(v, "vA", "leak với query {q:?}");
        }
    }
    // đối chứng: scope B thấy marker-vB (chứng minh test không rỗng vì lỗi khác)
    let b = Scope {
        vault_id: "vB".into(),
        project_id: None,
    };
    assert_eq!(search(&c, &b, "marker-vB", 1000).unwrap().len(), 60);
    // đối chứng âm: MATCH thô không qua gateway CÓ leak ⇒ cho thấy scope là do gateway ép, không phải do FTS
    let raw: i64 = c
        .query_row(
            "SELECT count(*) FROM docs_fts WHERE docs_fts MATCH '\"marker-vB\"'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(raw, 60);
}

fn run_worker(
    db: &Path,
    start: i64,
    count: i64,
    pend: i64,
    kill_after_acks: Option<usize>,
) -> (Vec<i64>, Option<i64>) {
    let mut ch = Command::new(env!("CARGO_BIN_EXE_p14"))
        .args([
            "worker",
            db.to_str().unwrap(),
            &start.to_string(),
            &count.to_string(),
            &pend.to_string(),
        ])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let rd = BufReader::new(ch.stdout.take().unwrap());
    let (mut acked, mut pending) = (vec![], None);
    for line in rd.lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let (k, n): (&str, i64) = (it.next().unwrap(), it.next().unwrap().parse().unwrap());
        if k == "COMMITTED" {
            acked.push(n);
            if Some(acked.len()) == kill_after_acks {
                break;
            }
        } else {
            pending = Some(n);
            break;
        }
    }
    ch.kill().unwrap(); // SIGKILL trên Unix
    let st = ch.wait().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(st.signal(), Some(9), "worker không chết bởi SIGKILL");
    }
    (acked, pending)
}

#[test]
fn durable_events_after_kill9_mid_transaction() {
    let d = tmp("evt");
    let db = d.join("e.db");
    {
        let mut c = open(&db).unwrap();
        migrate_to(&mut c, 2).unwrap();
    }
    // Case 1: kill -9 khi transaction đang mở (đã INSERT state+event nhưng chưa COMMIT)
    let (acked, pending) = run_worker(&db, 1, 100, 6, None);
    assert_eq!(acked, vec![1, 2, 3, 4, 5]);
    assert_eq!(pending, Some(6));
    let c = open(&db).unwrap();
    assert_eq!(
        event_ns(&c).unwrap(),
        vec![1, 2, 3, 4, 5],
        "mất event đã commit hoặc có event ma n=6"
    );
    assert_eq!(state_ns(&c).unwrap(), vec![1, 2, 3, 4, 5]);
    assert_eq!(integrity(&c).unwrap(), "ok");
    drop(c);

    // Case 2: 25 lần kill -9 ngẫu nhiên khi đang commit liên tục. acked ⊆ DB; DB \ acked ≤ 1 (commit xong, chưa kịp in ack)
    let mut next = 6;
    let mut total_unread = 0usize;
    for i in 0..25 {
        let k = 1 + (i * 7 + 3) % 40; // 1..40 commit trước khi kill
        let (acked, _) = run_worker(&db, next, 1000, -1, Some(k));
        let c = open(&db).unwrap();
        let ev = event_ns(&c).unwrap();
        let st = state_ns(&c).unwrap();
        assert_eq!(ev, st, "event và state lệch nhau (event ma/mất) ở vòng {i}");
        for n in &acked {
            assert!(ev.contains(n), "event đã ack n={n} bị mất ở vòng {i}");
        }
        let max_ack = acked.last().copied().unwrap_or(next - 1);
        let extra: Vec<_> = ev.iter().filter(|n| **n >= next && **n > max_ack).collect();
        // commit xong nhưng ack chưa được parent đọc (còn trong pipe) là hợp lệ; ghost = event không có state (đã kiểm ev==st ở trên)
        total_unread += extra.len();
        // dãy liên tục, không lỗ
        let mut s = ev.clone();
        s.sort();
        assert_eq!(
            s,
            (1..=*s.last().unwrap()).collect::<Vec<_>>(),
            "dãy event có lỗ"
        );
        assert_eq!(integrity(&c).unwrap(), "ok");
        next = *ev.last().unwrap() + 1;
    }
    println!(
        "kill9 rounds=25 events_final={} committed_but_ack_unread={total_unread}",
        next - 1
    );
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}
fn scan(dir: &Path, needle: &str) -> Vec<String> {
    let mut hit = vec![];
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            continue;
        }
        if contains(&std::fs::read(&p).unwrap(), needle.as_bytes()) {
            hit.push(p.file_name().unwrap().to_string_lossy().into());
        }
    }
    hit.sort();
    hit
}

#[test]
fn fake_secret_absent_from_db_wal_log_backup() {
    let d = tmp("sec");
    let mut c = open(&d.join("v.db")).unwrap();
    migrate_to(&mut c, 2).unwrap();
    seed(&mut c, &["vA"], 1, 5).unwrap();
    let ks = FakeKeystore::new(&d.join("keystore")).unwrap();
    let mut log = Log::new(&d.join("v.log")).unwrap();
    vault_put(&c, &ks, &mut log, "vA", "ref-1", "fake-token", FAKE_SECRET).unwrap();
    assert_eq!(ks.get("ref-1").unwrap(), FAKE_SECRET);
    backup_to(&c, &d.join("backup.db")).unwrap();
    // -wal còn nguyên vì connection chưa đóng
    assert!(d.join("v.db-wal").exists());
    assert_eq!(
        scan(&d, FAKE_SECRET),
        Vec::<String>::new(),
        "secret giả xuất hiện trong DB/WAL/log/backup"
    );
    // keystore (nơi duy nhất được phép giữ) có secret
    assert_eq!(
        scan(&d.join("keystore"), FAKE_SECRET),
        vec!["ref-1".to_string()]
    );
    // đối chứng dương: scanner phát hiện khi secret bị ghi nhầm vào DB và log
    c.execute(
        "INSERT INTO secret_refs(ref_id,vault_id,label) VALUES('leak','vA',?1)",
        [FAKE_SECRET],
    )
    .unwrap();
    log.line(&format!("oops {FAKE_SECRET}"));
    backup_to(&c, &d.join("leaky-backup.db")).unwrap();
    let hits = scan(&d, FAKE_SECRET);
    assert!(
        hits.contains(&"leaky-backup.db".to_string()) && hits.contains(&"v.log".to_string()),
        "scanner không bắt được leak giả: {hits:?}"
    );
}
