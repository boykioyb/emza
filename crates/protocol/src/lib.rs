//! Emza wire contract `emza.v1` for the UI <-> core slice (`docs/ui/slice-1-screens.md` §9).
//!
//! Rules (`docs/engineering/protocol-events.md`): explicit DTOs, never raw domain types; additive
//! changes only; unknown event types decode to [`Event::Unknown`] instead of failing; optional
//! numbers stay `None` when the provider did not report them (shown as "unknown", never 0).
//!
//! Wire shape of one streamed event (a flat JSON object, one per frame):
//!
//! ```json
//! {"event_id":"e-1","run_id":"r-1","seq":2,"occurred_at":"2026-12-01T09:00:01.250Z",
//!  "type":"message.delta","text":"xin chào"}
//! ```
//!
//! The envelope (`event_id`, `run_id`, `seq`, `occurred_at`) is required on every event, including
//! event types this build does not know, so a client can still track `seq` gaps and timing.
//!
//! Delivery is at-least-once: consumers dedupe on `(run_id, seq)` ([`EventEnvelope::dedupe_key`]).
//! `occurred_at` is RFC 3339 UTC with a `Z` suffix; durations travel as `*_ms` fields so the UI
//! never has to subtract timestamps.

use serde::{Deserialize, Serialize};

/// Makes the `type` tag of an internally tagged wire enum a string, always (T02-F01).
///
/// serde reads the tag of `#[serde(tag = "type")]` through the enum's variant identifier, which
/// also accepts an integer as a variant index: `{"type":7}` decoded as the eighth variant, so a
/// broken or hostile peer could fabricate `run.completed`. The enums below derive their
/// (de)serialization with `remote = "Self"` and this macro puts a [`Strict`] wrapper in front of
/// the derived `deserialize`: the wrapper reads the tag once more as a `String`, which rejects
/// every other JSON type. Valid frames, and unknown tag strings, decode exactly as before.
macro_rules! strict_tag {
    ($ty:ident) => {
        impl Serialize for $ty {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                $ty::serialize(self, s)
            }
        }

        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                fn inner<'de, D: serde::Deserializer<'de>>(d: D) -> Result<$ty, D::Error> {
                    $ty::deserialize(d)
                }
                /// Reads the tag as a string; the value itself is the enum's business.
                #[derive(Deserialize)]
                struct TagIsString {
                    #[serde(rename = "type")]
                    _tag: String,
                }
                #[derive(Deserialize)]
                struct Strict {
                    #[serde(flatten, deserialize_with = "inner")]
                    value: $ty,
                    #[serde(flatten)]
                    _tag: TagIsString,
                }
                Strict::deserialize(d).map(|strict| strict.value)
            }
        }
    };
}

/// Protocol namespace and major version.
pub const PROTO_VERSION: &str = "emza.v1";

/// Largest frame a peer may send, in bytes (P10 framing, 64 KiB).
pub const MAX_FRAME_BYTES: usize = 64 * 1024;

/// Stable machine codes for [`ErrorBody::code`]. The set is open: clients must tolerate codes they
/// do not know and fall back to `message` + `retryable`.
pub mod error_code {
    /// Provider process or API failed while running.
    pub const PROVIDER_FAILED: &str = "provider_failed";
    /// Provider did not answer within the deadline.
    pub const TIMEOUT: &str = "timeout";
    /// Provider needs the user to sign in again.
    pub const AUTH_REQUIRED: &str = "auth_required";
    /// Interrupt requested but the provider cannot interrupt.
    pub const INTERRUPT_UNSUPPORTED: &str = "interrupt_unsupported";
    /// Request rejected before the run started (bad input, unknown thread).
    pub const INVALID_REQUEST: &str = "invalid_request";
    /// The requested `since_seq` is older than what the server still keeps.
    pub const REPLAY_UNAVAILABLE: &str = "replay_unavailable";
    /// Unexpected internal failure; message is safe to show, no stack trace.
    pub const INTERNAL: &str = "internal";
    /// The run queue is full; retry later (`retryable = true`).
    pub const QUEUE_FULL: &str = "queue_full";
    /// A run has an event awaiting persistence; retry shortly (`retryable = true`).
    pub const RUN_BUSY: &str = "run_busy";
    /// The provider reported its quota is used up.
    pub const PROVIDER_QUOTA: &str = "provider_quota";
    /// Raised by a client, never sent by a daemon: the daemon answered but does not understand
    /// what was asked (for example a child thread asked of a daemon that predates them).
    pub const UNSUPPORTED: &str = "unsupported";
}

