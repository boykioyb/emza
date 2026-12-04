//! Adapter of `emza_application::account::AccountRepository` on `account` and `account_model`
//! (schema v11, M3-T04, ADR-0031).
//!
//! Nothing here reads or writes credential content: the store holds references (see the port).
//! Creating and removing an account append their `audit_event` row in the same transaction; the
//! row carries the provider and the mode, never the label (a label may be an e-mail address).

use crate::audit::insert_event;
use crate::{SqliteStore, err, map_err, sql};
use emza_application::account::{
    ACCOUNT_MAX_LABEL_BYTES, ACCOUNT_MAX_MODELS, ACCOUNT_MAX_PAGE, ACCOUNT_MAX_PROVIDER_BYTES,
    ACCOUNT_MODEL_MAX_PAGE, Account, AccountAudit, AccountMode, AccountModel, AccountModelPage,
    AccountPage, AccountRepository, AccountStatus, NewAccount, check_account_id, check_profile_ref,
};
use emza_application::audit::{AuditResult, NewAuditEvent};
use emza_application::ports::PortError;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, ffi, params};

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

fn in_use() -> PortError {
    err(
        "E_ACCOUNT_IN_USE",
        "a membership still uses this account",
        false,
    )
}

const COLUMNS: &str =
    "id, provider, label, mode, profile_ref, status, status_checked_ms, created_ms, version";

fn from_row(r: &Row<'_>) -> rusqlite::Result<Account> {
    let mode: String = r.get(3)?;
    let status: String = r.get(5)?;
    let version: i64 = r.get(8)?;
    Ok(Account {
        id: r.get(0)?,
        provider: r.get(1)?,
        label: r.get(2)?,
        mode: AccountMode::parse(&mode).ok_or(rusqlite::Error::InvalidQuery)?,
        profile_ref: r.get(4)?,
        status: AccountStatus::parse(&status).ok_or(rusqlite::Error::InvalidQuery)?,
        status_checked_ms: r.get(6)?,
        created_ms: r.get(7)?,
        version: u64::try_from(version).map_err(|_| rusqlite::Error::InvalidQuery)?,
    })
}

fn read(conn: &Connection, id: &str) -> Result<Option<Account>, PortError> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM account WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()
    .map_err(sql)
}

fn check_text(name: &str, text: &str, max: usize, required: bool) -> Result<(), PortError> {
    if (required && text.is_empty()) || text.len() > max || text.chars().any(char::is_control) {
        return Err(invalid(&format!(
            "account {name} is empty, too long or has a control character"
        )));
    }
    Ok(())
}

fn check_provider(provider: &str) -> Result<(), PortError> {
    let ok = !provider.is_empty()
        && provider.len() <= ACCOUNT_MAX_PROVIDER_BYTES
        && provider
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if ok {
        Ok(())
    } else {
        Err(invalid("provider is not lowercase kebab-case"))
    }
}

fn audit_event(id: &str, action: &str, who: &AccountAudit, after: Option<String>) -> NewAuditEvent {
    NewAuditEvent {
        actor: who.actor.clone(),
        scope: format!("account:{id}"),
        action: format!("account.{action}"),
        resource: id.to_owned(),
        result: AuditResult::Allowed,
        before_json: None,
        after_json: after,
        correlation_id: who.correlation_id.clone(),
    }
}

