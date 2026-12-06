//! Adapter of `emza_application::session::SessionRepository` on `thread_session` and
//! `run_snapshot` (schema v13, M3-T06, ADR-0032).
//!
//! `native_session` is stored and returned as the opaque text it is. A snapshot is written once,
//! either with the run ([`insert_run_snapshot`], called inside the transaction that creates the
//! run) or later for a run that has none; the schema refuses any update.

use crate::{SqliteStore, err, map_err, sql};
use emza_application::ports::PortError;
use emza_application::session::{
    NATIVE_SESSION_MAX_BYTES, NativeSession, NewRunSnapshot, RunSnapshot, SessionRepository,
    check_run_snapshot,
};
use emza_domain::ids::{RunId, ThreadId};
use rusqlite::{Connection, OptionalExtension, params};

/// Writes the snapshot of `run` on `conn`, which is the transaction of the caller. The caller has
/// validated `snapshot`; `created_ms` is the creation time of the run.
pub(crate) fn insert_run_snapshot(
    conn: &Connection,
    run: &RunId,
    snapshot: &NewRunSnapshot,
    created_ms: i64,
) -> Result<(), PortError> {
    conn.execute(
        "INSERT INTO run_snapshot(run_id, package_id, package_version, account_id, model_id,
                                  bot_name, membership_id, created_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            run.as_str(),
            snapshot.package_id,
            snapshot.package_version,
            snapshot.account_id,
            snapshot.model_id,
            snapshot.bot_name,
            snapshot.membership_id,
            created_ms
        ],
    )
    .map(|_| ())
    .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))
}

fn read_snapshot(conn: &Connection, run: &RunId) -> Result<Option<RunSnapshot>, PortError> {
    conn.query_row(
        "SELECT package_id, package_version, account_id, model_id, bot_name, membership_id,
                created_ms
           FROM run_snapshot WHERE run_id = ?1",
        [run.as_str()],
        |r| {
            Ok(RunSnapshot {
                run: run.clone(),
                values: NewRunSnapshot {
                    package_id: r.get(0)?,
                    package_version: r.get(1)?,
                    account_id: r.get(2)?,
                    model_id: r.get(3)?,
                    bot_name: r.get(4)?,
                    membership_id: r.get(5)?,
                },
                created_ms: r.get(6)?,
            })
        },
    )
    .optional()
    .map_err(sql)
}

fn check_membership_id(id: &str) -> Result<(), PortError> {
    emza_application::leader::check_leader_id(id)
}

impl SessionRepository for SqliteStore {
    fn bind_native_session(
        &mut self,
        thread: &ThreadId,
        membership: &str,
        native_session: &str,
    ) -> Result<(), PortError> {
        check_membership_id(membership)?;
        if native_session.is_empty()
            || native_session.len() > NATIVE_SESSION_MAX_BYTES
            || native_session.contains('\0')
        {
            return Err(err(
                "E_INVALID_INPUT",
                "native session is empty, too long or has a NUL",
                false,
            ));
        }
        // A foreign key that fails is an unknown thread or membership.
        self.conn
            .execute(
                "INSERT INTO thread_session(thread_id, membership_id, native_session, bound_ms)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(thread_id, membership_id)
                 DO UPDATE SET native_session = excluded.native_session,
                               bound_ms = excluded.bound_ms",
                params![
                    thread.as_str(),
                    membership,
                    native_session,
                    self.clock.now_ms()
                ],
            )
            .map(|_| ())
            .map_err(sql)
    }

    fn unbind_native_session(
        &mut self,
        thread: &ThreadId,
        membership: &str,
    ) -> Result<(), PortError> {
        check_membership_id(membership)?;
        self.conn
            .execute(
                "DELETE FROM thread_session WHERE thread_id = ?1 AND membership_id = ?2",
                params![thread.as_str(), membership],
            )
            .map(|_| ())
            .map_err(sql)
    }

    fn native_session(
        &self,
        thread: &ThreadId,
        membership: &str,
    ) -> Result<Option<NativeSession>, PortError> {
        check_membership_id(membership)?;
        self.conn
            .query_row(
                "SELECT native_session, bound_ms FROM thread_session
                  WHERE thread_id = ?1 AND membership_id = ?2",
                params![thread.as_str(), membership],
                |r| {
                    Ok(NativeSession {
                        native_session: r.get(0)?,
                        bound_ms: r.get(1)?,
                    })
                },
            )
            .optional()
            .map_err(sql)
    }

    fn record_run_snapshot(
        &mut self,
        run: &RunId,
        snapshot: &NewRunSnapshot,
    ) -> Result<RunSnapshot, PortError> {
        check_run_snapshot(snapshot)?;
        let now = self.clock.now_ms();
        insert_run_snapshot(&self.conn, run, snapshot, now)?;
        Ok(RunSnapshot {
            run: run.clone(),
            values: snapshot.clone(),
            created_ms: now,
        })
    }

    fn run_snapshot(&self, run: &RunId) -> Result<Option<RunSnapshot>, PortError> {
        read_snapshot(&self.conn, run)
    }
}
