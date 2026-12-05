//! Adapter of `emza_application::goal::GoalRepository` on `goal` (schema v14, M4-T02).
//!
//! Every mutation is compare-and-swapped and audited in one transaction. Audit payloads contain
//! status/version/scope metadata only: never the original request or contract text, which may
//! contain sensitive business information.

use crate::audit::insert_event;
use crate::{SqliteStore, err, map_err, sql};
use emza_application::audit::{AuditResult, NewAuditEvent};
use emza_application::goal::{
    GOAL_MAX_CONTRACT_BYTES, GOAL_MAX_PAGE, GOAL_MAX_REQUEST_BYTES, GOAL_MAX_TITLE_BYTES, Goal,
    GoalAudit, GoalPage, GoalRepository, GoalStatus, NewGoal, check_goal_id, check_goal_text,
};
use emza_application::ports::PortError;
use emza_domain::ids::{ProjectId, ThreadId};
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

const COLUMNS: &str = "id, project_id, thread_id, title, original_request, contract_json, status,
                       version, created_ms, updated_ms";

fn from_row(r: &Row<'_>) -> rusqlite::Result<Goal> {
    let project: String = r.get(1)?;
    let thread: Option<String> = r.get(2)?;
    let status: String = r.get(6)?;
    let version: i64 = r.get(7)?;
    Ok(Goal {
        id: r.get(0)?,
        project: ProjectId::parse(&project).map_err(|_| rusqlite::Error::InvalidQuery)?,
        thread: thread
            .map(|id| ThreadId::parse(&id))
            .transpose()
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
        title: r.get(3)?,
        original_request: r.get(4)?,
        contract_json: r.get(5)?,
        status: GoalStatus::parse(&status).ok_or(rusqlite::Error::InvalidQuery)?,
        version: u64::try_from(version).map_err(|_| rusqlite::Error::InvalidQuery)?,
        created_ms: r.get(8)?,
        updated_ms: r.get(9)?,
    })
}

fn read(conn: &Connection, id: &str) -> Result<Option<Goal>, PortError> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM goal WHERE id = ?1"),
        [id],
        from_row,
    )
    .optional()
    .map_err(sql)
}

fn check_new(new: &NewGoal) -> Result<(), PortError> {
    check_goal_id(&new.id)?;
    check_goal_text("title", &new.title, GOAL_MAX_TITLE_BYTES)?;
    check_goal_text(
        "original request",
        &new.original_request,
        GOAL_MAX_REQUEST_BYTES,
    )?;
    check_goal_text("contract", &new.contract_json, GOAL_MAX_CONTRACT_BYTES)?;
    Ok(())
}

fn audit_event(id: &str, action: &str, audit: &GoalAudit, after: String) -> NewAuditEvent {
    NewAuditEvent {
        actor: audit.actor.clone(),
        scope: format!("goal:{id}"),
        action: format!("goal.{action}"),
        resource: id.to_owned(),
        result: AuditResult::Allowed,
        before_json: None,
        after_json: Some(after),
        correlation_id: audit.correlation_id.clone(),
    }
}

fn update(
    store: &mut SqliteStore,
    id: &str,
    expected_version: u64,
    sql_update: &str,
    values: Vec<rusqlite::types::Value>,
    action: &str,
    audit: &GoalAudit,
) -> Result<Goal, PortError> {
    check_goal_id(id)?;
    let now = store.clock.now_ms();
    let tx = store
        .conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql)?;
    let Some(existing) = read(&tx, id)? else {
        return Err(err("E_NOT_FOUND", "goal not found", false));
    };
    if existing.version != expected_version {
        return Err(stale(existing.version));
    }
    let expected = i64::try_from(expected_version).unwrap_or(-1);
    let mut params = vec![rusqlite::types::Value::from(id.to_owned())];
    params.push(rusqlite::types::Value::from(expected));
    params.extend(values);
    params.push(rusqlite::types::Value::from(now));
    let changed = tx
        .execute(sql_update, rusqlite::params_from_iter(params))
        .map_err(sql)?;
    if changed != 1 {
        return Err(err("E_STORAGE", "goal update did not apply", false));
    }
    let after = format!("{{\"version\":{}}}", expected_version + 1);
    insert_event(&tx, now, &audit_event(id, action, audit, after))?;
    tx.commit().map_err(sql)?;
    read(&store.conn, id)?.ok_or_else(|| err("E_NOT_FOUND", "goal not found", false))
}

