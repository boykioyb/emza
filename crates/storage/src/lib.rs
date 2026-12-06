//! SQLite adapter for `emza_application::ports::ThreadRepository` (M2-T03).
//!
//! Opening, pragmas and migrations are adapted from P14 (copied selectively, no POC crate import).
//! Only this crate may use SQL (`dependency-graph.md` §1.5); plugins never reach the database.
//! Scope rule: every query is bound to a group or thread id, and replay joins `run` to `thread`.
//! Not in scope: FTS, vault ACL, at-rest encryption, PostgreSQL.

mod account;
mod audit;
mod blobs;
mod db_lock;
mod goal;
mod leader;
mod migrations;
mod package;
mod private_path;
mod session;
use session::insert_run_snapshot;
mod settings;
mod vault;

pub use blobs::{BlobReader, BlobStore, FinishedBlob};
pub use db_lock::DbLock;
pub use migrations::{
    DEFAULT_PROJECT_ID, DEFAULT_PROJECT_TITLE, MIGRATIONS, Migration, migrate_connection_to,
};

use emza_application::ports::{
    Author, CreatedCursor, GroupCursor, GroupPage, GroupSummary, MAX_LIST_MESSAGES,
    MAX_LIST_THREADS, MAX_REPLAY_EVENTS, PortError, ProjectCursor, ProjectPage, ProjectSummary,
    RunPage, StoredAttachment, StoredEvent, StoredMessage, StoredRun, ThreadCard, ThreadCardPage,
    ThreadCursor, ThreadPage, ThreadRepository, ThreadScope, ThreadSummary,
};
use emza_application::session::{NewRunSnapshot, check_run_snapshot};
use emza_domain::ids::{AttachmentId, GroupId, MessageId, ProjectId, RunId, ThreadId};
use emza_domain::run::RunState;
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, ffi, params};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Schema version this build writes.
pub const SCHEMA_VERSION: u32 = 14;

/// Largest message body, in bytes.
pub const MAX_BODY_BYTES: usize = 1024 * 1024;
/// Largest event payload, in bytes (same as the 64 KiB wire frame).
pub const MAX_PAYLOAD_BYTES: usize = 64 * 1024;
/// Largest group or thread title, in bytes.
pub const MAX_TITLE_BYTES: usize = 512;

/// Source of "now" in UTC epoch milliseconds; tests inject a fixed one.
pub trait Clock {
    fn now_ms(&self) -> i64;
}

/// Wall clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_millis()).ok())
            .unwrap_or(0)
    }
}

/// SQLite-backed repository.
pub struct SqliteStore {
    conn: Connection,
    clock: Box<dyn Clock>,
}

impl std::fmt::Debug for SqliteStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SqliteStore").finish_non_exhaustive()
    }
}

fn err(code: &'static str, message: &str, retryable: bool) -> PortError {
    PortError {
        code,
        message: message.to_owned(),
        retryable,
    }
}

/// The columns of one `attachment` row, in the order [`attachment_from_row`] reads them.
const ATTACHMENT_COLUMNS: &str = "id, name, size, media_type, sha256, created_ms";

fn attachment_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredAttachment> {
    let id: String = row.get(0)?;
    let size: i64 = row.get(2)?;
    Ok(StoredAttachment {
        id: AttachmentId::parse(&id).map_err(|_| rusqlite::Error::InvalidQuery)?,
        name: row.get(1)?,
        size: u64::try_from(size).map_err(|_| rusqlite::Error::InvalidQuery)?,
        media_type: row.get(3)?,
        sha256: row.get(4)?,
        created_ms: row.get(5)?,
    })
}

fn read_attachment(conn: &Connection, id: &AttachmentId) -> Result<StoredAttachment, PortError> {
    conn.query_row(
        &format!("SELECT {ATTACHMENT_COLUMNS} FROM attachment WHERE id = ?1"),
        [id.as_str()],
        attachment_from_row,
    )
    .optional()
    .map_err(sql)?
    .ok_or_else(|| err("E_NOT_FOUND", "attachment not found", false))
}

/// Most unattached attachments one [`SqliteStore::expire_attachments`] call drops (PROVISIONAL).
pub const EXPIRE_BATCH: i64 = 500;
/// Largest stored attachment name, in bytes (the daemon cleans names to this).
pub const MAX_ATTACHMENT_NAME_BYTES: usize = 255;
/// Largest stored `media_type`, in bytes.
pub const MAX_ATTACHMENT_MEDIA_TYPE_BYTES: usize = 127;

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Maps a driver error to a stable code; `on_unique` is the code for a PK/UNIQUE violation.
/// The message never carries SQL text or file paths.
fn map_err(e: rusqlite::Error, on_unique: &'static str) -> PortError {
    if let rusqlite::Error::SqliteFailure(f, _) = &e {
        match f.extended_code {
            ffi::SQLITE_CONSTRAINT_PRIMARYKEY | ffi::SQLITE_CONSTRAINT_UNIQUE => {
                return err(on_unique, "record already exists", false);
            }
            ffi::SQLITE_CONSTRAINT_FOREIGNKEY => {
                return err("E_NOT_FOUND", "parent record not found", false);
            }
            _ => {}
        }
        if f.extended_code == ffi::SQLITE_CONSTRAINT_TRIGGER {
            // Only the thread-parent triggers (migration v3) raise from a trigger.
            return err("E_INVALID_PARENT", "invalid parent thread", false);
        }
        if matches!(
            f.code,
            ffi::ErrorCode::DatabaseBusy | ffi::ErrorCode::DatabaseLocked
        ) {
            return err("E_STORAGE", "database is busy", true);
        }
        // A full disk can be freed by the person; the write is retryable once it is.
        if f.code == ffi::ErrorCode::DiskFull {
            return err("E_STORAGE", "disk is full", true);
        }
    }
    err("E_STORAGE", "storage error", false)
}

/// Every listing of this crate has a page size of 1 to `max`: there is no query without a bound.
fn check_limit(limit: u32, max: u32) -> Result<(), PortError> {
    if limit == 0 || limit > max {
        return Err(err("E_INVALID_INPUT", "page size is out of range", false));
    }
    Ok(())
}

fn sql(e: rusqlite::Error) -> PortError {
    map_err(e, "E_STORAGE")
}

/// A driver error met while opening (the file, the pragmas, the first read): what a restart of the
/// daemon cannot fix is told apart from the rest, with fixed messages (no path, no SQL).
/// - `E_DB_CORRUPT`: the file is not a database, or SQLite reports it corrupt;
/// - `E_DB_ACCESS`: the file cannot be opened, or permission or read-only refuses it;
/// - anything else is what [`sql`] says (a full disk is `E_STORAGE`, retryable).
fn open_err(e: rusqlite::Error) -> PortError {
    if let rusqlite::Error::SqliteFailure(f, _) = &e {
        match f.code {
            ffi::ErrorCode::NotADatabase | ffi::ErrorCode::DatabaseCorrupt => {
                return err(
                    "E_DB_CORRUPT",
                    "database file is not a usable database",
                    false,
                );
            }
            ffi::ErrorCode::CannotOpen
            | ffi::ErrorCode::PermissionDenied
            | ffi::ErrorCode::ReadOnly => {
                return err(
                    "E_DB_ACCESS",
                    "database file or directory cannot be used",
                    false,
                );
            }
            _ => {}
        }
    }
    sql(e)
}

