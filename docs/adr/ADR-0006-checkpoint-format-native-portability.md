# ADR-0006: Checkpoint format and portability versus native sessions

- **Status:** proposed · needs-POC — local: `P07.real`, `P12` (1 machine), `P02.real`/`P03.real` (native resume); remote: `P11.remote`, `P12.remote`
- **Owner:** TL · proposed POC executor: Dev-2 (Backend)
- **Sources:** decisions.md (open ADR #6), R06, `providers-context.md`, `runtime-concurrency.md`, `cluster.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** split per `dependency-graph.md` §2.1 (rework F01, 2026-12-01):
  - `ADR-0006` (local) closes before **M4** (adaptive recovery), with evidence on 1 machine plus a real provider. A real provider is already a hard condition of M3, so no new blocker is added.
  - `ADR-0006.remote` closes before **M5** (node loss recovery), with 2 real Mac Minis.
  - Mock/PROVISIONAL results in M1 do not close this ADR.

## Context
A checkpoint must restore goal/task/version, workspace revision/patch, evidence, remaining work and provider capabilities. There is no live process migration; hidden reasoning and opaque provider caches cannot be transferred. Native resume is only used when the provider supports it (Claude `--resume`, Codex `thread/resume` — read in the docs, not verified, see ADR-0002) and is usually tied to a node/account.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Rely only on native session resume | Cheap in tokens, keeps full context | Tied to node/account/provider; not cross-provider |
| B | Portable checkpoint (versioned manifest + content-addressed blobs + git ref/patch) with an optional native session ref | Cross-node/provider; verifiable | Costs tokens to rebuild context; summaries lose detail |
| C | Snapshot the whole working directory + raw transcript | Complete | Large, leaks secrets, not portable across providers |

## Trade-offs
B is the source of truth; the native ref is only an optimisation for the same provider/account/node. C violates redaction and wastes space.

## Proposed decision
1. **B** with an optional native ref. The manifest contains: `schema_version`, goal/task id + version, worker lineage, the lease epoch at creation, the workspace (repo, base commit, patch/bundle for uncommitted changes, hash), evidence refs, decisions, remaining work, test results, context refs, a provider capability snapshot, a native session ref (opaque, with node/account affinity).
2. Blobs are stored content-addressed, written atomically + hash-verified; checkpoints are immutable.
3. Resume: same provider/account/node and capability `resume=supported` → native; otherwise → a new session + portable handoff; same task/worker lineage, retry history not reset.
4. The serialization format (JSON with a schema version is the candidate) is settled in P07.

## Consequences
Checkpoints are sensitive data → redacted before storage, scoped to vault/project, respecting retention/GC (ADR-0012). Unsynchronised code may be lost between two checkpoints — state this clearly to the user.

## POC to close
| Part | POC (node in the graph) | Condition | Gate |
|---|---|---|---|
| Local | `P07` → `P07.real` | Move a task between 2 providers with a checkpoint, between 2 node processes on 1 machine; goal and code revision restored correctly; no claimed hidden state. The M1 run with a mock provider = PROVISIONAL; closing the ADR needs a rerun with a real provider | M4 |
| Local | `P12` (1 machine) | `kill -9` / simulated partition → recovery from a checkpoint, manifest hash verified | M4 |
| Local | `P02.real`, `P03.real` | Real native resume behaviour; if unsupported, record capability `unsupported`; the ADR can still close because the portable checkpoint is the source of truth | M4 (evidence already required from M3) |
| Remote (`ADR-0006.remote`) | `P11.remote`, `P12.remote` | A real node is lost → checkpoint restored on another node; a disconnected MacBook does not lose runs | M5 |

M1 only needs the status of `P11.remote`/`P12.remote`: real evidence, or `BLOCKED-USER` with a mitigation (soft edge).

## POC evidence / risks (M1, 2026-12-01)
Status stays **proposed**. Per the table above, `P07` with a mock provider is PROVISIONAL; closing the ADR needs `P07.real` (BLOCKED-USER until a test account exists) and `P12`.

- **P07 local, PASS 3/3 checklist, PROVISIONAL-mock** ([P07.md](../poc/results/P07.md)). POC code in `poc/P07-handoff/`. TL rerun: fmt, clippy, `cargo test --offline` all exit 0 (11 integration + 2 unit tests).
  - A type-B checkpoint can be created and restored: manifest + content-addressed blobs, atomic writes, 0444 files, hash verified on every read.
  - Restore runs in another process and node, goal and `head_commit`/tree match. Tampering with the manifest or a blob is detected, without leaving a half-restored workspace.
  - `not_transferable` must declare `hidden_reasoning`, `provider_opaque_cache`, `native_session_state`.
  - Native resume has **not run for real**. The native/portable decision function is only a policy.
- **Proposal for Decision #4 (not settled):** JSON + `schema_version` + `deny_unknown_fields` + in-memory migration (v1 → v2 without rewriting the file) + id = sha256 of the manifest bytes. Still open:
  - the bytes are not canonical, the id depends on field order;
  - not compared with other formats;
  - large blobs not measured.
- **Mandatory requirements before checkpoints become product code (M4), drawn from the P07 review:**
  1. **Checkpoint git commands must not run commands configured by the workspace.** A TL probe showed `core.fsmonitor`, `filter.<x>.clean`, `diff.<x>.textconv`, `diff.external` in the worker's `.git/config` all run even with `core.hooksPath=/dev/null` (P07 F3).
     - Mitigation: the worker sandbox denies writes to `.git/config`, `.git/hooks/`, `.git/info/` (related to ADR-0003, P06); the checkpoint's git disables fsmonitor, ext-diff, textconv and uses no filters; or the checkpoint runs inside the same sandbox profile as the worker.
  2. **Redaction must cover the whole secret block and rescan after redacting.** PEM keys are currently only masked for the first 64 bytes (P07 F1). Secret names must match by token, not substring (F4: `max_tokens=` was wrongly rejected).
  3. **Bundles for unpushed commits**, mandatory before `P11.remote`/M5 (F5). P07 currently clones from the local source repo.
  4. **The resume capability has 3 states with a `source`** (mock/measured). Only choose native when `supported` has been measured in `P02.real`/`P03.real` (F6).
  5. The product v1 schema adds: `goal_id`, lineage `{worker, seq, parent, retries}`, acceptance status, decision reasons, `account_ref`, path checks for file refs (F7, F10).
