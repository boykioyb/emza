//! Adapter of `emza_application::package::PackageRegistry` on the v9 tables (M2-R2-42, ADR-0021).
//!
//! Every change is one `IMMEDIATE` transaction: read the package, run the pure
//! `emza_application::package::transition`, compare `expected_version`, write the rows, append
//! the `audit_event` row (`audit::insert_event`). The audit payloads are built here from values
//! checked to be free of quotes and control characters (states, digests, versions, capability
//! names); nothing a package says in free text reaches an audit row.

use crate::audit::insert_event;
use crate::{SqliteStore, err, map_err, sql};
use emza_application::audit::{AuditResult, NewAuditEvent};
use emza_application::package::{
    FailureOutcome, Next, PACKAGE_MAX_CAPABILITIES, PACKAGE_MAX_PAGE, PACKAGE_MAX_PINS,
    PACKAGE_MAX_TEXT_BYTES, PackageAction, PackageAudit, PackageCommand, PackageEvent, PackagePage,
    PackagePin, PackageRecord, PackageRegistry, PackageState, TransitionError, VersionInfo,
    VersionRecord, VersionStatus, check_package_id, transition,
};
use emza_application::ports::PortError;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

fn invalid(message: &str) -> PortError {
    err("E_INVALID_INPUT", message, false)
}

fn stale(current: u64) -> PortError {
    err(
        "E_STALE_VERSION",
        &format!("stored version is {current}"),
        false,
    )
}

fn not_found() -> PortError {
    err("E_NOT_FOUND", "package not found", false)
}

fn transition_error(e: TransitionError) -> PortError {
    match e {
        TransitionError::NotAllowed => err(
            "E_INVALID_TRANSITION",
            "event is not allowed in this state",
            false,
        ),
        TransitionError::GrantRequired => err(
            "E_GRANT_REQUIRED",
            "grants do not cover the capabilities",
            false,
        ),
    }
}

fn corrupt() -> PortError {
    err("E_STORAGE", "invalid package row in database", false)
}

fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn valid_capability(c: &str) -> bool {
    !c.is_empty()
        && c.len() <= PACKAGE_MAX_TEXT_BYTES
        && c.as_bytes()[0].is_ascii_lowercase()
        && c.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
        })
}

/// Sorted, without duplicates; refuses a bad name or too many.
fn normalize_caps(list: &[String]) -> Result<Vec<String>, PortError> {
    if list.len() > PACKAGE_MAX_CAPABILITIES {
        return Err(invalid("too many capabilities"));
    }
    if !list.iter().all(|c| valid_capability(c)) {
        return Err(invalid("capability is not a dotted lowercase name"));
    }
    let mut sorted = list.to_vec();
    sorted.sort();
    sorted.dedup();
    if sorted.len() != list.len() {
        return Err(invalid("duplicate capability"));
    }
    Ok(sorted)
}

fn check_info(info: &VersionInfo) -> Result<Vec<String>, PortError> {
    if !is_hex64(&info.digest) {
        return Err(invalid("digest is not 64 lowercase hex characters"));
    }
    let version_ok = !info.version.is_empty()
        && info.version.len() <= PACKAGE_MAX_TEXT_BYTES
        && info
            .version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-'));
    if !version_ok {
        return Err(invalid("version text is not a SemVer string"));
    }
    let range_ok = !info.sdk_range.is_empty()
        && info.sdk_range.len() <= PACKAGE_MAX_TEXT_BYTES
        && info.sdk_range.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || matches!(
                    b,
                    b'.' | b',' | b'<' | b'>' | b'=' | b'^' | b'~' | b'*' | b'+' | b'-' | b' '
                )
        });
    if !range_ok {
        return Err(invalid("sdk range is not a SemVer range"));
    }
    normalize_caps(&info.capabilities)
}

fn check_user(user_id: &str) -> Result<(), PortError> {
    if user_id.is_empty() || user_id.len() > 128 || user_id.chars().any(char::is_control) {
        return Err(invalid(
            "user id is empty, too long or has a control character",
        ));
    }
    Ok(())
}

fn json_list(items: &[String]) -> String {
    let quoted: Vec<String> = items.iter().map(|i| format!("\"{i}\"")).collect();
    format!("[{}]", quoted.join(","))
}