/// A failure of the migration runner. A step that fails for a reason of its own is
/// `E_MIGRATION`; the ledger that names other steps is `E_SCHEMA_MISMATCH`; a corrupt file, an
/// access error, a busy or full disk keep the code [`open_err`] gives them: they are not the
/// step's fault, and the last two may pass on a retry.
fn migrate_err(e: migrations::MigrateError) -> PortError {
    match e {
        migrations::MigrateError::MissingStep => {
            err("E_MIGRATION", "migration step is missing", false)
        }
        migrations::MigrateError::ForeignKeys => err(
            "E_MIGRATION",
            "migration left a foreign key violated",
            false,
        ),
        migrations::MigrateError::Mismatch => err(
            "E_SCHEMA_MISMATCH",
            "database steps do not match this version of Emza",
            false,
        ),
        migrations::MigrateError::Sql(e) => {
            let mapped = open_err(e);
            if mapped.code == "E_STORAGE" && !mapped.retryable {
                err("E_MIGRATION", "migration step failed", false)
            } else {
                mapped
            }
        }
    }
}

fn state_str(s: RunState) -> &'static str {
    match s {
        RunState::Queued => "queued",
        RunState::Starting => "starting",
        RunState::Streaming => "streaming",
        RunState::ToolRunning => "tool_running",
        RunState::Interrupting => "interrupting",
        RunState::Interrupted => "interrupted",
        RunState::Completed => "completed",
        RunState::Failed => "failed",
        RunState::Disconnected => "disconnected",
        RunState::Lost => "lost",
    }
}

fn parse_state(s: &str) -> Result<RunState, PortError> {
    Ok(match s {
        "queued" => RunState::Queued,
        "starting" => RunState::Starting,
        "streaming" => RunState::Streaming,
        "tool_running" => RunState::ToolRunning,
        "interrupting" => RunState::Interrupting,
        "interrupted" => RunState::Interrupted,
        "completed" => RunState::Completed,
        "failed" => RunState::Failed,
        "disconnected" => RunState::Disconnected,
        "lost" => RunState::Lost,
        _ => return Err(err("E_STORAGE", "unknown run state in database", false)),
    })
}

/// Marks `thread` and, when it is a child, its parent as active at `ms` (never moving back).
/// Builds a [`ThreadSummary`] from the columns every thread query reads.
fn thread_summary(
    (id, group, title, parent): (&str, &str, String, Option<&str>),
    last_activity_ms: i64,
    created_ms: i64,
) -> Result<ThreadSummary, PortError> {
    let invalid_id = |_| err("E_STORAGE", "invalid id in database", false);
    Ok(ThreadSummary {
        id: ThreadId::parse(id).map_err(invalid_id)?,
        group: GroupId::parse(group).map_err(invalid_id)?,
        title,
        parent: parent
            .map(ThreadId::parse)
            .transpose()
            .map_err(invalid_id)?,
        last_activity_ms,
        created_ms,
    })
}

/// How a card statement is cut: one thread, the first page of a feed, or the page after a cursor.
/// The first and the next page are two statements, not one with `?3 IS NULL OR`: only without the
/// `OR` can SQLite turn the keyset into a range of the index and skip the pages already read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Paging {
    One,
    First,
    After,
}

/// Which threads a feed lists: two statements (never one with an `OR`) so each uses its own
/// partial index, `thread_roots_by_created` and `thread_children_by_created`.
fn card_scope(children: bool) -> &'static str {
    if children {
        "t.parent_id = ?1"
    } else {
        "t.group_id = ?2 AND t.parent_id IS NULL"
    }
}

/// The card statement. `scope` picks the threads; with paging the feed order, the keyset (`?3`,
/// `?4`, only for [`Paging::After`]) and `LIMIT ?5` apply. The counts and the newest run state are
/// read for the rows the page keeps, from the indexes of `run` and `thread`.
fn card_sql(scope: &str, paging: Paging) -> String {
    const FEED_ORDER: &str = "ORDER BY t.created_ms DESC, t.id DESC LIMIT ?5";
    let (keyset, order) = match paging {
        Paging::One => ("", ""),
        Paging::First => ("", FEED_ORDER),
        Paging::After => ("AND (t.created_ms, t.id) < (?3, ?4)", FEED_ORDER),
    };
    format!(
        "SELECT t.id, t.group_id, t.title, t.parent_id, t.last_activity_ms, t.created_ms,
                (SELECT COUNT(*) FROM run r WHERE r.thread_id = t.id),
                (SELECT COUNT(*) FROM thread c WHERE c.parent_id = t.id),
                (SELECT r.state FROM run r WHERE r.thread_id = t.id
                  ORDER BY r.created_ms DESC, r.id DESC LIMIT 1)
           FROM thread t
          WHERE ({scope}) {keyset} {order}"
    )
}

fn touch_thread(
    tx: &rusqlite::Transaction<'_>,
    thread: &ThreadId,
    ms: i64,
) -> Result<(), PortError> {
    tx.execute(
        "UPDATE thread SET last_activity_ms = max(last_activity_ms, ?2)
          WHERE id = ?1 OR id = (SELECT parent_id FROM thread WHERE id = ?1)",
        params![thread.as_str(), ms],
    )
    .map_err(sql)?;
    // The project of the thread moves with it, in the same transaction (contract 11).
    tx.execute(
        "UPDATE project SET last_activity_ms = max(last_activity_ms, ?2)
          WHERE id = (SELECT g.project_id FROM grp g JOIN thread t ON t.group_id = g.id
                       WHERE t.id = ?1)",
        params![thread.as_str(), ms],
    )
    .map(|_| ())
    .map_err(sql)
}

fn check_title(title: &str) -> Result<(), PortError> {
    if title.trim().is_empty() || title.len() > MAX_TITLE_BYTES {
        return Err(err("E_INVALID_INPUT", "title is empty or too long", false));
    }
    Ok(())
}

impl SqliteStore {
    /// Opens (creating if needed) the database at `path` and migrates it to [`SCHEMA_VERSION`].
    /// The file is private to the user (`0600`; a directory this call creates is `0700`).
    pub fn open(path: &Path) -> Result<Self, PortError> {
        Self::open_with_clock(path, Box::new(SystemClock))
    }