impl AccountRepository for SqliteStore {
    fn create_account(
        &mut self,
        new: &NewAccount,
        audit: &AccountAudit,
    ) -> Result<Account, PortError> {
        check_account_id(&new.id)?;
        check_provider(&new.provider)?;
        check_text("label", &new.label, ACCOUNT_MAX_LABEL_BYTES, false)?;
        check_profile_ref(&new.profile_ref)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        tx.execute(
            "INSERT INTO account(id, provider, label, mode, profile_ref, status,
                                 status_checked_ms, created_ms, version)
             VALUES (?1, ?2, ?3, ?4, ?5, 'unknown', NULL, ?6, 1)",
            params![
                new.id,
                new.provider,
                new.label,
                new.mode.as_str(),
                new.profile_ref,
                now
            ],
        )
        .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
        // Provider and mode are checked characters: no escaping is needed, and the label stays out.
        let after = format!(
            "{{\"provider\":\"{}\",\"mode\":\"{}\"}}",
            new.provider,
            new.mode.as_str()
        );
        insert_event(
            &tx,
            now,
            &audit_event(&new.id, "create", audit, Some(after)),
        )?;
        tx.commit().map_err(sql)?;
        Ok(Account {
            id: new.id.clone(),
            provider: new.provider.clone(),
            label: new.label.clone(),
            mode: new.mode,
            profile_ref: new.profile_ref.clone(),
            status: AccountStatus::Unknown,
            status_checked_ms: None,
            created_ms: now,
            version: 1,
        })
    }

    fn get_account(&self, id: &str) -> Result<Option<Account>, PortError> {
        check_account_id(id)?;
        read(&self.conn, id)
    }

    fn list_accounts(&self, after_id: Option<&str>, limit: u32) -> Result<AccountPage, PortError> {
        if limit == 0 || limit > ACCOUNT_MAX_PAGE {
            return Err(invalid("page size is out of range"));
        }
        let mut items = self
            .conn
            .prepare(&format!(
                "SELECT {COLUMNS} FROM account WHERE id > ?1 ORDER BY id LIMIT ?2"
            ))
            .map_err(sql)?
            .query_map(
                params![after_id.unwrap_or(""), i64::from(limit) + 1],
                from_row,
            )
            .map_err(sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql)?;
        let more = items.len() > limit as usize;
        items.truncate(limit as usize);
        let next_after_id = if more {
            items.last().map(|a| a.id.clone())
        } else {
            None
        };
        Ok(AccountPage {
            items,
            next_after_id,
        })
    }

    fn set_account_status(
        &mut self,
        id: &str,
        expected_version: u64,
        status: AccountStatus,
        checked_ms: i64,
    ) -> Result<Account, PortError> {
        check_account_id(id)?;
        let expected = i64::try_from(expected_version).unwrap_or(-1);
        let changed = self
            .conn
            .execute(
                "UPDATE account SET status = ?3, status_checked_ms = ?4, version = version + 1
                  WHERE id = ?1 AND version = ?2",
                params![id, expected, status.as_str(), checked_ms],
            )
            .map_err(sql)?;
        match (changed, read(&self.conn, id)?) {
            (1, Some(a)) => Ok(a),
            (_, None) => Err(err("E_NOT_FOUND", "account not found", false)),
            (_, Some(a)) => Err(stale(a.version)),
        }
    }

    fn remove_account(
        &mut self,
        id: &str,
        expected_version: u64,
        audit: &AccountAudit,
    ) -> Result<(), PortError> {
        check_account_id(id)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let Some(account) = read(&tx, id)? else {
            return Err(err("E_NOT_FOUND", "account not found", false));
        };
        if account.version != expected_version {
            return Err(stale(account.version));
        }
        let used: i64 = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM membership WHERE account_id = ?1)",
                [id],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if used == 1 {
            return Err(in_use());
        }
        // The foreign key is the backstop of the check above: no cascade reaches a membership.
        tx.execute("DELETE FROM account WHERE id = ?1", [id])
            .map_err(|e| match &e {
                rusqlite::Error::SqliteFailure(f, _)
                    if f.extended_code == ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
                {
                    in_use()
                }
                _ => sql(e),
            })?;
        let before = format!(
            "{{\"provider\":\"{}\",\"mode\":\"{}\"}}",
            account.provider,
            account.mode.as_str()
        );
        let mut event = audit_event(id, "remove", audit, None);
        event.before_json = Some(before);
        insert_event(&tx, now, &event)?;
        tx.commit().map_err(sql)
    }

    fn replace_models(&mut self, id: &str, models: &[AccountModel]) -> Result<(), PortError> {
        check_account_id(id)?;
        if models.len() > ACCOUNT_MAX_MODELS {
            return Err(invalid("too many models"));
        }
        for m in models {
            if m.account_id != id {
                return Err(invalid("model names another account"));
            }
            check_text("model id", &m.model_id, 128, true)?;
            check_text("model source", &m.source, 64, true)?;
            check_text("entitlement", &m.entitlement, 64, true)?;
            if let Some(note) = &m.billing_note {
                check_text("billing note", note, 256, false)?;
            }
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        if read(&tx, id)?.is_none() {
            return Err(err("E_NOT_FOUND", "account not found", false));
        }
        tx.execute("DELETE FROM account_model WHERE account_id = ?1", [id])
            .map_err(sql)?;
        for m in models {
            tx.execute(
                "INSERT INTO account_model(account_id, model_id, source, fetched_ms, entitlement,
                                           billing_note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    id,
                    m.model_id,
                    m.source,
                    m.fetched_ms,
                    m.entitlement,
                    m.billing_note
                ],
            )
            .map_err(|e| map_err(e, "E_INVALID_INPUT"))?;
        }
        tx.commit().map_err(sql)
    }

    fn list_models(
        &self,
        id: &str,
        after_model_id: Option<&str>,
        limit: u32,
    ) -> Result<AccountModelPage, PortError> {
        check_account_id(id)?;
        if limit == 0 || limit > ACCOUNT_MODEL_MAX_PAGE {
            return Err(invalid("page size is out of range"));
        }
        let mut items = self
            .conn
            .prepare(
                "SELECT account_id, model_id, source, fetched_ms, entitlement, billing_note
                   FROM account_model WHERE account_id = ?1 AND model_id > ?2
                  ORDER BY model_id LIMIT ?3",
            )
            .map_err(sql)?
            .query_map(
                params![id, after_model_id.unwrap_or(""), i64::from(limit) + 1],
                |r| {
                    Ok(AccountModel {
                        account_id: r.get(0)?,
                        model_id: r.get(1)?,
                        source: r.get(2)?,
                        fetched_ms: r.get(3)?,
                        entitlement: r.get(4)?,
                        billing_note: r.get(5)?,
                    })
                },
            )
            .map_err(sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql)?;
        let more = items.len() > limit as usize;
        items.truncate(limit as usize);
        let next_after_model_id = if more {
            items.last().map(|m| m.model_id.clone())
        } else {
            None
        };
        Ok(AccountModelPage {
            items,
            next_after_model_id,
        })
    }
}
