# ADR-0015: Resolving convention conflicts found in M0

- **Status:** proposed · no POC required (except item 6, which requires P01) · close at M0 review (M0-T07)
- **Owner:** TL
- **Sources:** M0-T02 comparison of `docs/engineering/*`, `docs/architecture/*`, the PO brief, `runs/M0/audit-requirements.md` (BA-1), and `runs/M0/version-candidates.md` (DevOps)
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** close before M2-01

## Context
Comparing the documents revealed conflicts and open questions. Each item below is a small, reversible decision. MUST standards remain in force. Any deviation is recorded as an exception with a rationale and a review date.

## Proposed decisions

| # | Conflict / open question | Source | Proposed decision | Rationale |
|---|---|---|---|---|
| 1 | ADR filenames: `NNNN-short-title.md` (git-delivery) vs `ADR-NNN-<slug>.md` (PO brief M0-T02) | `git-delivery.md`, M0-T02 brief | `docs/adr/ADR-NNNN-<slug>.md` (4 digits + `ADR-` prefix) | Retain the standard's 4-digit numbering and add a prefix for grep and links. If T07 requires the exact standard wording, use a script to rename the files without altering their contents |
| 2 | Canonical plugin ID: "reverse-domain or publisher/name (choose canonical in M0)" | `plugin-conventions.md` | `<publisher>/<name>`, with each part in lowercase kebab-case `[a-z0-9-]`. First-party plugins use the publisher `emza`. Settings key namespace `<publisher>.<name>.<key>` | Short, readable, independent of domain ownership, and maps 1-1 to registry directories |
| 3 | Location of M1 POC code | CLAUDE.md, `repository-layout.md` has no `poc/` | `poc/Pxx-<slug>/` at the root. Each POC is an independent Cargo project **outside** the product workspace and is deleted or archived after M1 | POCs must stay out of the product graph. The no-scaffolding rule still applies |
| 4 | Desktop/CLI/supervisor need a typed client and cannot pull in `application`/`transport` | `architecture-rules.md` (UI does not call runtime/DB), and the target tree has no client crate | Add `crates/client` (depends only on `protocol`) | Keeps desktop independent of application/runtime and keeps transport on the server side |
| 5 | Event versioning: `event_type` has `.v1` alongside `schema_version` | `protocol-events.md` | `event_type` carries the **major version** (`task.accepted.v1`, changes for breaking changes). `schema_version` is an **additive revision** within a major version (increasing integer) | The two fields serve distinct roles |
| 6 | Rune is a Git dependency with 8 crates under `[patch.crates-io]` vs "avoid unpinned Git dependencies" | `rust-conventions.md`, ADR-0001, `version-candidates.md` §2 | **Time-limited exception**: allow the exact source `https://github.com/anomalyco/rune` pinned by `rev` (full SHA), with `[patch.crates-io]` using the same `rev`. The `deny.toml` `allow-git` list allows only this URL. Review at each rev update and at M3 | There is no crates.io release, and pinning the SHA meets the intent of "pinned" |
| 7 | Where to put the mock provider | M2-09, `repository-layout.md` only has `providers/{claude-code,codex}` | `packages/providers/mock/` — uses the same SDK contract, is enabled only in dev/test builds or profiles, and is never an automatic fallback in production | `rust-conventions.md`: "No mock fallback silently used in production" |
| 8 | Telemetry crate creates cycles | `architecture-rules.md` ("Telemetry adapters must not introduce dependency cycles") | Only `apps/*` depends on `crates/telemetry`. Library crates only use the `tracing` facade | No library crate depends back on the telemetry adapter |
| 9 | Calls between capability crates | `architecture-rules.md` ("cross-capability dependencies via explicit contracts, no cycles") | Capability crates (runtime, scheduler, cluster, governance, vault, storage, security, settings, plugin-host, learning, maintenance, workbench, transport) **do not** depend on one another. They communicate through ports in `application` and are wired at the composition root | Avoids cycles and lets each capability be tested with a fake port |
| 10 | Binary names | The target tree shows only directory names | `emza-desktop`, `emza-server`, `emza-node`, `emza` (CLI), `emza-supervisor`. Crate package names use `emza-<name>` | Follows the `emza-*` rule in `repository-layout.md` |
| 11 | Proto namespace | `protocol-events.md` | Proto package `emza.v1`, with one file per service (`goal.proto`, `task.proto`…) | Follows the standard |
| 12 | Scope of "encrypted sync" (R09) and "marketplace" (R10) | audit CG-02, CG-03 | Encrypted sync = M11 (post-MVP). MVP includes only the local-first vault and backup/restore (ADR-0010). Public marketplace = M10. MVP only installs local packages (M6-05). Propose that the PO add cross-references in `requirements.md`/`mvp-scope.md` at T07 | Agreed requirements cannot be changed unilaterally |
| 13 | SDK location and allowed package dependencies | `repository-layout.md` (`sdk/` at the root), `architecture-rules.md` ("Plugins depend on public SDK/protocol only") | `sdk/` at the root, package `emza-sdk`, with no dependencies on internal crates. Allowlist for `packages/*`: `sdk` and `protocol`. Only `sdk` is expected to be used | The SDK is a public contract with its own version, independent of internal wire changes |
| 14 | Environment variables and Stable/Dev separation lack standard names | `repository-layout.md` ("Stable and Dev use separate directories, IPC endpoints and credentials") | Environment variable prefix `EMZA_`. A single channel setting, `stable`/`dev`, determines the data directory, UDS socket name, and Keychain service name. macOS bundle identifier: **UNKNOWN** (requires the organization name), to be finalized before M3 | A single source for isolation prevents accidental use of Stable credentials in Dev |

## Consequences
`docs/architecture/dependency-graph.md` and `docs/delivery/runs/M0/architecture-skeleton.md` use these decisions. The M2 xtask checks items 3, 4, 8, 9, and 13 with machine-readable rules.

## POCs required for closure
Only item 6 requires a POC (P01 verifies that the pinned rev and patch build). Close at the M0-T07 review.
