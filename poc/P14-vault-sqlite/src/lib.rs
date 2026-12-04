//! POC P14 — vault + SQLite. KHÔNG phải schema sản phẩm.
use rusqlite::{Connection, OpenFlags, params};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// Secret giả của fixture (không phải credential thật, không khớp mẫu sk-/ghp_/AKIA).
pub const FAKE_SECRET: &str = "P14FAKE-vault-secret-7c1e9a52d0b4";

pub fn open(path: &Path) -> Res<Connection> {
    let c = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )?;
    c.pragma_update(None, "journal_mode", "WAL")?;
    c.pragma_update(None, "synchronous", "FULL")?;
    c.pragma_update(None, "foreign_keys", "ON")?;
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(c)
}

// ---------- migrations (up/down, user_version) ----------
pub struct Migration {
    pub version: i64,
    pub up: &'static str,
    pub down: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        up: "
CREATE TABLE vaults(id TEXT PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE docs(
  id INTEGER PRIMARY KEY,
  vault_id TEXT NOT NULL REFERENCES vaults(id),
  project_id TEXT NOT NULL,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  created_ms INTEGER NOT NULL);
CREATE INDEX docs_scope ON docs(vault_id, project_id);
CREATE VIRTUAL TABLE docs_fts USING fts5(title, body, vault_id UNINDEXED, project_id UNINDEXED,
  content='docs', content_rowid='id');
CREATE TRIGGER docs_ai AFTER INSERT ON docs BEGIN
  INSERT INTO docs_fts(rowid,title,body,vault_id,project_id) VALUES (new.id,new.title,new.body,new.vault_id,new.project_id);
END;
CREATE TRIGGER docs_ad AFTER DELETE ON docs BEGIN
  INSERT INTO docs_fts(docs_fts,rowid,title,body,vault_id,project_id) VALUES ('delete',old.id,old.title,old.body,old.vault_id,old.project_id);
END;
CREATE TABLE secret_refs(ref_id TEXT PRIMARY KEY, vault_id TEXT NOT NULL REFERENCES vaults(id), label TEXT NOT NULL);
CREATE TABLE state(id INTEGER PRIMARY KEY, n INTEGER NOT NULL UNIQUE);
CREATE TABLE events(seq INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT NOT NULL, n INTEGER NOT NULL UNIQUE);
",
        down: "
DROP TABLE events; DROP TABLE state; DROP TABLE secret_refs;
DROP TRIGGER docs_ad; DROP TRIGGER docs_ai; DROP TABLE docs_fts;
DROP INDEX docs_scope; DROP TABLE docs; DROP TABLE vaults;
",
    },
    Migration {
        version: 2,
        up: "
ALTER TABLE docs ADD COLUMN tags TEXT NOT NULL DEFAULT '';
CREATE INDEX docs_created ON docs(created_ms);
",
        down: "
DROP INDEX docs_created;
ALTER TABLE docs DROP COLUMN tags;
",
    },
];

