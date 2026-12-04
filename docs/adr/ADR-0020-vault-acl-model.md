# ADR-0020: The vault ACL model in M2

- **Status:** proposed. Awaiting Security approval of items Q5(a–f). The R2-31 code (`crates/vault`) was written following the Q5 defaults in run 2 plan section 12; if Security asks for changes, the code is changed to follow this ADR, not the other way round. The `m2/r2-vault` branch is not merged.
- **Owner:** TL · reviewer: Security
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M2/run2/plan.md` sections 5.3 and 12 (Q5), `break-task.md` rows R2-30..R2-33, `docs/architecture/threat-model.md` T08 and B6, `docs/architecture/vault-learning.md`, ADR-0008 #1 and #3, ADR-0018 (one write connection), ADR-0028 (code first, tests batched at the end).
- **Related:** ADR-0024 (minimal project, vault in M3), ADR-0010 (key encryption), ADR-0021 (registry, written separately).

## Context
- M2 needs a vault with ACLs to score the exit gate (G5, G7, G9): queries are always scoped, no leaks across vaults/projects/threads, every decision leaves a trace.
- The schema has no `vault_id` yet; `grp` and `thread` belong to no vault (ADR-0024: vault, leader, membership in M3).
- The vault is **not on the wire** in M2 (`vault.*` over wire/MCP is M6-04). The surface is an in-process API only.
- The answers below follow the **Q5 defaults** (plan section 12), since Security has not recorded otherwise.

## Decision (answers to Q5 a–f)

### (a) Principals in M2
1. Only two kinds: **the local user** (`PrincipalKind::LocalUser`) and **the test principal** (`PrincipalKind::Test`). Bots, members, nodes, tools: not yet (M4/M5); see "Layers" below.
2. The `Principal` and `PrincipalId` types live in **`emza-domain`** (`principal.rs`, `ids.rs`), so settings, plugin-host, audit and the vault share them without depending on each other (F3). `domain` has no serde, so `Principal` **cannot be decoded from the wire**.
3. **Only the composition root builds a `Principal`** (binaries in `apps/*` or test harnesses), from what it authenticates itself (the local OS user). Library crates receive a `Principal`, never create one. **This cannot be enforced at the type level** (the constructor is `pub`); the constraint is a convention, documented in `principal.rs`, the `emza-vault` README and test R2-33 (SEC-V-06). Binding to the peer's uid (T08a) belongs to when the vault goes on the wire (M6-04).
4. Bootstrapping permissions: the composition root writes the local user's initial grants (through `VaultRepository::put_grant`, not through the gateway, since nobody holds the `grant` permission yet). This is in R2-32 and the app server, outside this ADR's scope.

### (b) Effect: default deny, deny beats allow
1. **Default deny:** no grant covering the target means denial.
2. **Deny beats allow** at every depth: a `deny` grant covering the target beats every `allow`, even a narrower `allow`.
3. **Coverage:** a grant on scope S covers S and every narrower scope below S (vault → project → thread), not wider scopes, not other vaults.
4. **Actions:** `read | search | list | create | update | grant`. Each grant has exactly one action (no wildcards, no "all").
5. **Layers and intersection:** effect = the **intersection** of every present layer. M2 only has the `Principal` layer (per-principal grants on the vault→project→thread tree). The `Bot`, `Node`, `Tool` layers are named in the type but **not implemented: an unknown layer or no layer at all means denial** (`DecisionReason::UnknownLayer`), so adding layers later can only narrow permissions.
6. **Revocation takes effect on the next action:** the gateway rereads grants from the repository on **every call**, no cache.
7. **`update` uses `version` (optimistic):** a stale version → `Conflict`, no overwrite.
8. **The `grant` permission and the rule "nobody can grant a permission they do not have":** every grant addition/removal requires `Action::Grant` on the grant's scope. Operations that **widen access** (adding an `Allow` grant, or removing a `Deny` grant) require a **second** condition: `evaluate` allows the actor itself `grant.action` on `grant.scope`. Two separate `evaluate` calls, each with an audit event. Failing means `Denied`. **Narrowing** operations (adding `Deny`, removing `Allow`) only need `Grant`. So someone holding only `grant` cannot give `read`/`update` to themselves or others. The pure function `acl::widens_access` decides which operations widen. This fixes a privilege escalation hole found by the parent session after the first report.

### (c) Storage option: A (separate tables)
- **A:** a pure ACL model + new vault tables (`vault`, `vault_doc`, `vault_acl`, FTS5 `vault_doc_fts`, R2-32), **no `vault_id` on `grp`/`thread` yet**. `ThreadRepository` and every v1 query are untouched.
- Interim consequence: **no thread↔vault link yet**. `project_id`/`thread_id` in a vault scope are ids stored by the vault, without foreign keys to the chat's `project`/`thread` until M3 (ADR-0024). Recorded here; re-linked in M3.
- Options B (re-link everything) and C (documentation only) are dropped for the reasons in plan 5.3.
- R2-32 constraints to keep: `vault_id` NOT NULL; `project_id`/`thread_id` optional with a CHECK that `thread_id` only exists with a `project_id` (matching `VaultScope::new`); composite foreign keys block cross-vault references.

### (d) `audit_event` content for allow and deny
The `audit_event` table is built by another chain; this ADR only settles its **content** (`VaultAuditEvent` in `application::vault`):
- `principal` (id), `principal_kind`, `action`, `scope` (vault, project?, thread?), `doc` (id, for operations by id), `effect` (`allow`|`deny`), `reason` (`allowed`, `default_deny`, `explicit_deny`, `unknown_layer`, `not_found`).
- **No** titles, content, snippets or search strings. Timestamps are added by the sink implementation.
- **Both allow and deny** are recorded. Allow is recorded **before** acting (meaning "permitted", not "done"). If recording allow fails, **nothing is done and a store error is returned** (fail closed). If recording deny fails, the request is still denied (the answer is already no).
- For operations by id where the document does not exist: record a `not_found` deny at the whole-vault scope.
- The sink only has `record` (append). There is no edit or delete path through the gateway.

### (e) Preventing leaks through FTS: snippets and ranking
1. The gateway computes the `ScopeFilter` (include/exclude) from the grants **before** calling the repository. For `list` and `search` on scope S: a deny covering S → the whole request is denied; a deny narrower than S → goes into `exclude`; an allow narrower than S → narrows `include` to exactly that allow; nothing left to include → denied.
2. The repository (R2-32) **applies the filter before ranking and before cutting snippets**: by a `rowid` JOIN with the scope-filtered document table, **not** by conditions placed inside the `MATCH` expression. Documents outside the permissions do not take part in matching, do not affect ranking (bm25 is computed on the filtered set), and do not appear in snippets.
3. Only storage emits `MATCH`. The gateway passes a `SearchQuery` as **plain text** (non-empty, ≤ 256 bytes, no NUL); storage must quote and escape it into an FTS5 string (plan R7, the 7 P14 attack queries).
4. Every call is bounded: `limit` clamped to 1..=100 (default 20, PROVISIONAL); search has no next cursor, lists are paginated by `(created_ms, id)`.
5. Operations by id: denial and "does not exist" return **the same error** `NotFound` (SEC-V-10), so existence is not revealed. Scope operations (`list/search/create/grant`) return `Denied`, decided only by scope, independent of whether the scope exists.

### (f) Tokenizer for Vietnamese with diacritics: **Unknown**
- Not measured. It is unknown whether `unicode61` (with or without `remove_diacritics`) matches "tiếng" with "tieng", and what that means for snippets/ranking. **No claim of Vietnamese support.**
- R2-32 chooses the tokenizer configuration and **records the observed behaviour** (SEC-V-09, type A: recorded, not asserted). A dedicated Vietnamese tokenizer is outside M2's scope.
- Risk: differing Unicode normalisation (NFC/NFD) can make the same word fail to match; storage should normalise to NFC before indexing and before querying (a proposal for R2-32, not decided).

## Known limits (no stronger claims)
- **ACLs cannot stop a process holding an open DB handle.** Process providers run with the same uid as the daemon; the 0600 DB file belongs to that uid, so file permissions cannot stop direct reads if the path is guessed (default `~/.emza/emza.sqlite`). P13 PASS relies on WASM and does not apply to processes; ADR-0008 #1 needs process plugins + an OS sandbox, and the sandbox is still **Unknown** (P08).
- Isolation therefore relies on: (1) every path to the vault going through the gateway; (2) **never granting** DB handles or paths to plugins (ADR-0008 #3, xtask F7: `plugin-host` and `packages/*` do not depend on `storage`/`vault`); (3) the env allowlist. Direct reads of the DB file from a same-uid process **cannot be blocked** without a sandbox: residual risk, **Unknown**, not recorded as PASS.
- **Permission checks and writes are two steps**, not one transaction: a revocation landing between them takes effect from the next call. With a single-write-connection worker (ADR-0018) this window is small but exists.
- `Principal` being built only by the composition root is a convention, not enforceable at the type level.
- DB encryption (ADR-0010), a Vietnamese tokenizer, backup (M7-05), wire/MCP exposure (M6-04), memory and learning (M7), cross-project promotion: out of scope.

## Dropped options
- **B, re-linking `grp`/`thread` with `vault_id`:** a migration touching all of storage and the wire, overlapping the backend/UI lanes, requiring a full `project` (M3).
- **C, ACL documentation only:** does not meet "vault ACL" at the exit gate.
- **Caching grants in the gateway:** faster, but revocation would not take effect immediately.
- **Allow beats deny, or deny only at the same depth:** opens privilege escalation through narrow grants.
- **Filtering scope after ranking:** snippets and ranking would touch documents outside the permissions.

## Consequences
- `crates/vault` (`emza-vault`) is pure, depending only on `application` and `domain` (edges already in `dependency-graph.md`; no external dependency added). Vocabulary and ports live in `application::vault`; `Principal` in `domain`.
- R2-32 implements `VaultRepository` and the audit sink in `storage` (migration per the ledger, real number at merge). R2-33 writes the security tests from the table below in the test phase.
- No wire commands added; `crates/protocol` and `apps/server` are untouched in this batch.

## Points for Security to review
1. ~~The broad administrative `grant` permission~~ fixed (item b.8): nobody can grant a permission they do not have. Remaining: someone holding `grant` can still remove others' `Allow` grants on that scope (narrowing, allowed on purpose).
2. The default "local user + test principal only", with a public `Principal::test` constructor (no cfg gate because harnesses in other crates need it): acceptable, or should xtask forbid its use outside `tests/` and `apps/*`?
3. Failing closed when recording an allow audit fails: may stop the vault when the audit table is full; acceptable?
4. The check-then-write gap (not in one transaction).
5. Vietnamese tokenizer Unknown and the NFC proposal.

## Mapping T08 to tests (listed only; written in the test phase, R2-33)
T08 criteria (`threat-model.md`): *Pass:* a search from scope A returns no results from vault/project B; direct DB access is refused. *Fail:* cross-vault/project leaks through search or a bypass path.

| T08 case | Test (`test-checklist.md`) | Notes |
|---|---|---|
| Reading a vault B document with a principal that only has vault A permissions | SEC-V-01 | `read` → `NotFound` |
| list/search/update across vaults, projects, threads | SEC-V-02 | deny or empty; includes the exclude/include filters |
| Gateway bypass: plugins are not *granted* DB handles/paths | SEC-V-03 | same-uid direct reads: **Unknown**, not PASS |
| Plugins/providers do not depend on `storage`/`vault` | SEC-V-04 | `check-architecture --inject providers-mock:storage`, `plugin-host:vault` exit 1 |
| Logs contain no document content / search terms | SEC-V-05 | also checks that `VaultAuditEvent` has no content field |
| Principals only from the composition root; a principal without grants → deny | SEC-V-06 | spoofing over the wire: N/A in M2 |
| Two concurrent writes to the same document: one wins, one `Conflict` | SEC-V-07 | |
| Corrupt/full DB: FTS and base tables do not diverge | SEC-V-08 | |
| Vietnamese with diacritics: behaviour recorded | SEC-V-09 | type A, no claim |
| No existence leak (identical `NotFound`) | SEC-V-10 | |
| Audit is append-only, denials are recorded too | SEC-V-11 | |
| Snippets and ranking do not reveal content outside permissions | SEC-V-12 | bm25 on the filtered set |
| The 7 P14 FTS5 attack queries + new cases | R2-32 `fts_query_is_escaped`, `fts_scope_no_cross_vault_leak`, `fts_rejects_cross_vault_reference` | storage |
| ACL properties (exhaustive grant/deny/layer combinations) | R2-31 `default_deny_without_grant`, `deny_beats_allow`, `revoke_applies_to_next_action`, `unknown_layer_fails_closed`, `stale_version_update_is_conflict` | `cargo test -p emza-vault`; written in the test phase, except a few existing unit cases |
