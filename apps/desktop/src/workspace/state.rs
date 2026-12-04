//! What the window shows of the daemon's data: groups (the sidebar), the root threads of each
//! group (its feed of cards), the child threads of a root thread, and where the user is (the
//! route and the way back). Ids are the daemon's own strings. The link (`chat::live`) fills it;
//! the views only read it, and the dialogs and the composers queue what they want made.
//!
//! A card field the daemon did not tell is `None`, never zero (`ThreadSummary` says so).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use emza_protocol::{GroupSummary, ProjectSummary, RunStatus, ThreadSummary};
use rune::TextEdit;

use super::{time, title};

/// Where a list or a page stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Load {
    /// Nothing asked yet.
    #[default]
    Idle,
    /// A request is out.
    Loading,
    /// Answered.
    Loaded,
    /// Refused or not understood: the safe text of why.
    Failed(&'static str),
}

/// One sidebar row: a group, which stands for a project until M3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupRow {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub last_activity_at: String,
    /// Root threads (children are not counted).
    pub thread_count: u64,
    /// Title of the thread with the newest activity.
    pub preview: Option<String>,
    /// The newest activity of this group the user has seen (what the dot compares against).
    pub seen_at: String,
}

impl GroupRow {
    /// Something happened here since the user last looked.
    pub fn unread(&self) -> bool {
        time::later(&self.last_activity_at, &self.seen_at)
    }

    fn from_summary(group: &GroupSummary) -> Self {
        Self {
            id: group.group_id.clone(),
            title: title::display(&group.title),
            created_at: group.created_at.clone(),
            last_activity_at: group.last_activity_at.clone(),
            thread_count: group.thread_count,
            preview: group.latest_thread_title.as_deref().map(title::display),
            seen_at: group.last_activity_at.clone(),
        }
    }
}

/// One entry of the project switcher (contract 11): a project, the top of the tree project, group,
/// thread, child thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRow {
    pub id: String,
    pub title: String,
    pub last_activity_at: String,
    /// Groups of the project, as the daemon last said.
    pub group_count: u64,
}

impl ProjectRow {
    fn from_summary(project: &ProjectSummary) -> Self {
        Self {
            id: project.project_id.clone(),
            title: title::display(&project.title),
            last_activity_at: project.last_activity_at.clone(),
            group_count: project.group_count,
        }
    }
}

/// One thread as a card shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub group_id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub created_at: Option<String>,
    pub last_activity_at: Option<String>,
    pub run_count: Option<u64>,
    pub child_count: Option<u64>,
    pub last_run_state: Option<RunStatus>,
}

impl Card {
    pub fn from_summary(thread: &ThreadSummary) -> Self {
        Self {
            id: thread.thread_id.clone(),
            group_id: thread.group_id.clone(),
            parent_id: thread.parent_id.clone(),
            title: title::display(&thread.title),
            created_at: thread.created_at.clone(),
            last_activity_at: thread.last_activity_at.clone(),
            run_count: thread.run_count,
            child_count: thread.child_count,
            last_run_state: thread.last_run_state,
        }
    }

    /// The newest run is still going.
    pub fn answering(&self) -> bool {
        self.last_run_state.is_some_and(running)
    }

    /// Fields a newer summary tells; what it leaves out stays as it was.
    fn update(&mut self, newer: Card) {
        self.title = newer.title;
        self.parent_id = newer.parent_id;
        self.created_at = newer.created_at.or(self.created_at.take());
        self.last_activity_at = newer.last_activity_at.or(self.last_activity_at.take());
        self.run_count = newer.run_count.or(self.run_count);
        self.child_count = newer.child_count.or(self.child_count);
        self.last_run_state = newer.last_run_state.or(self.last_run_state);
    }
}

/// A run in one of these states is still going.
pub fn running(state: RunStatus) -> bool {
    matches!(
        state,
        RunStatus::Queued
            | RunStatus::Starting
            | RunStatus::Streaming
            | RunStatus::ToolRunning
            | RunStatus::Interrupting
    )
}

/// How far a scrolling list was scrolled, written by the view while it scrolls and read when the
/// user comes back to it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Scroll {
    pub offset: f32,
    pub max: f32,
}

impl Scroll {
    pub fn at_bottom(self) -> bool {
        self.offset >= self.max - 1.0
    }
}

/// The root threads of one group, oldest first, with the way to older ones and the composer that
/// starts a new one.
#[derive(Debug)]
pub struct Feed {
    /// Thread ids, oldest first.
    pub cards: Vec<String>,
    /// Pass as `before` to get the next older page; `None` once there is none.
    pub next_before: Option<String>,
    pub load: Load,
    /// An older page is being fetched.
    pub loading_older: bool,
    /// The user scrolled to the top and there is an older page.
    pub older_wanted: bool,
    /// Card the keyboard is on.
    pub cursor: Option<String>,
    pub at_bottom: bool,
    /// Bumped when cards are inserted before the ones listed (an older page), so the virtualised
    /// list knows its rows are not only appended.
    pub rows_epoch: u64,
    /// "Start a thread in …".
    pub draft: TextEdit,
    /// The files of the first message (Lô 18).
    pub attach: crate::attach::Attach,
    pub composer_error: Option<&'static str>,
    /// The feed could not be refreshed (the cards listed are kept): why, as a line over them.
    pub note: Option<&'static str>,
    /// A message is on its way to the daemon (the thread, then the run).
    pub composing: bool,
    /// The submit the composer waits on (see [`Request`]).
    pub compose_ticket: Option<u64>,
    pub scroll: Rc<Cell<Scroll>>,
}

