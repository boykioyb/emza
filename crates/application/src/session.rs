//! Ports for the native session of a thread and the snapshot of a run (M3-T06, ADR-0032 #3, #4,
//! #11, ADR-0030).
//!
//! - **`thread_session`**: for a (thread, membership) the id the provider gave its own session
//!   (`SessionBound`), so the next run can resume it. The id is an opaque string: never parsed,
//!   only length-bounded.
//! - **`run_snapshot`**: what a run was made with, as **values** (package, version, account id,
//!   model, bot name, membership id). It has no foreign key to account, membership or bot
//!   definition, so changing or removing those never rewrites history, and it holds no account
//!   label (a label is what the person typed and may be an e-mail address). It is immutable: an
//!   `UPDATE` is refused by the schema. A run with no snapshot is a run from before the
//!   migration, or one a test inserted directly: the UI shows it as Unknown. From M3-T15 the
//!   runtime writes the snapshot **in the transaction that creates the run**
//!   ([`crate::ports::ThreadRepository::create_run_with_snapshot`]).
//!
//! There is no command to delete a thread yet. When there is, it must delete the `thread_session`
//! and `run_snapshot` rows of that thread in the same transaction, with a test (ADR-0032 #11).

use crate::ports::PortError;
use emza_domain::ids::{RunId, ThreadId};

/// Longest `native_session`, in bytes. PROVISIONAL.
pub const NATIVE_SESSION_MAX_BYTES: usize = 1024;
/// Longest id or name field of a snapshot, in bytes. PROVISIONAL.
pub const SNAPSHOT_MAX_FIELD_BYTES: usize = 256;

/// The provider's own session of a (thread, membership).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeSession {
    /// Opaque: stored and returned exactly as given.
    pub native_session: String,
    /// UTC epoch milliseconds when it was bound (or last re-bound).
    pub bound_ms: i64,
}

/// What a run is made with. The store adds the run id and the time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRunSnapshot {
    /// The provider package (`<publisher>/<name>`); never empty.
    pub package_id: String,
    pub package_version: Option<String>,
    /// The account's id, as a value to look up (and show "removed" when it is gone).
    pub account_id: Option<String>,
    pub model_id: Option<String>,
    /// The bot's name when the run was made; never empty.
    pub bot_name: String,
    pub membership_id: Option<String>,
}

/// A stored snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunSnapshot {
    pub run: RunId,
    pub values: NewRunSnapshot,
    /// UTC epoch milliseconds: the creation time of the run when written with it.
    pub created_ms: i64,
}

/// Checks the fields of a snapshot: lengths, no control character, `package_id` and `bot_name`
/// not empty.
pub fn check_run_snapshot(s: &NewRunSnapshot) -> Result<(), PortError> {
    let bad =
        |text: &str| text.len() > SNAPSHOT_MAX_FIELD_BYTES || text.chars().any(char::is_control);
    let optional_bad = |o: &Option<String>| o.as_deref().is_some_and(|t| t.is_empty() || bad(t));
    if s.package_id.trim().is_empty()
        || s.bot_name.trim().is_empty()
        || bad(&s.package_id)
        || bad(&s.bot_name)
        || optional_bad(&s.package_version)
        || optional_bad(&s.account_id)
        || optional_bad(&s.model_id)
        || optional_bad(&s.membership_id)
    {
        return Err(PortError {
            code: "E_INVALID_INPUT",
            message: "run snapshot has an empty, too long or control-character field".to_owned(),
            retryable: false,
        });
    }
    Ok(())
}

/// Native sessions and run snapshots. Errors: `E_INVALID_INPUT`, `E_NOT_FOUND` (an unknown thread,
/// membership or run), `E_ALREADY_EXISTS` (a run has its snapshot already), `E_STORAGE`.
pub trait SessionRepository {
    /// Binds `native_session` to (thread, membership), replacing an earlier one (one row per
    /// pair). The text is stored as given; empty, over [`NATIVE_SESSION_MAX_BYTES`] or with a NUL
    /// is `E_INVALID_INPUT`.
    fn bind_native_session(
        &mut self,
        thread: &ThreadId,
        membership: &str,
        native_session: &str,
    ) -> Result<(), PortError>;

    /// Removes the native session binding of (thread, membership). Missing is a no-op: the
    /// provider has already told us the handle is gone.
    fn unbind_native_session(
        &mut self,
        thread: &ThreadId,
        membership: &str,
    ) -> Result<(), PortError>;

    /// The native session of (thread, membership), if one was bound.
    fn native_session(
        &self,
        thread: &ThreadId,
        membership: &str,
    ) -> Result<Option<NativeSession>, PortError>;

    /// Writes the snapshot of an existing run that has none (a run created without one). For a
    /// run being created use `ThreadRepository::create_run_with_snapshot`, which does it in the
    /// same transaction.
    fn record_run_snapshot(
        &mut self,
        run: &RunId,
        snapshot: &NewRunSnapshot,
    ) -> Result<RunSnapshot, PortError>;

    /// The snapshot of a run; `None` for a run that has none (shown as Unknown).
    fn run_snapshot(&self, run: &RunId) -> Result<Option<RunSnapshot>, PortError>;
}