    /// Like [`SqliteStore::open`] with an injected clock.
    pub fn open_with_clock(path: &Path, clock: Box<dyn Clock>) -> Result<Self, PortError> {
        // T03-F01: file `0600`, a created directory `0700`, before SQLite touches the path.
        private_path::prepare(path)
            .map_err(|_| err("E_DB_ACCESS", "database path is not usable", false))?;
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
        )
        .map_err(open_err)?;
        Self::init(conn, clock, true)
    }

    /// Private in-memory database (tests, dev).
    pub fn open_in_memory(clock: Box<dyn Clock>) -> Result<Self, PortError> {
        let conn = Connection::open_in_memory().map_err(sql)?;
        Self::init(conn, clock, false)
    }

    fn init(conn: Connection, clock: Box<dyn Clock>, wal: bool) -> Result<Self, PortError> {
        // A file that is not a database shows up here, at the first statement, not at `open`.
        if wal {
            conn.pragma_update(None, "journal_mode", "WAL")
                .map_err(open_err)?;
        }
        conn.pragma_update(None, "synchronous", "FULL")
            .map_err(open_err)?;
        conn.pragma_update(None, "foreign_keys", "ON")
            .map_err(open_err)?;
        conn.busy_timeout(Duration::from_secs(5))
            .map_err(open_err)?;
        let mut store = Self { conn, clock };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&mut self) -> Result<(), PortError> {
        let found = migrations::user_version(&self.conn).map_err(open_err)?;
        if found > SCHEMA_VERSION {
            return Err(err(
                "E_SCHEMA_NEWER",
                "database was written by a newer version of Emza",
                false,
            ));
        }
        // A ledger that names other steps than this build's is refused before any step runs on
        // top of it, and checked again after the last one.
        migrations::verify_steps(&self.conn, MIGRATIONS).map_err(migrate_err)?;
        migrations::migrate_to(&mut self.conn, SCHEMA_VERSION, MIGRATIONS).map_err(migrate_err)?;
        migrations::verify_steps(&self.conn, MIGRATIONS).map_err(migrate_err)?;
        // Schema v4 dates the default project from the data and leaves it at 0 when there is none
        // (a new database): it takes this clock's time the first time the file is opened.
        let now = self.clock.now_ms();
        self.conn
            .execute(
                "UPDATE project SET created_ms = ?2, last_activity_ms = max(last_activity_ms, ?2)
                  WHERE id = ?1 AND created_ms = 0",
                params![DEFAULT_PROJECT_ID, now],
            )
            .map(|_| ())
            .map_err(sql)
    }

    /// The one place a run is created: the run, its message, its attachments and, when given, its
    /// snapshot, in one transaction.
    fn create_run_inner(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
        attachments: &[AttachmentId],
        max_age_ms: i64,
        snapshot: Option<&NewRunSnapshot>,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        if let Some(snapshot) = snapshot {
            check_run_snapshot(snapshot)?;
        }
        if user_text.len() > MAX_BODY_BYTES {
            return Err(err("E_INVALID_INPUT", "message body is too large", false));
        }
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        // History orders runs by creation time; keep it strictly increasing inside a thread so two
        // runs in one millisecond, or a clock that steps back, still sort in the order they began.
        let last: Option<i64> = tx
            .query_row(
                "SELECT MAX(created_ms) FROM run WHERE thread_id = ?1",
                [thread.as_str()],
                |r| r.get(0),
            )
            .map_err(sql)?;
        let created = last.map_or(now, |last| now.max(last.saturating_add(1)));
        tx.execute(
            "INSERT INTO run(id, thread_id, state, created_ms, updated_ms)
             VALUES (?1, ?2, 'queued', ?3, ?3)",
            params![run.as_str(), thread.as_str(), created],
        )
        .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
        if let Some(snapshot) = snapshot {
            insert_run_snapshot(&tx, run, snapshot, created)?;
        }
        tx.execute(
            "INSERT INTO message(thread_id, author, body, created_ms, run_id)
             VALUES (?1, 'user', ?2, ?3, ?4)",
            params![thread.as_str(), user_text, created, run.as_str()],
        )
        .map_err(sql)?;
        touch_thread(&tx, thread, created)?;
        // The files go onto the message in the same transaction: a file that cannot be attached
        // (unknown, on a message already, too old, listed twice) leaves no run behind.
        let oldest = now.saturating_sub(max_age_ms);
        let mut attached = Vec::with_capacity(attachments.len());
        for (position, id) in attachments.iter().enumerate() {
            let changed = tx
                .execute(
                    "UPDATE attachment SET run_id = ?1, position = ?2
                      WHERE id = ?3 AND run_id IS NULL AND created_ms >= ?4",
                    params![run.as_str(), position as i64, id.as_str(), oldest],
                )
                .map_err(sql)?;
            if changed != 1 {
                return Err(err("E_INVALID_ATTACHMENT", "invalid attachment", false));
            }
            attached.push(read_attachment(&tx, id)?);
        }
        tx.commit().map_err(sql)?;
        Ok(attached)
    }

    /// Schema version stored in the database right now.
    pub fn schema_version(&self) -> Result<u32, PortError> {
        migrations::user_version(&self.conn).map_err(sql)
    }

    /// Rolls the schema back to `target` (rollback path; data in dropped tables is lost).
    pub fn migrate_down_to(&mut self, target: u32) -> Result<(), PortError> {
        migrations::migrate_to(&mut self.conn, target, MIGRATIONS).map_err(migrate_err)
    }

    fn thread_exists(&self, thread: &ThreadId) -> Result<bool, PortError> {
        self.conn
            .query_row(
                "SELECT 1 FROM thread WHERE id = ?1",
                [thread.as_str()],
                |_| Ok(()),
            )
            .optional()
            .map(|o| o.is_some())
            .map_err(sql)
    }
}

impl ThreadRepository for SqliteStore {
    fn create_group(&mut self, group: &GroupId, title: &str) -> Result<(), PortError> {
        // The default project is where a group goes when none is named (contract 11).
        let default = ProjectId::parse(DEFAULT_PROJECT_ID)
            .map_err(|_| err("E_STORAGE", "invalid id in database", false))?;
        self.create_group_in(&default, group, title)
    }

    fn create_thread(
        &mut self,
        group: &GroupId,
        thread: &ThreadId,
        title: &str,
    ) -> Result<(), PortError> {
        check_title(title)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        tx.execute(
            "INSERT INTO thread(id, group_id, title, created_ms, last_activity_ms)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![thread.as_str(), group.as_str(), title, now],
        )
        .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
        // A new thread is activity of its project, in the same transaction (contract 11).
        touch_thread(&tx, thread, now)?;
        tx.commit().map_err(sql)
    }

    fn create_child_thread(
        &mut self,
        group: &GroupId,
        parent: &ThreadId,
        thread: &ThreadId,
        title: &str,
    ) -> Result<(), PortError> {
        check_title(title)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        // The triggers of migration v3 are the rule (parent exists, is a root, same group); a
        // violation is `E_INVALID_PARENT` whichever of them it was.
        tx.execute(
            "INSERT INTO thread(id, group_id, title, created_ms, last_activity_ms, parent_id)
             VALUES (?1, ?2, ?3, ?4, ?4, ?5)",
            params![thread.as_str(), group.as_str(), title, now, parent.as_str()],
        )
        .map_err(|e| match e {
            // A group that does not exist is just another way of being a wrong parent.
            rusqlite::Error::SqliteFailure(f, _)
                if f.extended_code == ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
            {
                err("E_INVALID_PARENT", "invalid parent thread", false)
            }
            other => map_err(other, "E_ALREADY_EXISTS"),
        })?;
        touch_thread(&tx, thread, now)?;
        tx.commit().map_err(sql)
    }

    fn list_threads(&self, group: &GroupId, limit: u32) -> Result<Vec<ThreadSummary>, PortError> {
        check_limit(limit, MAX_LIST_THREADS)?;
        self.read_threads(Some(group), None, i64::from(limit))
    }

    fn append_message(
        &mut self,
        thread: &ThreadId,
        author: Author,
        body: &str,
    ) -> Result<MessageId, PortError> {
        if body.len() > MAX_BODY_BYTES {
            return Err(err("E_INVALID_INPUT", "message body is too large", false));
        }
        let now = self.clock.now_ms();
        let who = match author {
            Author::User => "user",
            Author::Bot => "bot",
        };
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        tx.execute(
            "INSERT INTO message(thread_id, author, body, created_ms) VALUES (?1, ?2, ?3, ?4)",
            params![thread.as_str(), who, body, now],
        )
        .map_err(sql)?;
        let id: String = tx
            .query_row(
                "SELECT id FROM message WHERE n = last_insert_rowid()",
                [],
                |r| r.get(0),
            )
            .map_err(sql)?;
        touch_thread(&tx, thread, now)?;
        tx.commit().map_err(sql)?;
        MessageId::parse(&id).map_err(|_| err("E_STORAGE", "invalid id in database", false))
    }

