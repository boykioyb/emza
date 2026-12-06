//! Adapter of `emza_application::leader::LeaderRepository` on `bot_definition`, `membership` and
//! `project.primary_leader_membership_id` (schema v12, M3-T05, ADR-0032).
//!
//! The rules live in the schema (foreign keys, the partial unique index, the triggers of v12);
//! the checks here only give them clear error codes before a statement runs, and a trigger or
//! index that still fires is mapped to the same codes, so a writer that bypasses a check meets
//! the same answer.

use crate::{SqliteStore, err, map_err, sql};
use emza_application::leader::{
    BOT_MAX_FIELD_BYTES, BOT_MAX_NAME_BYTES, BotDefinition, BotFields, LeaderRepository,
    MEMBERSHIP_MAX_PAGE, Membership, MembershipPage, NewBotDefinition, NewMembership,
    PrimaryLeader, ROLE_LEADER, SoloLeaderUpsert, check_leader_id,
};
use emza_application::ports::PortError;
use emza_domain::ids::ProjectId;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, ffi, params};

fn invalid(message: &str) -> PortError {
    err("E_INVALID_INPUT", message, false)
}

fn not_found(what: &str) -> PortError {
    err("E_NOT_FOUND", &format!("{what} not found"), false)
}

fn stale(current: u64) -> PortError {
    err(
        "E_STALE_VERSION",
        &format!("stored version is {current}"),
        false,
    )
}

fn invalid_leader() -> PortError {
    err(
        "E_INVALID_LEADER",
        "membership is not a leader of this project",
        false,
    )
}

fn leader_exists() -> PortError {
    err(
        "E_LEADER_EXISTS",
        "the project has a leader membership already",
        false,
    )
}

fn corrupt() -> rusqlite::Error {
    rusqlite::Error::InvalidQuery
}

fn check_text(name: &str, text: &str, max: usize, required: bool) -> Result<(), PortError> {
    if (required && text.trim().is_empty())
        || text.len() > max
        || text.chars().any(char::is_control)
    {
        return Err(invalid(&format!(
            "{name} is empty, too long or has a control character"
        )));
    }
    Ok(())
}

fn check_fields(f: &BotFields) -> Result<(), PortError> {
    check_text("bot name", &f.name, BOT_MAX_NAME_BYTES, true)?;
    let provider_ok = !f.provider.is_empty()
        && f.provider.len() <= BOT_MAX_FIELD_BYTES
        && f.provider
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !provider_ok {
        return Err(invalid("provider is not lowercase kebab-case"));
    }
    if let Some(m) = &f.default_model {
        check_text("default model", m, BOT_MAX_FIELD_BYTES, true)?;
    }
    if let Some(a) = &f.avatar_key {
        check_text("avatar key", a, BOT_MAX_FIELD_BYTES, true)?;
    }
    Ok(())
}

const BOT_COLUMNS: &str = "id, name, provider, default_model, avatar_key, version";

fn bot_from_row(r: &Row<'_>) -> rusqlite::Result<BotDefinition> {
    let version: i64 = r.get(5)?;
    Ok(BotDefinition {
        id: r.get(0)?,
        fields: BotFields {
            name: r.get(1)?,
            provider: r.get(2)?,
            default_model: r.get(3)?,
            avatar_key: r.get(4)?,
        },
        version: u64::try_from(version).map_err(|_| corrupt())?,
    })
}

const MEMBERSHIP_COLUMNS: &str = "id, project_id, bot_definition_id, account_id, role, created_ms";

fn membership_from_row(r: &Row<'_>) -> rusqlite::Result<Membership> {
    let project: String = r.get(1)?;
    Ok(Membership {
        id: r.get(0)?,
        project: ProjectId::parse(&project).map_err(|_| corrupt())?,
        bot_definition_id: r.get(2)?,
        account_id: r.get(3)?,
        role: r.get(4)?,
        created_ms: r.get(5)?,
    })
}

