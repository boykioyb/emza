//! View state of the S1 shell. Persisted layout (`Prefs`), view state and runtime state are
//! kept apart (`ui-conventions.md`). Commands the shell cannot execute itself go to `outbox`
//! for the owning slice (T12 sidebar, T16 wiring) to drain.

use std::collections::BTreeMap;
use std::path::PathBuf;

use emza_protocol::{AccountModel, AccountSummary, LeaderSummary, PackageSummary};
use rune::TextEdit;

/// Moved to `prefs` in T22 so the theme is saved with the other appearance choices.
pub use super::prefs::Appearance;
use super::prefs::Prefs;
use emza_design_system::kit::shell::PaneState;

use super::layout::{
    INSPECTOR_DEFAULT, INSPECTOR_MAX, INSPECTOR_MIN, SIDEBAR_DEFAULT, SIDEBAR_MAX, SIDEBAR_MIN,
};

/// What the shell shows (S1 "Status").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Startup: shell frame + skeleton, "Connecting to runtime…".
    Loading,
    /// 0 projects.
    #[cfg_attr(
        all(not(debug_assertions), not(test)),
        expect(
            dead_code,
            reason = "TODO(M3): projects; the M2 live slice bootstraps one daemon thread"
        )
    )]
    Empty,
    /// Daemon not running (S6 `runtime-down`).
    RuntimeDown,
    Ready,
}

/// Connection badge. `None` in state means unknown, shown as "Unknown", never as connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    Connected,
    Reconnecting,
    Disconnected,
}

/// Typed commands the shell dispatches (`ui-conventions.md`: actions are typed commands).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    CreateProject,
    RestartRuntime,
    RetryConnection,
}

/// View state of the Accounts section in Settings (M3-T23). Data comes from the daemon over the
/// live connection; labels are display data only and are never logged.
#[derive(Debug)]
pub struct Accounts {
    pub load: crate::workspace::state::Load,
    pub items: Vec<AccountSummary>,
    /// Provider packages discovered from the daemon. `Unknown`/empty stays explicit; no provider is invented.
    pub packages_load: crate::workspace::state::Load,
    pub packages: Vec<PackageSummary>,
    /// Provider name and label of the account being created. Provider rows fill this from daemon package
    /// metadata; the daemon remains the validator.
    pub provider: TextEdit,
    pub label: TextEdit,
    /// A create/check/remove request is in flight.
    pub busy: bool,
    /// Discovered model snapshots by account id; missing means unknown/not loaded.
    pub models: BTreeMap<String, Vec<AccountModel>>,
    /// Account whose model refresh is in flight.
    pub models_busy: Option<String>,
    /// Account whose remove button was pressed once; the second press confirms.
    pub confirm_remove: Option<String>,
    /// Catalog key of a safe typed error.
    pub error: Option<&'static str>,
}

impl Default for Accounts {
    fn default() -> Self {
        Self {
            load: Default::default(),
            items: Vec::new(),
            packages_load: Default::default(),
            packages: Vec::new(),
            provider: TextEdit::new(""),
            label: TextEdit::new(""),
            busy: false,
            models: BTreeMap::new(),
            models_busy: None,
            confirm_remove: None,
            error: None,
        }
    }
}

/// First-run onboarding (M3-T24): account sign-in, model choice and the solo Leader before the
/// first project/thread exist. The daemon remains authoritative; the form never fabricates a
/// provider, account status, model, or login command.
#[derive(Debug, Default)]
pub struct Onboarding {
    /// Provider name selected from the daemon's package metadata.
    pub provider: TextEdit,
    /// User-entered account label.
    pub account_label: TextEdit,
    /// Account created for this onboarding, exactly as the daemon echoed it.
    pub account: Option<AccountSummary>,
    /// Model snapshot reported for that account; empty means the provider reported none.
    pub models: Vec<AccountModel>,
    /// A model refresh completed for `account` (even when the answer was empty).
    pub models_loaded: bool,
    /// Chosen or user-entered default model.
    pub model: TextEdit,
    /// User-entered solo Leader name.
    pub leader_name: TextEdit,
    /// A create/check/model/project/Leader/group/thread request is in flight.
    pub busy: bool,
    /// Catalog key of a safe typed error.
    pub error: Option<&'static str>,
    /// Titles captured when the final button was pressed.
    pub project_title: String,
    pub group_title: String,
    pub thread_title: String,
}

/// Editable solo-bot configuration of the project on screen. The daemon is authoritative; empty form fields
/// are shown only after it explicitly says there is no configured bot, never as a fabricated one.
#[derive(Debug)]
pub struct LeaderConfig {
    pub known: bool,
    pub current: Option<LeaderSummary>,
    pub name: TextEdit,
    pub provider: TextEdit,
    pub model: TextEdit,
    pub account: Option<String>,
    pub busy: bool,
    pub error: Option<&'static str>,
}

