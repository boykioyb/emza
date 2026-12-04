//! Adapter of `emza_application::vault::{VaultRepository, VaultAudit}` on the v10 tables
//! (M2-R2-32, ADR-0020).
//!
//! Search rules, all in this file:
//! - The text of a query becomes FTS5 syntax **here and only here**: every token is wrapped in
//!   double quotes (a quote inside is doubled), so no operator, column filter, `NEAR`, prefix or
//!   `-` reaches the parser as syntax. Tokens with no letter or digit are dropped; with none left
//!   the answer is empty without running `MATCH`.
//! - Scope is never a column of the index or part of the `MATCH` expression. Hits are joined to
//!   `vault_doc` on `rowid` and filtered there by the [`ScopeFilter`] (vault, include scopes,
//!   exclude scopes), so a document outside the filter is not a hit and its text is not a snippet.
//! - Hits are ordered by recency (`created_ms`, `n`, newest first), **not** by `bm25`: the BM25
//!   score uses statistics of the whole index (document frequencies across every vault), so a
//!   document outside the filter would still move the order of the ones inside it. Relevance
//!   ranking needs an index per vault and is not done in M2.
//! - Every call is bounded: the page or hit limit (at most `MAX_PAGE`), at most 16 query tokens and
//!   at most 32 include and 32 exclude scopes.
//!
//! The adapter does not normalize text: the gateway (`emza-vault`) turns document text and queries
//! into NFC before they get here.

use crate::audit::insert_event;
use crate::{SqliteStore, err, sql};
use emza_application::audit::{AuditResult, NewAuditEvent};
use emza_application::ports::PortError;
use emza_application::vault::{
    Action, DocCursor, DocPatch, DocSummary, Effect, Grant, MAX_PAGE, NewDoc, Page, PageRequest,
    ScopeFilter, SearchHit, SearchQuery, VaultAudit, VaultAuditEvent, VaultDoc, VaultRepository,
    VaultScope, VaultStoreError,
};
use emza_domain::ids::{PrincipalId, ProjectId, ThreadId, VaultDocId, VaultId};
use rusqlite::types::Value;
use rusqlite::{OptionalExtension, Row, params, params_from_iter};

/// Most tokens of one query that reach `MATCH`.
const MAX_QUERY_TOKENS: usize = 16;
/// Most include scopes, and most exclude scopes, of one filter.
const MAX_FILTER_SCOPES: usize = 32;
/// Most grants one `grants_for` reads. More than this fails closed (the gateway denies).
const MAX_GRANTS_READ: i64 = 10_000;

fn store_err(e: rusqlite::Error) -> VaultStoreError {
    let p = sql(e);
    if p.code == "E_NOT_FOUND" {
        VaultStoreError::NotFound
    } else {
        VaultStoreError::Port(p)
    }
}

fn port(code: &'static str, message: &str) -> VaultStoreError {
    VaultStoreError::Port(err(code, message, false))
}

fn corrupt() -> VaultStoreError {
    port("E_STORAGE", "invalid vault row in database")
}

/// The numeric part of `vd<n>`; `None` for anything else (it names no document).
fn doc_n(id: &VaultDocId) -> Option<i64> {
    id.as_str()
        .strip_prefix("vd")
        .and_then(|n| n.parse::<i64>().ok())
        .filter(|n| *n > 0)
}

fn doc_id(n: i64) -> Result<VaultDocId, VaultStoreError> {
    VaultDocId::parse(&format!("vd{n}")).map_err(|_| corrupt())
}

fn scope_from(
    vault: String,
    project: Option<String>,
    thread: Option<String>,
) -> Result<VaultScope, VaultStoreError> {
    let vault = VaultId::parse(&vault).map_err(|_| corrupt())?;
    let project = project
        .map(|p| ProjectId::parse(&p))
        .transpose()
        .map_err(|_| corrupt())?;
    let thread = thread
        .map(|t| ThreadId::parse(&t))
        .transpose()
        .map_err(|_| corrupt())?;
    VaultScope::new(vault, project, thread).map_err(|_| corrupt())
}

