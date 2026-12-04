# ADR-0015: Resolving convention conflicts found in M0

- **Status:** proposed · no POC needed (except item 6, which needs P01) · closed at the M0 review (M0-T07)
- **Owner:** TL
- **Sources:** M0-T02 cross-checking `docs/engineering/*`, `docs/architecture/*`, the PO brief, `runs/M0/audit-requirements.md` (BA-1), `runs/M0/version-candidates.md` (DevOps)
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closed before M2-01

## Context
Cross-checking the documents found contradictions or unsettled points. Each item below is a small, reversible decision. MUST standards are not changed; any deviation from a standard is recorded as an exception with a reason and a review date.

## Proposed decisions

| # | Conflict / unsettled point | Source | Proposed decision | Reason |
|---|---|---|---|---|
| 1 | ADR file name: `NNNN-short-title.md` (git-delivery) vs `ADR-NNN-<slug>.md` (PO brief M0-T02) | `git-delivery.md`, brief M0-T02 | `docs/adr/ADR-NNNN-<slug>.md` (4 digits + `ADR-` prefix) | Keeps the standard's 4-digit numbering, adds a prefix for grep/linking. If T07 wants the standard verbatim, rename with a script; content is unaffected |
| 2 | Canonical plugin ID: "reverse-domain or publisher/name (choose canonical in M0)" | `plugin-conventions.md` | `<publisher>/<name>`, each part lowercase kebab-case `[a-z0-9-]`; first-party uses publisher `emza`. Settings key namespace `<publisher>.<name>.<key>` | Short, readable, independent of domain ownership; maps 1-1 to registry directories |
| 3 | Location of M1 POC code | CLAUDE.md, `repository-layout.md` has no `poc/` | `poc/Pxx-<slug>/` at the root, each POC an independent Cargo project, **not** a member of the product workspace; deleted or archived after M1 | POCs must not pollute the product graph; the "no scaffolding" rule still holds |
| 4 | Desktop/CLI/supervisor need a typed client but must not pull in `application`/`transport` | `architecture-rules.md` (UI does not call the runtime/DB), the target tree has no client crate | Add `crates/client` (depends only on `protocol`) | Keeps desktop independent of application/runtime; transport stays on the server side |
| 5 | Event versioning: `event_type` has `.v1` and there is also `schema_version` | `protocol-events.md` | `event_type` carries the **major** (`task.accepted.v1`, changes on breaking changes); `schema_version` is the **additive revision** within the same major (increasing integer) | The two fields have two distinct roles, no overlap |
| 6 | Rune as a git dependency + `[patch.crates-io]` for 8 crates vs "avoid unpinned Git dependencies" | `rust-conventions.md`, ADR-0001, `version-candidates.md` §2 | **Time-boxed exception**: allow exactly the source `https://github.com/anomalyco/rune` pinned to a `rev` (full SHA), `[patch.crates-io]` with the same `rev`; `deny.toml` `allow-git` lists only this URL. Reviewed on every bump and at M3 | There is no release on crates.io; pinning the SHA satisfies the spirit of "pinned" |
| 7 | Where the mock provider lives | M2-09, `repository-layout.md` only has `providers/{claude-code,codex}` | `packages/providers/mock/` — goes through the same SDK contract; enabled only in dev/test builds/profiles, never an automatic fallback in production | `rust-conventions.md`: "No mock fallback silently used in production" |
| 8 | Telemetry crate causing cycles | `architecture-rules.md` ("Telemetry adapters must not introduce dependency cycles") | Only `apps/*` depend on `crates/telemetry`; library crates use only the `tracing` facade | No library crate points back to the telemetry adapter |
| 9 | Capability crates calling each other | `architecture-rules.md` ("cross-capability dependencies via explicit contracts, no cycles") | Capability crates (runtime, scheduler, cluster, governance, vault, storage, security, settings, plugin-host, learning, maintenance, workbench, transport) do **not** depend on each other; they communicate through ports in `application`, wired at the composition root | No cycles, each capability tested with fake ports |
| 10 | Binary names | the target tree only has directory names | `emza-desktop`, `emza-server`, `emza-node`, `emza` (CLI), `emza-supervisor`; crate packages `emza-<name>` | Follows the `emza-*` rule in `repository-layout.md` |
| 11 | Proto namespace | `protocol-events.md` | Proto package `emza.v1`; one file per service (`goal.proto`, `task.proto`…) | As in the standard |
| 12 | Scope of "encrypted sync" (R09) and "marketplace" (R10) | audit CG-02, CG-03 | Encrypted sync = M11 (post-MVP), the MVP has only a local-first vault + backup/restore (ADR-0010). Public marketplace = M10; the MVP only installs local packages (M6-05). Propose that the PO add cross-references in `requirements.md`/`mvp-scope.md` at T07 | Do not unilaterally change agreed requirements |
| 13 | Where the SDK lives and what packages may depend on | `repository-layout.md` (`sdk/` at the root), `architecture-rules.md` ("Plugins depend on public SDK/protocol only") | `sdk/` at the root, package `emza-sdk`, depending on no internal crate. Allowlist for `packages/*`: `sdk` and `protocol`; expected to use only `sdk` | The SDK is a public contract with its own version, not dragged along by internal wire changes |
| 14 | Environment variables and the Stable/Dev split have no standard names | `repository-layout.md` ("Stable and Dev use separate directories, IPC endpoints and credentials") | Env prefix `EMZA_`; the `stable`/`dev` channel is a single configuration value that decides the data dir, the UDS socket name and the Keychain service name. macOS bundle identifier: **UNKNOWN** (needs the organisation name), settled before M3 | One source decides isolation, avoiding Stable credentials being used by mistake in Dev |

## Consequences
`docs/architecture/dependency-graph.md` and `docs/delivery/runs/M0/architecture-skeleton.md` use the decisions above. The M2 xtask checks items 3, 4, 8, 9, 13 with machine-readable rules.

## POC to close
No POC needed, except item 6 (P01 confirms it builds with the pinned rev + patch). Closed at the M0-T07 review.