impl Default for Feed {
    fn default() -> Self {
        Self {
            cards: Vec::new(),
            next_before: None,
            load: Load::Idle,
            loading_older: false,
            older_wanted: false,
            cursor: None,
            at_bottom: true,
            rows_epoch: 0,
            draft: TextEdit::new(""),
            attach: crate::attach::Attach::default(),
            composer_error: None,
            note: None,
            composing: false,
            compose_ticket: None,
            scroll: Rc::default(),
        }
    }
}

/// The child threads of one root thread, oldest first. All of them are fetched (a day has few).
#[derive(Debug, Default)]
pub struct Children {
    pub ids: Vec<String>,
    pub load: Load,
    pub next_before: Option<String>,
    /// Bumped when children are inserted before the ones listed.
    pub epoch: u64,
}

/// Where the user is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// The cards of a group (its id).
    Feed(String),
    /// A thread, root or child (its id).
    Thread(String),
}

/// A place the user came from, to go back to.
#[derive(Debug, Clone)]
pub struct Frame {
    pub route: Route,
    pub scroll: Scroll,
}

/// One step of the breadcrumb.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    pub label: String,
    pub route: Route,
}

/// What the project switcher's "New project", the sidebar's "New group" and the feed's "New thread"
/// dialogs are making.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dialog {
    /// "New project" of the project switcher.
    NewProject,
    /// "Rename project" of the project switcher: the project (its id) the name is for.
    RenameProject {
        project: String,
    },
    NewGroup,
    /// A root thread of the group.
    NewThread {
        group: String,
    },
}

/// What a dialog or a composer asks the daemon to make, for `chat::live` to send once.
#[derive(Debug, Clone, PartialEq, Eq)]
///
/// Every request carries the `ticket` of the submit that made it. The answer comes back with it, and
/// only the dialog (or composer) that still waits on that ticket is touched by it: an answer that
/// comes late, after the user went on to something else, adds what it made and nothing more.
pub enum Request {
    Project {
        title: String,
        ticket: u64,
    },
    /// `project.rename`: a new title for `project`.
    RenameProject {
        project: String,
        title: String,
        ticket: u64,
    },
    Group {
        title: String,
        ticket: u64,
    },
    Thread {
        group: String,
        title: String,
        ticket: u64,
    },
    /// The composer of a feed: a thread titled by the message's first line, then the message as
    /// its first run.
    Compose {
        group: String,
        text: String,
        ticket: u64,
    },
}

impl Request {
    pub fn ticket(&self) -> u64 {
        match self {
            Self::Project { ticket, .. }
            | Self::RenameProject { ticket, .. }
            | Self::Group { ticket, .. }
            | Self::Thread { ticket, .. }
            | Self::Compose { ticket, .. } => *ticket,
        }
    }
}

/// What to do with the keys of the feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
    First,
    Last,
    PageUp,
    PageDown,
}

/// How many cards a page key moves by.
const PAGE: usize = 5;

#[derive(Debug)]
pub struct Workspace {
    /// The projects of the switcher, most recently active first (contract 11). Empty until the
    /// daemon listed them, and for a daemon that predates projects: then there is no switcher.
    pub projects: Vec<ProjectRow>,
    pub projects_load: Load,
    /// The project on screen: the groups below are its own. `None` while no project is known (no
    /// daemon answer yet, or a daemon without projects).
    pub project: Option<String>,
    /// The project was changed (by the switcher or a new project): `chat::live` lists its groups
    /// (taken once).
    pub project_switched: bool,
    /// The groups of the projects left, so coming back shows them while the daemon lists again.
    group_cache: BTreeMap<String, Vec<GroupRow>>,
    /// The groups of `project`, most recently active first.
    pub groups: Vec<GroupRow>,
    pub groups_load: Load,
    /// The group row the list's keyboard is on (its one Tab stop): ↑/↓ move it without opening
    /// the group, a click, Enter or Space open the group and bring it here. `None`: the open one.
    pub group_cursor: Option<String>,
    pub route: Option<Route>,
    pub back: Vec<Frame>,
    feeds: BTreeMap<String, Feed>,
    cards: BTreeMap<String, Card>,
    children: BTreeMap<String, Children>,
    /// Scroll of the chat of each thread on screen before, by thread id.
    scrolls: RefCell<BTreeMap<String, Rc<Cell<Scroll>>>>,
    pub dialog: Option<Dialog>,
    pub title_edit: TextEdit,
    pub title_error: bool,
    pub create_error: Option<&'static str>,
    request: Option<Request>,
    /// What the composer of the feed asked for (its own slot: a dialog and the composer can ask in
    /// the same poll, and neither may wipe the other's request).
    compose_request: Option<Request>,
    /// A request from a dialog is with the daemon (and no answer or timeout yet): the dialog
    /// cannot be submitted again, and no other opens.
    creating: bool,
    /// The submit the creating flag belongs to. It outlives a timeout (the request may still be
    /// answered), and a new dialog starts with none.
    pub(super) waiting: Option<u64>,
    /// The latest submit of the dialog that is open now; `None` once it is closed. An answer closes
    /// the dialog or shows its error only when it carries this ticket.
    dialog_ticket: Option<u64>,
    ticket_seq: u64,
    /// Today as `dd-mm-yyyy`: the title a new root thread starts with.
    pub today: fn() -> String,
    /// Now, for the times cards and rows show.
    pub now: fn() -> jiff::Timestamp,
    /// Local ids for what fixture mode makes.
    local: u64,
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            projects: Vec::new(),
            projects_load: Load::Idle,
            project: None,
            project_switched: false,
            group_cache: BTreeMap::new(),
            groups: Vec::new(),
            groups_load: Load::Idle,
            group_cursor: None,
            route: None,
            back: Vec::new(),
            feeds: BTreeMap::new(),
            cards: BTreeMap::new(),
            children: BTreeMap::new(),
            scrolls: RefCell::new(BTreeMap::new()),
            dialog: None,
            title_edit: TextEdit::new(""),
            title_error: false,
            create_error: None,
            request: None,
            compose_request: None,
            creating: false,
            waiting: None,
            dialog_ticket: None,
            ticket_seq: 0,
            today: super::today::today,
            now: time::now,
            local: 0,
        }
    }
}

