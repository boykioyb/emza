# M0 — Test checklist (M0 exit gate + POC M1 checklist)

Owner: QA-1 · M0-T05 · **Rework 2 2026-12-01 (F02/F03/F04/F05/F10, per the "Re-review — 2026-12-01" section of `review.md`, QA-2)** — aligned with `dependency-graph.md` §2.1/§2.4 (TL), `threat-model.md` §3/§5 (Security), `version-candidates.md`/`test-hardware.md` (DevOps), ADR-0013 (TL), and the PO decision in `STATUS.md` ("M0 re-review" section). The 2 outputs already exist and were cross-checked for this revision.

## Part A — M0 exit gate checklist

Per runs/M0/plan.md §Exit gate:

- [ ] 1. No critical decision remains hidden. Every open ADR (docs/adr/decisions.md) has a status, an owner, and a POC needed for closure. **Outside T05 scope — see `docs/adr/ADR-0001…0015-*.md` and the index in `decisions.md` (T02, TL).**
- [x] 2. The P01–P16 POC plan has measurable acceptance criteria, fixtures, hardware, an execution order, and a review. **Content DONE. Acceptance criteria and fixtures are in Part B/`fixtures.md`. The order matches `dependency-graph.md` §2.2/§2.4 (verified with the TL's §3 script, exit 0). Hardware follows `test-hardware.md` (DevOps). The 2 Mac Minis are still unavailable, so record PROVISIONAL/BLOCKED-USER per POC. M1 work that does not need that hardware can proceed.**
- [ ] 3. M0 engineering gate: the target tree, dependency allowlist, naming, and data/protocol conventions have been reviewed. ADRs cover conflicts, and the checklist maps to the backlog. **Owned by T02/T06 and assessed outside T05.**
- [ ] 4. review.md contains an independent review (T07, QA-2) of the POC acceptance criteria in this file. **F03/F04 rework is complete. QA-2 must review this revision again before M0-T05 can be considered done.**

Gate verdict for item (2): **PASS for content and dependencies, including hardware** under the PO's gate policy (STATUS.md, M0-T07). Items (1), (3), and (4) are outside T05's authority.

**F10 — sufficient conditions for the M1 gate (settled PO decision, "M0 re-review" section of `STATUS.md`):** each of the 16 POCs must have a reproducible, **recorded** result (one of PASS / PARTIAL / FAIL / BLOCKED-USER / PROVISIONAL-mock). No result may be left blank. A **critical** POC (P01/02/03/04/05/08/10/11/12) must be PASS, or BLOCKED-USER + mitigation if the blocker is a resource only the user can provide (`USER-accounts-spend`, `USER-hardware-p11`). **PARTIAL is insufficient to close M1 for a critical POC**, even when only part of it is incomplete. Only PASS or BLOCKED-USER + mitigation can close the M1 gate for a critical POC. A FAIL or PARTIAL result for a **non-critical** POC (P06/07/09/13/14/15/16) **does not block M1**, but requires a corresponding ADR update or backlog follow-up, and the related capability **must stay disabled** until that follow-up closes. **A non-critical POC with only a PROVISIONAL-mock or BLOCKED-USER result is treated as PARTIAL** (M1 can proceed, with the same follow-up and capability restrictions as above, per the PO's decision accepting the TL's proposal at the end of `STATUS.md`). A hard `Pnn` dependency edge in `dependency-graph.md` §2.4 requires **a recorded result** under this rule. For non-critical POCs, it accepts the applicable outcomes above.

## Part B — POC M1 checklist (P01–P16)

Acceptance format: each line specifies a concrete, measurable pass/fail condition. Numeric thresholds without a measured baseline are marked `(provisional)`. Replace proposed thresholds with actual measurements from the first run. Use them as hard pass/fail criteria only after establishing a baseline.

Required evidence format for every P (per testing-ci.md + security-observability.md):
`command run | exit code | commit/version | environment (OS, tool version) | log with secrets/tokens/account IDs redacted | expected vs actual | pass/fail | limits/known limitations`.
Do not log full prompts, tokens, headers, or real account IDs. Claim a pass only when evidence supports it.

### M1 execution order (by dependency, matching `dependency-graph.md` §2.2/§2.4)

Batches from the TL's graph (`deps delivery` block, §3 script — exit 0, valid topological order): **Batch 1** P01 P08 P10 P14 · **Batch 2** P02 P03 P09 P13 P11 · **Batch 3** P04 P06 P15 P16 · **Batch 4** P05 P07 · **Batch 5** P12. The linear order below (1→16) is a valid ordering of those 5 batches and preserves QA's choice in §2.2 (P08 before P02/P03).

| Order | P | Batch | Critical | Dependencies (matching `deps delivery`) | Allowed status (if USER resources are missing) |
|---|---|---|---|---|---|
| 1 | P01 | 1 | ✅ | M0 (no other POC dependencies) | **PASS** with evidence, or BLOCKED-USER+mitigation. PARTIAL cannot close M1 (critical). No USER-* resources required |
| 2 | P14 | 1 | | M0 | PASS/PARTIAL (non-critical). No USER-* resources required |
| 3 | P08 | 1 | ✅ | M0 | **PASS**, or BLOCKED-USER+mitigation. PARTIAL cannot close M1 (critical). No USER-* resources required |
| 4 | P10 | 1 | ✅ | M0 (UDS + mTLS loopback, real remote coverage at `P10`→`P11.remote`) | **PASS** (local scope), or BLOCKED-USER+mitigation. PARTIAL cannot close M1 (critical). Real remote coverage does not block M1 |
| 5 | P09 | 2 | | P10 | PASS/PARTIAL (non-critical) |
| 6 | P13 | 2 | | P08 | PASS/PARTIAL (non-critical) |
| 7 | P02 | 2 | ✅ | P08 (account-free work + mock = PROVISIONAL) | **PASS** for account-free work (critical, PARTIAL cannot close M1). `P02.real` = BLOCKED-USER (USER-accounts-spend) until M3 |
| 8 | P03 | 2 | ✅ | P08 (same as above) | **PASS** for account-free work (critical, PARTIAL cannot close M1). `P03.real` = BLOCKED-USER until M3 |
| 9 | P11 | 2 | ✅ | P08, P10 (local: control plane + 2 node processes on 1 machine) | **PASS** for the scope covering 1 machine (critical, PARTIAL cannot close M1), or BLOCKED-USER+mitigation. `P11.remote` = BLOCKED-USER (USER-hardware-p11) until M5. Mitigation = simulate with 2 processes and label PROVISIONAL |
| 10 | P04 | 3 | ✅ | P02, P03 (Keychain/LaunchAgent, Emza test secrets) | **PASS** for work that needs no real accounts (critical, PARTIAL cannot close M1). `P04.real` = BLOCKED-USER until M3 |
| 11 | P06 | 3 | | P02, P03 | PASS/PARTIAL (non-critical) |
| 12 | P15 | 3 | | P09, P10, P14 | PASS/PARTIAL (non-critical) |
| 13 | P16 | 3 | | P01, P08, P13 | PASS/PARTIAL (non-critical) |
| 14 | P05 | 4 | ✅ | P04 (env allowlist + denial of methods with side effects, using a mock) | **PASS** for the blocking mechanism (critical, PARTIAL cannot close M1). Real quota/billing = UNKNOWN until `P05.real` (BLOCKED-USER until M3) |
| 15 | P07 | 4 | | P02, P03, P06, P14 (mock provider = PROVISIONAL) | PASS/PARTIAL (non-critical). `P07.real` awaits `P02.real`/`P03.real` and must run before M4 |
| 16 | P12 | 5 | ✅ | P07, P11 (local: kill -9 + simulated partition on 1 machine) | **PASS** for the scope covering 1 machine (critical, PARTIAL cannot close M1), or BLOCKED-USER+mitigation. `P12.remote` = BLOCKED-USER (USER-hardware-p11) until M5 |

Note: Cross-checked against `dependency-graph.md` §2.2 ("QA's chosen order: run P08 before P02/P03") and §2.4 (`deps delivery` block, verification script exit 0). The table above corrects the dependency discrepancies identified in `review.md` (F03/F04): the previous version incorrectly listed P10→P08, listed P11/P13→P08+P10 together, and put P12 before P07. The "Allowed status" column applies the PO's gate policy (STATUS.md, M0-T07). For **critical** POCs (rows with ✅), only **PASS** or **BLOCKED-USER + mitigation** can close the M1 gate. **PARTIAL is insufficient**, even when only a small part is missing. For **non-critical** POCs, PASS/PARTIAL/FAIL all allow M1 to proceed, and **PROVISIONAL-mock/BLOCKED-USER are also treated as PARTIAL** (M1 can proceed, but follow-up is required and the capability stays disabled, per F10 above). Mock results are always PROVISIONAL and cannot close an ADR.

**Single source for all `.real`/`.remote` edges below:** `dependency-graph.md` §2.4, `deps delivery` block, lines 301–307 (`P02.real: P02 USER-accounts-spend`; `P03.real: P03 USER-accounts-spend`; `P04.real: P04 P02.real P03.real`; `P05.real: P05 P04.real`; `P07.real: P07 P02.real P03.real`; `P11.remote: P11 USER-hardware-p11`; `P12.remote: P12 P11.remote`). Cite these 7 lines for all `.real`/`.remote` references below, including `P12.remote → P12 + P11.remote` (line 307, via `P11.remote` on line 306). Do not cite these edges from ADRs or from other interpretations in this file.

### Detailed checklist

**P01 — Rune native macOS, IME, resize, split, streaming** · Critical · Fixture: fixtures.md#P01
- [ ] Type VI/JA text through an IME. All characters are preserved and preedit appears in the correct position.
- [ ] Resize min↔max 5 times in succession. Content remains unclipped and the app does not crash.
- [ ] Split into ≥2 panes. Each pane scrolls and takes focus independently.
- [ ] Run the mock stream at ≥20 tokens/s and measure the actual p95 frame latency (provisional, with no hard threshold yet).
- [ ] **Multiwindow:** open ≥2 independent Rune windows simultaneously (2 panes in the same window do not qualify). Each window keeps its own state and focus, and closing 1 does not crash the other. Evidence: screenshot/log of each window before and after closing 1. Source: `version-candidates.md` §2 has a "Multiple windows and overlays" section, but DevOps "only read the heading and has not read the contents," so P01 must verify actual behavior.
- [ ] Fail on lost input, a UI hang >2s (provisional), a crash, or a lack of window independence (a crash in 1 window crashes another).
- Non-goal: measurements on production hardware and multi-monitor benchmarks.
- Rune **candidate** commit `71add23e` (branch `dev`, no release or official pin yet, per `version-candidates.md` §2 and ADR-0001 `proposed`). **The actual pin for the M1 P01 run remains UNKNOWN until the run**, as stated in `fixtures.md:4`. Record the actual commit/revision used in the evidence. The candidate above is tentative. The upstream toolchain observed at this candidate commit is Rust 1.99.1/edition 2024. The actual MSRV remains UNKNOWN, and P01 can determine it by trying builds with progressively older versions if needed.

**P02 — Claude Code headless: stream, auth, resume, compact, interrupt** · Critical · Fixture: fixtures.md#P02
- [ ] The headless stream returns events that match the schema. Record the schema **observed when running the CLI version pinned for the POC** (candidate: npm `@anthropic-ai/claude-code` dist-tag `stable` 2.1.330, or 2.1.322 on the dev machine if a different version is pinned). Record the exact pin in the evidence, per `version-candidates.md` §7.
- [ ] Resume returns the correct session/task ID and previous context. **Record the observed outcome:** PASS if behavior matches the description above, or "unsupported" if the CLI does not support it. Run the pinned version to verify the behavior.
- [ ] Compact reduces the context size while preserving the original acceptance criteria. Record the observed outcome (PASS/FAIL/unsupported).
- [ ] Interrupt stops execution within a measured time (provisional ≤5s, to be updated with actual measurements).
- [ ] Explicitly mark any unsupported operation (e.g. fork) as "unsupported" based on observed behavior.
- [ ] **Authentication outcome — 3 required cases for the exact pinned CLI version, covering 3 distinct conditions:** (a) **metadata without an account** (`--version`, `--help`, within the "no login required" scope in `dependency-graph.md:194`): the commands **must SUCCEED** while logged out (exit 0, correct information printed) **without** an auth error. Record PASS if they succeed without login, or FAIL for any auth error, crash, or hang. (b) **operations that require an account** (logged out, invoking an operation that actually requires an account: stream/resume/compact/interrupt): **must return a clear auth error** without crashing or hanging. Record PASS/FAIL from observed behavior. (c) **authorized account** (`P02.real`, user-provided test account under `USER-accounts-spend`): login succeeds, the stream/resume/compact/interrupt cases above can run, and the observed PASS/FAIL/unsupported outcome is recorded. This scope is BLOCKED-USER until M3. Record results only once resources are available.
- The blocker has been reduced: a CLI version candidate is available (`version-candidates.md` §7), but releases are nearly daily (H risk). Record the exact pin used for the fixture run because schemas can differ across versions. Work requiring a real account (login) = `P02.real`, BLOCKED-USER until `USER-accounts-spend` is available (M3, see the single source cited above).

**P03 — Codex app-server: initialize/model discovery/stream/resume** · Critical · Fixture: fixtures.md#P03
- [ ] `initialize` returns a capability map with a protocol version. Record the actual outcome using the pinned app-server version (candidate: npm `@openai/codex` 0.172.0 / stable GitHub release `rust-v0.172.0`, dev machine 0.167.0). Record the exact pin because `app-server` labels itself `[experimental]`.
- [ ] Model discovery returns the provider's actual model list, without hardcoding. Record the observed outcome directly.
- [ ] Stream + resume behave as in P02. Record the observed outcome (PASS/FAIL/unsupported).
- [ ] **Authentication outcome — 3 required cases** (same structure as P02): (a) **metadata without an account** (`generate-json-schema` and equivalent login-free commands within the scope of `dependency-graph.md:194`): **must SUCCEED** while logged out without returning an auth error. (b) **operations that require an account** (`initialize`/model discovery/stream/resume while logged out): any operation that actually requires an account must return a clear auth error. (c) **authorized account** (`P03.real`, `USER-accounts-spend`): login succeeds and model discovery/stream/resume return actual PASS/FAIL/unsupported outcomes. BLOCKED-USER until M3.
- The blocker has been reduced: an app-server version candidate is available. Regenerate the schema for the exact pin before declaring P03 a pass (TL's note: "The Codex 0.172.0 schema has yet to be regenerated. The contract currently matches 0.167.0." P03 must do this work). Work requiring a real account = `P03.real`, BLOCKED-USER until M3 (see the single source cited above).

**P04 — Two accounts per provider** · Critical · Fixture: fixtures.md#P04
- [ ] Use 2 isolated profiles (separate config directories and keychains). No account A credential or session appears in account B's context.
- [ ] **(1) Process FAIL — stored evidence is unredacted:** logs, transcripts, and artifacts **saved in the report** during P04 must contain no plaintext tokens, API keys, session cookies, or real account IDs. Run a grep pattern check (`Authorization:`, `Bearer `, `sk-`, `api_key`, test email/account ID) across all evidence files **before attaching them to the report**. If the check finds anything, redact it before saving it as evidence and continue the test. Record a separate evidence-handling FAIL (a QA/harness collection error), and assess (2) separately.
- [ ] **(2) Capability/provider FAIL — a secret appears unexpectedly in raw output:** if the **original raw output** (before QA redaction) contains a secret or token somewhere it was never intended to be, record a FAIL for the specific provider and capability. Examples include a leak into a transcript sent to a model, plaintext displayed in the UI/stdout without going through the credential broker, or a write to a file outside the OS secret store. Record the provider and capability separately (e.g. "Claude Code CLI 2.1.330, `-p` mode: leaks `ANTHROPIC_API_KEY` into the transcript with `--verbose`"). Separate provider/capability reporting **still affects the overall verdict**. If this required case fails, **P04 is FAIL overall**, even if the failure was classified or the evidence was redacted before attachment.
- [ ] Headless login: record specific observed limitations (e.g. interactive OAuth is required).
- [ ] **Headless fallback follows ADR-0013 (authoritative source, lines 45–51)/threat-model T04/T11 in this 3-step order:** (a) first try running the provider in a **LaunchAgent in a logged-in user session** (ADR-0003, decision #4). (b) If Keychain/OAuth is still inaccessible after step (a), explicitly disable that provider's OAuth capability on the node ("unsupported", and the scheduler assigns no tasks for that provider to the node). (c) Use an API key only when the account is configured for API billing and the user has explicitly approved a budget (`USER-accounts-spend`). Never transition from (b) to (c) automatically. No plaintext credential file appears on disk as a fallback at any step.
- **Overall P04 verdict:** PASS only if both (1) and (2) PASS (no required case exposes secrets and the evidence is redacted according to procedure). Fail on any cross-leakage, or if required case (2) fails (a secret appears in raw output). **P04 is FAIL even if the issue was recorded separately by provider/capability or the evidence was redacted.** If case (1) fails (evidence was unredacted before attachment), record a separate process FAIL and verify (2) independently. Also fail if the system switches to an API key automatically (skipping LaunchAgent or the budget requirement) without a user-approved budget.
- The 2 **real** accounts per provider = `P04.real`, BLOCKED-USER until `USER-accounts-spend` is available (M3). Config directory/keychain isolation with Emza test secrets can run in M1.

**P05 — Quota and billing** · Critical · Fixture: fixtures.md#P05
- [ ] Compare measured quota (from the provider) with the internal estimate and record the numeric difference (no hard threshold, provisional). Real quota/billing = UNKNOWN until `P05.real`.
- [ ] **Strict subscription-only mode must BLOCK the operation** under ADR-0013. When an operation's cost/billing cannot be verified (measured/estimated = UNKNOWN), the system **fails closed** by refusing to execute the method. A warning alone is insufficient.
- [ ] **Method allowlist for the Codex adapter (ADR-0013 decision #1, line 34):** deny by default. Only allowlisted methods are permitted. Deny every other method, including new or unfamiliar methods in an unverified version, until classified. There are 3 distinct operation groups (ADR-0013 §Context): (1) read quota (`account/rateLimits/read`, `account/usage/read`) — **on the allowlist**, with no side effects. (2) Consume earned reset credit (`account/rateLimitResetCredit/consume`) — **off the allowlist**, denied by default. (3) Send a nudge email to the workspace owner (`account/sendAddCreditsNudgeEmail`) — **off the allowlist**, denied by default. Test 3 cases: group 1 can be called and returns data, groups 2 and 3 are denied by default because they are absent from the allowlist, and attempts to call either produce a denial log. **Add a 4th case** that calls any method outside the classified list (an unfamiliar or mock method). The same allowlist mechanism must deny it by default, even though the method is unknown.
- [ ] Env allowlist: remove `ANTHROPIC_API_KEY`/`OPENAI_API_KEY` from the provider process environment unless the account is configured for API billing and the user has approved a budget (ADR-0013 decision #1).
- Fail if the system allows unintended spend (a warning is insufficient), a group 2/3 method can be called without denial, or billing is UNKNOWN and the system proceeds as if the operation were free.
- Quota measured on a real account = `P05.real`, BLOCKED-USER until M3.

**P06 — Parallel workers/worktrees**
- [ ] 2 workers edit different files in 2 worktrees. Both finish independently without false conflicts.
- [ ] 2 workers deliberately edit a shared file. The conflict is explicitly detected without a silent overwrite.
- [ ] Merge and run tests after combining the work. Record the pass/fail result.

**P07 — Cross-provider/node handoff**
- [ ] The checkpoint includes the objective, acceptance criteria, completed/remaining work, decisions, file refs + revision, and test result.
- [ ] On restore to another provider/node, the goal + code revision match the checkpoint.
- [ ] Explicitly mark hidden reasoning and opaque cache as "not transferable".

**P08 — OS sandbox and gateway** · Critical · Fixture: fixtures.md#P08
- [ ] A Slack send through mock MCP is denied and produces an audit log.
- [ ] An outbound curl request from the sandbox is denied.
- [ ] Unauthorized subprocess spawning is denied.
- [ ] Access to files outside the project or to secrets is denied.
- [ ] Browser navigation to a domain outside the allowlist is denied.
- [ ] **TC-T05-01 (path traversal/zip slip, threat T05 — a separate case from "OS sandbox"):** extraction of an archive containing a `../` entry (zip slip) is rejected before writing to disk (no files are written outside the target directory). A symlink entry pointing outside the target directory is rejected the same way. An extracted entry exceeding the configured size (size bomb) is blocked before exhausting disk or RAM. Fixture: a sample malicious archive created for the test. See fixtures.md#P08.
- Fail if any channel gets through, if a blocked action lacks an audit record, or if a zip slip/symlink/size-bomb writes outside the target directory.
- If the sandbox API on macOS/Linux does not support a capability in practice, record "capability disabled" and make no sandboxing claim for it (per security-observability.md). The specific OS-level mechanism (Seatbelt/`sandbox-exec` — DEPRECATED per `man sandbox-exec`, or containers) is covered by ADR-0003/0008 (proposed, with P08 as the primary required POC). P08 measures actual behavior on the dev machine while those ADRs are still proposed.

**P09 — Native PTY**
- [ ] A multi-tab PTY runs a TUI (vim/htop) without breaking the layout.
- [ ] Unicode (CJK, emoji, combining marks) renders correctly.
- [ ] Resizing the PTY with the window changes the child process's actual terminal size (verify with `stty size` or equivalent).
- [ ] Ctrl+C sends SIGINT to the correct child process without killing another process.
- [ ] Input lease: when 2 clients contend, only 1 can write. The 2nd request is denied with a clear message.

**P10 — Daemon IPC and remote operation** · Critical · Fixture: fixtures.md#P10
- [ ] **Local scope (M1, real evidence):** UDS + mTLS RPC over loopback on 1 machine. Close the UI while a job is running. The job continues on the daemon (confirm ongoing progress through logs or side effects). Reopen/reconnect and receive all missed events by cursor, with no lost events or unmarked duplicates.
- [ ] **Remote scope (`P10`→`P11.remote`, BLOCKED-USER until M5):** apply the same 2 acceptance criteria over a real network between 2 Mac Minis. If the hardware is unavailable in M1, record BLOCKED-USER + mitigation. M1 loopback is a valid proxy for the IPC mechanism only, excluding real-network latency and packet loss.
- Fail if the job stops when the UI closes or a reconnect duplicates or loses events. Applies to the 2 scopes when evidence is available.

**P11 — Two Mac Mini nodes** · Critical · Fixture: fixtures.md#P11
- [ ] **Local scope (M1, 2 node processes on 1 machine — real evidence for this scope):** enrollment of 2 nodes with a short-lived token succeeds. Reject expired or invalid tokens. The scheduler selects the correct node by capability filter. Heartbeats arrive regularly. When a heartbeat is overdue past the (provisional) threshold, mark the node unavailable. Aggregate quota per account equals total quota used across the 2 nodes, without double-counting or incorrect division.
- [ ] **TC-T06-01 (node impersonation, threat T06):** mTLS case — a connection with a missing or incorrect certificate is rejected at the handshake before reaching the application layer. Revocation case — when a trusted node is revoked, reject its next heartbeat/task assignment immediately. Record the revocation command timestamp and the first denied request timestamp. The gap must qualify as immediate, with no delayed acceptance window.
- [ ] **Remote scope (`P11.remote`, BLOCKED-USER — requires `USER-hardware-p11`, mandatory before M5):** 2 real Mac Minis on the same LAN, MacBook disconnected, and a real partition. If hardware is unavailable in M1, record `PROVISIONAL (simulated with 2 processes/VMs)`. This result does not verify real hardware or close `ADR-0003.remote`/`ADR-0004.remote`/`ADR-0006.remote`/`ADR-0007.remote`.

**P12 — Partition/crash** · Critical · Fixture: fixtures.md#P12 · Depends on P07, P11 (`dependency-graph.md:299`: `P12: P07 P11`)
- [ ] **Local scope (M1, 1 machine):** simulate a network disconnection (firewall rule/kill socket) between 1 node and the control plane. On return, reject the node's old lease before reauthentication (no duplicate side effects). The control plane recovers the task from its checkpoint after marking the node lost. Reconcile known side effects without repeating completed actions.
- [ ] **TC-T10-01 (replay with the same identity on retry/reconnect, threat T10):** resend the same event/task (same correlation ID/sequence) after a node reconnects or a client retries. Invoke the mock side effect (e.g. Slack send, mock spend) exactly **1 time** and log "already processed" for the duplicate. Test separately for (a) a retry after a client timeout when the previous request already arrived and (b) a reconnect after a short disconnection. Fail if the mock side effect is called ≥2 times for the same correlation ID in any case.
- [ ] Document the control plane as a single point of failure (MVP) and make no HA claim.
- [ ] **Remote scope (`P12.remote`, BLOCKED-USER — requires `USER-hardware-p11`, mandatory before M5):** test a real network partition between 2 Mac Minis (unplug the cable or disable Wi-Fi). Simulation via `pfctl`/kill socket only qualifies as PROVISIONAL (simulated) if hardware is unavailable and cannot close `ADR-0006.remote`/`ADR-0007.remote`.
- Fail (all scopes) on duplicate side effects, an incorrect HA claim, or a replay that invokes the mock side effect again.

**P13 — Plugin runtime**
- [ ] Install the local mock plugin. Register resources/tools within the scope declared in the manifest.
- [ ] API/resource calls outside the declared scope are blocked.
- [ ] Dynamic settings take effect according to the declared apply_mode (instant/next request/...).
- [ ] **Crash isolation — evidence from either of the 2 mechanisms under consideration in ADR-0008 (process or WASM) is acceptable. A process list is optional:** deliberately crashing the plugin leaves the core process running. For an isolated process, confirm via process list/log. For a WASM sandbox, confirm via trap/exception boundary logs (the error is caught at the WASM boundary and the panic does not propagate to the host). This evidence **is sufficient** because WASM creates no separate process (see `fixtures.md:26`).
- [ ] Verify via the code path/logs that plugins cannot access the DB directly.

**P14 — Vault and SQLite**
- [ ] Schema migration N→N+1: row counts and checksums match before and after, with no data loss.
- [ ] Backup → restore: restored data matches the original (checksum).
- [ ] Scoped FTS search: a cross-vault query returns no results (no leakage).
- [ ] Durable events: kill the process mid-transaction. On restart, no committed events are lost and no "ghost" events appear (recorded events that never actually occurred).

**P15 — Resource lifecycle**
- [ ] Idle session >15m (candidate): suspend and record a measurable RSS reduction (before/after).
- [ ] Orphaned worktree (no lease/process): run GC as dry-run → authorize → verify, preserving worktrees with leases or dependencies.
- [ ] When a queue/cache exceeds configured limits, evict/throttle without an OOM or crash.

**P16 — Browser/UI automation (2 variants: web browser AND self-development automation on Rune)**
- [ ] **Variant A — browser automation (mock/real depends on the target):** use a dedicated profile separate from the user's personal profile. Semantic actions (find by accessibility label, click, type) work on a static internal test page (mock — PASS can close this in M1). Explicitly record any headless limitations (CAPTCHA, passkeys, etc.) as steps that could not be completed. Skipping a step cannot count as a pass.
- [ ] **Variant B — separate TC for semantic automation of Rune's own UI (self-development outside the browser):** use Rune headless mode (render PNG, dump element tree, script input, per `version-candidates.md` §2 "Headless / automation") to (a) dump the element tree of 1 sample Emza view and verify that the control can be found by accessibility label/role without fixed coordinates, (b) script clicks, typing, and file drag-and-drop on the control via the Rune headless API, and (c) compare the dumps before and after each action to confirm the expected state change. This is a different case from P01 (P01 tests real user typing/resizing. P16-B tests automated control of Emza's own UI). Record "UNKNOWN — adequacy for UI automation" if Rune's headless API cannot support (a)/(b)/(c) (per `version-candidates.md` §2: "Adequacy for UI automation of Emza itself: UNKNOWN").
- [ ] **Distinguish mock/real by provider/capability:** Variant A on an internal test page = mock, PROVISIONAL for "getting through CAPTCHA/passkeys on a real site" (this is untested and no pass is claimed). Variant B on real Rune UI = real evidence for the automation capability itself, independent of external providers/accounts.
- Fail if Variant A skips CAPTCHA/passkey and claims a pass, or Variant B cannot dump and match state through an accessibility label (report UNKNOWN. Code inspection cannot substitute for an actual run).

### Tests carried forward after M1 (F02 — per `threat-model.md` §5 and the PO decision in `STATUS.md`/"M0 re-review")

The following threats have gates **outside P01–P16**. The cases are defined in `threat-model.md` and will be run or rerun under backlog items in milestones after M1. They are recorded here to keep them visible at M0 closure. They are outside QA's M1 execution scope.

| TC | Threat | Gate (milestone/backlog) | Milestone and conditions | Execution owner |
|---|---|---|---|---|
| TC-T09-01 (a) | T09 audit tampering/self-approval — primary gate | **M4-03a** (child item of M4-03 Leader delegation) | Case 1: the bot principal cannot UPDATE/DELETE the audit table. Case 2: deny a Leader bot's request to approve its own privilege escalation/delegation and audit "self-approval denied". **Must PASS before delegation is enabled in M4**. Require PASS evidence for this case before enabling delegation. | TL (M4-03), QA-1 verification, Security review |
| TC-T09-01 (b) | T09, rerun when scope expands | **M7-07** (BA-2 proposal, SO-8) | Rerun case 1 and case 2 from (a) with Leader approval of project changes/learning enabled in M7. The expanded scope must still deny self-approval and preserve full audit coverage. | BA-2 adds to the official backlog, QA-1 verification, Security review |
| TC-T13-01 | T13 self-update supply chain | **M11-03** (self-development UI automation and stable update supervisor, `backlog.md:79`) | The supervisor refuses installation of an unsigned artifact or one signed by the wrong publisher. Block downgrade below the stable version except for an approved rollback. Verify that rollback restores the correct binary+migration. | DevOps (update supervisor), TL confirms the gate, Security review |
| TC-T14-01 | T14 XSS in privileged UI | **M6-05** (local packages / plugin contributes pages-fields-custom views, `backlog.md:53`) | A canary script in a plugin-contributed view cannot execute outside its own view (CSP/sandbox/iframe isolation). Test with a sample plugin that attempts script injection/DOM access in the host chrome. | Dev-7 (Frontend), Design (UX/UI) rendering review, Security review |
| TC-T16-01 | T16 package supply chain | **M10-01** (Marketplace/private registry, `backlog.md:72`) | The registry rejects imports with a package hash/signature mismatch. Flag typosquat-like names before permitting installation. Enforce lockfile pins with no silent auto-upgrades. | Dev-3 (Backend, registry), BA-2 cross-check, Legal (if licensing applies), Security review |

TC-T05-01 (P08), TC-T06-01 (P11), and TC-T10-01 (P12) **stay in Part B** above. They already have acceptance criteria and fixtures and run in the same M1 batch as their underlying POCs.

The cases carried forward in the table above **do not block M0** (M0 only requires the threat model to identify gates and owners, completed in `threat-model.md` §3) and **do not block M1** (their gates belong to milestones after M1). The related capabilities (M4 delegation, M7 Leader approval of learning, M11 real self-update, M6 plugin-contributed UI views, M10 marketplace/registry) must stay disabled until the corresponding TC passes, under F10 in Part A.

## POCs with acceptance criteria still to be finalized and why

All P01–P16 have minimum measurable acceptance criteria in Part B, cross-checked against `version-candidates.md`/`test-hardware.md` (T04) and `dependency-graph.md`/ADR (T02). The remaining UNKNOWNs require upstream or hardware confirmation and remain open until evidenced by running P01–P16. Internal documentation is already sufficient.

- **P01, P09, P16-B**: Rune's actual MSRV, Telex/VNI and Hiragana/Kana IME via winit ("incomplete" per upstream PLAN.md), docking/split, the terminal widget, and adequacy for automation all remain UNKNOWN upstream. P01/P09/P16 will measure them directly without waiting for more internal documentation.
- **P02, P03**: version candidates are available (`version-candidates.md` §7), but CLI/app-server versions change rapidly. Acceptance criteria must use the exact pin at run time. P03 must regenerate the schema for 0.172.0 before treating the result as current.
- **P02.real, P03.real, P04.real, P05.real**: real billing/quota/account behavior is UNKNOWN until `USER-accounts-spend` is available (BLOCKED-USER until M3, per ADR-0013 and `dependency-graph.md:290–293`).
- **P08**: the OS-level mechanism (Seatbelt/`sandbox-exec`, DEPRECATED per `man`, or containers) remains proposed in ADR-0003/0008. P08 measures actual behavior on the available dev machine while the ADRs are still proposed.
- **P11, P12 (remote)**: availability of 2 real Mac Minis is UNKNOWN, so remote work is BLOCKED-USER until M5 (`USER-hardware-p11`). Local work (1 machine) can proceed.
- **P13**: the isolation mechanism (process vs WASM) remains an open decision (ADR-0008). Acceptance criteria are functional and mechanism-independent. P13 can run in M1.

Once the user provides real accounts and 2 Mac Minis (decisions #2 and #3, see the table of 8 decisions sent to the owner), rerun the BLOCKED-USER items above, update them with actual PASS/FAIL outcomes, and close the corresponding ADRs/gates.