fn read_version_rows(
    conn: &Connection,
    id: &str,
    only: Option<VersionStatus>,
) -> Result<Vec<VersionRecord>, PortError> {
    let mut st = conn
        .prepare(
            "SELECT digest, version_text, sdk_range, status, installed_ms
               FROM package_version WHERE package_id = ?1 ORDER BY digest",
        )
        .map_err(sql)?;
    let rows = st
        .query_map([id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)?,
            ))
        })
        .map_err(sql)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql)?;
    let mut out = Vec::new();
    for (digest, version, sdk_range, status, installed_ms) in rows {
        let status = match status.as_str() {
            "current" => VersionStatus::Current,
            "pending" => VersionStatus::Pending,
            "retired" => VersionStatus::Retired,
            _ => return Err(corrupt()),
        };
        if only.is_some_and(|o| o != status) {
            continue;
        }
        let capabilities = conn
            .prepare(
                "SELECT capability FROM package_version_capability
                  WHERE package_id = ?1 AND digest = ?2 ORDER BY capability",
            )
            .map_err(sql)?
            .query_map(params![id, digest], |r| r.get::<_, String>(0))
            .map_err(sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql)?;
        out.push(VersionRecord {
            info: VersionInfo {
                digest,
                version,
                sdk_range,
                capabilities,
            },
            status,
            installed_ms,
        });
    }
    Ok(out)
}

fn read_package(conn: &Connection, id: &str) -> Result<Option<PackageRecord>, PortError> {
    let row = conn
        .query_row(
            "SELECT state, resume_state, version, failure_count, created_ms, updated_ms
               FROM package WHERE id = ?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, i64>(5)?,
                ))
            },
        )
        .optional()
        .map_err(sql)?;
    let Some((state, resume, version, failures, created_ms, updated_ms)) = row else {
        return Ok(None);
    };
    let state = PackageState::from_parts(&state, resume.as_deref()).ok_or_else(corrupt)?;
    let mut current = None;
    let mut pending = None;
    for v in read_version_rows(conn, id, None)? {
        match v.status {
            VersionStatus::Current => current = Some(v),
            VersionStatus::Pending => pending = Some(v),
            VersionStatus::Retired => {}
        }
    }
    let granted = conn
        .prepare("SELECT capability FROM package_grant WHERE package_id = ?1 ORDER BY capability")
        .map_err(sql)?
        .query_map([id], |r| r.get::<_, String>(0))
        .map_err(sql)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql)?;
    Ok(Some(PackageRecord {
        id: id.to_owned(),
        state,
        version: u64::try_from(version).map_err(|_| corrupt())?,
        current: current.ok_or_else(corrupt)?,
        pending,
        granted,
        failure_count: u32::try_from(failures).map_err(|_| corrupt())?,
        created_ms,
        updated_ms,
    }))
}

fn insert_version(
    tx: &Transaction<'_>,
    id: &str,
    info: &VersionInfo,
    caps: &[String],
    status: VersionStatus,
    now: i64,
) -> Result<(), PortError> {
    tx.execute(
        "INSERT INTO package_version(package_id, digest, version_text, sdk_range, status,
                                     installed_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            id,
            info.digest,
            info.version,
            info.sdk_range,
            status.as_str(),
            now
        ],
    )
    .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
    for c in caps {
        tx.execute(
            "INSERT INTO package_version_capability(package_id, digest, capability)
             VALUES (?1, ?2, ?3)",
            params![id, info.digest, c],
        )
        .map_err(sql)?;
    }
    Ok(())
}

fn replace_grants(
    tx: &Transaction<'_>,
    id: &str,
    caps: &[String],
    actor: &str,
    now: i64,
) -> Result<(), PortError> {
    tx.execute("DELETE FROM package_grant WHERE package_id = ?1", [id])
        .map_err(sql)?;
    for c in caps {
        tx.execute(
            "INSERT INTO package_grant(package_id, capability, granted_ms, granted_by)
             VALUES (?1, ?2, ?3, ?4)",
            params![id, c, now, actor],
        )
        .map_err(sql)?;
    }
    Ok(())
}

fn subset(needed: &[String], have: &[String]) -> bool {
    needed.iter().all(|c| have.contains(c))
}

fn audit(
    audit: &PackageAudit,
    id: &str,
    action: &str,
    before: Option<String>,
    after: Option<String>,
) -> NewAuditEvent {
    NewAuditEvent {
        actor: audit.actor.clone(),
        scope: format!("package:{id}"),
        action: format!("package.{action}"),
        resource: id.to_owned(),
        result: AuditResult::Allowed,
        before_json: before,
        after_json: after,
        correlation_id: audit.correlation_id.clone(),
    }
}

