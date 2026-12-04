//! Provider session boundary shared by the runtime and the stdio adapter.

use crate::attachments::{AttachmentRef, AttachmentSource};
use crate::ports::{PortError, SessionCapabilities, Support};
use std::sync::Arc;
use std::time::Duration;

/// Provenance of a provider's usage report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageSource {
    Provider,
    Estimate,
    Unknown,
}

/// Update for the session's single active run. The runtime owns the run/thread context,
/// wire metadata and tool-call correlation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionEvent {
    Started,
    Delta(String),
    ToolStarted {
        name: String,
    },
    ToolFinished {
        name: String,
        duration_ms: Option<u64>,
        ok: bool,
    },
    Usage {
        input: Option<u64>,
        output: Option<u64>,
        source: UsageSource,
    },
    Completed,
    Failed(PortError),
    Interrupted,
    InterruptUnsupported,
    /// The provider's own id for the session of this run (ADR-0030). Opaque: the runtime keeps it
    /// and gives it back in [`StartOptions::resume`], it never reads it.
    SessionBound {
        native_session: String,
    },
}

/// What a start may ask beyond the text (ADR-0030). Both are opaque strings the host does not
/// interpret. The default asks for nothing, which is the start every provider already takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartOptions {
    /// A model id the provider reported in a model list; `None` is its own default.
    pub model: Option<String>,
    /// A handle from an earlier [`SessionEvent::SessionBound`]; `None` starts a new session.
    pub resume: Option<String>,
}

impl StartOptions {
    /// `true` when nothing is asked for.
    pub fn is_empty(&self) -> bool {
        self.model.is_none() && self.resume.is_none()
    }
}

/// Whether an account is signed in. `Unknown` is shown as unknown, never as signed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Login {
    LoggedIn,
    LoggedOut,
    #[default]
    Unknown,
}

/// A provider's answer about its account. `error` is a fixed code of a typed failure (for
/// example `auth_required`), never provider text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountReport {
    pub support: Support,
    pub login: Login,
    pub error: Option<&'static str>,
}

impl AccountReport {
    /// What a provider that cannot say answers: nothing is known and nothing is invented.
    pub fn unsupported() -> Self {
        Self {
            support: Support::Unsupported,
            login: Login::Unknown,
            error: None,
        }
    }
}

/// One model a provider says it offers; nothing in Emza lists models itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelEntry {
    pub id: String,
    pub label: Option<String>,
    /// What the provider says about entitlement; `None` is "does not say".
    pub entitlement: Option<String>,
    pub cost_note: Option<String>,
}

/// A provider's answer to "which models": where the list came from and when, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelReport {
    pub support: Support,
    pub source: Option<String>,
    pub fetched_at_ms: Option<u64>,
    pub models: Vec<ModelEntry>,
    pub error: Option<&'static str>,
}

impl ModelReport {
    pub fn unsupported() -> Self {
        Self {
            support: Support::Unsupported,
            source: None,
            fetched_at_ms: None,
            models: Vec::new(),
            error: None,
        }
    }
}

/// A single provider process with at most one active run.
pub trait ProviderSession {
    fn capabilities(&self) -> SessionCapabilities;

    /// Start a run. An error means the caller should handle start failure immediately.
    fn start(&mut self, run_id: &str, text: &str) -> Result<(), PortError>;

    /// [`ProviderSession::start`] for a message with attachments (contract 12): the provider is
    /// told about `attachments` and reads their bytes from `source` while the run is active. The
    /// default is a session that knows nothing of attachments: without any it is `start`, with
    /// some it refuses (`attachments_unsupported`) instead of dropping them silently.
    fn start_with_attachments(
        &mut self,
        run_id: &str,
        text: &str,
        attachments: &[AttachmentRef],
        _source: Arc<dyn AttachmentSource>,
    ) -> Result<(), PortError> {
        if attachments.is_empty() {
            return self.start(run_id, text);
        }
        Err(PortError {
            code: "attachments_unsupported",
            message: "the provider cannot take attachments".to_owned(),
            retryable: false,
        })
    }

    /// [`ProviderSession::start_with_attachments`] that also carries a model and a resume handle
    /// (ADR-0030). Without any option it is that method; with one, a session that does not know
    /// them refuses (`options_unsupported`) instead of starting a run that ignores what was asked.
    fn start_with_options(
        &mut self,
        run_id: &str,
        text: &str,
        options: &StartOptions,
        attachments: &[AttachmentRef],
        source: Arc<dyn AttachmentSource>,
    ) -> Result<(), PortError> {
        if options.is_empty() {
            return self.start_with_attachments(run_id, text, attachments, source);
        }
        Err(PortError {
            code: "options_unsupported",
            message: "the provider cannot take a model or a resume handle".to_owned(),
            retryable: false,
        })
    }

    /// Ask the provider for the state of its account, waiting at most `wait` for the answer. Only
    /// between runs. The default is a session that cannot say.
    fn read_account(&mut self, _wait: Duration) -> Result<AccountReport, PortError> {
        Ok(AccountReport::unsupported())
    }

    /// Ask the provider for its models, waiting at most `wait`. Only between runs.
    fn list_models(&mut self, _wait: Duration) -> Result<ModelReport, PortError> {
        Ok(ModelReport::unsupported())
    }

    /// Request interruption. Check subsequent updates for the provider's acknowledgment.
    /// A write failure is returned immediately and the active run will also receive a terminal
    /// update on the next read.
    fn interrupt(&mut self) -> Result<(), PortError>;

    /// Whether the provider process can still take a run, for the daemon's health report. `None`
    /// is "cannot tell" and is the default: a session that does not know says so instead of
    /// claiming `true`. `Some(false)` is permanent for this session: the process is gone and a run
    /// can only fail until the daemon restarts (the runtime does not respawn a provider yet).
    fn is_alive(&self) -> Option<bool> {
        None
    }

    /// Receive an update or return `None` if no update is ready within the wait.
    /// An active run ends at `Completed`, `Failed` or `Interrupted`.
    fn next(&mut self, wait: Duration) -> Option<SessionEvent>;
}