/// FTS5 text of a query: each token quoted, joined by a space (all must match). `None` when no
/// token has a letter or a digit.
fn fts_query(query: &SearchQuery) -> Option<String> {
    let tokens: Vec<String> = query
        .as_str()
        .split_whitespace()
        .filter(|t| t.chars().any(char::is_alphanumeric))
        .take(MAX_QUERY_TOKENS)
        .map(|t| format!("\"{}\"", t.replace('"', "\"\"")))
        .collect();
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" "))
    }
}

/// SQL over `vault_doc d` that is true for the documents a filter admits, and its parameters.
/// Only placeholders: no id or text of the filter is part of the statement.
fn admit_sql(filter: &ScopeFilter) -> Result<(String, Vec<Value>), VaultStoreError> {
    if filter.include().len() > MAX_FILTER_SCOPES || filter.exclude().len() > MAX_FILTER_SCOPES {
        return Err(port("E_INVALID_INPUT", "too many scopes in the filter"));
    }
    let mut params: Vec<Value> = vec![Value::Text(filter.vault().as_str().to_owned())];
    let one = |s: &VaultScope, params: &mut Vec<Value>| -> String {
        // `IS` is equality that treats NULL as a value: a document with no project is not
        // covered by a project scope, and `NOT (NULL)` cannot drop it by accident.
        match (s.project_id(), s.thread_id()) {
            (None, _) => "1".to_owned(),
            (Some(p), None) => {
                params.push(Value::Text(p.as_str().to_owned()));
                "d.project_id IS ?".to_owned()
            }
            (Some(p), Some(t)) => {
                params.push(Value::Text(p.as_str().to_owned()));
                params.push(Value::Text(t.as_str().to_owned()));
                "(d.project_id IS ? AND d.thread_id IS ?)".to_owned()
            }
        }
    };
    let include: Vec<String> = filter
        .include()
        .iter()
        .map(|s| one(s, &mut params))
        .collect();
    let mut text = format!("d.vault_id = ? AND ({})", include.join(" OR "));
    if !filter.exclude().is_empty() {
        let exclude: Vec<String> = filter
            .exclude()
            .iter()
            .map(|s| one(s, &mut params))
            .collect();
        text.push_str(&format!(" AND NOT ({})", exclude.join(" OR ")));
    }
    Ok((text, params))
}

const DOC_COLUMNS: &str = "d.n, d.vault_id, d.project_id, d.thread_id, d.title, d.body, d.version, d.created_ms, d.updated_ms";

fn doc_from_row(r: &Row<'_>) -> rusqlite::Result<DocRow> {
    Ok((
        r.get(0)?,
        r.get(1)?,
        r.get(2)?,
        r.get(3)?,
        r.get(4)?,
        r.get(5)?,
        r.get(6)?,
        r.get(7)?,
        r.get(8)?,
    ))
}

type DocRow = (
    i64,
    String,
    Option<String>,
    Option<String>,
    String,
    String,
    i64,
    i64,
    i64,
);

fn to_doc(row: DocRow) -> Result<VaultDoc, VaultStoreError> {
    let (n, vault, project, thread, title, body, version, created_ms, updated_ms) = row;
    Ok(VaultDoc {
        id: doc_id(n)?,
        scope: scope_from(vault, project, thread)?,
        title,
        body,
        version: u64::try_from(version).map_err(|_| corrupt())?,
        created_ms,
        updated_ms,
    })
}

fn read_doc(
    conn: &rusqlite::Connection,
    vault: &VaultId,
    n: i64,
) -> Result<Option<VaultDoc>, VaultStoreError> {
    let row = conn
        .query_row(
            &format!("SELECT {DOC_COLUMNS} FROM vault_doc d WHERE d.n = ?1 AND d.vault_id = ?2"),
            params![n, vault.as_str()],
            doc_from_row,
        )
        .optional()
        .map_err(store_err)?;
    row.map(to_doc).transpose()
}

fn parse_action(s: &str) -> Result<Action, VaultStoreError> {
    Ok(match s {
        "read" => Action::Read,
        "search" => Action::Search,
        "list" => Action::List,
        "create" => Action::Create,
        "update" => Action::Update,
        "grant" => Action::Grant,
        _ => return Err(corrupt()),
    })
}