impl GoalRepository for SqliteStore {
    fn create_goal(&mut self, new: &NewGoal, audit: &GoalAudit) -> Result<Goal, PortError> {
        check_new(new)?;
        let now = self.clock.now_ms();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sql)?;
        tx.execute(
            "INSERT INTO goal(id, project_id, thread_id, title, original_request, contract_json,
                              status, version, created_ms, updated_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'draft', 1, ?7, ?7)",
            params![
                new.id,
                new.project.as_str(),
                new.thread.as_ref().map(ThreadId::as_str),
                new.title,
                new.original_request,
                new.contract_json,
                now
            ],
        )
        .map_err(|e| map_err(e, "E_ALREADY_EXISTS"))?;
        let after = format!(
            "{{\"project\":\"{}\",\"status\":\"draft\",\"version\":1}}",
            new.project.as_str()
        );
        insert_event(&tx, now, &audit_event(&new.id, "create", audit, after))?;
        tx.commit().map_err(sql)?;
        read(&self.conn, &new.id)?.ok_or_else(|| err("E_STORAGE", "goal insert missing", false))
    }

    fn get_goal(&self, id: &str) -> Result<Option<Goal>, PortError> {
        check_goal_id(id)?;
        read(&self.conn, id)
    }

    fn list_goals(
        &self,
        project: &ProjectId,
        after_id: Option<&str>,
        limit: u32,
    ) -> Result<GoalPage, PortError> {
        if limit == 0 || limit > GOAL_MAX_PAGE {
            return Err(invalid("page size is out of range"));
        }
        let mut items = self
            .conn
            .prepare(&format!(
                "SELECT {COLUMNS} FROM goal WHERE project_id = ?1 AND id > ?2 ORDER BY id LIMIT ?3"
            ))
            .map_err(sql)?
            .query_map(
                params![
                    project.as_str(),
                    after_id.unwrap_or(""),
                    i64::from(limit) + 1
                ],
                from_row,
            )
            .map_err(sql)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(sql)?;
        let more = items.len() > limit as usize;
        items.truncate(limit as usize);
        let next_after_id = if more {
            items.last().map(|goal| goal.id.clone())
        } else {
            None
        };
        Ok(GoalPage {
            items,
            next_after_id,
        })
    }

    fn revise_goal(
        &mut self,
        id: &str,
        expected_version: u64,
        title: &str,
        contract_json: &str,
        audit: &GoalAudit,
    ) -> Result<Goal, PortError> {
        check_goal_text("title", title, GOAL_MAX_TITLE_BYTES)?;
        check_goal_text("contract", contract_json, GOAL_MAX_CONTRACT_BYTES)?;
        update(
            self,
            id,
            expected_version,
            "UPDATE goal SET title = ?3, contract_json = ?4, version = version + 1,
                    updated_ms = ?5 WHERE id = ?1 AND version = ?2",
            vec![
                rusqlite::types::Value::from(title.to_owned()),
                rusqlite::types::Value::from(contract_json.to_owned()),
            ],
            "revise",
            audit,
        )
    }

    fn set_goal_status(
        &mut self,
        id: &str,
        expected_version: u64,
        status: GoalStatus,
        audit: &GoalAudit,
    ) -> Result<Goal, PortError> {
        update(
            self,
            id,
            expected_version,
            "UPDATE goal SET status = ?3, version = version + 1, updated_ms = ?4
              WHERE id = ?1 AND version = ?2",
            vec![rusqlite::types::Value::from(status.as_str().to_owned())],
            "status",
            audit,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Clock;
    use emza_application::audit::AuditLog;
    use emza_domain::ids::ProjectId;

    struct Fixed;
    impl Clock for Fixed {
        fn now_ms(&self) -> i64 {
            42
        }
    }

    fn store() -> SqliteStore {
        SqliteStore::open_in_memory(Box::new(Fixed)).expect("store")
    }

    fn audit() -> GoalAudit {
        GoalAudit {
            actor: "user-1".to_owned(),
            correlation_id: Some("corr-goal".to_owned()),
        }
    }

    fn new_goal(id: &str) -> NewGoal {
        NewGoal {
            id: id.to_owned(),
            project: ProjectId::parse("p-default").expect("project"),
            thread: None,
            title: "Ship governance".to_owned(),
            original_request: "original".to_owned(),
            contract_json: "{\"acceptance\":[]}".to_owned(),
        }
    }

    #[test]
    fn goal_create_read_list_revise_status_and_audit_are_transactional() {
        let mut store = store();
        let created = store
            .create_goal(&new_goal("g-1"), &audit())
            .expect("create");
        assert_eq!(created.status, GoalStatus::Draft);
        assert_eq!(created.version, 1);
        assert!(store.get_goal("g-1").expect("get").is_some());
        assert_eq!(
            store
                .list_goals(&created.project, None, 10)
                .expect("list")
                .items
                .len(),
            1
        );

        let revised = store
            .revise_goal(
                "g-1",
                1,
                "Ship workforce",
                "{\"acceptance\":[\"two tasks\"]}",
                &audit(),
            )
            .expect("revise");
        assert_eq!(revised.version, 2);
        assert_eq!(revised.original_request, "original");
        assert_eq!(
            store
                .revise_goal("g-1", 1, "stale", "{}", &audit())
                .expect_err("stale")
                .code,
            "E_STALE_VERSION"
        );
        let verified = store
            .set_goal_status("g-1", 2, GoalStatus::Verified, &audit())
            .expect("status");
        assert_eq!(verified.status, GoalStatus::Verified);
        assert_eq!(verified.version, 3);

        let page = store.list_page("goal:g-1", None, 10).expect("audit page");
        assert_eq!(page.events.len(), 3);
        assert!(page.events.iter().all(|event| event.actor == "user-1"));
    }

    #[test]
    fn invalid_goal_input_and_missing_project_fail_atomically() {
        let mut store = store();
        let mut bad = new_goal("g-bad");
        bad.title = String::new();
        assert_eq!(
            store.create_goal(&bad, &audit()).expect_err("bad").code,
            "E_INVALID_INPUT"
        );
        assert!(store.get_goal("g-bad").expect("read").is_none());

        let mut missing = new_goal("g-missing");
        missing.project = ProjectId::parse("p-missing").expect("project");
        assert_eq!(
            store
                .create_goal(&missing, &audit())
                .expect_err("missing project")
                .code,
            "E_NOT_FOUND"
        );
        assert!(store.get_goal("g-missing").expect("read").is_none());
    }
}