    fn list_messages(
        &self,
        thread: &ThreadId,
        after: Option<&MessageId>,
        limit: u32,
    ) -> Result<Vec<StoredMessage>, PortError> {
        check_limit(limit, MAX_LIST_MESSAGES)?;
        // A message id is `m<n>`; the cursor is that `n`. Anything else names no message.
        let after_n: i64 = match after {
            None => 0,
            Some(id) => id
                .as_str()
                .strip_prefix('m')
                .and_then(|n| n.parse::<i64>().ok())
                .filter(|n| *n >= 0)
                .ok_or_else(|| err("E_INVALID_CURSOR", "invalid cursor", false))?,
        };
        if !self.thread_exists(thread)? {
            return Err(err("E_NOT_FOUND", "thread not found", false));
        }
        let mut st = self
            .conn
            .prepare(
                "SELECT id, author, body, created_ms FROM message
                  WHERE thread_id = ?1 AND n > ?2 ORDER BY n LIMIT ?3",
            )
            .map_err(sql)?;
        let rows = st
            .query_map(params![thread.as_str(), after_n, i64::from(limit)], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (id, author, body, created_ms) = row.map_err(sql)?;
            out.push(StoredMessage {
                id: MessageId::parse(&id)
                    .map_err(|_| err("E_STORAGE", "invalid id in database", false))?,
                thread: thread.clone(),
                author: if author == "user" {
                    Author::User
                } else {
                    Author::Bot
                },
                body,
                created_ms,
            });
        }
        Ok(out)
    }

    fn create_run(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
    ) -> Result<(), PortError> {
        self.create_run_with_attachments(thread, run, user_text, &[], 0)
            .map(|_| ())
    }

    fn create_run_with_attachments(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
        attachments: &[AttachmentId],
        max_age_ms: i64,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        self.create_run_inner(thread, run, user_text, attachments, max_age_ms, None)
    }

    fn create_run_with_snapshot(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
        attachments: &[AttachmentId],
        max_age_ms: i64,
        snapshot: &NewRunSnapshot,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        self.create_run_inner(
            thread,
            run,
            user_text,
            attachments,
            max_age_ms,
            Some(snapshot),
        )
    }

    fn record_run_state(&mut self, run: &RunId, state: RunState) -> Result<(), PortError> {
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let current: Option<String> = tx
            .query_row("SELECT state FROM run WHERE id = ?1", [run.as_str()], |r| {
                r.get(0)
            })
            .optional()
            .map_err(sql)?;
        let current =
            parse_state(&current.ok_or_else(|| err("E_NOT_FOUND", "run not found", false))?)?;
        if current.is_terminal() && current != state {
            return Err(err(
                "E_INVALID_STATE",
                "run is already in a terminal state",
                false,
            ));
        }
        tx.execute(
            "UPDATE run SET state = ?2, updated_ms = ?3 WHERE id = ?1",
            params![run.as_str(), state_str(state), now],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)
    }