fn parse_effect(s: &str) -> Result<Effect, VaultStoreError> {
    Ok(match s {
        "allow" => Effect::Allow,
        "deny" => Effect::Deny,
        _ => return Err(corrupt()),
    })
}

impl SqliteStore {
    /// Creates a vault. `E_ALREADY_EXISTS` when it is there. Not a gateway call: vaults are made
    /// by the composition root (a vault has no wire in M2).
    pub fn create_vault(&self, vault: &VaultId) -> Result<(), PortError> {
        self.conn
            .execute(
                "INSERT INTO vault(id, created_ms) VALUES (?1, ?2)",
                params![vault.as_str(), self.clock.now_ms()],
            )
            .map(|_| ())
            .map_err(|e| crate::map_err(e, "E_ALREADY_EXISTS"))
    }

    /// Attaches a project to a vault (documents of the vault may then name it). `E_NOT_FOUND`
    /// when the vault or the project does not exist; attaching twice changes nothing.
    pub fn attach_project(&self, vault: &VaultId, project: &ProjectId) -> Result<(), PortError> {
        self.conn
            .execute(
                "INSERT OR IGNORE INTO vault_project(vault_id, project_id) VALUES (?1, ?2)",
                params![vault.as_str(), project.as_str()],
            )
            .map(|_| ())
            .map_err(sql)
    }

    /// Attaches a thread to a vault under a project of that vault. The thread must belong to the
    /// project (through its group) and the project must be attached to the vault, else
    /// `E_NOT_FOUND`; attaching twice changes nothing.
    pub fn attach_thread(
        &self,
        vault: &VaultId,
        project: &ProjectId,
        thread: &ThreadId,
    ) -> Result<(), PortError> {
        let belongs: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM thread t JOIN grp g ON g.id = t.group_id
                  WHERE t.id = ?1 AND g.project_id = ?2",
                params![thread.as_str(), project.as_str()],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        if belongs.is_none() {
            return Err(err("E_NOT_FOUND", "thread not found in the project", false));
        }
        self.conn
            .execute(
                "INSERT OR IGNORE INTO vault_thread(vault_id, project_id, thread_id)
                 VALUES (?1, ?2, ?3)",
                params![vault.as_str(), project.as_str(), thread.as_str()],
            )
            .map(|_| ())
            .map_err(sql)
    }
}