/// Stable machine code + safe message + retry hint. Never carries stack traces or secrets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    pub retryable: bool,
}

/// Where a usage number came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageSource {
    /// Reported by the provider for this run.
    Provider,
    /// Estimated by Emza; the UI must label it as an estimate.
    Estimate,
    /// No data.
    Unknown,
}

/// What a provider says it can do. A missing field means "not supported": the UI hides the control.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    #[serde(default)]
    pub interrupt: bool,
    #[serde(default)]
    pub steer: bool,
    #[serde(default)]
    pub queue: bool,
    #[serde(default)]
    pub resume: bool,
    /// The provider takes attachments (contract 12). Unlike the flags above, **absent is
    /// "unknown", not "no"**: a provider that never said keeps the attachment control, and the
    /// UI tells the user it may not read the file. `Some(false)` is a provider that said no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<bool>,
}

/// Event payloads, tagged by `type`. Envelope fields live in [`EventEnvelope`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum Event {
    /// Provider capabilities for this run; normally the first event.
    #[serde(rename = "provider.capabilities")]
    ProviderCapabilities {
        #[serde(flatten)]
        capabilities: Capabilities,
    },
    #[serde(rename = "run.started")]
    RunStarted {
        thread_id: String,
        /// Execution identity of the run; absent from old daemons and snapshot-less rows.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        snapshot: Option<RunSnapshotSummary>,
    },
    #[serde(rename = "message.delta")]
    MessageDelta { text: String },
    #[serde(rename = "tool.started")]
    ToolStarted {
        /// Correlates `tool.started` with its `tool.finished` when tools run concurrently.
        tool_call_id: String,
        name: String,
        /// Redacted, bounded one-line summary of the input; absent when none.
        #[serde(default)]
        input_summary: Option<String>,
    },
    #[serde(rename = "tool.finished")]
    ToolFinished {
        tool_call_id: String,
        name: String,
        ok: bool,
        /// `None` = not measured (UI shows "unknown", never 0).
        #[serde(default)]
        duration_ms: Option<u64>,
        /// Redacted, bounded one-line summary of the output; absent when none.
        #[serde(default)]
        output_summary: Option<String>,
    },
    #[serde(rename = "usage")]
    Usage {
        #[serde(default)]
        input: Option<u64>,
        #[serde(default)]
        output: Option<u64>,
        source: UsageSource,
    },
    /// Ack of `run.interrupt`.
    #[serde(rename = "run.interrupted")]
    RunInterrupted,
    #[serde(rename = "run.completed")]
    RunCompleted,
    #[serde(rename = "run.failed")]
    RunFailed { error: ErrorBody },
    /// Any event type this build does not know. Clients keep going and may show "unknown".
    #[serde(other)]
    Unknown,
}

strict_tag!(Event);

/// One event on the wire: required envelope plus the typed payload (flattened).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventEnvelope {
    /// Globally unique id of this event (for logs and idempotency).
    pub event_id: String,
    pub run_id: String,
    /// Per run, starts at 1, strictly increasing; used for gap detection and `since_seq` replay.
    pub seq: u64,
    /// RFC 3339 UTC, e.g. `2026-12-01T09:00:00.000Z`.
    pub occurred_at: String,
    #[serde(flatten)]
    pub event: Event,
}