impl Workspace {
    // ── groups ──────────────────────────────────────────────────────────────────────────────

    // ── projects ────────────────────────────────────────────────────────────────────────────

    /// The projects the daemon listed. The one on screen stays when it is still listed; else the
    /// first (the most recently active) takes its place, which is also how the first project is
    /// chosen. `prefer` (the one the user had last time) wins while nothing is on screen. A change
    /// of project is a switch like the user's: the screen is the new project's, not the old one's.
    pub fn set_projects(&mut self, list: &[ProjectSummary], prefer: Option<&str>) {
        self.projects = list.iter().map(ProjectRow::from_summary).collect();
        self.projects_load = Load::Loaded;
        let listed = |id: &str| self.projects.iter().any(|project| project.id == id);
        let keep = self.project.clone().filter(|id| listed(id));
        let chosen = keep
            .or_else(|| prefer.filter(|id| listed(id)).map(str::to_owned))
            .or_else(|| self.projects.first().map(|project| project.id.clone()));
        // What is kept of projects that are not listed any more is of no use.
        let kept: Vec<String> = self
            .projects
            .iter()
            .map(|project| project.id.clone())
            .collect();
        self.group_cache.retain(|id, _| kept.contains(id));
        if self.project != chosen {
            self.switch_to(chosen);
        }
    }

    /// The daemon has no projects (it predates them, or was replaced by one that does): the
    /// switcher goes and the sidebar is the plain one's. Returns whether there was a project on
    /// screen (then its groups are to be listed again, with none named).
    pub fn forget_projects(&mut self) -> bool {
        let was = self.project.is_some();
        self.projects.clear();
        self.group_cache.clear();
        if was {
            self.switch_to(None);
        }
        was
    }

    /// A project the daemon just made: first in the list.
    pub fn add_project(&mut self, project: &ProjectSummary) {
        self.projects.retain(|row| row.id != project.project_id);
        self.projects.insert(0, ProjectRow::from_summary(project));
        if self.projects_load != Load::Loaded {
            self.projects_load = Load::Loaded;
        }
    }

