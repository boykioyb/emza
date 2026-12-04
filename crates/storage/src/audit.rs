//! Adapter of `emza_application::audit::AuditLog` on `audit_event` (schema v7, ADR-0018).
//!
//! It shares [`SqliteStore`]'s one write connection: no second connection, so an audit row and
//! the change it records can be written in one transaction by a later capability (settings),
//! through [`insert_event`].

use crate::{SCHEMA_VERSION, SqliteStore, err, sql};
use emza_application::audit::{
    AUDIT_MAX_FIELD_BYTES, AUDIT_MAX_PAGE, AUDIT_MAX_PAYLOAD_BYTES, AuditEvent, AuditLog,
    AuditPage, AuditResult, NewAuditEvent,
};
use emza_application::ports::PortError;
use rusqlite::{Connection, params};

fn invalid(message: &str) -> PortError {
    err("E_INVALID_INPUT", message, false)
}

fn result_str(r: AuditResult) -> &'static str {
    match r {
        AuditResult::Allowed => "allowed",
        AuditResult::Denied => "denied",
        AuditResult::Failed => "failed",
    }
}

fn result_from(text: &str) -> Result<AuditResult, PortError> {
    match text {
        "allowed" => Ok(AuditResult::Allowed),
        "denied" => Ok(AuditResult::Denied),
        "failed" => Ok(AuditResult::Failed),
        _ => Err(err("E_STORAGE", "invalid audit result in database", false)),
    }
}

/// True for the characters a token body is made of in the rules of `scripts/secret-scan.sh`.
type Class = fn(char) -> bool;

fn alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
}
fn alnum_dash(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}
fn upper_digit(c: char) -> bool {
    c.is_ascii_uppercase() || c.is_ascii_digit()
}
fn generic_body(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '/' | '+' | '_' | '.' | '-')
}

/// Whether `prefix` occurs in `text` followed by at least `min` characters of `class`.
fn prefixed(text: &str, prefix: &str, min: usize, class: Class) -> bool {
    text.match_indices(prefix).any(|(at, _)| {
        text[at + prefix.len()..]
            .chars()
            .take_while(|c| class(*c))
            .count()
            >= min
    })
}

/// `password: "<16+ chars>"` and its relatives (the `generic-assign` rule).
fn assigned_secret(text: &str) -> bool {
    ["password", "passwd", "secret", "api_key", "apikey", "token"]
        .iter()
        .any(|key| {
            text.match_indices(key).any(|(at, _)| {
                let rest = text[at + key.len()..].trim_start_matches(['"', '\'']);
                let rest = rest.trim_start_matches(' ');
                let Some(rest) = rest.strip_prefix([':', '=']) else {
                    return false;
                };
                let rest = rest.trim_start_matches(' ');
                let Some(rest) = rest.strip_prefix(['"', '\'']) else {
                    return false;
                };
                let body = rest.chars().take_while(|c| generic_body(*c)).count();
                body >= 16 && rest[body..].starts_with(['"', '\''])
            })
        })
}

/// A minimum check, not a scanner: the same families of token as `scripts/secret-scan.sh`
/// (private keys, cloud and provider keys, JWTs, bearer headers, assigned passwords). The caller
/// redacts; this only refuses the obvious mistakes. It cannot know a secret that has no shape.
pub(crate) fn looks_like_secret(text: &str) -> bool {
    text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----")
        || prefixed(text, "AKIA", 16, upper_digit)
        || ["ghp_", "gho_", "ghu_", "ghs_", "ghr_"]
            .iter()
            .any(|p| prefixed(text, p, 36, alnum))
        || prefixed(text, "github_pat_", 20, alnum_dash)
        || prefixed(text, "sk-ant-", 20, alnum_dash)
        || prefixed(text, "sk-", 32, alnum)
        || prefixed(text, "AIza", 35, alnum_dash)
        || ["xoxb-", "xoxa-", "xoxp-", "xoxr-", "xoxs-"]
            .iter()
            .any(|p| prefixed(text, p, 10, |c| c.is_ascii_alphanumeric() || c == '-'))
        || prefixed(text, "sk_live_", 16, alnum)
        || prefixed(text, "rk_live_", 16, alnum)
        || text.match_indices("eyJ").any(|(at, _)| {
            // Three dot-separated runs: header, payload (also `eyJ`), signature.
            let mut parts = text[at..].splitn(3, '.');
            let run = |s: &str| s.chars().take_while(|c| alnum_dash(*c)).count();
            match (parts.next(), parts.next(), parts.next()) {
                (Some(a), Some(b), Some(c)) => {
                    a.len() >= 13
                        && run(a) == a.len()
                        && b.starts_with("eyJ")
                        && run(b) == b.len()
                        && b.len() >= 13
                        && run(c) >= 10
                }
                _ => false,
            }
        })
        || {
            let lower = text.to_ascii_lowercase();
            lower.match_indices("authorization:").any(|(at, _)| {
                let rest = lower[at + "authorization:".len()..].trim_start_matches(' ');
                rest.strip_prefix("bearer ")
                    .map(|t| {
                        t.trim_start_matches(' ')
                            .chars()
                            .take_while(|c| alnum(*c) || matches!(c, '.' | '_' | '-'))
                            .count()
                            >= 20
                    })
                    .unwrap_or(false)
            })
        }
        || assigned_secret(text)
}

