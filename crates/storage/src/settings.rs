//! Adapter of `emza_application::settings::SettingsRepository` on `setting_value` (schema v8,
//! M2-R2-21).
//!
//! `value_json` is opaque here: it is stored and returned as text, never parsed. Every write is
//! one `IMMEDIATE` transaction holding the compare-and-swap on `version` and the `audit_event`
//! row of the change (`audit::insert_event`), so a change and its record are stored together or
//! not at all. Every statement binds a scope, so no read or write reaches another scope's rows.

use crate::audit::insert_event;
use crate::{SqliteStore, err, sql};
use emza_application::audit::{AuditResult, NewAuditEvent};
use emza_application::ports::PortError;
use emza_application::settings::{
    SETTING_MAX_LAYERS, SETTING_MAX_LOCK_REASON_BYTES, SETTING_MAX_PAGE, SETTING_MAX_VALUE_BYTES,
    ScopeKind, ScopeRef, SetSetting, SettingAudit, SettingsPage, SettingsRepository, StoredSetting,
    check_setting_key,
};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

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

const COLUMNS: &str =
    "scope_kind, scope_id, key, value_json, version, locked, lock_reason, updated_ms";

fn from_row(r: &Row<'_>) -> rusqlite::Result<StoredSetting> {
    let kind: String = r.get(0)?;
    let id: String = r.get(1)?;
    let version: i64 = r.get(4)?;
    let locked: i64 = r.get(5)?;
    let scope = ScopeKind::parse(&kind)
        .and_then(|k| ScopeRef::new(k, &id).ok())
        .ok_or(rusqlite::Error::InvalidQuery)?;
    Ok(StoredSetting {
        scope,
        key: r.get(2)?,
        value_json: r.get(3)?,
        version: u64::try_from(version).map_err(|_| rusqlite::Error::InvalidQuery)?,
        locked: locked == 1,
        lock_reason: r.get(6)?,
        updated_ms: r.get(7)?,
    })
}

fn read_one(
    conn: &Connection,
    scope: &ScopeRef,
    key: &str,
) -> Result<Option<StoredSetting>, PortError> {
    conn.query_row(
        &format!(
            "SELECT {COLUMNS} FROM setting_value
              WHERE scope_kind = ?1 AND scope_id = ?2 AND key = ?3"
        ),
        params![scope.kind().as_str(), scope.id(), key],
        from_row,
    )
    .optional()
    .map_err(sql)
}

/// The audit scope string of a settings change: it names the scope, so a read of one scope's
/// audit never shows another's.
fn audit_scope(scope: &ScopeRef) -> String {
    format!("settings:{}:{}", scope.kind().as_str(), scope.id())
}

fn audit_event(scope: &ScopeRef, key: &str, action: &str, audit: &SettingAudit) -> NewAuditEvent {
    NewAuditEvent {
        actor: audit.actor.clone(),
        scope: audit_scope(scope),
        action: action.to_owned(),
        resource: key.to_owned(),
        result: AuditResult::Allowed,
        before_json: audit.before_json.clone(),
        after_json: audit.after_json.clone(),
        correlation_id: audit.correlation_id.clone(),
    }
}

fn check_value(write: &SetSetting) -> Result<(), PortError> {
    check_setting_key(&write.key)?;
    if write.value_json.len() > SETTING_MAX_VALUE_BYTES || write.value_json.contains('\0') {
        return Err(invalid("setting value is too large or has a NUL"));
    }
    match (&write.lock_reason, write.locked) {
        (Some(_), false) => return Err(invalid("a lock reason needs a lock")),
        (Some(reason), true)
            if reason.len() > SETTING_MAX_LOCK_REASON_BYTES || reason.contains('\0') =>
        {
            return Err(invalid("lock reason is too long"));
        }
        _ => {}
    }
    Ok(())
}

impl SettingsRepository for SqliteStore {
    fn get(&self, scope: &ScopeRef, key: &str) -> Result<Option<StoredSetting>, PortError> {
        check_setting_key(key)?;
        read_one(&self.conn, scope, key)
    }

