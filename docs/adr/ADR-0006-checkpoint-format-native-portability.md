# ADR-0006: Checkpoint format and portability compared with native sessions

- **Status:** proposed · needs-POC — local: `P07.real`, `P12` (1 machine), `P02.real`/`P03.real` (native resume); remote: `P11.remote`, `P12.remote`
- **Owner:** TL · Proposed POC executor: Dev-2 (Backend)
- **Sources:** decisions.md (open ADR #6), R06, `providers-context.md`, `runtime-concurrency.md`, `cluster.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** split according to `dependency-graph.md` §2.1 (rework F01, 2026-12-01):
  - `ADR-0006` (local) closes before **M4** (adaptive recovery), with evidence from 1 machine and real providers. Real providers are already a hard requirement for M3, so this adds no new blocker.
  - `ADR-0006.remote` closes before **M5** (node loss recovery), using 2 physical Mac Minis.
  - Mock/PROVISIONAL results in M1 cannot close this ADR.

## Context
A checkpoint must restore the goal/task/version, workspace revision/patch, evidence, remaining work, and provider capabilities. Live process migration is unavailable, and provider hidden reasoning and opaque caches cannot be transferred. Use native resume only when supported by the provider (Claude `--resume`, Codex `thread/resume` — documented but unverified, see ADR-0002). It is usually tied to a node/account.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Rely solely on native session resume | Low token cost, preserves full context | Tied to the node/account/provider, with no cross-provider support |
| B | Portable checkpoint (versioned manifest + content-addressed blob + Git ref/patch) with an optional native session ref | Works across nodes/providers and can be verified | Rebuilding context consumes tokens, and summaries lose detail |
| C | Snapshot the entire working directory + raw transcript | Comprehensive | Large, exposes secrets, and lacks portability across providers |

## Trade-offs
B is the source of truth. The native ref is an optimization for the same provider/account/node. C violates redaction requirements and consumes more storage.

## Proposed decision
1. **B** with an optional native ref. The manifest includes: `schema_version`, goal/task ID + version, worker lineage, lease epoch at creation, workspace (repo, base commit, patch/bundle for uncommitted changes, hash), evidence refs, decisions, remaining work, test results, context refs, provider capability snapshot, and native session ref (opaque, with node/account affinity).
2. Store blobs by content address, write atomically, and verify hashes. Checkpoints are immutable.
3. Resume natively when the provider/account/node match and capability is `resume=supported`. Otherwise, start a new session with a portable handoff. Preserve task/worker lineage and retry history.
4. P07 will settle the serialization format (versioned JSON is a candidate).

## Consequences
Checkpoint data is sensitive. Redact before storing, scope by vault/project, and honor retention/GC (ADR-0012). Unsynced code can be lost between checkpoints. Make this clear to the user.

## POCs required for closure
| Scope | POC (graph node) | Condition | Gate |
|---|---|---|---|
| Local | `P07` → `P07.real` | Transfer a task between 2 providers using a checkpoint, across 2 node processes on 1 machine. Restore the goal and code revision correctly, with no claims about hidden state. The M1 run with a mock provider is PROVISIONAL. Closing the ADR requires rerunning with real providers | M4 |
| Local | `P12` (1 machine) | `kill -9` / simulated partition → recover from the checkpoint and verify the manifest hash | M4 |
| Local | `P02.real`, `P03.real` | Verify actual native resume behavior. If unavailable, record the capability as `unsupported`. The ADR can still close because the portable checkpoint is the source of truth | M4 (evidence is already required by M3) |
| Remote (`ADR-0006.remote`) | `P11.remote`, `P12.remote` | Lose a physical node and restore the checkpoint on another node. Disconnecting the MacBook does not lose the run | M5 |

M1 only requires a status for `P11.remote`/`P12.remote`: evidence from a real run, or `BLOCKED-USER` with a mitigation (soft dependency).

## POC evidence / risks (M1, 2026-12-01)
Status remains **proposed**. As shown above, `P07` with a mock provider is PROVISIONAL. Closing the ADR requires `P07.real` (BLOCKED-USER until a test account is available) and `P12`.

- **P07 local, PASS 3/3 checklist, PROVISIONAL-mock** ([P07.md](../poc/results/P07.md)). POC code is in `poc/P07-handoff/`. TL reran fmt, clippy, and `cargo test --offline`, all exit 0 (11 integration + 2 unit tests).
  - Format B checkpoints can be created and restored: manifest + content-addressed blob, atomic writes, file mode 0444, and hash verification on every read.
  - Restore runs in a different process and on a different node, with matching goal and `head_commit`/tree. Changes to either the manifest or the blob are detected, with no partial workspace left behind.
  - `not_transferable` must declare `hidden_reasoning`, `provider_opaque_cache`, and `native_session_state`.
  - Native resume **has not been run with a real provider**. The native/portable selection function only implements policy.
- **Proposal for Decision #4 (pending):** JSON + `schema_version` + `deny_unknown_fields` + in-memory migration (v1 → v2 without rewriting the file) + ID = SHA-256 of the manifest bytes. Open items:
  - The bytes are not canonical yet, so the ID depends on field order.
  - Other formats have not been compared.
  - Large blobs have not been measured.
- **Requirements before checkpoints become product code (M4), from the P07 review:**
  1. **Checkpoint Git operations must not run commands configured by the workspace.** The TL probe found that `core.fsmonitor`, `filter.<x>.clean`, `diff.<x>.textconv`, and `diff.external` in the worker's `.git/config` could all run even with `core.hooksPath=/dev/null` (P07 F3).
     - Mitigations: the worker sandbox denies writes to `.git/config`, `.git/hooks/`, and `.git/info/` (related to ADR-0003, P06). Checkpoint Git disables fsmonitor, ext-diff, and textconv and avoids filters. Alternatively, run checkpoint operations under the same sandbox profile as the worker.
  2. **Redaction must cover the entire secret block and rescan after redacting.** PEM key redaction currently covers only the first 64 bytes (P07 F1). Match secret names as tokens. Substring matching incorrectly rejected `max_tokens=` (F4).
  3. **Bundle unpushed commits**, required before `P11.remote`/M5 (F5). P07 currently clones from the local source repo.
  4. **Resume capability has 3 states and a `source`** (mock/measured). Select native resume only when `supported` has been measured in `P02.real`/`P03.real` (F6).
  5. Product schema v1 adds `goal_id`, lineage `{worker, seq, parent, retries}`, acceptance status, decision rationale, `account_ref`, and path checks for file refs (F7, F10).