pub fn user_version(c: &Connection) -> Res<i64> {
    Ok(c.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// Chạy lên/xuống tới `target`; mỗi bước trong 1 transaction (lỗi ⇒ rollback, user_version giữ nguyên).
pub fn migrate_to(c: &mut Connection, target: i64) -> Res<()> {
    migrate_with(c, target, MIGRATIONS)
}

pub fn migrate_with(c: &mut Connection, target: i64, set: &[Migration]) -> Res<()> {
    loop {
        let cur = user_version(c)?;
        if cur == target {
            return Ok(());
        }
        let tx = c.transaction()?;
        if cur < target {
            let m = set
                .iter()
                .find(|m| m.version == cur + 1)
                .ok_or("thiếu migration")?;
            tx.execute_batch(m.up)?;
            tx.pragma_update(None, "user_version", m.version)?;
        } else {
            let m = set
                .iter()
                .find(|m| m.version == cur)
                .ok_or("thiếu migration")?;
            tx.execute_batch(m.down)?;
            tx.pragma_update(None, "user_version", m.version - 1)?;
        }
        tx.commit()?;
    }
}

// ---------- checksum ----------
/// Checksum SHA-256 trên nội dung các cột cho trước của bảng, theo thứ tự khoá.
pub fn table_checksum(
    c: &Connection,
    table: &str,
    cols: &[&str],
    order: &str,
) -> Res<(i64, String)> {
    let sql = format!(
        "SELECT {} FROM {} ORDER BY {}",
        cols.join(", "),
        table,
        order
    );
    let mut st = c.prepare(&sql)?;
    let n = cols.len();
    let mut h = Sha256::new();
    let mut rows = 0i64;
    let mut r = st.query([])?;
    while let Some(row) = r.next()? {
        for i in 0..n {
            let v: rusqlite::types::Value = row.get(i)?;
            h.update(format!("{v:?}|").as_bytes());
        }
        h.update(b"\n");
        rows += 1;
    }
    Ok((rows, hex(&h.finalize())))
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

// ---------- fixture ----------
pub fn seed(
    c: &mut Connection,
    vaults: &[&str],
    projects_per_vault: usize,
    docs_per_project: usize,
) -> Res<()> {
    let tx = c.transaction()?;
    for v in vaults {
        tx.execute(
            "INSERT INTO vaults(id,name) VALUES(?1,?2)",
            params![v, format!("Vault {v}")],
        )?;
        for p in 0..projects_per_vault {
            for d in 0..docs_per_project {
                // từ khoá chung "roadmap" ở mọi vault; "marker-<vault>" chỉ thuộc đúng vault đó
                let title = format!("Doc {d} of {v}/p{p}");
                let body = format!("roadmap notes alpha{} marker-{v} proj-{v}-p{p}", d % 7);
                tx.execute(
                    "INSERT INTO docs(vault_id,project_id,title,body,created_ms) VALUES(?1,?2,?3,?4,?5)",
                    params![v, format!("p{p}"), title, body, 1_700_000_000_000i64 + d as i64],
                )?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}

// ---------- scoped search (gateway) ----------
#[derive(Clone, Debug)]
pub struct Scope {
    pub vault_id: String,
    pub project_id: Option<String>,
}

/// Biến chuỗi người dùng thành chuỗi FTS5 an toàn: mỗi token là 1 phrase trong dấu nháy,
/// vô hiệu toán tử/column-filter (vault_id:..., NEAR, *, OR).
pub fn fts_quote(q: &str) -> String {
    q.split_whitespace()
        .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Đường duy nhất để tìm kiếm: scope luôn được ép vào truy vấn (không nhận SQL/MATCH thô).
pub fn search(c: &Connection, scope: &Scope, q: &str, limit: usize) -> Res<Vec<(i64, String)>> {
    let fq = fts_quote(q);
    if fq.is_empty() {
        return Ok(vec![]);
    }
    let mut sql = String::from(
        "SELECT d.id, d.title FROM docs_fts f JOIN docs d ON d.id=f.rowid \
         WHERE docs_fts MATCH ?1 AND d.vault_id=?2",
    );
    if scope.project_id.is_some() {
        sql.push_str(" AND d.project_id=?3");
    }
    sql.push_str(" ORDER BY f.rank, d.id LIMIT ");
    sql.push_str(&limit.to_string());
    let mut st = c.prepare(&sql)?;
    let map = |r: &rusqlite::Row| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?));
    let rows: Vec<_> = match &scope.project_id {
        Some(p) => st
            .query_map(params![fq, scope.vault_id, p], map)?
            .collect::<Result<_, _>>()?,
        None => st
            .query_map(params![fq, scope.vault_id], map)?
            .collect::<Result<_, _>>()?,
    };
    Ok(rows)
}

// ---------- vault: keystore giả (thay Keychain), DB chỉ giữ reference ----------
pub struct FakeKeystore {
    dir: PathBuf,
}

impl FakeKeystore {
    pub fn new(dir: &Path) -> Res<Self> {
        fs::create_dir_all(dir)?;
        Ok(Self {
            dir: dir.to_path_buf(),
        })
    }
    pub fn put(&self, id: &str, secret: &str) -> Res<()> {
        let p = self.dir.join(id);
        fs::write(&p, secret)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
    pub fn get(&self, id: &str) -> Res<String> {
        Ok(fs::read_to_string(self.dir.join(id))?)
    }
}

pub struct Log {
    f: fs::File,
}
impl Log {
    pub fn new(path: &Path) -> Res<Self> {
        Ok(Self {
            f: fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?,
        })
    }
    pub fn line(&mut self, s: &str) {
        let _ = writeln!(self.f, "{s}");
    }
}

/// Lưu secret vào keystore, DB chỉ ghi ref_id + label; log không chứa giá trị.
pub fn vault_put(
    c: &Connection,
    ks: &FakeKeystore,
    log: &mut Log,
    vault: &str,
    ref_id: &str,
    label: &str,
    secret: &str,
) -> Res<()> {
    ks.put(ref_id, secret)?;
    c.execute(
        "INSERT INTO secret_refs(ref_id,vault_id,label) VALUES(?1,?2,?3)",
        params![ref_id, vault, label],
    )?;
    log.line(&format!(
        "vault_put vault={vault} ref={ref_id} label={label} value=<redacted>"
    ));
    Ok(())
}

// ---------- backup / restore ----------
pub fn backup_to(c: &Connection, dest: &Path) -> Res<()> {
    let mut d = Connection::open(dest)?;
    let b = rusqlite::backup::Backup::new(c, &mut d)?;
    b.run_to_completion(64, std::time::Duration::from_millis(1), None)?;
    drop(b);
    // đưa bản backup về journal mode DELETE để file đơn lẻ, không -wal/-shm
    d.pragma_update(None, "journal_mode", "DELETE")?;
    Ok(())
}

pub fn integrity(c: &Connection) -> Res<String> {
    Ok(c.query_row("PRAGMA integrity_check", [], |r| r.get(0))?)
}
pub fn fts_integrity(c: &Connection) -> Res<()> {
    c.execute(
        "INSERT INTO docs_fts(docs_fts, rank) VALUES('integrity-check', 1)",
        [],
    )?;
    Ok(())
}

// ---------- durable events (outbox: state + event cùng transaction) ----------
/// Commit n: ghi state+event trong 1 transaction.
pub fn commit_event(c: &mut Connection, n: i64) -> Res<()> {
    let tx = c.transaction()?;
    tx.execute("INSERT INTO state(n) VALUES(?1)", [n])?;
    tx.execute("INSERT INTO events(kind,n) VALUES('state_changed',?1)", [n])?;
    tx.commit()?;
    Ok(())
}
/// Ghi dở n rồi dừng (transaction chưa commit) — trả về transaction đang mở.
pub fn pending_event(c: &mut Connection, n: i64) -> Res<rusqlite::Transaction<'_>> {
    let tx = c.transaction()?;
    tx.execute("INSERT INTO state(n) VALUES(?1)", [n])?;
    tx.execute("INSERT INTO events(kind,n) VALUES('state_changed',?1)", [n])?;
    Ok(tx)
}
pub fn event_ns(c: &Connection) -> Res<Vec<i64>> {
    let mut st = c.prepare("SELECT n FROM events ORDER BY seq")?;
    Ok(st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)
}
pub fn state_ns(c: &Connection) -> Res<Vec<i64>> {
    let mut st = c.prepare("SELECT n FROM state ORDER BY id")?;
    Ok(st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)
}