fn state_json(rec: &PackageRecord) -> String {
    let resume = rec
        .state
        .resume()
        .map_or(String::new(), |r| format!(",\"resume\":\"{}\"", r.as_str()));
    let pending = rec.pending.as_ref().map_or(String::new(), |p| {
        format!(",\"pending\":\"{}\"", p.info.digest)
    });
    format!(
        "{{\"state\":\"{}\"{resume},\"version\":{},\"digest\":\"{}\"{pending},\"granted\":{}}}",
        rec.state.as_str(),
        rec.version,
        rec.current.info.digest,
        json_list(&rec.granted)
    )
}

impl PackageRegistry for SqliteStore {
    fn get(&self, id: &str) -> Result<Option<PackageRecord>, PortError> {
        check_package_id(id)?;
        read_package(&self.conn, id)
    }

    fn list_page(&self, after_id: Option<&str>, limit: u32) -> Result<PackagePage, PortError> {
        if limit == 0 || limit > PACKAGE_MAX_PAGE {
            return Err(invalid("page size is out of range"));
        }
        let ids = self
            .conn
            .prepare("SELECT id FROM package WHERE id > ?1 ORDER BY id LIMIT ?2")
            .map_err(sql)?
            .query_map(params![after_id.unwrap_or(""), i64::from(limit) + 1], |r| {
                r.get::<_, String>(0)
            })
            .map_err(sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql)?;
        let more = ids.len() > limit as usize;
        let mut items = Vec::new();
        for id in ids.iter().take(limit as usize) {
            items.push(read_package(&self.conn, id)?.ok_or_else(corrupt)?);
        }
        let next_after_id = if more {
            items.last().map(|p| p.id.clone())
        } else {
            None
        };
        Ok(PackagePage {
            items,
            next_after_id,
        })
    }

    fn apply(&mut self, command: &PackageCommand) -> Result<Option<PackageRecord>, PortError> {
        let id = command.package_id.as_str();
        check_package_id(id)?;
        // Validate every payload before the transaction opens.
        let new_info = match &command.action {
            PackageAction::Install(info) | PackageAction::Update(info) => {
                Some((info, check_info(info)?))
            }
            _ => None,
        };
        let grant = match &command.action {
            PackageAction::Enable { grant } | PackageAction::Approve { grant } => {
                normalize_caps(grant)?
            }
            _ => Vec::new(),
        };
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let existing = read_package(&tx, id)?;
        let actor = command.audit.actor.as_str();

        if let PackageAction::Install(info) = &command.action {
            if existing.is_some() {
                return Err(err("E_ALREADY_EXISTS", "package already exists", false));
            }
            if command.expected_version != 0 {
                return Err(invalid("expected version of an install is 0"));
            }
            let Some(Next::State(state)) = transition(None, PackageEvent::Install).ok() else {
                return Err(corrupt());
            };
            let caps = new_info
                .as_ref()
                .map(|(_, c)| c.clone())
                .unwrap_or_default();
            tx.execute(
                "INSERT INTO package(id, state, resume_state, version, failure_count,
                                     created_ms, updated_ms)
                 VALUES (?1, ?2, NULL, 1, 0, ?3, ?3)",
                params![id, state.as_str(), now],
            )
            .map_err(sql)?;
            insert_version(&tx, id, info, &caps, VersionStatus::Current, now)?;
            let rec = read_package(&tx, id)?.ok_or_else(corrupt)?;
            insert_event(
                &tx,
                now,
                &audit(&command.audit, id, "install", None, Some(state_json(&rec))),
            )?;
            tx.commit().map_err(sql)?;
            return Ok(Some(rec));
        }

