//! Follows the pages of one `thread.list` (contract 9), `group.list` (contract 10) or
//! `project.list` (contract 11), without any I/O: the caller sends each page with [`crate::Client::list_threads_page`],
//! [`crate::Client::list_root_threads`], [`crate::Client::list_child_threads`] or
//! [`crate::Client::list_groups`], [`crate::Client::list_groups_in`] or
//! [`crate::Client::list_projects`], hands every `ack` to [`ThreadPager::accept`],
//! [`GroupPager::accept`] or [`ProjectPager::accept`] and does what it says.
//!
//! A daemon that predates paging answers its whole list with no `next_before`: that is one page and
//! the pager is done after it (a list over 256 threads is an `error` reply from such a daemon,
//! which never reaches the pager and is never retried). A newer daemon answers `next_before` while
//! more remain. A parent is never after its child in the order, but a thread whose activity rises
//! while the pages are fetched can be missed, so a child may arrive whose parent did not: the
//! caller shows it at the top level until its next refresh.

use emza_protocol::{AckResult, GroupSummary, ProjectSummary, ThreadSummary};
use std::collections::BTreeSet;

/// Pages one traversal may take: 100 pages of up to 256 threads is far beyond what a single user
/// has, and a bound for a daemon that never says it is done.
pub const MAX_LIST_PAGES: usize = 100;

/// What to do after a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PagerStep {
    /// Ask for the next page with this `before`.
    More { before: String },
    /// That was the last page: [`ThreadPager::into_threads`] holds everything.
    Done,
}

/// Why a traversal stopped early. What was collected so far is still in the pager.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PagerError {
    /// The daemon said more remain but gave nothing new: an empty page, or a cursor it had already
    /// given. Following it would loop.
    NoProgress,
    /// [`MAX_LIST_PAGES`] pages and still more.
    TooManyPages,
}

/// The part every pager shares: which cursors the daemon already gave and how many pages came.
#[derive(Debug, Default)]
struct Walk {
    given: BTreeSet<String>,
    pages: usize,
}

impl Walk {
    /// What to do after a page of `len` items that came with `next_before`.
    fn step(&mut self, len: usize, next_before: Option<&String>) -> Result<PagerStep, PagerError> {
        self.pages += 1;
        let Some(next) = next_before else {
            return Ok(PagerStep::Done);
        };
        if len == 0 || !self.given.insert(next.clone()) {
            return Err(PagerError::NoProgress);
        }
        if self.pages >= MAX_LIST_PAGES {
            return Err(PagerError::TooManyPages);
        }
        Ok(PagerStep::More {
            before: next.clone(),
        })
    }
}

/// Collects the threads of consecutive pages, in the daemon's order.
#[derive(Debug, Default)]
pub struct ThreadPager {
    threads: Vec<ThreadSummary>,
    walk: Walk,
}

impl ThreadPager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the `ack` of one page. `Err` stops the traversal (the threads so far are kept).
    pub fn accept(&mut self, result: &AckResult) -> Result<PagerStep, PagerError> {
        let page = result.threads.as_deref().unwrap_or_default();
        self.threads.extend(page.iter().cloned());
        self.walk.step(page.len(), result.next_before.as_ref())
    }

    /// Pages accepted so far.
    pub fn pages(&self) -> usize {
        self.walk.pages
    }

    /// Threads collected so far.
    pub fn threads(&self) -> &[ThreadSummary] {
        &self.threads
    }

    pub fn into_threads(self) -> Vec<ThreadSummary> {
        self.threads
    }
}

/// Collects the groups of consecutive `group.list` pages, in the daemon's order (contract 10).
/// Same rules as [`ThreadPager`]. A group that gets activity while the pages are fetched can be
/// missed, never listed twice.
#[derive(Debug, Default)]
pub struct GroupPager {
    groups: Vec<GroupSummary>,
    walk: Walk,
}

impl GroupPager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the `ack` of one page. `Err` stops the traversal (the groups so far are kept).
    pub fn accept(&mut self, result: &AckResult) -> Result<PagerStep, PagerError> {
        let page = result.groups.as_deref().unwrap_or_default();
        self.groups.extend(page.iter().cloned());
        self.walk.step(page.len(), result.next_before.as_ref())
    }

    /// Pages accepted so far.
    pub fn pages(&self) -> usize {
        self.walk.pages
    }

    /// Groups collected so far.
    pub fn groups(&self) -> &[GroupSummary] {
        &self.groups
    }

    pub fn into_groups(self) -> Vec<GroupSummary> {
        self.groups
    }
}

/// Collects the projects of consecutive `project.list` pages, in the daemon's order (contract 11).
/// Same rules as [`ThreadPager`]. A project that gets activity while the pages are fetched can be
/// missed, never listed twice.
#[derive(Debug, Default)]
pub struct ProjectPager {
    projects: Vec<ProjectSummary>,
    walk: Walk,
}

impl ProjectPager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes the `ack` of one page. `Err` stops the traversal (the projects so far are kept).
    pub fn accept(&mut self, result: &AckResult) -> Result<PagerStep, PagerError> {
        let page = result.projects.as_deref().unwrap_or_default();
        self.projects.extend(page.iter().cloned());
        self.walk.step(page.len(), result.next_before.as_ref())
    }

    /// Pages accepted so far.
    pub fn pages(&self) -> usize {
        self.walk.pages
    }

    /// Projects collected so far.
    pub fn projects(&self) -> &[ProjectSummary] {
        &self.projects
    }

    pub fn into_projects(self) -> Vec<ProjectSummary> {
        self.projects
    }
}
