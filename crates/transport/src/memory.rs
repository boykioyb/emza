//! Scripted in-memory [`Backend`] for tests and the pre-wiring dev server. Not a production
//! backend: runs are a fixed script of events appended on a timer; nothing is persisted.

use crate::backend::{
    Backend, GroupCreated, GroupDto, GroupListEntry, GroupListPage, ProjectDto, ProjectListEntry,
    ProjectListPage, RunEnd, RunEvents, RunStarted, ThreadDto, ThreadFeedScope, ThreadListEntry,
    ThreadListPage,
};
use emza_protocol::{
    ATTACHMENT_CHECKSUM_MISMATCH, ATTACHMENT_EMPTY, ATTACHMENT_TOO_LARGE, AttachmentLimits,
    AttachmentSummary, ErrorBody, Event, EventEnvelope, Health, HealthPhase, INVALID_ATTACHMENT,
    INVALID_ATTACHMENT_NAME, INVALID_CURSOR, INVALID_GROUP_TITLE, INVALID_LIST_REQUEST,
    INVALID_PROJECT, INVALID_PROJECT_TITLE, INVALID_UPLOAD, INVALID_UPLOAD_DATA,
    INVALID_UPLOAD_OFFSET, ProviderHealth, TOO_MANY_ATTACHMENTS, TOO_MANY_UPLOADS,
    UPLOAD_EXCEEDS_SIZE, UPLOAD_INCOMPLETE, UploadTicket, UsageSource, error_code, is_sha256_hex,
    sha256_hex,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

#[derive(Debug, Default)]
struct Run {
    events: Vec<EventEnvelope>,
    interrupted: bool,
}

/// The one instant of everything this scripted backend reports (it keeps no clock).
const AT: &str = "2026-12-01T00:00:00.000Z";

/// The default project of this scripted backend, as the real daemon has one.
const DEFAULT_PROJECT: &str = "p-default";

/// How many uploads this scripted backend keeps open at once.
const MAX_OPEN_UPLOADS: usize = 16;

/// One open upload: what was declared and what arrived.
#[derive(Debug)]
struct Upload {
    name: String,
    size: u64,
    media_type: Option<String>,
    data: Vec<u8>,
}

#[derive(Debug, Default)]
struct State {
    /// Open uploads and finished attachments (contract 12); nothing is written to disk.
    uploads: BTreeMap<String, Upload>,
    attachments: BTreeMap<String, AttachmentSummary>,
    /// Attachments that are on a message already.
    attached: BTreeSet<String>,
    /// In creation order; the default project is put first the first time one is needed.
    projects: Vec<ProjectDto>,
    /// Project of every group, by group id.
    group_project: BTreeMap<String, String>,
    groups: Vec<GroupDto>,
    threads: Vec<ThreadDto>,
    runs: BTreeMap<String, Run>,
    next: u64,
}

/// Emits `deltas` message deltas, `step` apart, between `run.started` and `run.completed`.
#[derive(Debug, Clone)]
pub struct MemoryBackend {
    state: Arc<Mutex<State>>,
    deltas: usize,
    step: Duration,
    limits: AttachmentLimits,
    started: Instant,
}

fn bad(msg: &str) -> ErrorBody {
    ErrorBody {
        code: error_code::INVALID_REQUEST.to_owned(),
        message: msg.to_owned(),
        retryable: false,
    }
}

fn ensure_default_project(s: &mut State) {
    if s.projects.is_empty() {
        s.projects.push(ProjectDto {
            project_id: DEFAULT_PROJECT.to_owned(),
            title: "Emza".to_owned(),
            created_at: AT.to_owned(),
            last_activity_at: AT.to_owned(),
            ..ProjectDto::default()
        });
    }
}

fn lock(m: &Mutex<State>) -> MutexGuard<'_, State> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

fn push(state: &Mutex<State>, run_id: &str, event: Event) {
    let mut s = lock(state);
    s.next += 1;
    let n = s.next;
    if let Some(r) = s.runs.get_mut(run_id) {
        let seq = r.events.len() as u64 + 1;
        r.events.push(EventEnvelope {
            event_id: format!("e-{n}"),
            run_id: run_id.to_owned(),
            seq,
            occurred_at: "2026-12-01T00:00:00.000Z".to_owned(),
            event,
        });
    }
}

impl MemoryBackend {
    pub fn new(deltas: usize, step: Duration) -> Self {
        Self {
            state: Arc::default(),
            deltas,
            step,
            limits: AttachmentLimits::default(),
            started: Instant::now(),
        }
    }

    /// The same backend taking attachments within `limits` (the default is the protocol's).
    #[must_use]
    pub fn with_attachment_limits(mut self, limits: AttachmentLimits) -> Self {
        self.limits = limits;
        self
    }
}

/// A name and nothing else: no path, no control characters; `None` when nothing is left. (The
/// daemon also puts it in NFC and cuts it to a limit; this scripted backend has no NFC.)
fn clean_name(name: &str) -> Option<String> {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = last.chars().filter(|c| !c.is_control()).collect();
    let cleaned = cleaned.trim().to_owned();
    (!cleaned.is_empty() && cleaned != "." && cleaned != "..").then_some(cleaned)
}

impl Backend for MemoryBackend {
    /// A scripted backend is always ready and has no provider, queue or worker loop to report on:
    /// those are said to be unknown, not invented.
    fn health(&self) -> Health {
        Health {
            protocol: emza_protocol::PROTO_VERSION.to_owned(),
            daemon_version: env!("CARGO_PKG_VERSION").to_owned(),
            schema_version: None,
            phase: HealthPhase::Ready,
            admitting: true,
            provider: ProviderHealth::Unknown,
            queue_depth: None,
            queue_capacity: None,
            last_tick_age_ms: None,
            provider_sessions: Vec::new(),
            provider_sessions_omitted: 0,
            uptime_ms: u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX),
        }
    }

    fn thread_list(
        &self,
        group_id: Option<&str>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        let s = lock(&self.state);
        // Creation order, which is stable under new threads; the cursor is the last thread id.
        let mut listed = s
            .threads
            .iter()
            .filter(|t| group_id.is_none_or(|g| g == t.group_id));
        if let Some(cursor) = before
            && !listed.by_ref().any(|t| t.thread_id == cursor)
        {
            return Err(bad("invalid cursor"));
        }
        let entries: Vec<ThreadListEntry> = listed
            .by_ref()
            .take(limit)
            .map(|t| ThreadListEntry {
                thread: t.clone(),
                next_before: t.thread_id.clone(),
            })
            .collect();
        Ok(ThreadListPage {
            entries,
            more: listed.next().is_some(),
        })
    }

    fn thread_feed(
        &self,
        scope: ThreadFeedScope<'_>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ThreadListPage, ErrorBody> {
        let s = lock(&self.state);
        let wrong = || bad(INVALID_LIST_REQUEST);
        // Newest created first = the reverse of creation order; the cursor is the last thread id.
        let mut listed: Vec<&ThreadDto> = match scope {
            ThreadFeedScope::Roots { group_id } => {
                if !s.groups.iter().any(|g| g.group_id == group_id) {
                    return Err(wrong());
                }
                s.threads
                    .iter()
                    .filter(|t| t.group_id == group_id && t.parent_id.is_none())
                    .collect()
            }
            ThreadFeedScope::Children {
                parent_id,
                group_id,
            } => {
                let parent = s
                    .threads
                    .iter()
                    .find(|t| t.thread_id == parent_id && t.parent_id.is_none())
                    .filter(|p| group_id.is_none_or(|g| g == p.group_id))
                    .ok_or_else(wrong)?;
                s.threads
                    .iter()
                    .filter(|t| t.parent_id.as_deref() == Some(parent.thread_id.as_str()))
                    .collect()
            }
        };
        listed.reverse();
        let mut rest = listed.into_iter();
        if let Some(cursor) = before
            && !rest.by_ref().any(|t| t.thread_id == cursor)
        {
            return Err(bad(INVALID_CURSOR));
        }
        let cards: Vec<ThreadListEntry> = rest
            .by_ref()
            .take(limit)
            .map(|t| ThreadListEntry {
                thread: ThreadDto {
                    created_at: Some(AT.to_owned()),
                    last_activity_at: Some(AT.to_owned()),
                    run_count: Some(0),
                    child_count: Some(
                        s.threads
                            .iter()
                            .filter(|c| c.parent_id.as_deref() == Some(t.thread_id.as_str()))
                            .count() as u64,
                    ),
                    ..t.clone()
                },
                next_before: t.thread_id.clone(),
            })
            .collect();
        Ok(ThreadListPage {
            entries: cards,
            more: rest.next().is_some(),
        })
    }

    fn group_list(
        &self,
        project_id: Option<&str>,
        before: Option<&str>,
        limit: usize,
    ) -> Result<GroupListPage, ErrorBody> {
        let mut s = lock(&self.state);
        ensure_default_project(&mut s);
        let project = project_id.unwrap_or(DEFAULT_PROJECT);
        if !s.projects.iter().any(|p| p.project_id == project) {
            return Err(bad(INVALID_LIST_REQUEST));
        }
        let mut rest = s
            .groups
            .iter()
            .rev()
            .filter(|g| s.group_project.get(&g.group_id).map(String::as_str) == Some(project));
        if let Some(cursor) = before
            && !rest.by_ref().any(|g| g.group_id == cursor)
        {
            return Err(bad(INVALID_CURSOR));
        }
        let entries: Vec<GroupListEntry> = rest
            .by_ref()
            .take(limit)
            .map(|g| {
                let roots: Vec<&ThreadDto> = s
                    .threads
                    .iter()
                    .filter(|t| t.group_id == g.group_id && t.parent_id.is_none())
                    .collect();
                GroupListEntry {
                    group: GroupDto {
                        thread_count: roots.len() as u64,
                        latest_thread_title: roots.last().map(|t| t.title.clone()),
                        ..g.clone()
                    },
                    next_before: g.group_id.clone(),
                }
            })
            .collect();
        Ok(GroupListPage {
            entries,
            more: rest.next().is_some(),
            project_id: Some(project.to_owned()),
        })
    }

    fn group_create(
        &self,
        project_id: Option<&str>,
        title: &str,
    ) -> Result<GroupCreated, ErrorBody> {
        if title.trim().is_empty() {
            return Err(bad(INVALID_GROUP_TITLE));
        }
        let mut s = lock(&self.state);
        ensure_default_project(&mut s);
        let project = project_id.unwrap_or(DEFAULT_PROJECT).to_owned();
        if !s.projects.iter().any(|p| p.project_id == project) {
            return Err(bad(INVALID_PROJECT));
        }
        s.next += 1;
        let group = GroupDto {
            group_id: format!("g-{}", s.next),
            title: title.to_owned(),
            created_at: AT.to_owned(),
            last_activity_at: AT.to_owned(),
            ..GroupDto::default()
        };
        s.groups.push(group.clone());
        s.group_project
            .insert(group.group_id.clone(), project.clone());
        Ok(GroupCreated {
            group,
            project_id: Some(project),
        })
    }

    fn project_list(
        &self,
        before: Option<&str>,
        limit: usize,
    ) -> Result<ProjectListPage, ErrorBody> {
        let mut s = lock(&self.state);
        ensure_default_project(&mut s);
        let mut rest = s.projects.iter().rev();
        if let Some(cursor) = before
            && !rest.by_ref().any(|p| p.project_id == cursor)
        {
            return Err(bad(INVALID_CURSOR));
        }
        let entries: Vec<ProjectListEntry> = rest
            .by_ref()
            .take(limit)
            .map(|p| ProjectListEntry {
                project: ProjectDto {
                    group_count: s
                        .group_project
                        .values()
                        .filter(|project| **project == p.project_id)
                        .count() as u64,
                    ..p.clone()
                },
                next_before: p.project_id.clone(),
            })
            .collect();
        Ok(ProjectListPage {
            entries,
            more: rest.next().is_some(),
        })
    }

    fn project_create(&self, title: &str) -> Result<ProjectDto, ErrorBody> {
        if title.trim().is_empty() {
            return Err(bad(INVALID_PROJECT_TITLE));
        }
        let mut s = lock(&self.state);
        ensure_default_project(&mut s);
        s.next += 1;
        let project = ProjectDto {
            project_id: format!("p-{}", s.next),
            title: title.to_owned(),
            created_at: AT.to_owned(),
            last_activity_at: AT.to_owned(),
            ..ProjectDto::default()
        };
        s.projects.push(project.clone());
        Ok(project)
    }

    fn project_rename(&self, project_id: &str, title: &str) -> Result<ProjectDto, ErrorBody> {
        let mut s = lock(&self.state);
        ensure_default_project(&mut s);
        // The project first, then the title: the same order as the real daemon.
        let Some(project) = s.projects.iter_mut().find(|p| p.project_id == project_id) else {
            return Err(bad(INVALID_PROJECT));
        };
        if title.trim().is_empty() {
            return Err(bad(INVALID_PROJECT_TITLE));
        }
        title.clone_into(&mut project.title);
        let renamed = project.clone();
        Ok(ProjectDto {
            group_count: s
                .group_project
                .values()
                .filter(|project| **project == renamed.project_id)
                .count() as u64,
            ..renamed
        })
    }

    fn thread_create(
        &self,
        group_id: &str,
        parent_id: Option<&str>,
        title: &str,
    ) -> Result<ThreadDto, ErrorBody> {
        if title.trim().is_empty() {
            return Err(bad("title must not be empty"));
        }
        let mut s = lock(&self.state);
        if let Some(parent) = parent_id {
            // Same rule as the real daemon: an existing root thread of the same group.
            let ok = s
                .threads
                .iter()
                .any(|t| t.thread_id == parent && t.parent_id.is_none() && t.group_id == group_id);
            if !ok {
                return Err(bad("invalid parent thread"));
            }
        }
        if !s.groups.iter().any(|g| g.group_id == group_id) {
            // As the real daemon does: a thread of an unknown group makes the group, in the
            // default project.
            ensure_default_project(&mut s);
            s.group_project
                .insert(group_id.to_owned(), DEFAULT_PROJECT.to_owned());
            s.groups.push(GroupDto {
                group_id: group_id.to_owned(),
                title: group_id.to_owned(),
                created_at: AT.to_owned(),
                last_activity_at: AT.to_owned(),
                ..GroupDto::default()
            });
        }
        s.next += 1;
        let t = ThreadDto {
            thread_id: format!("t-{}", s.next),
            group_id: group_id.to_owned(),
            title: title.to_owned(),
            parent_id: parent_id.map(str::to_owned),
            ..ThreadDto::default()
        };
        s.threads.push(t.clone());
        Ok(t)
    }

    fn attachment_limits(&self) -> Result<AttachmentLimits, ErrorBody> {
        Ok(self.limits)
    }

    fn attachment_begin(
        &self,
        name: &str,
        size: u64,
        media_type: Option<&str>,
    ) -> Result<UploadTicket, ErrorBody> {
        if size == 0 {
            return Err(bad(ATTACHMENT_EMPTY));
        }
        if size > self.limits.max_bytes {
            return Err(bad(ATTACHMENT_TOO_LARGE));
        }
        let name = clean_name(name).ok_or_else(|| bad(INVALID_ATTACHMENT_NAME))?;
        let mut s = lock(&self.state);
        if s.uploads.len() >= MAX_OPEN_UPLOADS {
            return Err(bad(TOO_MANY_UPLOADS));
        }
        s.next += 1;
        let upload_id = format!("u-{:032x}", s.next);
        s.uploads.insert(
            upload_id.clone(),
            Upload {
                name,
                size,
                media_type: media_type.map(str::to_owned),
                data: Vec::new(),
            },
        );
        Ok(UploadTicket {
            upload_id,
            chunk_bytes: self.limits.chunk_bytes,
        })
    }

    fn attachment_chunk(
        &self,
        upload_id: &str,
        offset: u64,
        data: &[u8],
    ) -> Result<u64, ErrorBody> {
        let mut s = lock(&self.state);
        let upload = s
            .uploads
            .get_mut(upload_id)
            .ok_or_else(|| bad(INVALID_UPLOAD))?;
        if data.len() > self.limits.chunk_bytes as usize {
            return Err(bad(INVALID_UPLOAD_DATA));
        }
        if offset != upload.data.len() as u64 {
            return Err(bad(INVALID_UPLOAD_OFFSET));
        }
        if offset + data.len() as u64 > upload.size {
            return Err(bad(UPLOAD_EXCEEDS_SIZE));
        }
        upload.data.extend_from_slice(data);
        Ok(upload.data.len() as u64)
    }

    fn attachment_finish(
        &self,
        upload_id: &str,
        sha256: &str,
    ) -> Result<AttachmentSummary, ErrorBody> {
        let mut s = lock(&self.state);
        let upload = s
            .uploads
            .get(upload_id)
            .ok_or_else(|| bad(INVALID_UPLOAD))?;
        if upload.data.len() as u64 != upload.size {
            return Err(bad(UPLOAD_INCOMPLETE));
        }
        let actual = sha256_hex(&upload.data);
        if !is_sha256_hex(sha256) || actual != sha256 {
            // Nothing is kept of a file that is not the one the client hashed.
            s.uploads.remove(upload_id);
            return Err(bad(ATTACHMENT_CHECKSUM_MISMATCH));
        }
        let Some(upload) = s.uploads.remove(upload_id) else {
            return Err(bad(INVALID_UPLOAD));
        };
        s.next += 1;
        let stored = AttachmentSummary {
            attachment_id: format!("a-{:032x}", s.next),
            name: upload.name,
            size: upload.size,
            media_type: upload.media_type,
            sha256: actual,
        };
        s.attachments
            .insert(stored.attachment_id.clone(), stored.clone());
        Ok(stored)
    }

    fn attachment_cancel(&self, upload_id: &str) -> Result<(), ErrorBody> {
        lock(&self.state).uploads.remove(upload_id);
        Ok(())
    }

    fn run_start_attached(
        &self,
        thread_id: &str,
        text: &str,
        attachment_ids: &[String],
    ) -> Result<RunStarted, ErrorBody> {
        let attachments = {
            let s = lock(&self.state);
            if !s.threads.iter().any(|t| t.thread_id == thread_id) {
                return Err(bad("unknown thread"));
            }
            if attachment_ids.len() > self.limits.max_per_message as usize {
                return Err(bad(TOO_MANY_ATTACHMENTS));
            }
            let mut seen = BTreeSet::new();
            let mut found = Vec::new();
            for id in attachment_ids {
                let attachment = s
                    .attachments
                    .get(id)
                    .filter(|_| !s.attached.contains(id) && seen.insert(id.as_str()))
                    .ok_or_else(|| bad(INVALID_ATTACHMENT))?;
                found.push(attachment.clone());
            }
            found
        };
        let run_id = self.run_start(thread_id, text)?;
        lock(&self.state)
            .attached
            .extend(attachment_ids.iter().cloned());
        Ok(RunStarted {
            run_id,
            attachments,
        })
    }

    fn run_start(&self, thread_id: &str, _text: &str) -> Result<String, ErrorBody> {
        let run_id = {
            let mut s = lock(&self.state);
            if !s.threads.iter().any(|t| t.thread_id == thread_id) {
                return Err(bad("unknown thread"));
            }
            s.next += 1;
            let id = format!("r-{}", s.next);
            s.runs.insert(id.clone(), Run::default());
            id
        };
        push(
            &self.state,
            &run_id,
            Event::RunStarted {
                thread_id: thread_id.to_owned(),
                snapshot: None,
            },
        );
        let (state, rid, deltas, step) = (
            Arc::clone(&self.state),
            run_id.clone(),
            self.deltas,
            self.step,
        );
        std::thread::spawn(move || {
            for i in 0..deltas {
                std::thread::sleep(step);
                if lock(&state).runs.get(&rid).is_none_or(|r| r.interrupted) {
                    return;
                }
                push(
                    &state,
                    &rid,
                    Event::MessageDelta {
                        text: format!("d{i} "),
                    },
                );
            }
            if lock(&state).runs.get(&rid).is_some_and(|r| !r.interrupted) {
                push(
                    &state,
                    &rid,
                    Event::Usage {
                        input: Some(1),
                        output: Some(deltas as u64),
                        source: UsageSource::Provider,
                    },
                );
                push(&state, &rid, Event::RunCompleted);
            }
        });
        Ok(run_id)
    }

    fn run_interrupt(&self, run_id: &str) -> Result<(), ErrorBody> {
        {
            let mut s = lock(&self.state);
            let r = s.runs.get_mut(run_id).ok_or_else(|| bad("unknown run"))?;
            if r.interrupted
                || r.events
                    .last()
                    .is_some_and(|e| matches!(e.event, Event::RunCompleted))
            {
                return Ok(());
            }
            r.interrupted = true;
        }
        push(&self.state, run_id, Event::RunInterrupted);
        Ok(())
    }

    fn run_last_seq(&self, run_id: &str) -> Result<u64, ErrorBody> {
        let s = lock(&self.state);
        s.runs
            .get(run_id)
            .map(|r| r.events.len() as u64)
            .ok_or_else(|| bad("unknown run"))
    }

    fn run_events(
        &self,
        run_id: &str,
        since_seq: Option<u64>,
        limit: usize,
    ) -> Result<RunEvents, ErrorBody> {
        let s = lock(&self.state);
        let r = s.runs.get(run_id).ok_or_else(|| bad("unknown run"))?;
        let from = usize::try_from(since_seq.unwrap_or(0)).unwrap_or(usize::MAX);
        let events = r.events.iter().skip(from).take(limit).cloned().collect();
        Ok(RunEvents {
            events,
            last_seq: r.events.len() as u64,
            end: if r.events.last().is_some_and(|e| {
                matches!(
                    e.event,
                    Event::RunCompleted | Event::RunFailed { .. } | Event::RunInterrupted
                )
            }) {
                RunEnd::Ended
            } else {
                RunEnd::Running
            },
        })
    }
}