        let rec = existing.ok_or_else(not_found)?;
        if rec.version != command.expected_version {
            return Err(stale(rec.version));
        }
        // The event, from facts read out of the stored rows.
        let effective_grant =
            if matches!(command.action, PackageAction::Enable { .. }) && grant.is_empty() {
                rec.granted.clone()
            } else {
                grant.clone()
            };
        let event = match &command.action {
            PackageAction::Install(_) => return Err(corrupt()),
            PackageAction::Enable { .. } => PackageEvent::Enable {
                granted: subset(&rec.current.info.capabilities, &effective_grant),
            },
            PackageAction::Disable => PackageEvent::Disable,
            PackageAction::Update(_) => PackageEvent::Update {
                adds_capabilities: !new_info
                    .as_ref()
                    .is_some_and(|(_, caps)| subset(caps, &rec.granted)),
            },
            PackageAction::Approve { .. } => PackageEvent::Approve,
            PackageAction::Reject => PackageEvent::Reject,
            PackageAction::Release => PackageEvent::Release,
            PackageAction::Uninstall => PackageEvent::Uninstall,
        };
        let next = transition(Some(rec.state), event).map_err(transition_error)?;
        let new_state = match next {
            Next::Removed => {
                tx.execute("DELETE FROM package WHERE id = ?1", [id])
                    .map_err(sql)?;
                insert_event(
                    &tx,
                    now,
                    &audit(
                        &command.audit,
                        id,
                        "uninstall",
                        Some(state_json(&rec)),
                        None,
                    ),
                )?;
                tx.commit().map_err(sql)?;
                return Ok(None);
            }
            Next::State(s) => s,
        };
        match &command.action {
            PackageAction::Enable { .. } => {
                replace_grants(&tx, id, &effective_grant, actor, now)?;
            }
            PackageAction::Update(info) => {
                let caps = new_info
                    .as_ref()
                    .map(|(_, c)| c.clone())
                    .unwrap_or_default();
                if new_state.resume().is_some() {
                    insert_version(&tx, id, info, &caps, VersionStatus::Pending, now)?;
                } else {
                    tx.execute(
                        "UPDATE package_version SET status = 'retired'
                          WHERE package_id = ?1 AND status = 'current'",
                        [id],
                    )
                    .map_err(sql)?;
                    insert_version(&tx, id, info, &caps, VersionStatus::Current, now)?;
                }
            }
            PackageAction::Approve { .. } => {
                let pending = rec.pending.as_ref().ok_or_else(corrupt)?;
                if !subset(&pending.info.capabilities, &grant) {
                    return Err(transition_error(TransitionError::GrantRequired));
                }
                tx.execute(
                    "UPDATE package_version SET status = 'retired'
                      WHERE package_id = ?1 AND status = 'current'",
                    [id],
                )
                .map_err(sql)?;
                tx.execute(
                    "UPDATE package_version SET status = 'current'
                      WHERE package_id = ?1 AND digest = ?2",
                    params![id, pending.info.digest],
                )
                .map_err(sql)?;
                replace_grants(&tx, id, &grant, actor, now)?;
            }
            PackageAction::Reject => {
                tx.execute(
                    "DELETE FROM package_version WHERE package_id = ?1 AND status = 'pending'",
                    [id],
                )
                .map_err(sql)?;
            }
            PackageAction::Release => {
                tx.execute("UPDATE package SET failure_count = 0 WHERE id = ?1", [id])
                    .map_err(sql)?;
            }
            PackageAction::Install(_) | PackageAction::Disable | PackageAction::Uninstall => {}
        }
        tx.execute(
            "UPDATE package SET state = ?2, resume_state = ?3, version = version + 1,
                    updated_ms = ?4
              WHERE id = ?1",
            params![
                id,
                new_state.as_str(),
                new_state.resume().map(|r| r.as_str()),
                now
            ],
        )
        .map_err(sql)?;
        let after = read_package(&tx, id)?.ok_or_else(corrupt)?;
        insert_event(
            &tx,
            now,
            &audit(
                &command.audit,
                id,
                event.as_str(),
                Some(state_json(&rec)),
                Some(state_json(&after)),
            ),
        )?;
        tx.commit().map_err(sql)?;
        Ok(Some(after))
    }

    fn record_provider_failure(
        &mut self,
        id: &str,
        threshold: u32,
        audit_who: &PackageAudit,
    ) -> Result<FailureOutcome, PortError> {
        check_package_id(id)?;
        if threshold == 0 {
            return Err(invalid("threshold is at least 1"));
        }
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let rec = read_package(&tx, id)?.ok_or_else(not_found)?;
        let count = rec.failure_count.saturating_add(1);
        let quarantine = count >= threshold && rec.state == PackageState::Enabled;
        tx.execute(
            "UPDATE package SET failure_count = ?2 WHERE id = ?1",
            params![id, count],
        )
        .map_err(sql)?;
        if quarantine {
            let Ok(Next::State(state)) = transition(Some(rec.state), PackageEvent::Quarantine)
            else {
                return Err(corrupt());
            };
            tx.execute(
                "UPDATE package SET state = ?2, resume_state = NULL, version = version + 1,
                        updated_ms = ?3
                  WHERE id = ?1",
                params![id, state.as_str(), now],
            )
            .map_err(sql)?;
            let after = read_package(&tx, id)?.ok_or_else(corrupt)?;
            insert_event(
                &tx,
                now,
                &audit(
                    audit_who,
                    id,
                    "quarantine",
                    Some(state_json(&rec)),
                    Some(state_json(&after)),
                ),
            )?;
        }
        tx.commit().map_err(sql)?;
        Ok(FailureOutcome {
            count,
            quarantined: quarantine,
        })
    }

    fn record_provider_success(&mut self, id: &str) -> Result<(), PortError> {
        check_package_id(id)?;
        let n = self
            .conn
            .execute("UPDATE package SET failure_count = 0 WHERE id = ?1", [id])
            .map_err(sql)?;
        if n == 0 {
            return Err(not_found());
        }
        Ok(())
    }

    fn put_pin(
        &mut self,
        id: &str,
        user_id: &str,
        digest: &str,
        audit_who: &PackageAudit,
    ) -> Result<PackagePin, PortError> {
        check_package_id(id)?;
        check_user(user_id)?;
        if !is_hex64(digest) {
            return Err(invalid("digest is not 64 lowercase hex characters"));
        }
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let known: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM package_version
                  WHERE package_id = ?1 AND digest = ?2 AND status IN ('current', 'retired')",
                params![id, digest],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        if known.is_none() {
            return Err(err("E_NOT_FOUND", "package version not found", false));
        }
        let before: Option<String> = tx
            .query_row(
                "SELECT digest FROM package_pin
                  WHERE package_id = ?1 AND scope_kind = 'user' AND scope_id = ?2",
                params![id, user_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        if before.is_none() {
            let n: i64 = tx
                .query_row(
                    "SELECT count(*) FROM package_pin WHERE package_id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .map_err(sql)?;
            if n >= i64::from(PACKAGE_MAX_PINS) {
                return Err(invalid("too many pins"));
            }
        }
        tx.execute(
            "INSERT INTO package_pin(package_id, scope_kind, scope_id, digest, pinned_ms)
             VALUES (?1, 'user', ?2, ?3, ?4)
             ON CONFLICT(package_id, scope_kind, scope_id)
             DO UPDATE SET digest = excluded.digest, pinned_ms = excluded.pinned_ms",
            params![id, user_id, digest, now],
        )
        .map_err(sql)?;
        insert_event(
            &tx,
            now,
            &audit(
                audit_who,
                id,
                "pin",
                before.map(|d| format!("{{\"digest\":\"{d}\"}}")),
                Some(format!("{{\"digest\":\"{digest}\"}}")),
            ),
        )?;
        tx.commit().map_err(sql)?;
        Ok(PackagePin {
            package_id: id.to_owned(),
            user_id: user_id.to_owned(),
            digest: digest.to_owned(),
            pinned_ms: now,
        })
    }

    fn clear_pin(
        &mut self,
        id: &str,
        user_id: &str,
        audit_who: &PackageAudit,
    ) -> Result<bool, PortError> {
        check_package_id(id)?;
        check_user(user_id)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let before: Option<String> = tx
            .query_row(
                "SELECT digest FROM package_pin
                  WHERE package_id = ?1 AND scope_kind = 'user' AND scope_id = ?2",
                params![id, user_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        let Some(before) = before else {
            return Ok(false);
        };
        tx.execute(
            "DELETE FROM package_pin
              WHERE package_id = ?1 AND scope_kind = 'user' AND scope_id = ?2",
            params![id, user_id],
        )
        .map_err(sql)?;
        insert_event(
            &tx,
            now,
            &audit(
                audit_who,
                id,
                "unpin",
                Some(format!("{{\"digest\":\"{before}\"}}")),
                None,
            ),
        )?;
        tx.commit().map_err(sql)?;
        Ok(true)
    }

    fn pins(&self, id: &str) -> Result<Vec<PackagePin>, PortError> {
        check_package_id(id)?;
        self.conn
            .prepare(
                "SELECT scope_id, digest, pinned_ms FROM package_pin
                  WHERE package_id = ?1 AND scope_kind = 'user' ORDER BY scope_id LIMIT ?2",
            )
            .map_err(sql)?
            .query_map(params![id, i64::from(PACKAGE_MAX_PINS)], |r| {
                Ok(PackagePin {
                    package_id: id.to_owned(),
                    user_id: r.get(0)?,
                    digest: r.get(1)?,
                    pinned_ms: r.get(2)?,
                })
            })
            .map_err(sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql)
    }
}