    fn layers(&self, key: &str, scopes: &[ScopeRef]) -> Result<Vec<StoredSetting>, PortError> {
        check_setting_key(key)?;
        if scopes.len() > SETTING_MAX_LAYERS {
            return Err(invalid("too many scopes"));
        }
        let mut found = Vec::new();
        for scope in scopes {
            if let Some(s) = read_one(&self.conn, scope, key)? {
                found.push(s);
            }
        }
        Ok(found)
    }

    fn set(&mut self, write: &SetSetting) -> Result<StoredSetting, PortError> {
        check_value(write)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let current = read_one(&tx, &write.scope, &write.key)?.map(|s| s.version);
        let version = match current {
            None if write.expected_version == 0 => {
                tx.execute(
                    "INSERT INTO setting_value(scope_kind, scope_id, key, value_json, version,
                                               locked, lock_reason, updated_ms)
                     VALUES (?1, ?2, ?3, ?4, 1, ?5, ?6, ?7)",
                    params![
                        write.scope.kind().as_str(),
                        write.scope.id(),
                        write.key,
                        write.value_json,
                        write.locked,
                        write.lock_reason,
                        now
                    ],
                )
                .map_err(sql)?;
                1
            }
            Some(v) if v == write.expected_version => {
                tx.execute(
                    "UPDATE setting_value
                        SET value_json = ?4, version = version + 1, locked = ?5,
                            lock_reason = ?6, updated_ms = ?7
                      WHERE scope_kind = ?1 AND scope_id = ?2 AND key = ?3",
                    params![
                        write.scope.kind().as_str(),
                        write.scope.id(),
                        write.key,
                        write.value_json,
                        write.locked,
                        write.lock_reason,
                        now
                    ],
                )
                .map_err(sql)?;
                v + 1
            }
            other => return Err(stale(other.unwrap_or(0))),
        };
        insert_event(
            &tx,
            now,
            &audit_event(&write.scope, &write.key, "settings.set", &write.audit),
        )?;
        tx.commit().map_err(sql)?;
        Ok(StoredSetting {
            scope: write.scope.clone(),
            key: write.key.clone(),
            value_json: write.value_json.clone(),
            version,
            locked: write.locked,
            lock_reason: write.lock_reason.clone(),
            updated_ms: now,
        })
    }

    fn clear(
        &mut self,
        scope: &ScopeRef,
        key: &str,
        expected_version: u64,
        audit: &SettingAudit,
    ) -> Result<(), PortError> {
        check_setting_key(key)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        match read_one(&tx, scope, key)? {
            None => return Err(err("E_NOT_FOUND", "setting not found", false)),
            Some(s) if s.version != expected_version => return Err(stale(s.version)),
            Some(_) => {}
        }
        tx.execute(
            "DELETE FROM setting_value WHERE scope_kind = ?1 AND scope_id = ?2 AND key = ?3",
            params![scope.kind().as_str(), scope.id(), key],
        )
        .map_err(sql)?;
        insert_event(&tx, now, &audit_event(scope, key, "settings.clear", audit))?;
        tx.commit().map_err(sql)
    }

    fn list_page(
        &self,
        scope: &ScopeRef,
        after_key: Option<&str>,
        limit: u32,
    ) -> Result<SettingsPage, PortError> {
        if limit == 0 || limit > SETTING_MAX_PAGE {
            return Err(invalid("page size is out of range"));
        }
        let mut st = self
            .conn
            .prepare(&format!(
                "SELECT {COLUMNS} FROM setting_value
                  WHERE scope_kind = ?1 AND scope_id = ?2 AND key > ?3
                  ORDER BY key LIMIT ?4"
            ))
            .map_err(sql)?;
        let rows = st
            .query_map(
                params![
                    scope.kind().as_str(),
                    scope.id(),
                    after_key.unwrap_or(""),
                    i64::from(limit) + 1
                ],
                from_row,
            )
            .map_err(sql)?;
        let mut items = rows.collect::<Result<Vec<_>, _>>().map_err(sql)?;
        let more = items.len() > limit as usize;
        items.truncate(limit as usize);
        let next_after_key = if more {
            items.last().map(|s| s.key.clone())
        } else {
            None
        };
        Ok(SettingsPage {
            items,
            next_after_key,
        })
    }
}
