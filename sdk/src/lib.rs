//! Emza provider/plugin SDK contract. Packages depend on this crate (and `emza-protocol`) only.
//! No Tokio, no anyhow (`dependency-graph.md` external rules).

use serde::{Deserialize, Serialize};

/// Version of the stdio JSON-lines protocol between plugin-host and a provider package.
pub const SDK_PROTOCOL_VERSION: u32 = 1;

/// Tri-state support flag. `Unknown` is shown as unknown, never treated as supported.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    Supported,
    Unsupported,
    #[default]
    Unknown,
}

/// Capabilities a provider package declares in its `hello` line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub interrupt: Support,
    pub steer: Support,
    pub queue: Support,
    pub resume: Support,
    pub usage: Support,
    /// Whether the provider reads the files attached to a message (contract 12). A provider that
    /// never says (every one written before attachments) is `Unknown`, which is not "no".
    #[serde(default)]
    pub attachments: Support,
}

/// First line a provider package writes on stdout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub sdk: u32,
    pub provider: String,
    pub capabilities: Capabilities,
}

/// Where a usage number came from (provider-level; the host maps it to the wire type).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageSource {
    Provider,
    Estimate,
    Unknown,
}

/// Kind of a typed provider failure (ADR-0030, section 2). A kind carries a fixed code and a fixed
/// sentence and nothing the provider said (no stderr, path or environment), so it can reach a
/// client and a log as it is. Provider text never decides anything but the kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderErrorKind {
    AuthRequired,
    SessionNotFound,
    RateLimited,
    Billing,
    Network,
    CliUnsupportedVersion,
    CliExited,
    Unknown,
}

/// Whether a failure kind has been seen from a real CLI or is only what its documentation says.
/// A `DocsOnly` kind has tests on hand-written fixtures and is never shown as seen (G3-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorEvidence {
    Observed,
    DocsOnly,
}

impl ProviderErrorKind {
    /// Every kind, in the order of ADR-0030.
    pub const ALL: [Self; 8] = [
        Self::AuthRequired,
        Self::SessionNotFound,
        Self::RateLimited,
        Self::Billing,
        Self::Network,
        Self::CliUnsupportedVersion,
        Self::CliExited,
        Self::Unknown,
    ];

    /// The fixed code (the serde name).
    pub const fn code(self) -> &'static str {
        match self {
            Self::AuthRequired => "auth_required",
            Self::SessionNotFound => "session_not_found",
            Self::RateLimited => "rate_limited",
            Self::Billing => "billing",
            Self::Network => "network",
            Self::CliUnsupportedVersion => "cli_unsupported_version",
            Self::CliExited => "cli_exited",
            Self::Unknown => "unknown",
        }
    }

    /// The fixed sentence. Nothing a provider wrote is in it.
    pub const fn message(self) -> &'static str {
        match self {
            Self::AuthRequired => "the provider account needs to sign in",
            Self::SessionNotFound => "the provider has no session to resume",
            Self::RateLimited => "the provider is rate limited",
            Self::Billing => "the provider reported a billing problem",
            Self::Network => "the provider could not reach its service",
            Self::CliUnsupportedVersion => "the provider CLI version is not supported",
            Self::CliExited => "the provider CLI exited",
            Self::Unknown => "the provider reported a failure",
        }
    }

    /// Strongest evidence for the kind from any CLI so far (ADR-0030 table). `CliUnsupportedVersion`
    /// is computed by Emza from a version compare, not seen from a CLI, so it is `DocsOnly` here;
    /// `Unknown` is the safe default and has nothing to observe.
    pub const fn evidence(self) -> ErrorEvidence {
        match self {
            Self::AuthRequired | Self::SessionNotFound | Self::CliExited => ErrorEvidence::Observed,
            Self::RateLimited
            | Self::Billing
            | Self::Network
            | Self::CliUnsupportedVersion
            | Self::Unknown => ErrorEvidence::DocsOnly,
        }
    }

    /// Kind for a code in the wire spelling; anything else is `None` (not guessed).
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code() == code)
    }
}

/// Whether the account a provider runs under is signed in. `Unknown` is shown as unknown and is
/// never treated as signed in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginState {
    LoggedIn,
    LoggedOut,
    #[default]
    Unknown,
}

/// One model a provider says it offers. Nothing here is a built-in list: the provider reports it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelInfo {
    /// Opaque id the provider takes back in [`HostCommand::Start::model`].
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// What the provider says about entitlement; `None` is "does not say", not "entitled".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entitlement: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_note: Option<String>,
}

