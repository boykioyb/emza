# emza-vault

- **Purpose:** vault ACL evaluation and the gateway use cases (`read`, `list`, `search`, `create`, `update`, `grant`, `revoke`) over the ports in `emza_application::vault` (ADR-0020). Pure: no IO, no SQL, no clock, no wire.
- **Public API:** `acl::{evaluate, scope_filter}`, `gateway::{VaultGateway, VaultError}`. Vocabulary (scope, action, grant, layer, decision, repository and audit ports) is in `emza_application::vault`; `Principal` is in `emza_domain::principal`.
- **Allowed deps:** internal: `emza-application`, `emza-domain` only (`docs/architecture/dependency-graph.md`, checked by `cargo xtask check-architecture`). No external crates.
- **Invariants:** default deny; a covering deny beats any allow; effective right is the intersection of the layers present and an unimplemented layer (bot, node, tool) denies; grants are read on every call, never cached; every decision is audited (identifiers and codes, no document text); an allow that cannot be audited does nothing; a refusal by document id is `NotFound`, identical to "absent".
- **Who builds a `Principal`:** only a composition root. Not enforceable by type; see `emza_domain::principal` and ADR-0020.
- **Not here:** storage, migration and FTS5 (R2-32), security tests (R2-33), wire or MCP (M6-04).
- **Tests:** `cargo test -p emza-vault`.