fn read_bot(conn: &Connection, id: &str) -> Result<Option<BotDefinition>, PortError> {
    conn.query_row(
        &format!("SELECT {BOT_COLUMNS} FROM bot_definition WHERE id = ?1"),
        [id],
        bot_from_row,
    )
    .optional()
    .map_err(sql)
}

fn read_membership(conn: &Connection, id: &str) -> Result<Option<Membership>, PortError> {
    conn.query_row(
        &format!("SELECT {MEMBERSHIP_COLUMNS} FROM membership WHERE id = ?1"),
        [id],
        membership_from_row,
    )
    .optional()
    .map_err(sql)
}

/// A statement that touches `membership` or `project`: the codes of the v12 rules.
fn leader_rule_err(e: rusqlite::Error) -> PortError {
    if let rusqlite::Error::SqliteFailure(f, _) = &e {
        match f.extended_code {
            ffi::SQLITE_CONSTRAINT_TRIGGER => return invalid_leader(),
            ffi::SQLITE_CONSTRAINT_UNIQUE => return leader_exists(),
            _ => {}
        }
    }
    map_err(e, "E_ALREADY_EXISTS")
}

impl LeaderRepository for SqliteStore {
    fn create_bot_definition(
        &mut self,
        new: &NewBotDefinition,
    ) -> Result<BotDefinition, PortError> {
        check_leader_id(&new.id)?;
        check_fields(&new.fields)?;
        self.conn
            .execute(
                "INSERT INTO bot_definition(id, name, provider, default_model, avatar_key, version)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1)",
                params![
                    new.id,
                    new.fields.name,
                    new.fields.provider,
                    new.fields.default_model,
                    new.fields.avatar_key
                ],
            )
            .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
        Ok(BotDefinition {
            id: new.id.clone(),
            fields: new.fields.clone(),
            version: 1,
        })
    }

    fn get_bot_definition(&self, id: &str) -> Result<Option<BotDefinition>, PortError> {
        check_leader_id(id)?;
        read_bot(&self.conn, id)
    }

    fn replace_bot_definition(
        &mut self,
        id: &str,
        expected_version: u64,
        fields: &BotFields,
    ) -> Result<BotDefinition, PortError> {
        check_leader_id(id)?;
        check_fields(fields)?;
        let expected = i64::try_from(expected_version).unwrap_or(-1);
        let changed = self
            .conn
            .execute(
                "UPDATE bot_definition
                    SET name = ?3, provider = ?4, default_model = ?5, avatar_key = ?6,
                        version = version + 1
                  WHERE id = ?1 AND version = ?2",
                params![
                    id,
                    expected,
                    fields.name,
                    fields.provider,
                    fields.default_model,
                    fields.avatar_key
                ],
            )
            .map_err(sql)?;
        match (changed, read_bot(&self.conn, id)?) {
            (1, Some(b)) => Ok(b),
            (_, None) => Err(not_found("bot definition")),
            (_, Some(b)) => Err(stale(b.version)),
        }
    }