    fn run_state(&self, thread: &ThreadId, run: &RunId) -> Result<RunState, PortError> {
        let s: Option<String> = self
            .conn
            .query_row(
                "SELECT state FROM run WHERE id = ?1 AND thread_id = ?2",
                params![run.as_str(), thread.as_str()],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        parse_state(&s.ok_or_else(|| err("E_NOT_FOUND", "run not found", false))?)
    }

    fn append_run_event(&mut self, event: &StoredEvent) -> Result<(), PortError> {
        if event.payload.len() > MAX_PAYLOAD_BYTES {
            return Err(err("E_INVALID_INPUT", "event payload is too large", false));
        }
        let seq = i64::try_from(event.seq)
            .ok()
            .filter(|s| *s > 0)
            .ok_or_else(|| {
                err(
                    "E_INVALID_INPUT",
                    "seq must be between 1 and i64::MAX",
                    false,
                )
            })?;
        // T03-F02: the run's log is append-only and gapless. In one immediate transaction the
        // event must be the next seq (the first is 1), and the run must not be finished. The
        // runtime appends a terminal event first and records the terminal state after it, so a
        // run that is already terminal can take no more events.
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let row: Option<(String, Option<i64>)> = tx
            .query_row(
                "SELECT state, (SELECT MAX(seq) FROM run_event WHERE run_id = run.id)
                 FROM run WHERE id = ?1",
                [event.run.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(sql)?;
        let (state, last) = row.ok_or_else(|| err("E_NOT_FOUND", "run not found", false))?;
        if parse_state(&state)?.is_terminal() {
            return Err(err(
                "E_INVALID_STATE",
                "run is already in a terminal state",
                false,
            ));
        }
        let last = last.unwrap_or(0);
        if seq <= last {
            return Err(err(
                "E_DUPLICATE_SEQ",
                "an event with this seq is already stored",
                false,
            ));
        }
        if seq != last.saturating_add(1) {
            return Err(err(
                "E_SEQ_GAP",
                "seq must follow the last stored event of the run",
                false,
            ));
        }
        tx.execute(
            "INSERT INTO run_event(run_id, seq, kind, payload, at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                event.run.as_str(),
                seq,
                event.kind,
                event.payload,
                event.at_ms
            ],
        )
        .map_err(|e| map_err(e, "E_DUPLICATE_SEQ"))?;
        tx.commit().map_err(sql)
    }

    fn replay_run_events(
        &self,
        thread: &ThreadId,
        run: &RunId,
        since_seq: Option<u64>,
        limit: u32,
    ) -> Result<Vec<StoredEvent>, PortError> {
        check_limit(limit, MAX_REPLAY_EVENTS)?;
        self.read_run_events(thread, run, since_seq, i64::from(limit))
    }
}

/// Terminal event kinds a run log can end with (`RunOutput::kind` in `emza-runtime`).
const TERMINAL_KINDS: &str = "('run.completed', 'run.failed', 'run.interrupted')";

impl SqliteStore {
    /// Marks every run a previous daemon left unfinished. The state comes from the log: a run whose
    /// last event is terminal had only missed the state write (the runtime logs the terminal event
    /// first), so it gets that state; any other run is `lost`. Writes **no event**. Call only while
    /// holding the [`DbLock`], once, before serving. Returns how many runs were changed.
    pub fn mark_unfinished_runs_lost(&mut self) -> Result<u64, PortError> {
        let now = self.clock.now_ms();
        let n = self
            .conn
            .execute(
                "UPDATE run SET
                       updated_ms = COALESCE(
                         (SELECT e.at_ms FROM run_event e WHERE e.run_id = run.id
                            AND e.kind IN ('run.completed', 'run.failed', 'run.interrupted')
                            ORDER BY e.seq DESC LIMIT 1), ?1),
                       state = CASE
                       (SELECT kind FROM run_event e WHERE e.run_id = run.id ORDER BY seq DESC LIMIT 1)
                       WHEN 'run.completed' THEN 'completed'
                       WHEN 'run.failed' THEN 'failed'
                       WHEN 'run.interrupted' THEN 'interrupted'
                       ELSE 'lost' END
                     WHERE state NOT IN ('interrupted', 'completed', 'failed', 'lost')",
                [now],
            )
            .map_err(sql)?;
        Ok(n as u64)
    }

    /// State of a run and whether its log ends with a terminal event (`E_NOT_FOUND` outside `thread`).
    pub fn run_progress(
        &self,
        thread: &ThreadId,
        run: &RunId,
    ) -> Result<(RunState, bool), PortError> {
        let row: Option<(String, i64)> = self
            .conn
            .query_row(
                &format!(
                    "SELECT r.state,
                            COALESCE((SELECT e.kind IN {TERMINAL_KINDS} FROM run_event e
                                       WHERE e.run_id = r.id ORDER BY e.seq DESC LIMIT 1), 0)
                     FROM run r WHERE r.id = ?1 AND r.thread_id = ?2"
                ),
                params![run.as_str(), thread.as_str()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(sql)?;
        let (state, ended) = row.ok_or_else(|| err("E_NOT_FOUND", "run not found", false))?;
        Ok((parse_state(&state)?, ended != 0))
    }

    /// Newest-first page of `thread`'s runs (T16c). `before` is a run of the same thread: only runs
    /// created before it are returned (`E_NOT_FOUND` when it is not one). Reads only inside `thread`.
    pub fn list_run_page(
        &self,
        thread: &ThreadId,
        before: Option<&RunId>,
        limit: u32,
    ) -> Result<RunPage, PortError> {
        if !self.thread_exists(thread)? {
            return Err(err("E_NOT_FOUND", "thread not found", false));
        }
        let cursor: Option<(i64, String)> = match before {
            None => None,
            Some(run) => Some(
                self.conn
                    .query_row(
                        "SELECT created_ms, id FROM run WHERE id = ?1 AND thread_id = ?2",
                        params![run.as_str(), thread.as_str()],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                    .map_err(sql)?
                    .ok_or_else(|| err("E_NOT_FOUND", "run not found", false))?,
            ),
        };
        let (cursor_ms, cursor_id) = cursor.map_or((None, None), |(ms, id)| (Some(ms), Some(id)));
        let want = i64::from(limit).saturating_add(1);
        let mut st = self
            .conn
            .prepare(&format!(
                "SELECT r.id, r.state, r.created_ms, r.updated_ms,
                        (SELECT m.body FROM message m
                          WHERE m.run_id = r.id AND m.thread_id = r.thread_id AND m.author = 'user'),
                        COALESCE((SELECT MAX(e.seq) FROM run_event e WHERE e.run_id = r.id), 0),
                        COALESCE((SELECT e.kind IN {TERMINAL_KINDS} FROM run_event e
                                   WHERE e.run_id = r.id ORDER BY e.seq DESC LIMIT 1), 0),
                        rs.package_id, rs.package_version, rs.account_id, rs.model_id,
                        rs.bot_name, rs.membership_id
                 FROM run r
                 LEFT JOIN run_snapshot rs ON rs.run_id = r.id
                 WHERE r.thread_id = ?1
                   AND (?2 IS NULL OR (r.created_ms, r.id) < (?2, ?3))
                 ORDER BY r.created_ms DESC, r.id DESC
                 LIMIT ?4"
            ))
            .map_err(sql)?;
        let rows = st
            .query_map(params![thread.as_str(), cursor_ms, cursor_id, want], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<String>>(10)?,
                    r.get::<_, Option<String>>(11)?,
                    r.get::<_, Option<String>>(12)?,
                ))
            })
            .map_err(sql)?;
        let bad = |_| err("E_STORAGE", "invalid value in database", false);
        let mut runs = Vec::new();
        for row in rows {
            let (
                id,
                state,
                created_ms,
                updated_ms,
                user_text,
                last_seq,
                ended,
                package_id,
                package_version,
                account_id,
                model_id,
                bot_name,
                membership_id,
            ) = row.map_err(sql)?;
            let snapshot = package_id.map(|package_id| NewRunSnapshot {
                package_id,
                package_version,
                account_id,
                model_id,
                bot_name: bot_name.unwrap_or_default(),
                membership_id,
            });
            let run = RunId::parse(&id).map_err(bad)?;
            runs.push(StoredRun {
                state: parse_state(&state)?,
                user_text,
                created_ms,
                updated_ms,
                last_seq: u64::try_from(last_seq)
                    .map_err(|_| err("E_STORAGE", "invalid seq", false))?,
                ended_by_event: ended != 0,
                attachments: self.attachments_of_run(&run)?,
                snapshot,
                run,
            });
        }
        let more = runs.len() > limit as usize;
        runs.truncate(limit as usize);
        Ok(RunPage { runs, more })
    }

    /// First `limit` threads of the sidebar order, for the authenticated single-user local daemon.
    /// A missing group selects all groups in this local store. `limit` is 1 to
    /// [`MAX_LIST_THREADS`] (`E_INVALID_INPUT` otherwise), so even the all-groups listing is
    /// bounded. Later pages: [`Self::list_local_thread_page`].
    pub fn list_local_threads(
        &self,
        group: Option<&GroupId>,
        limit: u32,
    ) -> Result<Vec<ThreadSummary>, PortError> {
        check_limit(limit, MAX_LIST_THREADS)?;
        self.read_threads(group, None, i64::from(limit))
    }

    /// One page of the sidebar order (contract 9): `last_activity_ms` newest first, then a root
    /// before a child (a parent is never older than its child, so it is listed first or on an
    /// earlier page), then `id`. `before` is the [`ThreadSummary::cursor`] of the last thread of
    /// the previous page; only threads after it are returned. It is a position, not a row: the
    /// thread it names may have moved since, and threads created since sort before it, so pages
    /// never repeat a thread. A thread whose activity rises while paging can be missed, never
    /// listed twice. `before` must name an existing thread (of `group` when one is given) with
    /// the same root/child kind, else `E_INVALID_CURSOR` (one message, whatever was wrong).
    pub fn list_local_thread_page(
        &self,
        group: Option<&GroupId>,
        before: Option<&ThreadCursor>,
        limit: u32,
    ) -> Result<ThreadPage, PortError> {
        if let Some(cursor) = before {
            let kind: Option<i64> = self
                .conn
                .query_row(
                    "SELECT parent_id IS NOT NULL FROM thread
                      WHERE id = ?1 AND (?2 IS NULL OR group_id = ?2)",
                    params![cursor.id.as_str(), group.map(GroupId::as_str)],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if kind != Some(i64::from(cursor.is_child)) {
                return Err(err("E_INVALID_CURSOR", "invalid cursor", false));
            }
        }
        let want = i64::from(limit).saturating_add(1);
        let mut threads = self.read_threads(group, before, want)?;
        let more = threads.len() > limit as usize;
        threads.truncate(limit as usize);
        Ok(ThreadPage { threads, more })
    }

    fn read_threads(
        &self,
        group: Option<&GroupId>,
        before: Option<&ThreadCursor>,
        limit: i64,
    ) -> Result<Vec<ThreadSummary>, PortError> {
        // One statement for every listing, so the paged and the whole order cannot drift apart.
        // The key mixes directions (activity descending, kind and id ascending), hence the
        // spelled-out comparison instead of a row-value one.
        let mut statement = self
            .conn
            .prepare(
                "SELECT id, group_id, title, parent_id, last_activity_ms, created_ms FROM thread
                  WHERE (?1 IS NULL OR group_id = ?1)
                    AND (?2 IS NULL
                         OR last_activity_ms < ?2
                         OR (last_activity_ms = ?2
                             AND ((parent_id IS NOT NULL) > ?3
                                  OR ((parent_id IS NOT NULL) = ?3 AND id > ?4))))
                  ORDER BY last_activity_ms DESC, (parent_id IS NOT NULL), id
                  LIMIT ?5",
            )
            .map_err(sql)?;
        let rows = statement
            .query_map(
                params![
                    group.map(GroupId::as_str),
                    before.map(|c| c.last_activity_ms),
                    before.map(|c| i64::from(c.is_child)),
                    before.map(|c| c.id.as_str()),
                    limit
                ],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, i64>(5)?,
                    ))
                },
            )
            .map_err(sql)?;
        let mut result = Vec::new();
        for row in rows {
            let (id, group, title, parent, last_activity_ms, created_ms) = row.map_err(sql)?;
            result.push(thread_summary(
                (&id, &group, title, parent.as_deref()),
                last_activity_ms,
                created_ms,
            )?);
        }
        Ok(result)
    }