impl VaultRepository for SqliteStore {
    fn grants_for(
        &self,
        principal: &PrincipalId,
        vault: &VaultId,
    ) -> Result<Vec<Grant>, VaultStoreError> {
        let mut st = self
            .conn
            .prepare(
                "SELECT project_id, thread_id, action, effect FROM vault_acl
                  WHERE principal_id = ?1 AND vault_id = ?2 ORDER BY id LIMIT ?3",
            )
            .map_err(store_err)?;
        let rows = st
            .query_map(
                params![principal.as_str(), vault.as_str(), MAX_GRANTS_READ + 1],
                |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                    ))
                },
            )
            .map_err(store_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(store_err)?;
        if rows.len() as i64 > MAX_GRANTS_READ {
            return Err(port("E_STORAGE", "too many grants to evaluate"));
        }
        rows.into_iter()
            .map(|(project, thread, action, effect)| {
                Ok(Grant {
                    principal: principal.clone(),
                    scope: scope_from(vault.as_str().to_owned(), project, thread)?,
                    action: parse_action(&action)?,
                    effect: parse_effect(&effect)?,
                })
            })
            .collect()
    }

    fn get_doc(
        &self,
        vault: &VaultId,
        doc: &VaultDocId,
    ) -> Result<Option<VaultDoc>, VaultStoreError> {
        let Some(n) = doc_n(doc) else {
            return Ok(None);
        };
        read_doc(&self.conn, vault, n)
    }

    fn list_docs(
        &self,
        filter: &ScopeFilter,
        page: &PageRequest,
    ) -> Result<Page<DocSummary>, VaultStoreError> {
        let limit = page.limit().clamp(1, MAX_PAGE);
        let (admit, mut params) = admit_sql(filter)?;
        let mut sql_text = format!(
            "SELECT d.n, d.vault_id, d.project_id, d.thread_id, d.title, d.version, d.created_ms
               FROM vault_doc d WHERE {admit}"
        );
        if let Some(after) = page.after() {
            let n = doc_n(&after.id).ok_or_else(|| port("E_INVALID_INPUT", "invalid cursor"))?;
            sql_text.push_str(" AND (d.created_ms, d.n) > (?, ?)");
            params.push(Value::Integer(after.created_ms));
            params.push(Value::Integer(n));
        }
        sql_text.push_str(" ORDER BY d.created_ms, d.n LIMIT ?");
        params.push(Value::Integer(
            i64::try_from(limit).map_err(|_| corrupt())? + 1,
        ));
        let mut st = self.conn.prepare(&sql_text).map_err(store_err)?;
        let rows = st
            .query_map(params_from_iter(params), |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, i64>(6)?,
                ))
            })
            .map_err(store_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(store_err)?;
        let more = rows.len() > limit;
        let mut items = Vec::new();
        for (n, vault, project, thread, title, version, created_ms) in rows.into_iter().take(limit)
        {
            items.push(DocSummary {
                id: doc_id(n)?,
                scope: scope_from(vault, project, thread)?,
                title,
                version: u64::try_from(version).map_err(|_| corrupt())?,
                created_ms,
            });
        }
        let next = if more {
            items.last().map(|d| DocCursor {
                created_ms: d.created_ms,
                id: d.id.clone(),
            })
        } else {
            None
        };
        Ok(Page { items, next })
    }

    fn search_docs(
        &self,
        filter: &ScopeFilter,
        query: &SearchQuery,
        limit: usize,
    ) -> Result<Vec<SearchHit>, VaultStoreError> {
        let Some(fts) = fts_query(query) else {
            return Ok(Vec::new());
        };
        let limit = limit.clamp(1, MAX_PAGE);
        let (admit, scope_params) = admit_sql(filter)?;
        let mut params = vec![Value::Text(fts)];
        params.extend(scope_params);
        params.push(Value::Integer(i64::try_from(limit).map_err(|_| corrupt())?));
        // The scope filter and the join are in the same statement as `MATCH`, but scope is a
        // condition on `vault_doc`, never on the index (see the module doc).
        let mut st = self
            .conn
            .prepare(&format!(
                "SELECT d.n, d.vault_id, d.project_id, d.thread_id, d.title,
                        snippet(vault_doc_fts, -1, '', '', ' ... ', 16)
                   FROM vault_doc_fts
                   JOIN vault_doc d ON d.n = vault_doc_fts.rowid
                  WHERE vault_doc_fts MATCH ? AND {admit}
                  ORDER BY d.created_ms DESC, d.n DESC
                  LIMIT ?"
            ))
            .map_err(store_err)?;
        let rows = st
            .query_map(params_from_iter(params), |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })
            .map_err(store_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(store_err)?;
        rows.into_iter()
            .map(|(n, vault, project, thread, title, snippet)| {
                Ok(SearchHit {
                    id: doc_id(n)?,
                    scope: scope_from(vault, project, thread)?,
                    title,
                    snippet,
                })
            })
            .collect()
    }

    fn create_doc(&self, doc: &NewDoc) -> Result<VaultDoc, VaultStoreError> {
        let now = self.clock.now_ms();
        let scope = doc.scope();
        self.conn
            .execute(
                "INSERT INTO vault_doc(vault_id, project_id, thread_id, title, body, version,
                                       created_ms, updated_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?6)",
                params![
                    scope.vault().as_str(),
                    scope.project_id().map(ProjectId::as_str),
                    scope.thread_id().map(ThreadId::as_str),
                    doc.title(),
                    doc.body(),
                    now
                ],
            )
            .map_err(store_err)?;
        Ok(VaultDoc {
            id: doc_id(self.conn.last_insert_rowid())?,
            scope: scope.clone(),
            title: doc.title().to_owned(),
            body: doc.body().to_owned(),
            version: 1,
            created_ms: now,
            updated_ms: now,
        })
    }

    fn update_doc(
        &self,
        vault: &VaultId,
        doc: &VaultDocId,
        expected_version: u64,
        patch: &DocPatch,
    ) -> Result<VaultDoc, VaultStoreError> {
        let Some(n) = doc_n(doc) else {
            return Err(VaultStoreError::NotFound);
        };
        // A version beyond the column's range matches no row and reads back as a conflict.
        let expected = i64::try_from(expected_version).unwrap_or(-1);
        let now = self.clock.now_ms();
        // One statement: the compare and the write cannot be separated by another writer.
        let changed = self
            .conn
            .execute(
                "UPDATE vault_doc
                    SET title = COALESCE(?4, title), body = COALESCE(?5, body),
                        version = version + 1, updated_ms = ?6
                  WHERE n = ?1 AND vault_id = ?2 AND version = ?3",
                params![
                    n,
                    vault.as_str(),
                    expected,
                    patch.title(),
                    patch.body(),
                    now
                ],
            )
            .map_err(store_err)?;
        if changed == 1 {
            return read_doc(&self.conn, vault, n)?.ok_or(VaultStoreError::NotFound);
        }
        match read_doc(&self.conn, vault, n)? {
            None => Err(VaultStoreError::NotFound),
            Some(found) => Err(VaultStoreError::VersionConflict {
                current: found.version,
            }),
        }
    }

    fn put_grant(&self, grant: &Grant) -> Result<(), VaultStoreError> {
        self.conn
            .execute(
                "INSERT INTO vault_acl(principal_id, vault_id, project_id, thread_id, action,
                                       effect, created_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) ON CONFLICT DO NOTHING",
                params![
                    grant.principal.as_str(),
                    grant.scope.vault().as_str(),
                    grant.scope.project_id().map(ProjectId::as_str),
                    grant.scope.thread_id().map(ThreadId::as_str),
                    grant.action.as_str(),
                    grant.effect.as_str(),
                    self.clock.now_ms()
                ],
            )
            .map(|_| ())
            .map_err(store_err)
    }

    fn delete_grant(&self, grant: &Grant) -> Result<bool, VaultStoreError> {
        self.conn
            .execute(
                "DELETE FROM vault_acl
                  WHERE principal_id = ?1 AND vault_id = ?2 AND project_id IS ?3
                    AND thread_id IS ?4 AND action = ?5 AND effect = ?6",
                params![
                    grant.principal.as_str(),
                    grant.scope.vault().as_str(),
                    grant.scope.project_id().map(ProjectId::as_str),
                    grant.scope.thread_id().map(ThreadId::as_str),
                    grant.action.as_str(),
                    grant.effect.as_str(),
                ],
            )
            .map(|n| n > 0)
            .map_err(store_err)
    }
}