/// A file attached to the message that starts a run, as the provider is told about it (contract
/// 12). The bytes are not here: the provider asks for them with [`ProviderEvent::ReadAttachment`]
/// and the host answers with [`HostCommand::AttachmentData`]; there is no path to open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentInfo {
    pub attachment_id: String,
    /// Only a name; the host already cleaned it.
    pub name: String,
    /// Bytes in the file.
    pub size: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// SHA-256 of the bytes, lowercase hex: what the provider can check what it read against.
    pub sha256: String,
}

/// Largest number of raw bytes the host returns for one [`ProviderEvent::ReadAttachment`]; a
/// provider that asks for more gets this many. 32 KiB is 43 692 base64 characters, which keeps
/// the whole stdio line far under the 64 KiB line limit.
pub const ATTACHMENT_READ_MAX_BYTES: usize = 32 * 1024;

/// Base64 (standard, padded) of `bytes`, the form file bytes take on the stdio lines.
pub fn encode_bytes(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The bytes of [`encode_bytes`]; `None` for anything that is not canonical base64.
pub fn decode_bytes(text: &str) -> Option<Vec<u8>> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.decode(text).ok()
}

/// Lines the host writes to a provider's stdin (JSON lines, one object per line).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostCommand {
    /// Start one run. The provider answers with `ProviderEvent` lines. `attachments` (contract 12)
    /// are the files of the user's message, in order; empty for a message without any, and then
    /// the line is the one a provider written before attachments reads.
    Start {
        run_id: String,
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachments: Vec<AttachmentInfo>,
        /// Opaque model id (ADR-0030); absent is the provider's own default.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
        /// Opaque handle from an earlier [`ProviderEvent::SessionBound`]; the host never reads it.
        /// Absent starts a new session.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        resume: Option<String>,
    },
    /// Ask for the sign-in state of the account the provider runs under. Answered by
    /// [`ProviderEvent::AccountStatus`] (`support: unsupported` from a provider that cannot say).
    ReadAccount { request_id: String },
    /// Ask for the models the provider offers. Answered by [`ProviderEvent::ModelList`].
    ListModels { request_id: String },
    /// Answers [`ProviderEvent::ReadAttachment`]: `data` is base64 of the bytes from `offset`, at
    /// most [`ATTACHMENT_READ_MAX_BYTES`]; empty when `offset` is at or past the end of the file.
    AttachmentData {
        run_id: String,
        attachment_id: String,
        offset: u64,
        data: String,
    },
    /// Answers [`ProviderEvent::ReadAttachment`] when the file cannot be read (it is not one of
    /// this run's, or it is gone). The host says no more than that.
    AttachmentUnavailable {
        run_id: String,
        attachment_id: String,
    },
    /// Ask the run to stop. Answered by `Interrupted` or `InterruptUnsupported`.
    Interrupt { run_id: String },
    /// Advance a provider's fake clock (only honoured when started with `--clock fake`).
    Tick { ms: u64 },
    /// Finish cleanly.
    Shutdown,
}