    /// The title of the project on screen.
    pub fn project_title(&self) -> Option<&str> {
        let id = self.project.as_deref()?;
        self.projects
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.title.as_str())
    }

    /// The daemon knows projects: the switcher is drawn (a daemon that predates them answers
    /// `unsupported`, and then the sidebar is the one project's).
    pub fn has_projects(&self) -> bool {
        self.projects_load == Load::Loaded && !self.projects.is_empty()
    }

    /// The user (or a new project) moves to `id`: its groups replace the sidebar's, the screen is
    /// the empty one (or the first cached group's feed), and `project_switched` asks the daemon
    /// to list them again. Returns whether it moved (it did not when `id` is the project on screen
    /// or is not listed).
    pub fn select_project(&mut self, id: &str) -> bool {
        if self.project.as_deref() == Some(id) || !self.projects.iter().any(|row| row.id == id) {
            return false;
        }
        self.switch_to(Some(id.to_owned()));
        true
    }

    /// The one place the project on screen changes: what is shown of the old one is put away (its
    /// groups are kept while it is listed), the new one's kept groups are shown, and the screen is
    /// the empty one or the first group's feed.
    fn switch_to(&mut self, id: Option<String>) {
        if let Some(old) = self.project.take()
            && self.projects.iter().any(|row| row.id == old)
        {
            self.group_cache
                .insert(old, std::mem::take(&mut self.groups));
        }
        self.groups = id
            .as_ref()
            .and_then(|id| self.group_cache.remove(id))
            .unwrap_or_default();
        self.groups_load = if self.groups.is_empty() {
            Load::Idle
        } else {
            Load::Loaded
        };
        self.project = id;
        self.group_cursor = None;
        self.route = None;
        self.back.clear();
        self.project_switched = true;
        if let Some(first) = self.groups.first().map(|row| row.id.clone()) {
            self.open_group(&first);
        }
    }

    /// "New project": an empty name, to be typed.
    pub fn begin_project(&mut self) -> bool {
        self.begin(Dialog::NewProject, String::new())
    }

    /// "Rename project": the name of the project on screen, selected, to be replaced. Opens nothing
    /// without a project on screen.
    pub fn begin_rename_project(&mut self) -> bool {
        let Some(project) = self.project.clone() else {
            return false;
        };
        let Some(name) = self.project_title().map(str::to_owned) else {
            return false;
        };
        self.begin(Dialog::RenameProject { project }, name)
    }

    /// The daemon renamed `project`: its title changes in the switcher (nothing else does: a rename
    /// is not activity).
    pub fn project_renamed(&mut self, project: &ProjectSummary) {
        if let Some(row) = self
            .projects
            .iter_mut()
            .find(|row| row.id == project.project_id)
        {
            row.title = title::display(&project.title);
        }
    }

    /// The groups the daemon listed, most recently active first. What the user has seen of a
    /// group already listed is kept (its dot), so a re-list does not light every group.
    pub fn set_groups(&mut self, list: &[GroupSummary]) {
        let mut seen: BTreeMap<String, String> = self
            .groups
            .drain(..)
            .map(|group| (group.id, group.seen_at))
            .collect();
        self.groups = list
            .iter()
            .map(|summary| {
                let mut row = GroupRow::from_summary(summary);
                if let Some(at) = seen.remove(&row.id) {
                    row.seen_at = at;
                }
                row
            })
            .collect();
        self.groups_load = Load::Loaded;
        // The count the menu shows is what was just listed.
        if let Some(id) = self.project.clone()
            && let Some(project) = self.projects.iter_mut().find(|row| row.id == id)
        {
            project.group_count = self.groups.len() as u64;
        }
    }

    /// A group the daemon just made in the project on screen: first in the list.
    pub fn add_group(&mut self, group: &GroupSummary) {
        self.add_group_to(None, group);
    }

    /// A group the daemon made in `project` (`None`: the project on screen, or the one a daemon
    /// without projects has). When the user has left that project since, the group goes to what is
    /// kept of it, not into the sidebar of the project on screen.
    pub fn add_group_to(&mut self, project: Option<&str>, group: &GroupSummary) {
        let row = GroupRow::from_summary(group);
        let current = self.project.clone();
        let target = project.map(str::to_owned).or_else(|| current.clone());
        let list = match &target {
            Some(id) if Some(id) != current.as_ref() => {
                self.group_cache.entry(id.clone()).or_default()
            }
            _ => &mut self.groups,
        };
        let known = list.iter().any(|existing| existing.id == group.group_id);
        list.retain(|existing| existing.id != group.group_id);
        list.insert(0, row);
        if !known
            && let Some(id) = target
            && let Some(project) = self.projects.iter_mut().find(|row| row.id == id)
        {
            project.group_count += 1;
        }
    }

    pub fn group(&self, id: &str) -> Option<&GroupRow> {
        self.groups.iter().find(|row| row.id == id)
    }

    /// The row of the list that holds the keyboard: the cursor if it is still listed, else the open
    /// group, else the first row.
    pub fn current_group(&self) -> Option<String> {
        let rows = &self.groups;
        let named = |id: Option<&str>| {
            id.filter(|id| rows.iter().any(|row| row.id == *id))
                .map(str::to_owned)
        };
        named(self.group_cursor.as_deref())
            .or_else(|| named(self.open_group_id()))
            .or_else(|| rows.first().map(|row| row.id.clone()))
    }

    /// Something happened in `group`: its activity and preview move, and it goes first. The user
    /// sees it happen when it is the group open.
    pub fn touch_group(&mut self, group: &str, at: &str, preview: Option<&str>) {
        let open = self.open_group_id().is_some_and(|open| open == group);
        let Some(at_index) = self.groups.iter().position(|row| row.id == group) else {
            return;
        };
        let mut row = self.groups.remove(at_index);
        if time::later(at, &row.last_activity_at) {
            row.last_activity_at = at.to_owned();
        }
        if let Some(preview) = preview {
            row.preview = Some(title::display(preview));
        }
        if open {
            row.seen_at.clone_from(&row.last_activity_at);
        }
        self.groups.insert(0, row);
    }

    // ── route and the way back ──────────────────────────────────────────────────────────────

    /// The group of the screen: the feed's, or the thread's.
    pub fn open_group_id(&self) -> Option<&str> {
        match self.route.as_ref()? {
            Route::Feed(group) => Some(group),
            Route::Thread(thread) => self.cards.get(thread).map(|card| card.group_id.as_str()),
        }
    }

    pub fn open_thread_id(&self) -> Option<&str> {
        match self.route.as_ref()? {
            Route::Thread(thread) => Some(thread),
            Route::Feed(_) => None,
        }
    }

    /// The sidebar's pick: the feed of `group`, with nothing to go back to. The group is seen.
    pub fn open_group(&mut self, group: &str) {
        self.group_cursor = Some(group.to_owned());
        self.back.clear();
        self.route = Some(Route::Feed(group.to_owned()));
        self.mark_seen(group);
        // A feed that could not be loaded is tried again when the user comes back to it.
        let feed = self.feeds.entry(group.to_owned()).or_default();
        if matches!(feed.load, Load::Failed(_)) {
            feed.load = Load::Idle;
        }
    }

    /// A card was opened: where the user was goes on the way back, with its scroll.
    pub fn open_thread(&mut self, thread: &str) {
        if self.open_thread_id() == Some(thread) {
            return;
        }
        if let Some(route) = self.route.clone() {
            let scroll = self.scroll_of(&route);
            self.back.push(Frame { route, scroll });
        }
        self.route = Some(Route::Thread(thread.to_owned()));
        if let Some(group) = self.open_group_id().map(str::to_owned) {
            self.mark_seen(&group);
        }
    }

    /// Back: the place the user came from, with the scroll it had; `None` when there is none.
    pub fn go_back(&mut self) -> Option<Frame> {
        let frame = self.back.pop()?;
        self.route = Some(frame.route.clone());
        Some(frame)
    }

    /// The scroll cell of the list on screen for `route`, shared with the view that writes it.
    pub fn thread_scroll(&self, thread: &str) -> Rc<Cell<Scroll>> {
        Rc::clone(
            self.scrolls
                .borrow_mut()
                .entry(thread.to_owned())
                .or_default(),
        )
    }

    fn scroll_of(&self, route: &Route) -> Scroll {
        match route {
            Route::Feed(group) => self.feeds.get(group).map(|feed| feed.scroll.get()),
            Route::Thread(thread) => self.scrolls.borrow().get(thread).map(|cell| cell.get()),
        }
        .unwrap_or_default()
    }

    fn mark_seen(&mut self, group: &str) {
        if let Some(row) = self.groups.iter_mut().find(|row| row.id == group) {
            row.seen_at.clone_from(&row.last_activity_at);
        }
    }

    /// The breadcrumb of the screen: group, thread, child thread. Each step says where it goes.
    pub fn crumbs(&self) -> Vec<Crumb> {
        let Some(route) = &self.route else {
            return Vec::new();
        };
        let mut crumbs = Vec::new();
        let group = self.open_group_id();
        if let Some(group) = group {
            crumbs.push(Crumb {
                label: self
                    .group(group)
                    .map_or_else(|| group.to_owned(), |row| row.title.clone()),
                route: Route::Feed(group.to_owned()),
            });
        }
        if let Route::Thread(thread) = route
            && let Some(card) = self.cards.get(thread)
        {
            if let Some(parent) = card.parent_id.as_ref().and_then(|p| self.cards.get(p)) {
                crumbs.push(Crumb {
                    label: parent.title.clone(),
                    route: Route::Thread(parent.id.clone()),
                });
            }
            crumbs.push(Crumb {
                label: card.title.clone(),
                route: Route::Thread(card.id.clone()),
            });
        }
        crumbs
    }

    /// A breadcrumb step was pressed: go there. A step above the screen is a way back, so what
    /// was open from it is dropped from the way back rather than piled on. Returns the scroll the
    /// screen had when it was left (a step that is a way back), else the default (a screen not seen
    /// before: its newest end).
    pub fn go_to(&mut self, route: &Route) -> Scroll {
        let keep = self
            .back
            .iter()
            .rposition(|frame| frame.route == *route)
            .map(|i| i + 1);
        if let Some(len) = keep {
            self.back.truncate(len);
            return self.go_back().map(|frame| frame.scroll).unwrap_or_default();
        }
        match route {
            Route::Feed(group) => self.open_group(group),
            Route::Thread(thread) => self.open_thread(thread),
        }
        Scroll::default()
    }

    // ── cards and feeds ─────────────────────────────────────────────────────────────────────

    pub fn card(&self, id: &str) -> Option<&Card> {
        self.cards.get(id)
    }

    pub fn feed(&self, group: &str) -> Option<&Feed> {
        self.feeds.get(group)
    }

    pub fn feed_mut(&mut self, group: &str) -> &mut Feed {
        self.feeds.entry(group.to_owned()).or_default()
    }

    /// The children of a root thread, oldest first.
    pub fn children_of(&self, parent: &str) -> Option<&Children> {
        self.children.get(parent)
    }

    pub fn children_mut(&mut self, parent: &str) -> &mut Children {
        self.children.entry(parent.to_owned()).or_default()
    }

    /// A page of root threads, newest first as the daemon lists them. `Older` goes before the
    /// cards already listed; `Newest` (the first page, or a refresh) updates the ones it knows and
    /// appends new ones at the end. A card is listed once.
    pub fn apply_roots(
        &mut self,
        group: &str,
        page: &[ThreadSummary],
        next_before: Option<String>,
        kind: Page,
    ) {
        let mut fresh = Vec::new();
        for thread in page.iter().rev() {
            let card = Card::from_summary(thread);
            match self.cards.get_mut(&card.id) {
                Some(known) => known.update(card),
                None => {
                    fresh.push(card.id.clone());
                    self.cards.insert(card.id.clone(), card);
                }
            }
        }
        let feed = self.feeds.entry(group.to_owned()).or_default();
        match kind {
            Page::Older => {
                if !fresh.is_empty() {
                    fresh.append(&mut feed.cards);
                    feed.cards = fresh;
                    feed.rows_epoch += 1;
                }
                feed.next_before = next_before;
                feed.loading_older = false;
                feed.older_wanted = false;
            }
            Page::Newest => {
                feed.note = None;
                let first = feed.load != Load::Loaded;
                feed.cards.extend(fresh);
                if first {
                    feed.next_before = next_before;
                }
                feed.load = Load::Loaded;
            }
        }
        if feed.cursor.is_none() {
            feed.cursor = feed.cards.last().cloned();
        }
    }

    /// A page of child threads of `parent`, newest first. `Older` goes before the ones listed; a
    /// `Newest` page (the first load, or a refresh after the link came back) updates the ones it
    /// knows and puts the new ones at the end, where the newest belong.
    pub fn apply_children(
        &mut self,
        parent: &str,
        page: &[ThreadSummary],
        next_before: Option<String>,
        kind: Page,
    ) {
        let mut fresh = Vec::new();
        for thread in page.iter().rev() {
            let card = Card::from_summary(thread);
            match self.cards.get_mut(&card.id) {
                Some(known) => known.update(card),
                None => {
                    fresh.push(card.id.clone());
                    self.cards.insert(card.id.clone(), card);
                }
            }
        }
        let list = self.children.entry(parent.to_owned()).or_default();
        match kind {
            Page::Older => {
                if !fresh.is_empty() {
                    fresh.append(&mut list.ids);
                    list.ids = fresh;
                    list.epoch += 1;
                }
                list.next_before = next_before;
            }
            Page::Newest => {
                let first = list.ids.is_empty();
                list.ids.extend(fresh);
                if first {
                    list.next_before = next_before;
                }
            }
        }
        if list.next_before.is_none() {
            list.load = Load::Loaded;
        }
    }

    /// A card to edit, for tests that need a summary the daemon would not send (one without a time).
    #[cfg(test)]
    pub(crate) fn card_mut_for_test(&mut self, id: &str) -> Option<&mut Card> {
        self.cards.get_mut(id)
    }

    /// A thread the daemon just made: at the end of its feed (a root) or of its parent's children
    /// (a child), and its group moves up.
    pub fn add_created(&mut self, thread: &ThreadSummary) {
        let card = Card::from_summary(thread);
        let (id, group, parent) = (
            card.id.clone(),
            card.group_id.clone(),
            card.parent_id.clone(),
        );
        if self.cards.contains_key(&id) {
            return;
        }
        let at = card
            .created_at
            .clone()
            .unwrap_or_else(|| self.now().to_string());
        let heading = card.title.clone();
        self.cards.insert(id.clone(), card);
        match parent {
            Some(parent) => {
                let list = self.children.entry(parent.clone()).or_default();
                list.ids.push(id);
                if let Some(parent_card) = self.cards.get_mut(&parent) {
                    parent_card.child_count = Some(parent_card.child_count.unwrap_or(0) + 1);
                    parent_card.last_activity_at = Some(at.clone());
                }
            }
            None => {
                let feed = self.feeds.entry(group.clone()).or_default();
                feed.cards.push(id.clone());
                feed.at_bottom = true;
                feed.cursor = Some(id);
                if let Some(row) = self.groups.iter_mut().find(|row| row.id == group) {
                    row.thread_count += 1;
                }
            }
        }
        self.touch_group(&group, &at, Some(&heading));
    }

    /// A run started in `thread`: one more reply, running now.
    pub fn note_run_started(&mut self, thread: &str, at: &str) {
        let Some(card) = self.cards.get_mut(thread) else {
            return;
        };
        card.run_count = Some(card.run_count.unwrap_or(0) + 1);
        card.last_run_state = Some(RunStatus::Starting);
        card.last_activity_at = Some(at.to_owned());
        let (group, parent, heading) = (
            card.group_id.clone(),
            card.parent_id.clone(),
            card.title.clone(),
        );
        if let Some(parent) = parent
            && let Some(card) = self.cards.get_mut(&parent)
        {
            card.last_activity_at = Some(at.to_owned());
        }
        self.touch_group(&group, at, Some(&heading));
    }

    /// The newest run of `thread` is now in `state`.
    pub fn note_run_state(&mut self, thread: &str, state: RunStatus) {
        if let Some(card) = self.cards.get_mut(thread) {
            card.last_run_state = Some(state);
        }
    }

    pub fn now(&self) -> jiff::Timestamp {
        (self.now)()
    }

    // ── keyboard on the feed ────────────────────────────────────────────────────────────────

    /// Moves the keyboard's card. Returns the card it is on now.
    pub fn step_cursor(&mut self, group: &str, step: Step) -> Option<String> {
        let feed = self.feeds.get_mut(group)?;
        if feed.cards.is_empty() {
            return None;
        }
        let at = feed
            .cursor
            .as_ref()
            .and_then(|id| feed.cards.iter().position(|card| card == id));
        let last = feed.cards.len() - 1;
        let to = match (step, at) {
            (Step::First, _) => 0,
            (Step::Last, _) => last,
            (Step::Up, Some(i)) => i.saturating_sub(1),
            (Step::Down, Some(i)) => (i + 1).min(last),
            (Step::PageUp, Some(i)) => i.saturating_sub(PAGE),
            (Step::PageDown, Some(i)) => (i + PAGE).min(last),
            (Step::Up | Step::PageUp, None) | (Step::Down | Step::PageDown, None) => last,
        };
        feed.cursor = Some(feed.cards[to].clone());
        feed.cursor.clone()
    }

    // ── dialogs and what they ask for ───────────────────────────────────────────────────────

    /// "New group": today's date, selected so typing replaces it (a group per day stands in for a
    /// thread per day, ADR-0027). Opens nothing while a request of a dialog is still with the daemon
    /// (a second one would race it).
    pub fn begin_group(&mut self) -> bool {
        let date = (self.today)();
        self.begin(Dialog::NewGroup, date)
    }

    /// "New thread" in `group`: an empty title, to be typed.
    pub fn begin_thread(&mut self, group: &str) -> bool {
        self.begin(
            Dialog::NewThread {
                group: group.to_owned(),
            },
            String::new(),
        )
    }

    fn begin(&mut self, dialog: Dialog, prefill: String) -> bool {
        if self.creating {
            return false;
        }
        self.title_edit = TextEdit::new(prefill);
        let end = self.title_edit.text.len();
        self.title_edit.set_selection(0, end);
        self.title_error = false;
        self.create_error = None;
        self.request = None;
        // A new dialog belongs to no request: an answer from an earlier one must not close it.
        self.waiting = None;
        self.dialog_ticket = None;
        self.dialog = Some(dialog);
        true
    }

    fn next_ticket(&mut self) -> u64 {
        self.ticket_seq += 1;
        self.ticket_seq
    }

    /// The dialog closed without making anything. A request already with the daemon still
    /// completes: what it makes is real, and shows.
    pub fn cancel_dialog(&mut self) {
        self.dialog = None;
        self.dialog_ticket = None;
        self.title_error = false;
        self.create_error = None;
    }

    pub fn creating(&self) -> bool {
        self.creating
    }

    pub fn has_title(&self) -> bool {
        !self.title_edit.text.trim().is_empty()
    }

    /// Keeps the title field within the limits as it is typed or pasted.
    pub fn clamp_title(&mut self) -> bool {
        title::clamp(&mut self.title_edit)
    }

    /// Enter in a dialog. A bad title only flags the field; a good one queues one request (a
    /// second Enter while it waits queues nothing). Returns whether a request was queued.
    pub fn submit_dialog(&mut self) -> bool {
        let Some(dialog) = self.dialog.clone() else {
            return false;
        };
        if self.creating {
            return false;
        }
        let name = title::clean(&self.title_edit.text);
        if !title::valid(&name) {
            self.title_error = true;
            return false;
        }
        self.title_error = false;
        self.create_error = None;
        let ticket = self.next_ticket();
        let request = match dialog {
            Dialog::NewProject => Request::Project {
                title: name,
                ticket,
            },
            Dialog::RenameProject { project } => {
                // The same name asks for nothing: the dialog closes.
                if self
                    .projects
                    .iter()
                    .any(|row| row.id == project && row.title == name)
                {
                    self.cancel_dialog();
                    return false;
                }
                Request::RenameProject {
                    project,
                    title: name,
                    ticket,
                }
            }
            Dialog::NewGroup => Request::Group {
                title: name,
                ticket,
            },
            Dialog::NewThread { group } => Request::Thread {
                group,
                title: name,
                ticket,
            },
        };
        self.request = Some(request);
        self.waiting = Some(ticket);
        self.dialog_ticket = Some(ticket);
        self.creating = true;
        true
    }

    /// The composer of the feed of `group`: queues the message to start a thread with. Returns
    /// whether it did (nothing to send, or one already on its way, queues nothing).
    pub fn submit_composer(&mut self, group: &str) -> bool {
        let Some(feed) = self.feeds.get(group) else {
            return false;
        };
        let text = feed.draft.text.trim().to_owned();
        if feed.composing
            || feed.draft.is_composing()
            || !feed.attach.send_ready()
            || title::from_message(&text).is_none()
        {
            return false;
        }
        let ticket = self.next_ticket();
        let feed = self.feed_mut(group);
        feed.composing = true;
        feed.compose_ticket = Some(ticket);
        feed.composer_error = None;
        self.compose_request = Some(Request::Compose {
            group: group.to_owned(),
            text,
            ticket,
        });
        true
    }

    /// Calls `f` with the attachment list of every feed composer (`chat::live` drives their uploads).
    pub fn each_attach(&mut self, mut f: impl FnMut(&mut crate::attach::Attach)) {
        for feed in self.feeds.values_mut() {
            f(&mut feed.attach);
        }
    }

    /// A feed composer has a file being read or going up right now (see `Attach::flowing`).
    pub fn attach_flowing(&self) -> bool {
        self.feeds.values().any(|feed| feed.attach.flowing())
    }

    /// A feed composer has a file being read or an upload going up.
    pub fn attach_busy(&self) -> bool {
        self.feeds.values().any(|feed| feed.attach.busy())
    }

    /// The files of the message the composer of `group` has sent go with that message: they leave
    /// the composer, for the first run of the thread it made.
    pub fn take_composer_files(&mut self, group: &str) -> Vec<crate::attach::SentFile> {
        self.feeds
            .get_mut(group)
            .map(|feed| feed.attach.take_for_send())
            .unwrap_or_default()
    }

    /// What was asked for, for `chat::live` to send (once).
    pub fn take_request(&mut self) -> Option<Request> {
        self.request.take().or_else(|| self.compose_request.take())
    }

    /// The daemon refused what a dialog asked for, or could not be asked, or did not answer in
    /// time: the dialog says why and keeps what was typed. An answer to a submit the dialog no
    /// longer belongs to (it was closed and another opened) is not for it.
    pub fn dialog_failed(&mut self, ticket: u64, why: &'static str) {
        if self.waiting == Some(ticket) {
            self.creating = false;
        }
        if self.dialog_ticket == Some(ticket) {
            self.create_error = Some(why);
        }
    }

    /// The same for the composer of the feed of `group`: the message stays in its draft.
    pub fn composer_failed(&mut self, group: &str, ticket: u64, why: &'static str) {
        if let Some(feed) = self.feeds.get_mut(group)
            && feed.compose_ticket == Some(ticket)
        {
            feed.composing = false;
            feed.composer_error = Some(why);
        }
    }

    /// The thread or group the dialog asked for exists. Returns whether the dialog that asked is
    /// still open: then the wait is over and it closes. A late answer (the dialog was closed, or
    /// another opened, or a newer submit waits) leaves the screen alone; the caller adds what was
    /// made either way.
    pub fn dialog_answered(&mut self, ticket: u64) -> bool {
        if self.waiting == Some(ticket) {
            self.waiting = None;
            self.creating = false;
        }
        if self.dialog.is_none() || self.dialog_ticket != Some(ticket) {
            return false;
        }
        self.dialog_ticket = None;
        self.create_error = None;
        self.dialog = None;
        true
    }

    /// A composed message is on its way as a run: the draft is spent, unless it was changed since
    /// (a late answer must not wipe what the user is writing now).
    pub fn composer_done(&mut self, group: &str, ticket: u64, text: &str) {
        let Some(feed) = self.feeds.get_mut(group) else {
            return;
        };
        if feed.draft.text.trim() == text {
            feed.draft = TextEdit::new("");
            feed.composer_error = None;
        }
        if feed.compose_ticket == Some(ticket) {
            feed.composing = false;
            feed.compose_ticket = None;
        }
    }

    // ── what fixture mode makes by itself ───────────────────────────────────────────────────

    /// A local id for something fixture mode makes (nothing there goes to a daemon).
    pub fn local_id(&mut self, kind: &str) -> String {
        self.local += 1;
        format!("{kind}-local-{}", self.local)
    }

    /// Fixture mode: carries out what a dialog asked for, here (nothing goes to a daemon).
    pub fn make_locally(&mut self, request: &Request) {
        let now = self.now().to_string();
        match request {
            Request::RenameProject { project, title, .. } => {
                if let Some(row) = self.projects.iter_mut().find(|row| row.id == *project) {
                    row.title = title.clone();
                }
            }
            Request::Project { title, .. } => {
                let id = self.local_id("project");
                self.add_project(&ProjectSummary {
                    project_id: id.clone(),
                    title: title.clone(),
                    created_at: now.clone(),
                    last_activity_at: now,
                    group_count: 0,
                });
                self.select_project(&id);
                // Nothing is listed from a daemon here: the new project is empty, and says so.
                self.groups_load = Load::Loaded;
            }
            Request::Group { title, .. } => {
                let id = self.local_id("group");
                self.add_group(&GroupSummary {
                    group_id: id.clone(),
                    title: title.clone(),
                    created_at: now.clone(),
                    last_activity_at: now,
                    ..GroupSummary::default()
                });
                self.open_group(&id);
            }
            Request::Thread { group, title, .. } => {
                let id = self.local_id("thread");
                self.add_created(&ThreadSummary {
                    thread_id: id,
                    group_id: group.clone(),
                    title: title.clone(),
                    parent_id: None,
                    created_at: Some(now.clone()),
                    last_activity_at: Some(now),
                    run_count: Some(0),
                    child_count: Some(0),
                    last_run_state: None,
                });
            }
            Request::Compose { .. } => {}
        }
    }

    /// Fixture mode: the composer of the feed of `group` makes a thread titled by the message,
    /// with one reply. Returns whether it did.
    pub fn submit_composer_local(&mut self, group: &str) -> bool {
        let Some(feed) = self.feeds.get(group) else {
            return false;
        };
        let text = feed.draft.text.trim().to_owned();
        let Some(name) = title::from_message(&text) else {
            return false;
        };
        let now = self.now().to_string();
        let id = self.local_id("thread");
        self.add_created(&ThreadSummary {
            thread_id: id,
            group_id: group.to_owned(),
            title: name,
            parent_id: None,
            created_at: Some(now.clone()),
            last_activity_at: Some(now),
            run_count: Some(1),
            child_count: Some(0),
            last_run_state: Some(RunStatus::Completed),
        });
        // Nothing is waited on here: the draft is spent.
        if let Some(feed) = self.feeds.get_mut(group) {
            feed.draft = TextEdit::new("");
            feed.composer_error = None;
        }
        true
    }
}

/// Which page of a list arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// The newest threads: the first page, or a refresh.
    Newest,
    /// An older page, for a scroll to the top.
    Older,
}