impl Default for LeaderConfig {
    fn default() -> Self {
        Self {
            known: false,
            current: None,
            name: TextEdit::new(""),
            provider: TextEdit::new(""),
            model: TextEdit::new(""),
            account: None,
            busy: false,
            error: None,
        }
    }
}

impl LeaderConfig {
    pub fn fill(&mut self, current: Option<LeaderSummary>) {
        self.known = true;
        if let Some(leader) = &current {
            self.name.replace_text(leader.bot.name.clone());
            self.provider.replace_text(leader.bot.provider.clone());
            self.model
                .replace_text(leader.bot.default_model.clone().unwrap_or_default());
            self.account = leader.account_id.clone();
        } else {
            self.name.clear();
            self.provider.clear();
            self.model.clear();
            self.account = None;
        }
        self.current = current;
    }
}

#[derive(Debug)]
pub struct State {
    pub phase: Phase,
    pub connection: Option<Connection>,
    /// What the daemon said about attachments on this connection (Lô 18): `chat::live` asks
    /// `attachment.limits` once the link is up and again after every reconnect; nothing is offered
    /// and no id is sent until it answered.
    pub attach: crate::attach::Support,
    pub project: Option<String>,
    /// Name of the current project's solo Leader as last answered by the daemon; `None` means
    /// unknown or absent, never a fabricated fallback.
    pub leader_name: Option<String>,
    pub prefs: Prefs,
    /// The kit's pane states (T25): width, open/closed and the grip drag of the sidebar and the
    /// inspector. They are the truth for those four prefs while the app runs; [`State::sync_prefs`]
    /// copies them into `prefs` (and saves) once a drag is over.
    pub sidebar_pane: PaneState,
    pub inspector_pane: PaneState,
    pub prefs_path: Option<PathBuf>,
    pub drawer_open: bool,
    /// The project switcher's menu is open (Lô 14.2).
    pub project_menu_open: bool,
    pub palette_open: bool,
    /// The ⌘K palette's filter and highlighted row (T28); reset each time it opens.
    pub palette: super::palette::Palette,
    /// The toast on screen (T30), if any.
    pub toast: Option<super::toast::Shown>,
    /// The wall-clock minute the times on screen ("3 hours ago") were last read at.
    pub times_minute: i64,
    /// Accounts shown on the Settings screen (M3-T23).
    pub accounts: Accounts,
    /// First-run setup shown when the daemon has projects but no project exists yet (M3-T24).
    pub onboarding: Onboarding,
    /// Solo bot configuration of the project on screen (M3-T25).
    pub leader_config: LeaderConfig,
    /// T22: the Settings screen is the current route of the content panel (instead of the
    /// thread). The thread selection, the chat and its composer draft stay as they were, so
    /// leaving Settings returns to them unchanged.
    pub settings_open: bool,
    /// T22: key of what had focus when Settings opened, focused again when it closes.
    pub settings_return: Option<String>,
    pub outbox: Vec<Command>,
    /// Groups, their feeds, the threads and where the user is (Lô 12).
    pub ws: crate::workspace::state::Workspace,
    /// A list to put back where it was left, once its screen is up (`workspace::nav::restore`).
    pub restore_scroll: Option<(&'static str, crate::workspace::state::Scroll)>,
    pub inspector: crate::inspector::state::Inspector,
    pub notice: crate::banner::Notice,
    #[cfg(debug_assertions)]
    pub playback: Option<crate::dev_source::Playback>,
    pub chat: Option<crate::chat::Chat>,
    /// Daemon link (M2-T16c). `None` in fixture/dev mode.
    pub live: Option<crate::chat::live::Live>,
}

impl State {
    pub fn new(phase: Phase, prefs: Prefs, prefs_path: Option<PathBuf>) -> Self {
        Self {
            phase,
            connection: None,
            attach: crate::attach::Support::default(),
            project: None,
            leader_name: None,
            sidebar_pane: sidebar_pane(&prefs),
            inspector_pane: inspector_pane(&prefs),
            prefs,
            prefs_path,
            drawer_open: false,
            project_menu_open: false,
            palette_open: false,
            palette: Default::default(),
            toast: None,
            times_minute: 0,
            accounts: Accounts::default(),
            onboarding: Onboarding::default(),
            leader_config: LeaderConfig::default(),
            settings_open: false,
            settings_return: None,
            outbox: Vec::new(),
            ws: Default::default(),
            restore_scroll: None,
            inspector: Default::default(),
            notice: Default::default(),
            #[cfg(debug_assertions)]
            playback: None,
            chat: None,
            live: None,
        }
    }