    /// One page of groups, most recently active first (contract 10): `last_activity_ms` (the
    /// newest activity of any of its threads, `created_ms` for a group without threads)
    /// descending, then `id`. `before` is the [`GroupSummary::cursor`] of the last group of the
    /// previous page; like the thread cursor it is a position, so a group that moves while paging
    /// can be missed but never listed twice. It must name an existing group, else
    /// `E_INVALID_CURSOR`.
    pub fn list_group_page(
        &self,
        project: &ProjectId,
        before: Option<&GroupCursor>,
        limit: u32,
    ) -> Result<GroupPage, PortError> {
        self.check_project(project)?;
        if let Some(cursor) = before {
            let known: Option<i64> = self
                .conn
                .query_row(
                    "SELECT 1 FROM grp WHERE id = ?1 AND project_id = ?2",
                    params![cursor.id.as_str(), project.as_str()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if known.is_none() {
                return Err(err("E_INVALID_CURSOR", "invalid cursor", false));
            }
        }
        let want = i64::from(limit).saturating_add(1);
        let mut groups = self.read_groups(
            before.map(|c| c.last_activity_ms),
            before.map(|c| c.id.as_str()),
            None,
            Some(project.as_str()),
            want,
        )?;
        let more = groups.len() > limit as usize;
        groups.truncate(limit as usize);
        Ok(GroupPage { groups, more })
    }

    /// `E_INVALID_SCOPE` ("invalid list request") when `project` is not a project.
    fn check_project(&self, project: &ProjectId) -> Result<(), PortError> {
        let known: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM project WHERE id = ?1",
                [project.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql)?;
        known
            .map(|_| ())
            .ok_or_else(|| err("E_INVALID_SCOPE", "invalid list request", false))
    }

    /// Registers a finished upload as an attachment (contract 12), on no message yet and dated now.
    /// The bytes are in the blob store under `sha256`; this row says what they are. A name that is
    /// empty or longer than [`MAX_ATTACHMENT_NAME_BYTES`], a media type longer than
    /// [`MAX_ATTACHMENT_MEDIA_TYPE_BYTES`], a size of 0 or a hash that is not 64 lowercase hex
    /// characters is `E_INVALID_INPUT`; a used id `E_ALREADY_EXISTS`.
    pub fn create_attachment(
        &mut self,
        id: &AttachmentId,
        name: &str,
        size: u64,
        media_type: Option<&str>,
        sha256: &str,
    ) -> Result<StoredAttachment, PortError> {
        let invalid = || err("E_INVALID_INPUT", "invalid attachment", false);
        if name.is_empty()
            || name.len() > MAX_ATTACHMENT_NAME_BYTES
            || media_type.is_some_and(|t| t.len() > MAX_ATTACHMENT_MEDIA_TYPE_BYTES)
            || size == 0
            || !is_sha256_hex(sha256)
        {
            return Err(invalid());
        }
        let size = i64::try_from(size).map_err(|_| invalid())?;
        let now = self.clock.now_ms();
        self.conn
            .execute(
                "INSERT INTO attachment(id, name, size, media_type, sha256, created_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id.as_str(), name, size, media_type, sha256, now],
            )
            .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
        read_attachment(&self.conn, id)
    }

    /// One attachment (`E_NOT_FOUND` when there is none).
    pub fn attachment(&self, id: &AttachmentId) -> Result<StoredAttachment, PortError> {
        read_attachment(&self.conn, id)
    }

    /// The attachments of a run's user message, in the order they were attached.
    pub fn attachments_of_run(&self, run: &RunId) -> Result<Vec<StoredAttachment>, PortError> {
        let mut statement = self
            .conn
            .prepare(&format!(
                "SELECT {ATTACHMENT_COLUMNS} FROM attachment WHERE run_id = ?1 ORDER BY position"
            ))
            .map_err(sql)?;
        let rows = statement
            .query_map([run.as_str()], attachment_from_row)
            .map_err(sql)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sql)
    }

    /// Drops the attachments that are on no message and are older than `max_age_ms`, and returns
    /// them so the caller can remove their blobs ([`SqliteStore::blob_in_use`] says which). At most
    /// [`EXPIRE_BATCH`] (the oldest) per call, so one sweep is bounded however many are due; the
    /// rest go on the next call.
    pub fn expire_attachments(
        &mut self,
        max_age_ms: i64,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        let oldest = self.clock.now_ms().saturating_sub(max_age_ms);
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let expired = {
            let mut statement = tx
                .prepare(&format!(
                    "SELECT {ATTACHMENT_COLUMNS} FROM attachment
                      WHERE run_id IS NULL AND created_ms < ?1 ORDER BY created_ms, id LIMIT ?2"
                ))
                .map_err(sql)?;
            let rows = statement
                .query_map(params![oldest, EXPIRE_BATCH], attachment_from_row)
                .map_err(sql)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(sql)?
        };
        for attachment in &expired {
            tx.execute(
                "DELETE FROM attachment WHERE id = ?1 AND run_id IS NULL",
                [attachment.id.as_str()],
            )
            .map_err(sql)?;
        }
        tx.commit().map_err(sql)?;
        Ok(expired)
    }

    /// Whether any attachment row has the content `sha256`: a blob nobody points at can go.
    pub fn blob_in_use(&self, sha256: &str) -> Result<bool, PortError> {
        let found: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM attachment WHERE sha256 = ?1 LIMIT 1",
                [sha256],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql)?;
        Ok(found.is_some())
    }