/// Lines a provider writes to stdout after `Hello`. `at_ms` is the provider clock (real or fake);
/// the host assigns `seq` and wall-clock `occurred_at`. Unknown types decode to `Unknown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProviderEvent {
    Started {
        run_id: String,
        at_ms: u64,
    },
    Delta {
        run_id: String,
        at_ms: u64,
        text: String,
    },
    ToolStarted {
        run_id: String,
        at_ms: u64,
        tool: String,
    },
    ToolFinished {
        run_id: String,
        at_ms: u64,
        tool: String,
        duration_ms: Option<u64>,
        ok: bool,
    },
    /// Absent numbers stay `None`; they are never zero.
    Usage {
        run_id: String,
        at_ms: u64,
        input: Option<u64>,
        output: Option<u64>,
        source: UsageSource,
    },
    Completed {
        run_id: String,
        at_ms: u64,
    },
    Failed {
        run_id: String,
        at_ms: u64,
        code: String,
        message: String,
        retryable: bool,
        /// Typed kind (ADR-0030). Absent from a provider written before it: the host then falls
        /// back to its fixed `provider_failed`, it does not guess a kind from `code`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<ProviderErrorKind>,
    },
    /// The provider's own id for the session of the run (ADR-0030), for the host to keep and give
    /// back as [`HostCommand::Start::resume`]. Opaque to the host.
    SessionBound {
        run_id: String,
        at_ms: u64,
        native_session: String,
    },
    /// Answers [`HostCommand::ReadAccount`]. `support` is `unsupported` or `unknown` when the
    /// provider cannot say; `login` is then `unknown`. `error` says why a read failed.
    AccountStatus {
        request_id: String,
        at_ms: u64,
        #[serde(default)]
        support: Support,
        #[serde(default)]
        login: LoginState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<ProviderErrorKind>,
    },
    /// Answers [`HostCommand::ListModels`]. `models` is empty when `support` is not `supported`.
    /// `source` says where the list came from; `fetched_at_ms` is the provider clock reading.
    ModelList {
        request_id: String,
        at_ms: u64,
        #[serde(default)]
        support: Support,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fetched_at_ms: Option<u64>,
        #[serde(default)]
        models: Vec<ModelInfo>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<ProviderErrorKind>,
    },
    /// Run stopped because the host asked and the provider confirmed.
    Interrupted {
        run_id: String,
        at_ms: u64,
    },
    /// Provider cannot interrupt; the run keeps going.
    InterruptUnsupported {
        run_id: String,
        at_ms: u64,
    },
    /// The provider wants bytes of one of the run's attachments (contract 12): `len` bytes from
    /// `offset` (the host returns at most [`ATTACHMENT_READ_MAX_BYTES`]). Answered by
    /// [`HostCommand::AttachmentData`] or [`HostCommand::AttachmentUnavailable`].
    ReadAttachment {
        run_id: String,
        at_ms: u64,
        attachment_id: String,
        offset: u64,
        len: u32,
    },
    #[serde(other)]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_provider_event_decodes_to_unknown() {
        let e: ProviderEvent = serde_json::from_str(r#"{"type":"future","x":1}"#).expect("decode");
        assert_eq!(e, ProviderEvent::Unknown);
    }

    #[test]
    fn usage_none_round_trips_as_null_not_zero() {
        let e = ProviderEvent::Usage {
            run_id: "r".into(),
            at_ms: 1,
            input: None,
            output: None,
            source: UsageSource::Unknown,
        };
        let line = serde_json::to_string(&e).expect("encode");
        assert!(line.contains(r#""input":null"#), "{line}");
        assert_eq!(
            serde_json::from_str::<ProviderEvent>(&line).expect("decode"),
            e
        );
    }

    #[test]
    fn a_start_without_attachments_is_the_line_a_provider_before_them_reads() {
        let start = HostCommand::Start {
            run_id: "r".into(),
            text: "hi".into(),
            attachments: Vec::new(),
            model: None,
            resume: None,
        };
        assert_eq!(
            serde_json::to_string(&start).expect("encode"),
            r#"{"type":"start","run_id":"r","text":"hi"}"#
        );
        let old: HostCommand =
            serde_json::from_str(r#"{"type":"start","run_id":"r","text":"hi"}"#).expect("old line");
        assert_eq!(old, start);
    }

    #[test]
    fn a_start_with_attachments_and_the_answers_round_trip() {
        let info = AttachmentInfo {
            attachment_id: "a-1".into(),
            name: "báo cáo.pdf".into(),
            size: 5,
            media_type: None,
            sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824".into(),
        };
        for command in [
            HostCommand::Start {
                run_id: "r".into(),
                text: "xem".into(),
                attachments: vec![info],
                model: None,
                resume: None,
            },
            HostCommand::AttachmentData {
                run_id: "r".into(),
                attachment_id: "a-1".into(),
                offset: 0,
                data: encode_bytes(b"hello"),
            },
            HostCommand::AttachmentUnavailable {
                run_id: "r".into(),
                attachment_id: "a-2".into(),
            },
        ] {
            let line = serde_json::to_string(&command).expect("encode");
            assert!(!line.contains("media_type"), "{line}");
            assert_eq!(
                serde_json::from_str::<HostCommand>(&line).expect("decode"),
                command
            );
        }
    }

    #[test]
    fn a_provider_asks_for_bytes_with_one_event_and_old_hosts_ignore_it() {
        let line = r#"{"type":"read_attachment","run_id":"r","at_ms":3,"attachment_id":"a-1","offset":32768,"len":32768}"#;
        assert_eq!(
            serde_json::from_str::<ProviderEvent>(line).expect("decode"),
            ProviderEvent::ReadAttachment {
                run_id: "r".into(),
                at_ms: 3,
                attachment_id: "a-1".into(),
                offset: 32_768,
                len: 32_768,
            }
        );
    }

    #[test]
    fn a_hello_that_never_said_is_unknown_for_attachments_not_unsupported() {
        let line = r#"{"sdk":1,"provider":"old","capabilities":{"interrupt":"supported","steer":"unsupported","queue":"unsupported","resume":"unknown","usage":"supported"}}"#;
        let hello: Hello = serde_json::from_str(line).expect("old hello");
        assert_eq!(hello.capabilities.attachments, Support::Unknown);
        assert_eq!(Support::default(), Support::Unknown);
    }

    #[test]
    fn bytes_round_trip_as_base64_and_only_canonical_text_decodes() {
        let bytes: Vec<u8> = (0..=255u8)
            .cycle()
            .take(ATTACHMENT_READ_MAX_BYTES)
            .collect();
        assert_eq!(decode_bytes(&encode_bytes(&bytes)), Some(bytes));
        assert_eq!(decode_bytes("AA"), None);
        assert_eq!(decode_bytes("AA==\n"), None);
    }

    #[test]
    fn host_command_uses_snake_case_tags() {
        let c: HostCommand =
            serde_json::from_str(r#"{"type":"interrupt","run_id":"r"}"#).expect("decode");
        assert_eq!(c, HostCommand::Interrupt { run_id: "r".into() });
    }

    #[test]
    fn start_carries_model_and_resume_only_when_set() {
        let start = HostCommand::Start {
            run_id: "r".into(),
            text: "hi".into(),
            attachments: Vec::new(),
            model: Some("m-1".into()),
            resume: Some("native-9".into()),
        };
        let line = serde_json::to_string(&start).expect("encode");
        assert_eq!(
            line,
            r#"{"type":"start","run_id":"r","text":"hi","model":"m-1","resume":"native-9"}"#
        );
        assert_eq!(
            serde_json::from_str::<HostCommand>(&line).expect("decode"),
            start
        );
    }

    #[test]
    fn the_new_events_round_trip_and_old_lines_still_decode() {
        for event in [
            ProviderEvent::SessionBound {
                run_id: "r".into(),
                at_ms: 1,
                native_session: "s-1".into(),
            },
            ProviderEvent::AccountStatus {
                request_id: "q".into(),
                at_ms: 2,
                support: Support::Supported,
                login: LoginState::LoggedOut,
                error: Some(ProviderErrorKind::AuthRequired),
            },
            ProviderEvent::ModelList {
                request_id: "q".into(),
                at_ms: 3,
                support: Support::Supported,
                source: Some("cli".into()),
                fetched_at_ms: Some(3),
                models: vec![ModelInfo {
                    id: "m-1".into(),
                    label: None,
                    entitlement: Some("unknown".into()),
                    cost_note: None,
                }],
                error: None,
            },
        ] {
            let line = serde_json::to_string(&event).expect("encode");
            assert_eq!(
                serde_json::from_str::<ProviderEvent>(&line).expect("decode"),
                event
            );
        }
        // A `failed` line from a provider written before typed errors has no kind.
        let old =
            r#"{"type":"failed","run_id":"r","at_ms":1,"code":"x","message":"m","retryable":true}"#;
        assert!(matches!(
            serde_json::from_str::<ProviderEvent>(old).expect("old failed"),
            ProviderEvent::Failed { kind: None, .. }
        ));
        // An answer that says nothing is unknown, not supported and not zero models.
        let bare = r#"{"type":"model_list","request_id":"q","at_ms":1}"#;
        assert!(matches!(
            serde_json::from_str::<ProviderEvent>(bare).expect("bare"),
            ProviderEvent::ModelList { support: Support::Unknown, ref models, .. } if models.is_empty()
        ));
    }

    #[test]
    fn every_error_kind_has_a_fixed_code_sentence_and_evidence() {
        for kind in ProviderErrorKind::ALL {
            let json = serde_json::to_string(&kind).expect("encode");
            assert_eq!(json, format!("\"{}\"", kind.code()));
            assert_eq!(ProviderErrorKind::from_code(kind.code()), Some(kind));
            assert!(!kind.message().is_empty());
        }
        assert_eq!(ProviderErrorKind::from_code("provider_failed"), None);
        assert_eq!(
            ProviderErrorKind::AuthRequired.evidence(),
            ErrorEvidence::Observed
        );
        assert_eq!(
            ProviderErrorKind::RateLimited.evidence(),
            ErrorEvidence::DocsOnly
        );
        assert_eq!(SDK_PROTOCOL_VERSION, 1);
    }
}