impl EventEnvelope {
    /// Key consumers use to drop duplicates under at-least-once delivery.
    pub fn dedupe_key(&self) -> (&str, u64) {
        (&self.run_id, self.seq)
    }
}

/// Whether `s` is an RFC 3339 UTC timestamp in the shape this protocol emits
/// (`YYYY-MM-DDTHH:MM:SS[.fff…]Z`) and a real calendar moment: month 1-12, a day the month has
/// (leap years included), hour < 24, minute < 60, second <= 60 (a leap second).
pub fn is_rfc3339_utc(s: &str) -> bool {
    let b = s.as_bytes();
    let digits =
        |r: std::ops::Range<usize>| b.get(r).is_some_and(|x| x.iter().all(u8::is_ascii_digit));
    if b.len() < 20 || !s.is_ascii() || !s.ends_with('Z') {
        return false;
    }
    let shape = digits(0..4)
        && b[4] == b'-'
        && digits(5..7)
        && b[7] == b'-'
        && digits(8..10)
        && b[10] == b'T'
        && digits(11..13)
        && b[13] == b':'
        && digits(14..16)
        && b[16] == b':'
        && digits(17..19);
    let rest = &s[19..s.len() - 1];
    let frac_ok = rest.is_empty()
        || (rest.starts_with('.')
            && rest.len() > 1
            && rest[1..].bytes().all(|c| c.is_ascii_digit()));
    if !(shape && frac_ok) {
        return false;
    }
    let num = |r: std::ops::Range<usize>| s[r].parse::<u32>().unwrap_or(u32::MAX);
    let (year, month, day) = (num(0..4), num(5..7), num(8..10));
    let (hour, minute, second) = (num(11..13), num(14..16), num(17..19));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day) && hour < 24 && minute < 60 && second <= 60
}

/// Why [`EventEnvelope::validate`] refused an envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeError {
    /// `event_id` or `run_id` is empty.
    EmptyId,
    /// `seq` is 0; sequence numbers start at 1.
    ZeroSeq,
    /// `occurred_at` is not an RFC 3339 UTC moment ([`is_rfc3339_utc`]).
    BadTimestamp,
}

impl EventEnvelope {
    /// Checks what decoding does not (T02-F02): non-empty ids, `seq >= 1`, a real
    /// `occurred_at`. Call it where a frame enters a process (the client does); the message
    /// carries no frame content, so it is safe to log.
    pub fn validate(&self) -> Result<(), EnvelopeError> {
        if self.event_id.is_empty() || self.run_id.is_empty() {
            Err(EnvelopeError::EmptyId)
        } else if self.seq == 0 {
            Err(EnvelopeError::ZeroSeq)
        } else if !is_rfc3339_utc(&self.occurred_at) {
            Err(EnvelopeError::BadTimestamp)
        } else {
            Ok(())
        }
    }
}

/// Commands the UI sends to core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", tag = "type")]
pub enum Command {
    #[serde(rename = "run.start")]
    RunStart {
        request_id: String,
        thread_id: String,
        text: String,
        /// Attachments finished with `attachment.finish` and not on any message yet (contract
        /// 12), in the order they show. Empty is a message without any, and the frame is the one
        /// a daemon before attachments reads. The ack's `attachments` is the echo.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachment_ids: Vec<String>,
    },
    #[serde(rename = "run.interrupt")]
    RunInterrupt { request_id: String, run_id: String },
    #[serde(rename = "run.subscribe")]
    RunSubscribe {
        request_id: String,
        run_id: String,
        since_seq: Option<u64>,
    },
}

strict_tag!(Command);