    /// Creates a project (contract 11), dated now. `E_ALREADY_EXISTS` for a used id.
    pub fn create_project(&mut self, project: &ProjectId, title: &str) -> Result<(), PortError> {
        check_title(title)?;
        let now = self.clock.now_ms();
        self.conn
            .execute(
                "INSERT INTO project(id, title, created_ms, last_activity_ms) VALUES (?1, ?2, ?3, ?3)",
                params![project.as_str(), title, now],
            )
            .map(|_| ())
            .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))
    }

    /// Renames `project` to `title` (contract 11). The project is checked first: one that does not
    /// exist is `E_INVALID_PROJECT`, whatever the title; then the title is checked like
    /// [`SqliteStore::create_project`]'s. A rename is not activity: `last_activity_ms` and the
    /// project's place in the list stay as they were.
    pub fn rename_project(&mut self, project: &ProjectId, title: &str) -> Result<(), PortError> {
        let invalid = || err("E_INVALID_PROJECT", "invalid project", false);
        if !self.has_project(project.as_str())? {
            return Err(invalid());
        }
        check_title(title)?;
        let count = self
            .conn
            .execute(
                "UPDATE project SET title = ?2 WHERE id = ?1",
                params![project.as_str(), title],
            )
            .map_err(sql)?;
        if count == 0 { Err(invalid()) } else { Ok(()) }
    }

    fn has_project(&self, id: &str) -> Result<bool, PortError> {
        let known: Option<i64> = self
            .conn
            .query_row("SELECT 1 FROM project WHERE id = ?1", [id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(sql)?;
        Ok(known.is_some())
    }

    /// Whether a project id names a project. Composition roots use this to tell "no project" from
    /// "project without a Leader"; the sidebar's paged reads never need it.
    pub fn project_exists(&self, project: &ProjectId) -> Result<bool, PortError> {
        self.has_project(project.as_str())
    }

    /// The project a thread belongs to, or `None` when the thread does not exist.
    pub fn project_of_thread(&self, thread: &ThreadId) -> Result<Option<ProjectId>, PortError> {
        self.conn
            .query_row(
                "SELECT g.project_id FROM thread t JOIN grp g ON g.id = t.group_id WHERE t.id = ?1",
                [thread.as_str()],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(sql)?
            .map(|id| {
                ProjectId::parse(&id)
                    .map_err(|_| err("E_STORAGE", "stored project id is invalid", false))
            })
            .transpose()
    }

    /// Creates a group in `project` (contract 11) and moves the project's activity to its
    /// creation, in one transaction. A project that does not exist is `E_INVALID_PROJECT`.
    pub fn create_group_in(
        &mut self,
        project: &ProjectId,
        group: &GroupId,
        title: &str,
    ) -> Result<(), PortError> {
        check_title(title)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        tx.execute(
            "INSERT INTO grp(id, title, created_ms, project_id) VALUES (?1, ?2, ?3, ?4)",
            params![group.as_str(), title, now, project.as_str()],
        )
        .map_err(|e| match e {
            rusqlite::Error::SqliteFailure(f, _)
                if f.extended_code == ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
            {
                err("E_INVALID_PROJECT", "invalid project", false)
            }
            other => map_err(other, "E_ALREADY_EXISTS"),
        })?;
        tx.execute(
            "UPDATE project SET last_activity_ms = max(last_activity_ms, ?2) WHERE id = ?1",
            params![project.as_str(), now],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)
    }

    /// One page of projects, most recently active first (contract 11): `last_activity_ms`
    /// descending, then `id`. `before` is the [`ProjectSummary::cursor`] of the last project of the
    /// previous page; a position, as for groups (a project that moves while paging can be missed,
    /// never listed twice). It must name an existing project, else `E_INVALID_CURSOR`.
    pub fn list_project_page(
        &self,
        before: Option<&ProjectCursor>,
        limit: u32,
    ) -> Result<ProjectPage, PortError> {
        if let Some(cursor) = before {
            let known: Option<i64> = self
                .conn
                .query_row(
                    "SELECT 1 FROM project WHERE id = ?1",
                    [cursor.id.as_str()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if known.is_none() {
                return Err(err("E_INVALID_CURSOR", "invalid cursor", false));
            }
        }
        let want = i64::from(limit).saturating_add(1);
        let mut projects = self.read_projects(
            before.map(|c| c.last_activity_ms),
            before.map(|c| c.id.as_str()),
            None,
            want,
        )?;
        let more = projects.len() > limit as usize;
        projects.truncate(limit as usize);
        Ok(ProjectPage { projects, more })
    }

    /// One project as `project.list` shows it (`E_NOT_FOUND` when there is none).
    pub fn project_summary(&self, project: &ProjectId) -> Result<ProjectSummary, PortError> {
        self.read_projects(None, None, Some(project.as_str()), 1)?
            .into_iter()
            .next()
            .ok_or_else(|| err("E_NOT_FOUND", "project not found", false))
    }

    fn read_projects(
        &self,
        after_activity: Option<i64>,
        after_id: Option<&str>,
        only: Option<&str>,
        limit: i64,
    ) -> Result<Vec<ProjectSummary>, PortError> {
        let mut statement = self
            .conn
            .prepare(
                "SELECT p.id, p.title, p.created_ms, p.last_activity_ms,
                        (SELECT COUNT(*) FROM grp g WHERE g.project_id = p.id)
                   FROM project p
                  WHERE (?1 IS NULL OR p.last_activity_ms < ?1
                         OR (p.last_activity_ms = ?1 AND p.id > ?2))
                    AND (?3 IS NULL OR p.id = ?3)
                  ORDER BY p.last_activity_ms DESC, p.id LIMIT ?4",
            )
            .map_err(sql)?;
        let rows = statement
            .query_map(params![after_activity, after_id, only, limit], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .map_err(sql)?;
        let mut result = Vec::new();
        for row in rows {
            let (id, title, created_ms, last_activity_ms, groups) = row.map_err(sql)?;
            result.push(ProjectSummary {
                id: ProjectId::parse(&id)
                    .map_err(|_| err("E_STORAGE", "invalid id in database", false))?,
                title,
                created_ms,
                last_activity_ms,
                group_count: u64::try_from(groups)
                    .map_err(|_| err("E_STORAGE", "invalid count", false))?,
            });
        }
        Ok(result)
    }

    /// One group as `group.list` shows it (`E_NOT_FOUND` when there is none).
    pub fn group_summary(&self, group: &GroupId) -> Result<GroupSummary, PortError> {
        self.read_groups(None, None, Some(group.as_str()), None, 1)?
            .into_iter()
            .next()
            .ok_or_else(|| err("E_NOT_FOUND", "group not found", false))
    }

    /// `activity` is computed for every group (one index probe each), the page is cut, and only
    /// then are the counts and the preview title read, for the groups of the page.
    fn read_groups(
        &self,
        after_activity: Option<i64>,
        after_id: Option<&str>,
        only: Option<&str>,
        project: Option<&str>,
        limit: i64,
    ) -> Result<Vec<GroupSummary>, PortError> {
        let mut statement = self
            .conn
            .prepare(
                "WITH act AS (
                     SELECT g.id AS id,
                            MAX(g.created_ms, COALESCE(
                                (SELECT MAX(t.last_activity_ms) FROM thread t
                                  WHERE t.group_id = g.id), g.created_ms)) AS activity
                       FROM grp g
                      WHERE (?3 IS NULL OR g.id = ?3) AND (?5 IS NULL OR g.project_id = ?5))
                 SELECT p.id, g.title, g.created_ms, p.activity,
                        (SELECT COUNT(*) FROM thread t
                          WHERE t.group_id = p.id AND t.parent_id IS NULL),
                        (SELECT t.title FROM thread t
                          WHERE t.group_id = p.id AND t.parent_id IS NULL
                          ORDER BY t.last_activity_ms DESC, t.id LIMIT 1)
                   FROM (SELECT id, activity FROM act
                          WHERE (?1 IS NULL OR activity < ?1 OR (activity = ?1 AND id > ?2))
                          ORDER BY activity DESC, id LIMIT ?4) p
                   JOIN grp g ON g.id = p.id
                  ORDER BY p.activity DESC, p.id",
            )
            .map_err(sql)?;
        let rows = statement
            .query_map(
                params![after_activity, after_id, only, limit, project],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, Option<String>>(5)?,
                    ))
                },
            )
            .map_err(sql)?;
        let mut result = Vec::new();
        for row in rows {
            let (id, title, created_ms, last_activity_ms, count, latest_thread_title) =
                row.map_err(sql)?;
            result.push(GroupSummary {
                id: GroupId::parse(&id)
                    .map_err(|_| err("E_STORAGE", "invalid id in database", false))?,
                title,
                created_ms,
                last_activity_ms,
                thread_count: u64::try_from(count)
                    .map_err(|_| err("E_STORAGE", "invalid count", false))?,
                latest_thread_title,
            });
        }
        Ok(result)
    }

    /// One page of the feed of `scope` (contract 10): the root threads of a group, or the child
    /// threads of a root thread, `created_ms` newest first, then `id` descending, each with what a
    /// card shows. `before` is the [`ThreadCard::cursor`] of the last card of the previous page.
    ///
    /// A scope that names nothing listable (a group that does not exist, a parent that does not
    /// exist, is itself a child or lives in another group than the one given) is
    /// `E_INVALID_SCOPE`; a cursor that names no card of the scope (or one whose creation time is
    /// not the card's) is `E_INVALID_CURSOR`. The scope is checked first.
    pub fn list_thread_card_page(
        &self,
        scope: &ThreadScope,
        before: Option<&CreatedCursor>,
        limit: u32,
    ) -> Result<ThreadCardPage, PortError> {
        let (parent, group) = self.check_scope(scope)?;
        if let Some(cursor) = before {
            let created: Option<i64> = self
                .conn
                .query_row(
                    "SELECT created_ms FROM thread
                      WHERE id = ?1 AND (parent_id IS ?2) AND (?2 IS NOT NULL OR group_id = ?3)",
                    params![cursor.id.as_str(), parent.as_deref(), group.as_deref()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?;
            if created != Some(cursor.created_ms) {
                return Err(err("E_INVALID_CURSOR", "invalid cursor", false));
            }
        }
        let want = i64::from(limit).saturating_add(1);
        let mut cards = self.read_cards(
            card_scope(parent.is_some()),
            params![
                parent.as_deref(),
                group.as_deref(),
                before.map(|c| c.created_ms),
                before.map(|c| c.id.as_str()),
                want
            ],
            if before.is_some() {
                Paging::After
            } else {
                Paging::First
            },
        )?;
        let more = cards.len() > limit as usize;
        cards.truncate(limit as usize);
        Ok(ThreadCardPage { cards, more })
    }

    /// The query plan SQLite chooses for a page of the feed of `scope` (`after` = the page after a
    /// cursor, else the first page): the lines of `EXPLAIN QUERY PLAN` of the real statement. For
    /// tests and measurements, so that an index that stops being used cannot go unnoticed.
    pub fn explain_card_page(
        &self,
        scope: &ThreadScope,
        after: bool,
    ) -> Result<Vec<String>, PortError> {
        let (parent, _) = self.check_scope(scope)?;
        let paging = if after { Paging::After } else { Paging::First };
        let text = format!(
            "EXPLAIN QUERY PLAN {}",
            card_sql(card_scope(parent.is_some()), paging)
        );
        let mut statement = self.conn.prepare(&text).map_err(sql)?;
        let rows = statement
            .query_map(
                params![parent.as_deref(), None::<&str>, 0i64, "", 51i64],
                |row| row.get::<_, String>(3),
            )
            .map_err(sql)?;
        rows.map(|r| r.map_err(sql)).collect()
    }

    /// One thread as a feed card (`E_NOT_FOUND` when there is none), e.g. for the ack of a
    /// `thread.create`.
    pub fn thread_card(&self, thread: &ThreadId) -> Result<ThreadCard, PortError> {
        self.read_cards("t.id = ?1", params![thread.as_str()], Paging::One)?
            .into_iter()
            .next()
            .ok_or_else(|| err("E_NOT_FOUND", "thread not found", false))
    }

    /// `(parent, group)` to read with: a root listing has no parent and a group, a children
    /// listing a parent and no group (the parent's group is already the group).
    fn check_scope(
        &self,
        scope: &ThreadScope,
    ) -> Result<(Option<String>, Option<String>), PortError> {
        let bad = || err("E_INVALID_SCOPE", "invalid list request", false);
        match scope {
            ThreadScope::Roots(group) => {
                let known: Option<i64> = self
                    .conn
                    .query_row("SELECT 1 FROM grp WHERE id = ?1", [group.as_str()], |r| {
                        r.get(0)
                    })
                    .optional()
                    .map_err(sql)?;
                known.ok_or_else(bad)?;
                Ok((None, Some(group.as_str().to_owned())))
            }
            ThreadScope::Children { parent, group } => {
                let row: Option<(String, bool)> = self
                    .conn
                    .query_row(
                        "SELECT group_id, parent_id IS NULL FROM thread WHERE id = ?1",
                        [parent.as_str()],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()
                    .map_err(sql)?;
                match row {
                    Some((parent_group, true))
                        if group.as_ref().is_none_or(|g| g.as_str() == parent_group) =>
                    {
                        Ok((Some(parent.as_str().to_owned()), None))
                    }
                    _ => Err(bad()),
                }
            }
        }
    }

    /// The card statement (see [`card_sql`]) run with `args`.
    fn read_cards(
        &self,
        scope: &str,
        args: &[&dyn rusqlite::ToSql],
        paging: Paging,
    ) -> Result<Vec<ThreadCard>, PortError> {
        let mut statement = self.conn.prepare(&card_sql(scope, paging)).map_err(sql)?;
        let rows = statement
            .query_map(args, |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })
            .map_err(sql)?;
        let count = |n: i64| u64::try_from(n).map_err(|_| err("E_STORAGE", "invalid count", false));
        let mut cards = Vec::new();
        for row in rows {
            let (id, group, title, parent, activity, created, runs, children, state) =
                row.map_err(sql)?;
            cards.push(ThreadCard {
                summary: thread_summary(
                    (&id, &group, title, parent.as_deref()),
                    activity,
                    created,
                )?,
                run_count: count(runs)?,
                child_count: count(children)?,
                last_run_state: state.as_deref().map(parse_state).transpose()?,
            });
        }
        Ok(cards)
    }

    /// Highest committed sequence of a run in the supplied owning thread, or zero
    /// for a run that exists but has not emitted an event.
    pub fn run_last_seq(&self, thread: &ThreadId, run: &RunId) -> Result<u64, PortError> {
        let seq: Option<i64> = self
            .conn
            .query_row(
                "SELECT COALESCE((
                     SELECT seq FROM run_event WHERE run_id = r.id ORDER BY seq DESC LIMIT 1
                 ), 0)
                 FROM run r WHERE r.id = ?1 AND r.thread_id = ?2",
                params![run.as_str(), thread.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(sql)?;
        let seq = seq.ok_or_else(|| err("E_NOT_FOUND", "run not found", false))?;
        u64::try_from(seq).map_err(|_| err("E_STORAGE", "invalid seq", false))
    }

    /// Bounded cursor read for a run in the supplied owning thread. `limit` is 1 to
    /// [`MAX_REPLAY_EVENTS`], else `E_INVALID_INPUT`.
    pub fn replay_run_event_page(
        &self,
        thread: &ThreadId,
        run: &RunId,
        since_seq: Option<u64>,
        limit: u32,
    ) -> Result<Vec<StoredEvent>, PortError> {
        check_limit(limit, MAX_REPLAY_EVENTS)?;
        self.read_run_events(thread, run, since_seq, i64::from(limit))
    }

    fn read_run_events(
        &self,
        thread: &ThreadId,
        run: &RunId,
        since_seq: Option<u64>,
        limit: i64,
    ) -> Result<Vec<StoredEvent>, PortError> {
        // `None` replays from the start; a since_seq beyond i64 range has no events by definition.
        let since = match since_seq {
            None => 0,
            Some(s) => match i64::try_from(s) {
                Ok(v) => v,
                Err(_) => return Ok(Vec::new()),
            },
        };
        let mut st = self
            .conn
            .prepare(
                "SELECT e.seq, e.kind, e.payload, e.at_ms
                 FROM run_event e JOIN run r ON r.id = e.run_id
                 WHERE e.run_id = ?1 AND r.thread_id = ?2 AND e.seq > ?3
                 ORDER BY e.seq LIMIT ?4",
            )
            .map_err(sql)?;
        let rows = st
            .query_map(params![run.as_str(), thread.as_str(), since, limit], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(sql)?;
        let mut out = Vec::new();
        for row in rows {
            let (seq, kind, payload, at_ms) = row.map_err(sql)?;
            out.push(StoredEvent {
                run: run.clone(),
                seq: u64::try_from(seq).map_err(|_| err("E_STORAGE", "invalid seq", false))?,
                kind,
                payload,
                at_ms,
            });
        }
        Ok(out)
    }
}