    fn create_membership(&mut self, new: &NewMembership) -> Result<Membership, PortError> {
        check_leader_id(&new.id)?;
        check_leader_id(&new.bot_definition_id)?;
        check_text("role", &new.role, 32, true)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        if new.role == ROLE_LEADER {
            let has: i64 = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM membership
                                    WHERE project_id = ?1 AND role = 'leader')",
                    [new.project.as_str()],
                    |r| r.get(0),
                )
                .map_err(sql)?;
            if has == 1 {
                return Err(leader_exists());
            }
        }
        tx.execute(
            "INSERT INTO membership(id, project_id, bot_definition_id, account_id, role,
                                    created_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                new.id,
                new.project.as_str(),
                new.bot_definition_id,
                new.account_id,
                new.role,
                now
            ],
        )
        .map_err(leader_rule_err)?;
        tx.commit().map_err(sql)?;
        Ok(Membership {
            id: new.id.clone(),
            project: new.project.clone(),
            bot_definition_id: new.bot_definition_id.clone(),
            account_id: new.account_id.clone(),
            role: new.role.clone(),
            created_ms: now,
        })
    }

    fn get_membership(&self, id: &str) -> Result<Option<Membership>, PortError> {
        check_leader_id(id)?;
        read_membership(&self.conn, id)
    }

    fn list_memberships(
        &self,
        project: &ProjectId,
        after: Option<(i64, &str)>,
        limit: u32,
    ) -> Result<MembershipPage, PortError> {
        if limit == 0 || limit > MEMBERSHIP_MAX_PAGE {
            return Err(invalid("page size is out of range"));
        }
        let (after_ms, after_id) = after.unwrap_or((i64::MIN, ""));
        let mut items = self
            .conn
            .prepare(&format!(
                "SELECT {MEMBERSHIP_COLUMNS} FROM membership
                  WHERE project_id = ?1 AND (created_ms, id) > (?2, ?3)
                  ORDER BY created_ms, id LIMIT ?4"
            ))
            .map_err(sql)?
            .query_map(
                params![project.as_str(), after_ms, after_id, i64::from(limit) + 1],
                membership_from_row,
            )
            .map_err(sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql)?;
        let more = items.len() > limit as usize;
        items.truncate(limit as usize);
        let next_after = if more {
            items.last().map(|m| (m.created_ms, m.id.clone()))
        } else {
            None
        };
        Ok(MembershipPage { items, next_after })
    }

    fn set_membership_account(
        &mut self,
        membership: &str,
        account_id: Option<&str>,
    ) -> Result<Membership, PortError> {
        check_leader_id(membership)?;
        let changed = self
            .conn
            .execute(
                "UPDATE membership SET account_id = ?2 WHERE id = ?1",
                params![membership, account_id],
            )
            .map_err(|e| match &e {
                // The account does not exist: the only foreign key this statement can break.
                rusqlite::Error::SqliteFailure(f, _)
                    if f.extended_code == ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
                {
                    not_found("account")
                }
                _ => sql(e),
            })?;
        if changed == 0 {
            return Err(not_found("membership"));
        }
        read_membership(&self.conn, membership)?.ok_or_else(|| not_found("membership"))
    }

    fn set_primary_leader(
        &mut self,
        project: &ProjectId,
        membership: Option<&str>,
    ) -> Result<(), PortError> {
        if let Some(m) = membership {
            check_leader_id(m)?;
        }
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        if let Some(m) = membership {
            let found = read_membership(&tx, m)?.ok_or_else(|| not_found("membership"))?;
            if found.project != *project || found.role != ROLE_LEADER {
                return Err(invalid_leader());
            }
        }
        let changed = tx
            .execute(
                "UPDATE project SET primary_leader_membership_id = ?2 WHERE id = ?1",
                params![project.as_str(), membership],
            )
            .map_err(leader_rule_err)?;
        if changed == 0 {
            return Err(not_found("project"));
        }
        tx.commit().map_err(sql)
    }

    fn primary_leader(&self, project: &ProjectId) -> Result<Option<PrimaryLeader>, PortError> {
        let id: Option<Option<String>> = self
            .conn
            .query_row(
                "SELECT primary_leader_membership_id FROM project WHERE id = ?1",
                [project.as_str()],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        let Some(Some(id)) = id else {
            return Ok(None);
        };
        let membership =
            read_membership(&self.conn, &id)?.ok_or_else(|| not_found("membership"))?;
        let bot = read_bot(&self.conn, &membership.bot_definition_id)?
            .ok_or_else(|| not_found("bot definition"))?;
        Ok(Some(PrimaryLeader { membership, bot }))
    }

    fn put_solo_leader(&mut self, upsert: &SoloLeaderUpsert) -> Result<PrimaryLeader, PortError> {
        check_leader_id(&upsert.bot_definition_id)?;
        check_leader_id(&upsert.membership_id)?;
        check_fields(&upsert.fields)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        let project_exists: i64 = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM project WHERE id = ?1)",
                [upsert.project.as_str()],
                |r| r.get(0),
            )
            .map_err(sql)?;
        if project_exists == 0 {
            return Err(not_found("project"));
        }
        let current_id: Option<String> = tx
            .query_row(
                "SELECT primary_leader_membership_id FROM project WHERE id = ?1",
                [upsert.project.as_str()],
                |r| r.get(0),
            )
            .map_err(sql)?;

        let (membership, bot) = if let Some(current_id) = current_id {
            let membership =
                read_membership(&tx, &current_id)?.ok_or_else(|| not_found("membership"))?;
            let bot = read_bot(&tx, &membership.bot_definition_id)?
                .ok_or_else(|| not_found("bot definition"))?;
            if upsert.expected_bot_version != Some(bot.version) {
                return Err(stale(bot.version));
            }
            let expected = i64::try_from(bot.version).unwrap_or(-1);
            let changed = tx
                .execute(
                    "UPDATE bot_definition
                        SET name = ?3, provider = ?4, default_model = ?5, avatar_key = ?6,
                            version = version + 1
                      WHERE id = ?1 AND version = ?2",
                    params![
                        membership.bot_definition_id,
                        expected,
                        upsert.fields.name,
                        upsert.fields.provider,
                        upsert.fields.default_model,
                        upsert.fields.avatar_key
                    ],
                )
                .map_err(sql)?;
            if changed != 1 {
                return Err(stale(bot.version));
            }
            tx.execute(
                "UPDATE membership SET account_id = ?2 WHERE id = ?1",
                params![current_id, upsert.account_id],
            )
            .map_err(|e| match &e {
                rusqlite::Error::SqliteFailure(f, _)
                    if f.extended_code == ffi::SQLITE_CONSTRAINT_FOREIGNKEY =>
                {
                    not_found("account")
                }
                _ => sql(e),
            })?;
            let membership =
                read_membership(&tx, &current_id)?.ok_or_else(|| not_found("membership"))?;
            let bot = read_bot(&tx, &membership.bot_definition_id)?
                .ok_or_else(|| not_found("bot definition"))?;
            (membership, bot)
        } else {
            if upsert.expected_bot_version.is_some() {
                return Err(stale(0));
            }
            tx.execute(
                "INSERT INTO bot_definition(id, name, provider, default_model, avatar_key, version)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1)",
                params![
                    upsert.bot_definition_id,
                    upsert.fields.name,
                    upsert.fields.provider,
                    upsert.fields.default_model,
                    upsert.fields.avatar_key
                ],
            )
            .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
            tx.execute(
                "INSERT INTO membership(id, project_id, bot_definition_id, account_id, role,
                                        created_ms)
                 VALUES (?1, ?2, ?3, ?4, 'leader', ?5)",
                params![
                    upsert.membership_id,
                    upsert.project.as_str(),
                    upsert.bot_definition_id,
                    upsert.account_id,
                    now
                ],
            )
            .map_err(leader_rule_err)?;
            tx.execute(
                "UPDATE project SET primary_leader_membership_id = ?2 WHERE id = ?1",
                params![upsert.project.as_str(), upsert.membership_id],
            )
            .map_err(leader_rule_err)?;
            (
                Membership {
                    id: upsert.membership_id.clone(),
                    project: upsert.project.clone(),
                    bot_definition_id: upsert.bot_definition_id.clone(),
                    account_id: upsert.account_id.clone(),
                    role: ROLE_LEADER.to_owned(),
                    created_ms: now,
                },
                BotDefinition {
                    id: upsert.bot_definition_id.clone(),
                    fields: upsert.fields.clone(),
                    version: 1,
                },
            )
        };
        tx.commit().map_err(sql)?;
        Ok(PrimaryLeader { membership, bot })
    }
}