fn check_field(name: &str, value: &str, required: bool) -> Result<(), PortError> {
    if required && value.is_empty() {
        return Err(invalid(&format!("audit {name} is empty")));
    }
    if value.len() > AUDIT_MAX_FIELD_BYTES {
        return Err(invalid(&format!("audit {name} is too long")));
    }
    if looks_like_secret(value) {
        return Err(invalid(&format!("audit {name} looks like a secret")));
    }
    Ok(())
}

fn check_payload(name: &str, value: Option<&str>) -> Result<(), PortError> {
    let Some(value) = value else {
        return Ok(());
    };
    if value.len() > AUDIT_MAX_PAYLOAD_BYTES {
        return Err(invalid(&format!("audit {name} is too large")));
    }
    if looks_like_secret(value) {
        return Err(invalid(&format!("audit {name} looks like a secret")));
    }
    Ok(())
}

fn validate(event: &NewAuditEvent) -> Result<(), PortError> {
    check_field("actor", &event.actor, true)?;
    check_field("scope", &event.scope, true)?;
    check_field("action", &event.action, true)?;
    check_field("resource", &event.resource, false)?;
    if let Some(correlation) = &event.correlation_id {
        check_field("correlation id", correlation, false)?;
    }
    check_payload("before", event.before_json.as_deref())?;
    check_payload("after", event.after_json.as_deref())
}

/// Validates and inserts one event on `conn`, which may be inside a transaction of the caller, so
/// a capability can write its change and the audit row together. Returns the new id.
pub(crate) fn insert_event(
    conn: &Connection,
    at_ms: i64,
    event: &NewAuditEvent,
) -> Result<u64, PortError> {
    validate(event)?;
    conn.execute(
        "INSERT INTO audit_event(at_ms, actor, scope, action, resource, result, before_json,
                                 after_json, schema_version, correlation_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            at_ms,
            event.actor,
            event.scope,
            event.action,
            event.resource,
            result_str(event.result),
            event.before_json,
            event.after_json,
            SCHEMA_VERSION,
            event.correlation_id,
        ],
    )
    .map_err(sql)?;
    u64::try_from(conn.last_insert_rowid()).map_err(|_| err("E_STORAGE", "invalid id", false))
}

impl AuditLog for SqliteStore {
    fn append(&mut self, event: &NewAuditEvent) -> Result<u64, PortError> {
        let now = self.clock.now_ms();
        insert_event(&self.conn, now, event)
    }

    fn list_page(
        &self,
        scope: &str,
        before_id: Option<u64>,
        limit: u32,
    ) -> Result<AuditPage, PortError> {
        if scope.is_empty() {
            return Err(invalid("audit scope is empty"));
        }
        if limit == 0 || limit > AUDIT_MAX_PAGE {
            return Err(invalid("audit page size is out of range"));
        }
        // An id beyond the column's range is older than nothing: every id is below it.
        let before = before_id.map_or(i64::MAX, |id| i64::try_from(id).unwrap_or(i64::MAX));
        let mut st = self
            .conn
            .prepare(
                "SELECT id, at_ms, actor, scope, action, resource, result, before_json, after_json,
                        schema_version, correlation_id
                   FROM audit_event
                  WHERE scope = ?1 AND id < ?2
                  ORDER BY id DESC LIMIT ?3",
            )
            .map_err(sql)?;
        let rows = st
            .query_map(params![scope, before, i64::from(limit) + 1], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, u32>(9)?,
                    r.get::<_, Option<String>>(10)?,
                ))
            })
            .map_err(sql)?;
        let mut events = Vec::new();
        for row in rows {
            let (id, at_ms, actor, scope, action, resource, result, before, after, schema, corr) =
                row.map_err(sql)?;
            events.push(AuditEvent {
                id: u64::try_from(id).map_err(|_| err("E_STORAGE", "invalid id", false))?,
                at_ms,
                actor,
                scope,
                action,
                resource,
                result: result_from(&result)?,
                before_json: before,
                after_json: after,
                schema_version: schema,
                correlation_id: corr,
            });
        }
        let more = events.len() > limit as usize;
        events.truncate(limit as usize);
        Ok(AuditPage { events, more })
    }
}