mod attachment;
pub use attachment::{
    ATTACHMENT_CHECKSUM_MISMATCH, ATTACHMENT_CHUNK_MAX_BYTES, ATTACHMENT_DEFAULT_MAX_BYTES,
    ATTACHMENT_DEFAULT_MAX_PER_MESSAGE, ATTACHMENT_EMPTY, ATTACHMENT_MAX_PER_MESSAGE_CEILING,
    ATTACHMENT_MEDIA_TYPE_MAX_BYTES, ATTACHMENT_NAME_MAX_BYTES, ATTACHMENT_TOO_LARGE,
    ATTACHMENTS_UNSUPPORTED, AttachmentLimits, AttachmentSummary, INVALID_ATTACHMENT,
    INVALID_ATTACHMENT_NAME, INVALID_UPLOAD, INVALID_UPLOAD_DATA, INVALID_UPLOAD_OFFSET,
    SHA256_HEX_LEN, Sha256Hasher, TOO_MANY_ATTACHMENTS, TOO_MANY_UPLOADS, UPLOAD_EXCEEDS_SIZE,
    UPLOAD_INCOMPLETE, UploadTicket, decode_chunk, encode_chunk, is_sha256_hex, sha256_hex,
};
mod health;
pub use health::{
    HEALTH_MAX_BYTES, Health, HealthPhase, ProviderHealth, ProviderSessionHealth, SystemCommand,
};
mod settings;
pub use settings::{
    ApplyState, LayerOutcome, SETTING_CHAIN_MAX, SETTING_VALUE_MAX_BYTES, SettingLayer,
    SettingLock, SettingReason, SettingReset, SettingResult, SettingScope, SettingSource,
    SettingsCommand, SourceKind, setting_error,
};
mod package;
pub use package::{
    PACKAGE_GRANT_MAX, PACKAGE_LIST_DEFAULT_LIMIT, PACKAGE_LIST_MAX_LIMIT, PACKAGE_PATH_MAX_BYTES,
    PackageCommand, PackagePage, PackageResult, PackageState, PackageSummary, package_error,
};
mod account;
pub use account::{
    ACCOUNT_LIST_DEFAULT_LIMIT, ACCOUNT_LIST_MAX_LIMIT, ACCOUNT_MODEL_LIST_DEFAULT_LIMIT,
    ACCOUNT_MODEL_LIST_MAX_LIMIT, AccountCommand, AccountMode, AccountModel, AccountModelPage,
    AccountPage, AccountResult, AccountStatus, AccountSummary, account_error,
};
mod leader;
pub use leader::{
    LeaderAnswer, LeaderBot, LeaderCommand, LeaderResult, LeaderSummary, leader_error,
};
mod control;
pub use control::{
    AckResult, GROUP_LIST_DEFAULT_LIMIT, GROUP_LIST_MAX_LIMIT, GroupSummary, HISTORY_DEFAULT_LIMIT,
    HISTORY_MAX_LIMIT, INVALID_CURSOR, INVALID_GROUP_TITLE, INVALID_LIST_REQUEST, INVALID_PROJECT,
    INVALID_PROJECT_TITLE, PROJECT_LIST_DEFAULT_LIMIT, PROJECT_LIST_MAX_LIMIT, ProjectSummary,
    Reply, RunSnapshotSummary, RunStatus, RunSummary, ServerFrame, THREAD_FEED_DEFAULT_LIMIT,
    THREAD_FEED_MAX_LIMIT, THREAD_LIST_DEFAULT_LIMIT, THREAD_LIST_MAX_LIMIT, ThreadCommand,
    ThreadHistory, ThreadListKind, ThreadSummary, UNKNOWN_COMMAND_TYPE,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn env(seq: u64, event: Event) -> EventEnvelope {
        EventEnvelope {
            event_id: format!("e-{seq}"),
            run_id: "r1".into(),
            seq,
            occurred_at: "2026-12-01T09:00:00.000Z".into(),
            event,
        }
    }

    fn round_trip(e: &EventEnvelope) {
        let json = serde_json::to_string(e).expect("serialize");
        assert!(json.len() < MAX_FRAME_BYTES);
        let back: EventEnvelope = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(&back, e, "{json}");
    }

    #[test]
    fn every_known_event_round_trips() {
        let all = vec![
            Event::ProviderCapabilities {
                capabilities: Capabilities {
                    interrupt: true,
                    steer: false,
                    queue: false,
                    resume: true,
                    attachments: None,
                },
            },
            Event::RunStarted {
                thread_id: "t1".into(),
                snapshot: None,
            },
            Event::MessageDelta {
                text: "xin chào 日本語".into(),
            },
            Event::ToolStarted {
                tool_call_id: "c1".into(),
                name: "read_file".into(),
                input_summary: Some("src/main.rs".into()),
            },
            Event::ToolFinished {
                tool_call_id: "c1".into(),
                name: "read_file".into(),
                ok: true,
                duration_ms: Some(12),
                output_summary: None,
            },
            Event::Usage {
                input: Some(10),
                output: None,
                source: UsageSource::Provider,
            },
            Event::RunInterrupted,
            Event::RunCompleted,
            Event::RunFailed {
                error: ErrorBody {
                    code: error_code::TIMEOUT.into(),
                    message: "no answer".into(),
                    retryable: true,
                },
            },
        ];
        for (i, ev) in all.into_iter().enumerate() {
            round_trip(&env(i as u64 + 1, ev));
        }
    }

    #[test]
    fn wire_shape_is_flat_with_dotted_type() {
        let json = serde_json::to_string(&env(2, Event::MessageDelta { text: "hi".into() }))
            .expect("serialize");
        for needle in [
            r#""event_id":"e-2""#,
            r#""run_id":"r1""#,
            r#""seq":2"#,
            r#""occurred_at":"2026-12-01T09:00:00.000Z""#,
            r#""type":"message.delta""#,
            r#""text":"hi""#,
        ] {
            assert!(json.contains(needle), "{needle} missing in {json}");
        }
    }

    #[test]
    fn unknown_event_type_decodes_to_unknown_and_keeps_envelope() {
        let back: EventEnvelope = serde_json::from_str(
            r#"{"event_id":"e9","run_id":"r1","seq":9,"occurred_at":"2026-12-01T09:00:00Z","type":"run.future_thing","x":{"a":1}}"#,
        )
        .expect("deserialize");
        assert_eq!(back.event, Event::Unknown);
        assert_eq!(back.seq, 9);
        assert_eq!(back.run_id, "r1");
    }

    #[test]
    fn missing_usage_numbers_are_none_not_zero() {
        // Fields omitted entirely, and fields explicitly null, both mean "not reported".
        for body in [
            r#""source":"unknown""#,
            r#""input":null,"output":null,"source":"unknown""#,
        ] {
            let json = format!(
                r#"{{"event_id":"e4","run_id":"r1","seq":4,"occurred_at":"2026-12-01T09:00:00Z","type":"usage",{body}}}"#
            );
            let back: EventEnvelope = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(
                back.event,
                Event::Usage {
                    input: None,
                    output: None,
                    source: UsageSource::Unknown
                }
            );
        }
    }

    #[test]
    fn missing_capabilities_mean_unsupported() {
        let back: EventEnvelope = serde_json::from_str(
            r#"{"event_id":"e1","run_id":"r1","seq":1,"occurred_at":"2026-12-01T09:00:00Z","type":"provider.capabilities"}"#,
        )
        .expect("deserialize");
        assert_eq!(
            back.event,
            Event::ProviderCapabilities {
                capabilities: Capabilities::default()
            }
        );
    }

    #[test]
    fn extra_fields_on_known_events_are_ignored() {
        let back: EventEnvelope = serde_json::from_str(
            r#"{"event_id":"e2","run_id":"r1","seq":2,"occurred_at":"2026-12-01T09:00:00Z","type":"message.delta","text":"a","added_later":true}"#,
        )
        .expect("deserialize");
        assert_eq!(back.event, Event::MessageDelta { text: "a".into() });
    }

    #[test]
    fn missing_envelope_field_is_rejected() {
        let r: Result<EventEnvelope, _> = serde_json::from_str(
            r#"{"run_id":"r1","seq":2,"occurred_at":"2026-12-01T09:00:00Z","type":"run.completed"}"#,
        );
        assert!(r.is_err(), "event_id is required");
        let r: Result<EventEnvelope, _> = serde_json::from_str(
            r#"{"event_id":"e","run_id":"r1","occurred_at":"2026-12-01T09:00:00Z","type":"run.completed"}"#,
        );
        assert!(r.is_err(), "seq is required, even for unknown types");
    }

    #[test]
    fn known_event_missing_required_field_is_error_not_unknown() {
        let r: Result<EventEnvelope, _> = serde_json::from_str(
            r#"{"event_id":"e","run_id":"r1","seq":1,"occurred_at":"2026-12-01T09:00:00Z","type":"message.delta"}"#,
        );
        assert!(r.is_err());
    }

    #[test]
    fn rfc3339_shape_check() {
        assert!(is_rfc3339_utc("2026-12-01T09:00:00Z"));
        assert!(is_rfc3339_utc("2026-12-01T09:00:00.250Z"));
        for bad in [
            "",
            "2026-12-01 09:00:00Z",
            "2026-12-01T09:00:00",
            "2026-12-01T09:00:00+07:00",
            "2026-12-01T09:00:00.Z",
            "2026-12-01T09:00:00.2xZ",
            "ngày-không-hợp-lệ-ở-đây-Z",
        ] {
            assert!(!is_rfc3339_utc(bad), "{bad}");
        }
    }

    #[test]
    fn rfc3339_checks_the_calendar() {
        for ok in [
            "2026-12-31T23:59:59Z",
            "2028-02-29T00:00:00Z",
            "2000-02-29T12:00:00Z",
            "2026-06-30T23:59:60Z",
        ] {
            assert!(is_rfc3339_utc(ok), "{ok}");
        }
        for bad in [
            "2026-13-45T99:99:99Z",
            "2026-02-31T09:00:00Z",
            "2026-02-29T09:00:00Z",
            "1900-02-29T09:00:00Z",
            "2026-04-31T09:00:00Z",
            "2026-00-10T09:00:00Z",
            "2026-12-00T09:00:00Z",
            "2026-12-01T24:00:00Z",
            "2026-12-01T09:60:00Z",
            "2026-12-01T09:00:61Z",
        ] {
            assert!(!is_rfc3339_utc(bad), "{bad}");
        }
    }

    #[test]
    fn validate_refuses_empty_ids_seq_zero_and_impossible_times() {
        let ok = env(1, Event::RunCompleted);
        assert_eq!(ok.validate(), Ok(()));
        let mut e = ok.clone();
        e.seq = 0;
        assert_eq!(e.validate(), Err(EnvelopeError::ZeroSeq));
        let mut e = ok.clone();
        e.run_id.clear();
        assert_eq!(e.validate(), Err(EnvelopeError::EmptyId));
        let mut e = ok.clone();
        e.event_id.clear();
        assert_eq!(e.validate(), Err(EnvelopeError::EmptyId));
        let mut e = ok;
        e.occurred_at = "2026-13-45T99:99:99Z".into();
        assert_eq!(e.validate(), Err(EnvelopeError::BadTimestamp));
        e.occurred_at = "hôm qua".into();
        assert_eq!(e.validate(), Err(EnvelopeError::BadTimestamp));
    }

    #[test]
    fn commands_round_trip() {
        let c = Command::RunSubscribe {
            request_id: "q".into(),
            run_id: "r1".into(),
            since_seq: None,
        };
        let json = serde_json::to_string(&c).expect("serialize");
        assert_eq!(serde_json::from_str::<Command>(&json).expect("de"), c);
    }
}