impl VaultAudit for SqliteStore {
    fn record(&self, event: &VaultAuditEvent) -> Result<(), PortError> {
        let scope = &event.scope;
        // Identifiers and codes only: every id is `[A-Za-z0-9_-]`, so the JSON needs no escaping,
        // and no title, body, snippet or query is ever part of the row.
        let mut after = format!(
            "{{\"principal_kind\":\"{}\",\"reason\":\"{}\"",
            event.principal_kind.as_str(),
            event.reason.as_str()
        );
        if let Some(p) = scope.project_id() {
            after.push_str(&format!(",\"project\":\"{p}\""));
        }
        if let Some(t) = scope.thread_id() {
            after.push_str(&format!(",\"thread\":\"{t}\""));
        }
        after.push('}');
        let resource = event.doc.as_ref().map_or_else(
            || {
                let mut r = format!("vault/{}", scope.vault());
                if let Some(p) = scope.project_id() {
                    r.push_str(&format!("/{p}"));
                }
                if let Some(t) = scope.thread_id() {
                    r.push_str(&format!("/{t}"));
                }
                r
            },
            |d| d.to_string(),
        );
        insert_event(
            &self.conn,
            self.clock.now_ms(),
            &NewAuditEvent {
                actor: event.principal.to_string(),
                scope: format!("vault:{}", scope.vault()),
                action: format!("vault.{}", event.action.as_str()),
                resource,
                result: match event.effect {
                    Effect::Allow => AuditResult::Allowed,
                    Effect::Deny => AuditResult::Denied,
                },
                before_json: None,
                after_json: Some(after),
                correlation_id: None,
            },
        )
        .map(|_| ())
    }
}
