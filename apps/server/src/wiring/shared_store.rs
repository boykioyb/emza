//! One SQLite store shared by the provider-session services of the pool (M3-T07). The worker is
//! the only thread that ever uses it, so the sharing is `Rc<RefCell<_>>`: every service still sees
//! the one writer, and every storage operation keeps the ordering of that thread.

use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;

use emza_application::ports::{
    Author, PortError, StoredAttachment, StoredEvent, StoredMessage, ThreadRepository,
    ThreadSummary,
};
use emza_application::session::NewRunSnapshot;
use emza_domain::ids::{AttachmentId, GroupId, MessageId, RunId, ThreadId};
use emza_domain::run::RunState;
use emza_storage::SqliteStore;

/// A cloneable handle to the daemon's one store. Cloning shares the same store; it never opens a
/// second connection.
#[derive(Debug, Clone)]
pub(super) struct SharedStore {
    inner: Rc<RefCell<SqliteStore>>,
}

impl SharedStore {
    pub(super) fn new(store: SqliteStore) -> Self {
        Self {
            inner: Rc::new(RefCell::new(store)),
        }
    }

    pub(super) fn borrow(&self) -> Ref<'_, SqliteStore> {
        self.inner.borrow()
    }

    pub(super) fn borrow_mut(&self) -> RefMut<'_, SqliteStore> {
        self.inner.borrow_mut()
    }
}

impl ThreadRepository for SharedStore {
    fn create_group(&mut self, group: &GroupId, title: &str) -> Result<(), PortError> {
        self.borrow_mut().create_group(group, title)
    }

    fn create_thread(
        &mut self,
        group: &GroupId,
        thread: &ThreadId,
        title: &str,
    ) -> Result<(), PortError> {
        self.borrow_mut().create_thread(group, thread, title)
    }

    fn create_child_thread(
        &mut self,
        group: &GroupId,
        parent: &ThreadId,
        thread: &ThreadId,
        title: &str,
    ) -> Result<(), PortError> {
        self.borrow_mut()
            .create_child_thread(group, parent, thread, title)
    }

    fn list_threads(&self, group: &GroupId, limit: u32) -> Result<Vec<ThreadSummary>, PortError> {
        self.borrow().list_threads(group, limit)
    }

    fn append_message(
        &mut self,
        thread: &ThreadId,
        author: Author,
        body: &str,
    ) -> Result<MessageId, PortError> {
        self.borrow_mut().append_message(thread, author, body)
    }

    fn list_messages(
        &self,
        thread: &ThreadId,
        after: Option<&MessageId>,
        limit: u32,
    ) -> Result<Vec<StoredMessage>, PortError> {
        self.borrow().list_messages(thread, after, limit)
    }

    fn create_run(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
    ) -> Result<(), PortError> {
        self.borrow_mut().create_run(thread, run, user_text)
    }

    fn create_run_with_attachments(
        &mut self,
        thread: &ThreadId,
        run: &RunId,
        user_text: &str,
        attachments: &[AttachmentId],
        max_age_ms: i64,
    ) -> Result<Vec<StoredAttachment>, PortError> {
        self.borrow_mut().create_run_with_attachments(
            thread,
            run,
            user_text,
            attachments,
            max_age_ms,
        )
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
        self.borrow_mut().create_run_with_snapshot(
            thread,
            run,
            user_text,
            attachments,
            max_age_ms,
            snapshot,
        )
    }

    fn record_run_state(&mut self, run: &RunId, state: RunState) -> Result<(), PortError> {
        self.borrow_mut().record_run_state(run, state)
    }

    fn run_state(&self, thread: &ThreadId, run: &RunId) -> Result<RunState, PortError> {
        self.borrow().run_state(thread, run)
    }

    fn append_run_event(&mut self, event: &StoredEvent) -> Result<(), PortError> {
        self.borrow_mut().append_run_event(event)
    }

    fn replay_run_events(
        &self,
        thread: &ThreadId,
        run: &RunId,
        since_seq: Option<u64>,
        limit: u32,
    ) -> Result<Vec<StoredEvent>, PortError> {
        self.borrow()
            .replay_run_events(thread, run, since_seq, limit)
    }
}