    pub fn dark(&self, system_dark: bool) -> bool {
        match self.prefs.appearance {
            Appearance::System => system_dark,
            Appearance::Dark => true,
            Appearance::Light => false,
        }
    }

    /// The design-system theme for this frame: scheme from `appearance` (or the system), contrast
    /// and density from Settings, reduced motion from the host (`Cx::is_reduced_motion`).
    pub fn theme(&self, system_dark: bool, reduce_motion: bool) -> emza_design_system::Theme {
        use emza_design_system::{Appearance as Look, Contrast, Density, Theme};
        Theme::from_appearance(
            Look::new(self.dark(system_dark))
                .contrast(if self.prefs.high_contrast {
                    Contrast::High
                } else {
                    Contrast::Standard
                })
                .density(if self.prefs.compact {
                    Density::Compact
                } else {
                    Density::Comfortable
                })
                .reduce_motion(reduce_motion),
        )
    }

    /// Prefs as they stand now: the saved ones with the panes' current widths and open states.
    pub fn current_prefs(&self) -> Prefs {
        Prefs {
            sidebar_w: self.sidebar_pane.width(),
            sidebar_collapsed: !self.sidebar_pane.is_open(),
            inspector_w: self.inspector_pane.width(),
            inspector_open: self.inspector_pane.is_open(),
            // The project on screen is the one to come back to; before the daemon says which, the
            // one saved last time stays.
            // (Not in fixture mode, whose projects are made up: a debug run must not overwrite the
            // project the user really had.)
            last_project: self
                .live
                .as_ref()
                .and_then(|_| self.ws.project.clone())
                .or_else(|| self.prefs.last_project.clone()),
            ..self.prefs.clone()
        }
    }

    /// Bot display name for this frame. Fixture mode keeps its labelled fixture bot; live mode shows
    /// the daemon-provided Leader name or "Unknown", never a fabricated fallback.
    pub fn bot_name(&self) -> &str {
        if self.live.is_some() {
            self.leader_name.as_deref().unwrap_or("Unknown")
        } else {
            crate::chat::bot::NAME
        }
    }

    /// The name of the project on screen: the daemon's title for it, else the name the app was given
    /// (fixture mode), else the default one's.
    pub fn project_name(&self) -> &str {
        self.ws
            .project_title()
            .or(self.project.as_deref())
            .unwrap_or(crate::chat::live::PROJECT)
    }

    pub fn save_prefs(&self) {
        if let Some(p) = &self.prefs_path {
            self.current_prefs().save_async(p.clone());
        }
    }

    /// The kit has no "drag ended" callback, so the app looks: once no grip is held, a pane that
    /// moved or opened or closed (grip, the sidebar's toggle, a drag below half the minimum) is
    /// copied into `prefs` and saved. Returns true when it saved.
    pub fn sync_prefs(&mut self) -> bool {
        if self.sidebar_pane.is_resizing() || self.inspector_pane.is_resizing() {
            return false;
        }
        let now = self.current_prefs();
        if now == self.prefs {
            return false;
        }
        self.prefs = now;
        self.save_prefs();
        true
    }

    /// The inspector is open (⌘⇧I, its header button, the dev hooks).
    pub fn inspector_open(&self) -> bool {
        self.inspector_pane.is_open()
    }

    pub fn set_inspector_open(&mut self, open: bool) {
        self.inspector_pane.set_open(open);
    }

    /// The sidebar is folded to the rail by its toggle, or by dragging it shut.
    pub fn sidebar_collapsed(&self) -> bool {
        !self.sidebar_pane.is_open()
    }

    pub fn set_sidebar_collapsed(&mut self, collapsed: bool) {
        self.sidebar_pane.set_open(!collapsed);
    }
}

/// The sidebar's pane: 200 to 360 pt, 260 by default, the saved width and open state.
fn sidebar_pane(prefs: &Prefs) -> PaneState {
    let pane = PaneState::new(SIDEBAR_DEFAULT)
        .range(SIDEBAR_MIN, SIDEBAR_MAX)
        .with_width(prefs.sidebar_w);
    if prefs.sidebar_collapsed {
        pane.collapsed()
    } else {
        pane
    }
}

/// The inspector's pane: 320 to 480 pt, 360 by default, the saved width and open state.
fn inspector_pane(prefs: &Prefs) -> PaneState {
    let pane = PaneState::new(INSPECTOR_DEFAULT)
        .range(INSPECTOR_MIN, INSPECTOR_MAX)
        .with_width(prefs.inspector_w);
    if prefs.inspector_open {
        pane
    } else {
        pane.collapsed()
    }
}
