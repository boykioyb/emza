# Delivery status
M0 DONE — conditional PASS (Re-review 3, QA-2, 2026-12-01). All other milestones NOT STARTED. No code, benchmarks, or POCs have been verified.

| Milestone | Status | Evidence | Blocker |
|---|---|---|---|
| M0 | DONE — conditional PASS (Re-review 3, 2026-12-01) | docs/delivery/runs/M0/review.md:207; graph check exit 0, injecting M1:~P05 and desktop:runtime exit 1; rg credential scan exit 1, 0 matches (65 paths) | No blocker. For follow-up before M1 starts, see "M0 closure" |
| M1 | IN PROGRESS (per `docs/delivery/milestones.md`) | docs/delivery/milestones.md | — |
| M2 | IN PROGRESS: run 1 (UI slice using mocks) merged into `m2/integration`, with most tasks SUBMITTED; run 2 follows ADR-0028: batch 1 merged in integration round 18, batch 2 in round 20, and R2-44 in round 21 (19 tasks SUBMITTED, code complete, acceptance tests outstanding); the test phase has yet to run | docs/delivery/runs/M2/, "Integration" section below; [run2/break-task.md](docs/delivery/runs/M2/run2/break-task.md) | Exit gate has yet to be assessed; R2-51, R2-52 BLOCKED-USER (Q13, Q3) |
| M3 | IN PROGRESS (code): plan merged in round 18 ([runs/M3/plan.md](docs/delivery/runs/M3/plan.md), 40 tasks); ADRs 0029..0033 proposed (round 19), with additions finalized in round 20; M3-T21 merged in round 20; round 21 merged backend batch 1 (T02..T06, T09), the `claude-code` package (T12), the `codex` package (T13), and T22, all SUBMITTED; Codex CLI pin raised to 0.173.0 (owner, 2026-12-04) | docs/delivery/runs/M3/ | Exit gate requires real providers (BLOCKED-USER, Q1 of the M3 plan) |
| M4 | NOT STARTED | — | — |
| M5 | NOT STARTED | — | — |
| M6 | NOT STARTED | — | — |
| M7 | NOT STARTED | — | — |
| M8 | NOT STARTED | — | — |
| M9 | NOT STARTED | — | — |
| M10 | NOT STARTED | — | — |
| M11 | NOT STARTED | — | — |
| M12 | NOT STARTED | — | — |

## M0-T05 (QA-1) — POC acceptance + fixtures + M1 execution order
Outputs are docs/poc/fixtures.md and docs/delivery/runs/M0/test-checklist.md. All 16 POCs (P01–P16) have measurable pass/fail acceptance criteria, fixtures (mock/test accounts, with no real credentials), an environment, an evidence format, and a proposed M1 execution order based on dependencies. P01/02/03/04/05/08/10/11/12 are marked critical. No POCs have run (outside T05 scope). Blocker: T02 (ADR-*.md, dependency-graph.md) and T04 (version-candidates.md, test-hardware.md) were unpublished at the time of writing (2026-12-01 13:xx), so cross-checking was not possible. Items that depend on specific versions or hardware (P02, P03, P05, P08, P11, P12, P13, P14, P16) are marked UNKNOWN/PROVISIONAL in the 2 output files and require updates from TL/DevOps followed by QA review. Independent review (T07, QA-2) is still pending.

## Specification update v1.1
Engineering standards added; implementation and POC status unchanged. All new CI commands and dependency candidates require validation. No code or tests executed for Emza itself.

## M0-T04 (DevOps) — version candidates + test hardware
Outputs are docs/delivery/runs/M0/version-candidates.md and test-hardware.md (checked 2026-12-01 via the crates.io/GitHub/npm APIs and commands on the dev machine, with no pinning, installation, cloning, or builds). Update: Rune is anomalyco/rune (owner confirmed), still in pre-release, with no tag or crates.io release. The upstream Rune toolchain at commit 71add23e is Rust 1.99.1 (actual MSRV UNKNOWN), with a Git revision pin and 8 crate patches. UNKNOWN: Telex/VNI/Japanese IME, docking, multi-window limits, VoiceOver, and terminal widget (P01/P09/P16). Missing: 2 Mac Minis, Claude/Codex test accounts, and VN/JP IMEs on the dev machine.

## M0-T07 (QA-2 review, PO summary) — 2026-12-01
Round 1 verdict: **FAIL**. PASS: T01. Conditional PASS: T02, T04. FAIL: T03 (F02), T05 (F02–F05), T06 (F08).
Independent evidence (review.md): `python3 -I -c "<script check-graph>" docs/architecture/dependency-graph.md` exit 0; injecting `desktop:runtime` exit 1; injecting `P08:P02` exit 1. Credential scan `rg --hidden --no-ignore ...` exit 1, 0 matching lines. Build, CI, and POCs have yet to run (outside M0 scope).
PO decision for F01 (gate policy when only the user can supply missing resources):
- M1 can close when each critical POC has real evidence or a BLOCKED-USER status with an explicit mitigation. BLOCKED-USER applies only when the blocker is a resource only the user can supply (Mac Mini, provider account). Mock evidence is PROVISIONAL and does not close an ADR.
- USER edges in the graph are soft for M1/M2 and hard for M3 (P02–P05 need real provider evidence) and M5 (remote P11/P12 need 2 real Mac Minis).
- Split the local and remote gates. The local portions of P11/P12 and ADR-0006/0007 can close with evidence from 1 machine for M2/M4. The remote portions block M5.
Fixes in progress: F01/F05 TL; F02/F05 Security; F03/F04 QA-1; F06/F07 DevOps; F08 BA-2. QA-2 will re-review the fixes before M0 closes.

## M0 rework (PO summary, 2026-12-01 13:55)
Fixed and self-reported: F01/F05 (TL — graph exit 0, 10 injection controls exit 1), F02 + half of F05 (Security — threat model §5 adds TC-T05/T06/T09/T10/T13/T14/T16-01), F06/F07 + F05 test-hardware (DevOps), F08 (BA-2 — 139 MUST + 1 SHOULD, 11 gaps mapped to M1-07/M2-01a/M2-01b/M3-07/M7-07). Still open: F03/F04 (QA-1, in progress) and QA-2 re-review of all F01–F08. M0 remains open.

## M0-T05 rework 2 (QA-1, 2026-12-01 ~14:10) — F02/F03/F04/F05/F10
Edited `docs/delivery/runs/M0/test-checklist.md` and `docs/poc/fixtures.md` (only 2 files, no POC runs, no real credentials):
- **F02:** Added "Follow-on tests after M1" — TC-T09-01 (a) M4-03a (primary gate, PASS before enabling delegation in M4), (b) M7-07 (rerun); TC-T13-01 → M11-03; TC-T14-01 → M6-05; TC-T16-01 → M10-01. TC-T05/T06/T10 remain in Part B (P08/P11/P12).
- **F03:** Changed the P12 header from "Depends on P11" → "Depends on P07, P11" (matches `dependency-graph.md:288`); replaced `P14.real-account`, which is absent from the graph, with `P02.real, P03.real, P04.real, P05.real`; identified Rune as a **candidate** (the actual M1 pin is UNKNOWN), matching `fixtures.md:4`; added 1 reference for all `.real`/`.remote` edges, pointing to `dependency-graph.md:290–296`, including `P12.remote: P12 P11.remote`.
- **F04:** Added auth outcomes for 2 cases in P02/P03 (no account per `dependency-graph.md:194` and an authorized `P0x.real` account). P04 distinguishes FAIL (1) stored evidence has not been redacted (procedural) from FAIL (2) a secret appears unexpectedly in raw output (provider/capability, recorded separately by name). P13 accepts evidence of WASM traps or isolation without requiring a process list.
- **F05:** Added the LaunchAgent step in P04 before turning off OAuth (ADR-0013 lines 45–51). P05 replaces "denylist" → default-deny method allowlist (ADR-0013 line 34) and adds an unknown/unclassified method case.
- **F10:** Documented the M1 gate criteria per the PO decision: 16/16 POCs have recorded results (PASS/PARTIAL/FAIL/BLOCKED-USER/PROVISIONAL-mock); critical POCs must PASS or be BLOCKED-USER with mitigation; non-critical FAIL/PARTIAL does not block M1 but requires ADR/backlog follow-up and the associated capability must stay disabled.
No POCs have run (out of scope). Awaiting the next QA-2 re-review.

## M0 re-review (QA-2, 2026-12-01 ~14:00) + PO decision
Re-review verdict: **FAIL**. Closed: F07, F08 (traceability), F01 (resource gate). Open: F02 (Critical, T09 gate), F03, F04, F05, F06. New: F10. Independent evidence: check-graph exit 0; injecting P11:USER-hardware-p11, P02:USER-accounts-spend, and desktop:runtime each exited 1; checklist matches the edges and batches for 16/16 POCs; credential scan exit 1, 0 matches. Build/CI/POC: NOT RUN.
Final PO decision:
- **T09 gate:** Split TC-T09-01. (a) Prevent self-approval and self-escalation, with an append-only audit trail for approval and delegation actions → proposed item **M4-03a** (sub-item of M4-03 leader delegation), which must PASS before delegation is enabled in M4. (b) Rerun TC-T09-01 when extending leader approval to project changes/learning → **M7-07**. Owners: Security (threat), BA-2 (mapping), QA-1 (checklist).
- **F10 — M1 gate criteria:** Each of the 16 POCs must have a reproducible, recorded result (PASS / PARTIAL / FAIL / BLOCKED-USER / PROVISIONAL-mock). Critical POCs must PASS, or be BLOCKED-USER with a mitigation when a resource only the user can supply is missing. A non-critical FAIL/PARTIAL does not block M1, but requires an ADR update or backlog follow-up and the corresponding capability must stay disabled. A hard edge in the graph requires a recorded result, regardless of whether that result is PASS.
Fixes in progress: Security (T09), BA-2 (M7-07/M4-03a), TL (F06 skeleton:34, F10 graph + decisions.md:16 + ADR-0003), DevOps (F05 allowlist, F06 license), QA-1 (F02 follow-on test cases, F03, F04, F05, F10 checklist). QA-2 will then conduct re-review 2.

### M0 follow-up Low (QA-1, 2026-12-01 ~14:20) — F03 re-review 3
Edited `docs/delivery/runs/M0/test-checklist.md` and `docs/poc/fixtures.md` (only 2 files, with assessment criteria unchanged):
- `test-checklist.md:51` and `fixtures.md:6`: the old line references (290–296, "line 296 via line 295") no longer matched the current `dependency-graph.md`. Updated them to lines 301–307 (`P02.real`→301, `P03.real`→302, `P04.real`→303, `P05.real`→304, `P07.real`→305, `P11.remote`→306, `P12.remote`→307, "line 307 via line 306").
- `test-checklist.md:135`: `dependency-graph.md:288` → `:299` (actual line for `P12: P07 P11`).
- `fixtures.md:27`: added "depends on P07, P11" (previously listed only P11) and cited `dependency-graph.md:299`.
- `test-checklist.md:71`: corrected "2 mandatory cases" to "3 mandatory cases" to match the 3 listed cases (a)(b)(c).
No POC runs or real credentials.

### M0 rework round 2 — PO checked the files (2026-12-01 ~14:30)
- Security/BA-2/TL/DevOps/QA-1 reported completion. The PO verified that "denylist" remains only in the checklist explanation; M4-03a appears in the threat model (2), engineering map (7), and checklist (1); `P14.real-account` remains only in review.md (quoting the earlier finding); skeleton:34 identifies 1.99.1 as the upstream Rune toolchain and makes no claim that it is the minimum.
- Graph check: `python3 -I -c "$script" docs/architecture/dependency-graph.md` exit 0; `--inject-delivery 'M1:~P05'` exit 1.
- PO decision: accept the TL proposal at dependency-graph.md:225. A non-critical POC with only PROVISIONAL-mock or BLOCKED-USER is treated as PARTIAL (does not block M1, requires follow-up, and leaves the capability disabled).
- Minor open item: version-candidates.md:128 still contains the stale instruction "record as 'not cross-checked'" (Low).
- Next: QA-2 re-review 3.
- User decision #8 (owner, 2026-12-01 ~14:35): host the git remote on the GitHub account https://github.com/boykioyb. Default repository name is `emza` (unconfirmed). The repository has yet to be created or pushed. Run `git init` and create the remote at the start of M2, following the rule against AI attribution in commits and PRs.

## M0 closure — conditional PASS (PO, 2026-12-01 ~14:50)
Re-review 3 (QA-2, review.md:207): F04 closed; the QA criteria portion of F10 closed; F01/F02/F05/F07/F08 closed. Build, CI, P01–P16 NOT RUN (outside M0 scope).
Follow-ups are non-blocking for M0 and must be completed before M1 starts:
- TL (Medium): the check-graph script fails to detect **missing** hard edges (removing `M1 → P13` still exits 0). Check that M1 has all 16/16 hard edges for P01–P16 before using the script as the automated M1 gate.
- QA-1 (Low): fix stale line references in test-checklist.md:51,135, fixtures.md:6 (graph §2.4: P12 line 299, .real/.remote lines 301–307); list both P07 + P11 in fixtures.md:27; change P02 "2 mandatory cases" → 3 cases.
- DevOps (Low): stale note in version-candidates.md:128 and conflicting license for `interprocess` 2.4.11 on lines 64 vs 114.
- Security (Low): the summary sentence in threat-model.md:96 omits M4-03a.
- PO: add the 6 proposed IDs (M1-07, M2-01a, M2-01b, M3-07, M4-03a, M7-07) to backlog.md when planning M1/M2.

### M0 follow-up — PO checked the files (2026-12-01 ~15:00) — closed
- TL: dependency-graph.md §2.5 `deps required` (57 edges); added a direct check for mandatory edges to the script. PO rerun: actual graph exit 0; `--drop-delivery M1:P13` exit 1 (`ERROR required: thiếu cạnh cứng M1 -> P13`); temporary version with P13 removed only from line 332 exit 1; `--inject-delivery 'M1:~P05'` exit 1. QA-2 has yet to independently review the script fix → include it in the M1-T17 review.
- QA-1: test-checklist.md:51/71/135, fixtures.md:6/27. The PO verified P02 has "3 mandatory cases", P12 fixtures list "P07, P11", and references 301–307 match the graph.
- DevOps: version-candidates.md:64 `interprocess` = `0BSD OR Apache-2.0` matches line 114. Line 128 now reflects the current state.
- Security: threat-model.md:96 includes M4-03a (primary) + M7-07 (rerun).
- Credential scan (sk-/ghp_/AKIA/private key) across docs + STATUS.md: exit 1, 0 matches.
- PO: added 6 IDs to backlog.md (M1-07, M2-01a, M2-01b, M3-07, M4-03a, M7-07). milestones.md: M0 DONE, M1 IN PROGRESS.

## M1 — Technical POC: kickoff (PO, 2026-12-01 ~15:05)
Plan: docs/delivery/runs/M1/{plan,break-task,test-checklist,review}.md. POC code lives in `poc/Pnn-<slug>/` (disposable, outside the workspace), and results live in `docs/poc/results/Pnn.md`.
Batch 0: M1-T00 toolchain pin (DevOps). Batch 1 (P01 P08 P10 P14) starts once T00 has a result.
Defaults for user decisions #2/#3/#8: no accounts or spending → `.real` BLOCKED-USER; run P11/P12 as 2 processes on 1 machine; use the macOS dev machine.

### M1-T00 / M1-07 toolchain — PASS (DevOps; PO checked the files 2026-12-01)
- Rune revision pin `71add23e500d76f4fc62802b5b8203ed111c6c03` (upstream dev has `27807fd8`, 1 commit newer and unnecessary for M1). Rust 1.99.1 + clippy/rustfmt/wasm32. The machine default stays at 1.94.1.
- PO checks: `git rev-parse HEAD` in poc/rune-upstream matches the pin; `rustup toolchain list` includes 1.99.1; `cargo +1.99.1 deny --version` exit 0 (0.22.2); poc/out/hello.png is a 640x400 PNG. Build/run/test of the `hello` example follows DevOps evidence (exit 0). The PO did not rerun the build.
- Evidence: docs/poc/results/M1-07-toolchain.md. Still unverified: real GUI/IME/resize (P01), git dependency + [patch] from an external crate, wasm32 build, `cargo deny check` (M2), and actual Rune MSRV.
- Open Low item: version-candidates.md:128 still says cargo-deny requires ≥1.95 with the machine on 1.94.1. The machine now also has 1.99.1 (fix during M1-T17 review).
- Start batch 1: T01 P01 (Dev-7/Dev-8), T02 P08 (Security), T03 P10 (Dev-1), T04 P14 (Dev-4).

### M1 batch 1 — results (PO checked 2026-12-01 ~15:40)
| POC | Owner self-assessment | PO assessment against the M1 gate | PO rerun |
|---|---|---|---|
| P01 Rune UI (critical) | PARTIAL | PARTIAL — real VI Telex / JA Hiragana IME requires manual input → BLOCKED-USER (owner asked to try typing); the cause of the missing draft A marker during a repeat run is unclear → Dev-7 to investigate | pending (GUI) |
| P08 sandbox (critical) | "Conditional PASS" | **PARTIAL** — browser allowlist outstanding (does not qualify as BLOCKED-USER), structured audit PARTIAL → Security rework. Finding: `sandbox-exec (deny default)` SIGABRT on macOS 27.0 → TL to document in ADR-0003/0008 | `run-all.sh` exit 0, archive case REJECTED/benign EXTRACTED |
| P10 IPC (critical) | PASS local; remote BLOCKED-USER | PASS local (awaiting QA-2 review) | `cargo test` 12 passed, exit 0 |
| P14 vault/SQLite | PASS | PASS (awaiting QA-2 review). The `search()` function enforces FTS scoping. Raw MATCH exposes another vault → depends on P13 to keep plugins from accessing the DB | `cargo test` 6 passed, exit 0 |
Credential scan of docs + 4 POC directories: exit 1, 0 matches.
Batch 2 started (T02/T03 dependencies have results. The remaining browser/audit work in P08 is outside what P02/P03/P09/P11/P13 depend on): P09 Dev-2, P13 Dev-3→P03 Dev-3, P02 Dev-1→P11 DevOps+Dev-1.

### M1 batch 1 rework + batch 2 (first part) — PO checked 2026-12-01 ~16:10
| POC | Owner | QA review | PO assessment | PO rerun |
|---|---|---|---|---|
| P01 Rune UI | Dev-7: missing marker occurred in 0/10 native runs, earlier cause UNKNOWN; manual checklist available | — | PARTIAL, awaiting owner manual IME check (P01.md) | pending (GUI) |
| P08 sandbox | Security: PASS (browser through the allowlist proxy, JSON audit for 6 channels) | pending | **PARTIAL** — TL verified that `(deny default)` works with `(allow file-read* (literal "/"))` added. The claim that "default-deny is not feasible" in P08.md is incorrect → Security to rerun sections 0, 2–4 under deny default | `run-all.sh` exit 0 |
| P10 IPC | Dev-1: PASS local | QA-2: PARTIAL — a future cursor receives `caught_up` | PARTIAL → Dev-1 to fix | `cargo test` 12 passed |
| P14 vault | Dev-4: PASS | QA-2: PARTIAL — `cargo fmt --check` exit 1 | PARTIAL → Dev-4 to fix | `cargo test` 6 passed; fmt exit 1 (confirmed) |
| P09 PTY | Dev-2: 5/5 | pending (Dev-5) | awaiting review | `cargo test` 5 passed; fmt exit 0 |
| P13 plugin | Dev-3: 5/5 | pending (QA-2) | awaiting review | `cargo test` 6 passed; fmt exit 0 |
| P02 Claude Code | Dev-1: (a)(b) PASS, (c) BLOCKED-USER; stream/interrupt PARTIAL | pending (QA-1) | awaiting review | `cargo test` 9 passed; fmt exit 0 |
- ADRs: TL updated ADR-0003/0005/0008/0010 + decisions.md (still Proposed). The PO adopted the default proposed by TL: use B1 Seatbelt `(deny default)` as the primary boundary, disable the capability as a fallback (no automatic fallback to `allow default`), and smoke-test default-deny at node startup. The owner can change this.
- P02 finding: the Claude Code auth error has no machine-readable code. The adapter recognizes it using the string `Not logged in` → risk from wording or locale changes.
- Credential scan of docs + poc (excluding target and rune-upstream): 0 matches.
- Coordination: Dev-3 on P03; DevOps + Dev-1 on P11 (after Dev-1 fixes P10).

### M1 — update, 2026-12-01 15:10 (PO)
PO reruns: P10 `cargo test` 14 passed (including `future_cursor_is_an_explicit_error_not_caught_up`), fmt exit 0; P14 fmt --check exit 0, 6 tests passed; P11 Dev-1 version 4 tests passed, DevOps version `scripts/run-local.sh` exit 0 (42 PASS, 0 FAIL); P03 6 tests passed, fmt exit 0; P08 `run-all.sh` exit 0, 0 FAIL. Credential scan of docs/ + poc/ matched only the scanning command's own regex at M0/review.md:103, which contains no secret.

| POC | Implementer | Independent review | PO assessment |
|---|---|---|---|
| P01 Rune UI | PARTIAL | — | PARTIAL, awaiting an owner manual IME check (BLOCKED-USER) |
| P08 sandbox | PASS (rework 3, under `(deny default)`) | TL rechecked the mechanism | **PASS** |
| P10 IPC | PASS local, fixed FutureCursor | QA-2 re-review in progress | awaiting re-review |
| P14 vault | PASS, fmt fixed | QA-2 PARTIAL (fmt only) | **PASS** (sole finding closed, PO confirmed fmt exit 0) |
| P09 PTY | 5/5 | Dev-5 PASS (F01–F03 Minor, Dev-2, deferred to M2) | **PASS** |
| P13 plugin | 5/5 | QA-2 PASS | **PASS** |
| P02 Claude Code | (a)(b) PASS, (c) BLOCKED-USER | QA-1 PARTIAL — P02-F01 Major: CLI opens 3 HTTPS connections without logging in | PARTIAL → Security to identify egress destinations |
| P11 multinode | PASS local PROVISIONAL (2 implementations, Dev-1/DevOps), remote BLOCKED-USER | QA-2 review in progress | awaiting review; TL to choose reference implementation and exit codes |
| P03 Codex | PARTIAL (initialize lacks capability map) | QA-1 review in progress | awaiting review |

In progress: Security P02-F01; QA-2 P10 re-review and P11 review; QA-1 P03 review; TL P11 decision. Pending start: P04–P07, P12, P15, P16.

### 2026-12-01 15:20 — PO assessment after P10/P11/P02-F01/P03 reviews; batch 3 starts
PO reruns: P10 `cargo test --offline` 14 passed exit 0; P11 (Dev-1 version) 4 passed exit 0; P02 9 passed exit 0. Cross-checked the P10, P11, and P03 sections of review.md, the P02-F01 section of P02.md, and the "TL Decision" section of P11.md.

| POC | Review | PO assessment |
|---|---|---|
| P10 IPC (critical) | QA-2: PASS local, P10-F01 closed | **PASS** local; remote BLOCKED-USER (M5) |
| P11 multinode | QA-2: PASS local for both implementations; DevOps corrected 5 unconditional PASS lines | **PASS** local PROVISIONAL (Dev-1 version); remote BLOCKED-USER. Consolidation of the 2 versions under ADR-0004 #7 is follow-up work |
| P02 Claude Code | QA-1 PARTIAL; P02-F01 confirmed: destination `api.anthropic.com`, honors `HTTPS_PROXY`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` → 0 CONNECT | **BLOCKED-USER + mitigation**: account-free portion PASS; real stream/interrupt/resume/compact require an account → P02.real (M3). F02 locale → M2 backlog (Dev-1) |
| P03 Codex | QA-1 PARTIAL; `initialize` lacks the field by upstream schema design in 0.167.0, capability is at `modelProvider/capabilities/read` | PARTIAL → Dev-3 to verify the capability RPC offline and F02; Security to identify egress for P03-F01 |

PO decision (default, ADRs remain Proposed until T17): P11 uses Dev-1's implementation as the reference, with the DevOps measurement script running against the Dev-1 binary. Node exit codes 64/65/76/77/78 follow ADR-0004. Claude Code child processes spawned by Emza set `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` by default, with a minimal egress allowlist of `api.anthropic.com:443` (add to ADR-0013/P08 in T17).

Batch 3 starts: T10 P04 (Security + Dev-3), T11 P06 (Dev-2), T12 P15 (DevOps), T13 P16 headless browser portion (Dev-6; Rune semantics await P01). Fixes: Dev-1 + DevOps consolidate P11; Dev-3 handles P03-F02 and capability RPC; Security handles P03-F01.
Pending start: T14 P05 (awaits T10), T15 P07 (awaits T11), T16 P12 (awaits T15). P01 awaits an owner manual IME check.

### 2026-12-01 — PO assessment of batch 3 after independent reruns
PO reruns (`cargo test --offline`): P11 7 passed (exit 0), P03 8 passed (exit 0), P06 3 passed (exit 0). P16 `evidence/final-run.log` ends in exit=0: the proxy permits example.com and blocks example.net.

| POC | Status | Notes |
|---|---|---|
| P08, P09, P13, P14 | PASS | |
| P10 | PASS local | |
| P11 | PASS local PROVISIONAL | DevOps is updating the harness to use the Dev-1 binary, verify actual exit codes, and clean up evidence/ |
| P02 | BLOCKED-USER + mitigation | Egress allowlist api.anthropic.com:443 + CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 |
| P03 | BLOCKED-USER + mitigation | Account-free portion passed. Codex calls chatgpt.com and github.com and honors HTTPS_PROXY. It has no flag to turn off that traffic, so the mitigation is a proxy allowlist. P03.real moves to M3 |
| P04 | PARTIAL | Security finished profile isolation. Dev-3 is implementing the adapter, followed by QA-1 review |
| P06 | Self-PASS 3/3 | Awaiting Dev-5 review |
| P16 | PARTIAL | Browser/proxy portion passed. Rune portion is blocked on P01. Awaiting Dev-5 review |
| P01 | PARTIAL | Awaiting manual IME check by the user (Telex, Hiragana) |
| P07 | Started | TL + Dev-4 implement, QA-2 reviews. TL also handles T17 (ADR-0013 egress) |
| P15 | Not started | DevOps will start after the P11 harness is done |
| P05, P12 | Pending start | P05 starts after P04, P12 after P07 |

Blocker: DevOps ran 2 threads that overwrote each other's scripts/ at 15:19–15:20, so P11 evidence/ contains 1 run marked FAIL (1/70). DevOps is cleaning it up.

### 2026-12-01 15:45 — PO checks after reviews of P06/P16 (Dev-5), P07 (Dev-4), and P11 consolidation (DevOps)
| POC | Evidence independently checked by the PO | Status |
|---|---|---|
| P06 | Dev-5 review: PASS, 14 negative cases; F01–F03 Minor (Dev-2) | PASS (local Git; mock adapter PROVISIONAL) |
| P16 | Dev-5: P16-A PASS; P16-F02 Major — proxy does not validate the port (`CONNECT example.com:80` gets through) | PARTIAL; P16-B BLOCKED-USER via P01; F02/F04 assigned to Security |
| P07 | `cargo test --offline` exit 0 (2+11 passed) | Self-PASS, PROVISIONAL-mock; awaiting QA-2 review |
| P11 | evidence/run-*.txt: last 6 runs 71 PASS/0 FAIL, 2 older FAIL runs kept as evidence; harness/ DEPRECATED | PASS local PROVISIONAL; awaiting QA-2 re-review |
| P04 | Security: isolation PASS. Dev-3 stopped mid-task (Codex quota exhausted until 18:21), leaving src/lib.rs unfinished | PARTIAL; adapter reassigned to Dev-2 |
| P15 | directory not yet created | Assigned to DevOps |
| P12 | — | TL + Dev-4 to start if break-task permits |
| ADR-0013 | Dev-4 added the egress allowlist section | TL to review and add host:port; Proposed |

### 2026-12-01 15:50 — Owner decision: prioritize UI + features
- Owner: "Reviews are holding us up too much. Prioritize the UI and features."
- M1 no longer blocks M2/M3 from starting. Open POC work (P04 adapter, P05, P12, P15, P16-F02/F04 proxy fixes) continues in parallel. QA review becomes **non-blocking** and can follow later. Major security findings must still be fixed before enabling the associated features.
- Start a vertical UI slice with a mock provider: minimal Rust workspace + native shell (Rune) + group/thread/chat/composer + mock streaming. Limit M2 foundation work to what the UI slice needs.
- This is an exception to the M1 gate in dependency-graph.md/plan.md. TL records the exception in an ADR (Proposed). MUST requirements for secrets, egress, and credentials remain unchanged.
- Main risk: P01 (Rune IME Telex/Hiragana) still needs a manual check. If it fails, the UI shell needs a different direction.

### 2026-12-01 ~15:50 — TL: P07 review + M1-T17
| Command (TL rerun) | Directory | Exit | Result |
|---|---|---:|---|
| `cargo fmt --all -- --check` | `poc/P07-handoff/` | 0 | clean |
| `cargo clippy --all-targets --offline -- -D warnings` | `poc/P07-handoff/` | 0 | 0 warning |
| `cargo test --offline` | `poc/P07-handoff/` | 0 | 11 integration + 2 unit tests passed |
| TL probe outside the repo, `cargo test --offline -- --nocapture` | `<scratch>/drafts/p07-review` | 0 | logged observations: a PEM key escaped redaction (F1), UTF-8 panic (F2), workspace git executes commands via fsmonitor/filter/textconv/ext-diff (F3), `max_tokens=` was misidentified as a secret (F4) |

- P07: TL accepted PASS for 3/3 checklist items, PROVISIONAL-mock. "Redaction" was downgraded to PARTIAL. High findings F1/F3 became pre-M4 requirements in ADR-0006. No POC code changes.
- T17: ADR-0013 egress section adds rules 4–8: Codex works with deny-all, prevent proxy bypass, Seatbelt permits only the loopback port (unverified), do not replace the env allowlist, match `host:port` (P16-F02). ADR remains Proposed.
- Files changed by TL: `docs/adr/ADR-0013-cloud-cost-account-terms.md`, `docs/adr/ADR-0006-checkpoint-format-native-portability.md`, `docs/adr/decisions.md`, `docs/poc/results/P07.md` ("TL Assessment" section), `STATUS.md`. `poc/P07-*` unchanged.
- Incident: at ~15:28 TL overwrote Dev-4's `Cargo.toml` and `src/lib.rs` in `poc/P07-handoff/` by creating files without first checking the directory. Dev-4 rewrote them.
- Open items: QA-2 independent verification is pending; `P07.real` BLOCKED-USER; Seatbelt limiting access to the loopback proxy port remains unverified.

### 2026-12-01 ~16:15 — TL: ADR-0013 egress + M1-T16/P12 kickoff
- ADR-0013, "Egress allowlist per CLI": cross-checked against P02-F01 and P03-F01. Rule 7 was rewritten as follows:
  - match the allowlist by `host:port` (`:443` only), normalizing the host before matching (P16-F02/F03);
  - deny literal IP destinations;
  - also deny resolved IPs that are not public: loopback, RFC 1918, link-local/metadata, CGNAT, ULA, IPv4-mapped;
  - connect to the exact IP that was checked (P16-F04).
  - Still unverified: Security is fixing the P08 proxy. The ADR remains **proposed**. `docs/adr/decisions.md` was updated accordingly.
- P12 started because P07 and P11 have results (`plan.md:24`).
  - Design in `docs/poc/results/P12.md`: lease and epoch in SQLite, CAS, effect journal, dedupe by correlation_id, netcut relay (no sudo/pfctl), fake clock, cases T1–T9, no HA.
  - Dev-4 implements in `poc/P12-partition/` (thread "P12 partition/crash (M1-T16)").
  - Deviation from break-task: the listed owner is Dev-1. Under PO decision 9f47f12d, TL handles design and Dev-4 handles data and implementation. QA-2 verifies.
  - Status is **RUNNING**, with results pending.

### 2026-12-01 ~17:00 — TL: shift priority to the M2 UI slice (assignment 92b6eb48)
- **ADR-0016 (proposed):**
  - M1 does not block M2/M3 from *starting*. The M3 slice (shell, group/thread/chat/composer, streaming) moves up and runs against a mock.
  - QA review is non-blocking. `scripts/ci-local.sh` is the blocking gate.
  - Major security findings still block the associated features.
  - "Empty crate" exception: crates must have minimal content and a README.
  - `dependency-graph.md` and the M2/M3 exit gates are unchanged; check-graph still exits 0.
  - Added a row to the ADR table in `docs/adr/decisions.md`.
- **M2 run docs:** `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`.
  - 20 tasks with owners, dependencies, acceptance criteria, evidence, and non-goals: UI Dev-7/Dev-8, backend Dev-3/Dev-1/Dev-4, QA Dev-6/Dev-5, CI DevOps.
  - M2-T00 (manual A-IME check) is the gate for composer M2-T13.
- **Workspace skeleton (M2-T01, DONE):**
  - 15 members: `crates/{domain,application,protocol,client,transport,storage,runtime,plugin-host,design-system,telemetry}`, `sdk`, `packages/providers/mock`, `apps/{desktop,server}`, `xtask`.
  - Rust 1.99.1, edition 2024, Rune rev `71add23e` + 9 patches.
  - Workspace lints: `unsafe_code=forbid` and deny unwrap/expect/panic/todo outside tests.
  - `cargo xtask check-architecture` checks graph, forbidden edges, cycles, external allow/deny, README, and `[lints]`.

| Command (repo root, offline) | Exit | Result |
|---|---:|---|
| `cargo generate-lockfile --offline` | 0 | 458 packages, new `Cargo.lock` |
| `cargo build --workspace --offline --locked` | 0 | includes Rune |
| `cargo fmt --all -- --check` | 0 | after `cargo fmt --all` |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 | after extracting the `ForbidRule` type (first run exit 101, `type_complexity`) |
| `cargo test --workspace --offline --locked` | 0 | 22 tests, including 2 headless Rune `Runtime` tests |
| `cargo xtask check-architecture` | 0 | 15 crates, 25 internal edges, 5 external edges |
| `cargo xtask check-architecture --inject domain:storage` (along with `desktop:storage`, `providers-mock:storage`, `--inject-ext domain:tokio`, `application:rusqlite`) | 1 | correctly detects forbidden edges |
| check-graph / `--inject-crate domain:storage` | 0 / 1 | PASS |
| `scripts/ci-local.sh` | 0 | 9/9 gates behaved as expected; log `docs/delivery/runs/M2/evidence/ci-local-20261201.txt` |
| `git init -b main` | 0 | local, **no commit yet, no remote** (baseline commit and secret scan are M2-T01c) |

- **Files created:**
  - Root: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `.editorconfig`, `.cargo/config.toml`, `.gitignore`.
  - Each member: `Cargo.toml`, `src/*`, `README.md`.
  - `scripts/ci-local.sh`, `docs/adr/ADR-0016-delivery-priority-exception-ui-slice.md`, `docs/delivery/runs/M2/*`.
- **Files edited:** `docs/adr/decisions.md`, `STATUS.md`. `poc/` untouched.
- **P12:** DEFERRED by the PO. Dev-4 recorded the status in `docs/poc/results/P12.md` (no code created, T1–T9 not run).
- **Unverified:**
  - `cargo deny` (needs network access for the advisory DB, task M2-T01b).
  - Opening an `emza-desktop` window on a real display (only headless tests so far).
  - A-IME (BLOCKED-USER, requires a person to type).
  - Independent review of T01 (DevOps, non-blocking).

### 2026-12-01 16:10 — PO: final M1 batch results + M2 UI slice assignments
- PO reruns: P04 `cargo test --offline` exit 0 (7 pass); P15 exit 0 (6 pass); `test_allowlist_proxy.py` exit 0; workspace build/clippy -D warnings/fmt --check exit 0.
- P04 adapter (Dev-2) complete, overall PARTIAL because P04.real is BLOCKED-USER. P15 PASS local PROVISIONAL-mock (DevOps, pending review). P16-F02/F03/F04 fixed in the P08 proxy (Security; dynamic DNS rebinding TOCTOU untested). P11 QA-2 re-review: PASS local (P11-R01 run count mismatch, owner DevOps). P07 QA-2: PARTIAL (P07-Q1 High, transformed inputs escape redaction, owner Dev-4, before M4).
- M2 assignments: T02 Dev-2 (replacing Dev-3, who hit the quota), T10 Dev-8, T11 Dev-7, T03 Dev-4, T04 Dev-1, T01b/T01c DevOps. T00 (IME) awaits the owner.

### 2026-12-01 16:15 — TL: record the PO default for A-IME (assignment 92b6eb48)
- No one has typed the A-IME cases (M2-T00). PO default: Dev-7 handles T11 (shell), then T14 (chat). **T13 composer BLOCKED** until A-IME-1…4 PASS. Do not build a temporary composer outside Rune.
- Edited `docs/delivery/runs/M2/break-task.md` ("16:15 update" section; T02 assignee Dev-3 → Dev-2 per the 16:10 PO decision) and `test-checklist.md` row S4 (NOT RUN → BLOCKED).
- No `scripts/ci-local.sh` rerun at this point: Dev-7 (`apps/desktop/src/shell/`), Dev-8 (`crates/design-system/src/components/`), and `crates/application/src/ports.rs` are undergoing parallel edits, so the gate result would not be representative. Rerun the gate for each DONE task.
- Open: a person to type the A-IME cases (owner or designee); T05/T07 still list Dev-3, with the PO to confirm after T04.

## M2-T01b/T01c (DevOps, 2026-12-01)
- deny.toml + cargo-deny gate enabled by default; `EMZA_CI_DENY=1 scripts/ci-local.sh` exit 0; secret scan 0 findings; local baseline commit, pre-push hook installed. Details: docs/delivery/runs/M2/break-task.md (Evidence M2-T01b/T01c section).

## M2-T05 (Dev-2, 2026-12-01)

- Plugin host runs the T04 mock over SDK stdio and forwards updates to `application::provider::ProviderSession`. Removed the forbidden edge to protocol and restored the SDK version re-export for the server. T07/T08 own envelope creation.
- `cargo test -p emza-plugin-host --offline --locked` exit 0 (17 PASS), `cargo xtask check-architecture` exit 0, `scripts/ci-local.sh` exit 0 (cargo-deny uses the offline advisory cache), secret scan exit 0.
- Scope includes `crates/plugin-host`, the port in `crates/application`, the corresponding entry in Cargo.lock, and T05 records. Daemon E2E, sandboxing, and descendant process cleanup remain unverified. Evidence in `docs/delivery/runs/M2/break-task.md`.

## 2026-12-01 — M2-T16a desktop event source (Dev-2)

- Added `apps/desktop/src/live_source.rs` and its module declaration in `main.rs`. The selector chooses the T09 client or debug playback in one place. Poll returns `EventEnvelope`, exposes S6 status, and preserves reconnection when the live connection drops.
- `cargo test -p emza-desktop --offline` exit 0, 44 PASS on the final run. CI exited 0 before parallel changes and exited 1 on the subsequent run due to fmt and telemetry redaction tests. [Evidence M2-T16a](docs/delivery/runs/M2/break-task.md#evidence-m2-t16a-khang-2026-12-01).
- Awaiting T08a/T16 for source selection at startup and verification of daemon UDS, the live banner, and E2E. QA has yet to verify independently.

## M2-T14 — S3 Chat preview (Dev-7, 2026-12-01)

- SUBMITTED. Replays 7/7 T10a fixtures in Rune chat, covering Stop/timeout/ack, Retry retaining the error, Unknown, scroll anchoring at the bottom, and virtual rows.
- Headless 9/9 exit 0, desktop 44/44 in CI, build and 6 dark/light screenshots exit 0. `scripts/ci-local.sh` exit 1 for formatting only in server, telemetry, and transport. T14 commands, files, and evidence (`docs/delivery/runs/M2/evidence/T14/README.md`).
- S3-2 debug p95 49,06 ms, max 51,82 ms. Native performance, VoiceOver, and history/reconnect/reopen after connecting the client remain unverified. Composer still awaits T13/IME.

### M2-T08b — Wiring daemon (Dev-3, 2026-12-01)
- The real backend connects transport, worker runtime, SQLite, and plugin host via configuration. Mock is enabled only in dev/test channels. Added scoped/limited SQLite queries and fixed the state transition when the mock opens a tool before the first delta.
- `CARGO_NET_OFFLINE=true cargo test -p emza-server -p emza-storage -p emza-runtime` exit 0, 28 tests including 9 wiring tests and all six T04 scenarios. `scripts/ci-local.sh` exit 0, including offline cargo-deny with the advisory cache.
- In-process evidence includes replay even after reopening SQLite, interrupt ACK, a provider exit becoming `run.failed`, and a worker independent of subscribers. Desktop/UDS E2E and run recovery after a daemon crash were unverified in T08b.

### 2026-12-01 20:44 — TL: split MVP work for parallel execution (assignment 09be7039)
- The 20:32 PO decision is recorded in `docs/delivery/runs/M2/break-task.md`, "2026-12-01 20:40 update" section.
  - T08 splits into T08a (Dev-1: transport + `main.rs`) and T08b (Dev-3: `wiring.rs`).
  - T16 splits into T16a (Dev-2: `live_source.rs`), T16b (Dev-4: `scripts/e2e-slice.sh`), and T16c (Dev-7: enable UI with the real daemon, after T14).
  - TL added T02b (wire request/response in `emza-protocol`, DONE) and T09b (Dev-4: UDS transport in `crates/client`).
  - **T13 conditionally unblocked:** implement after T14 using a Rune input, without a web view. No DONE or release until A-IME-1…4 PASS. If IME fails, record an ADR and consider rework.
  - T17 QA runs in parallel and is non-blocking.
- Finalized file boundaries (one owner per path) and 6 contracts: T02b wire, `wiring::backend() -> Result<_, (u8, String)>` seam, daemon env, daemon-driven scenario selection, `run_events` pull, and exit codes.
  - Env and exit codes reflect actual code at 20:44: supports explicit `EMZA_PROVIDER*` and the `EMZA_MOCK_*` shortcut.
  - Mock runs only in dev/test. Stable has no implicit provider and returns exit 78.
- Sent file boundaries and specific assignments to Dev-1, Dev-3, Dev-4, Dev-2, and Dev-7. The assignment to Dev-3 (change the `backend()` signature) failed because Dev-3's Codex account hit its limit until 01:25 on 02/12. By 20:41 someone had fixed this in `wiring/worker.rs`.
- T02b evidence (commands run with `CARGO_TARGET_DIR=target/tl-t02b`):
  - `cargo test -p emza-protocol --offline --locked` exit 0 (16 unit + 9 fixture).
  - `cargo clippy -p emza-protocol --all-targets --offline --locked -- -D warnings` exit 0.
  - `cargo fmt -p emza-protocol -- --check` exit 0.
- Server seam evidence (20:44, same target dir):
  - ~20:38 `cargo check -p emza-server --offline --locked` exit 101 (E0308); rerun at 20:44 exit 0.
  - `cargo test -p emza-server --offline --locked` exit 0 (9 passed).
  - `cargo build -p emza-server -p emza-providers-mock --offline --locked` exit 0.
- Ran the daemon manually with the socket and DB in a 0700 temporary directory (`~/.emza` untouched):
  - Missing `EMZA_PROVIDER`, default channel: exit 78.
  - `EMZA_PROVIDER=mock` with `EMZA_CHANNEL=stable`: exit 78.
  - `EMZA_PROVIDER=mock` with `EMZA_CHANNEL=test` (usage scenario): socket present, `listening` log, DB directory `drwx------`, file `-rw-------`. SIGTERM shutdown exits 143. The daemon does not yet shut down gracefully, recorded for T08a to review.
- Finding (Low, `apps/server/src/wiring.rs:57-66`): on the stable channel, missing `EMZA_PROVIDER` yields "mock provider requires dev or test channel" instead of "provider selection is missing". The exit code is correct, but the message is misleading for operators. Assigned to Dev-3 for when Dev-3's account quota resets.
- Files changed: `crates/protocol/src/control.rs` (new), `crates/protocol/src/lib.rs` (+2 lines), `docs/delivery/runs/M2/break-task.md`, `docs/delivery/runs/M2/test-checklist.md` (row S4), `STATUS.md`.
- Unverified:
  - `scripts/ci-local.sh` has yet to be rerun because of parallel edits.
  - Whether transport and client have switched to the protocol type (at 20:44 `ThreadDto` was still a separate struct; Dev-1 is editing transport).
  - The telemetry redaction test failure reported by Dev-2 has yet to be rechecked.
  - E2E over UDS has yet to run.

## M2-T12/T15 · Sidebar, Inspector, and banner (Dev-8, 2026-12-01)

- T12 PASS headless S2-1…S2-6. Covers group/thread creation, Vietnamese/Japanese search, ⌘N, F2, unread, and run status in the virtualized list.
- T15 SUBMITTED mock. Inspector opens from each run's footer, shows observed/Unknown, and masks free-form fields in Raw Events and clipboard output. The banner retains existing data, then simulates reconnect/restored. Integration points are `main.rs`, `shell/{mod,state,view,actions}.rs`, and the T14 chat hook. Features live in `apps/desktop/src/{sidebar,inspector,banner}`. Reuses T10a fixtures and the design-system Theme and components.
- `scripts/ci-local.sh` exit 0, 64 desktop tests passed. `cargo check -p emza-desktop --release --locked --offline` exit 0. Build and 5 `--snap` captures exit 0. T12 (`docs/delivery/runs/M2/evidence/T12/README.md`) · T15 (`docs/delivery/runs/M2/evidence/T15/README.md`).
- Awaiting T13/T16c for drafts, Send, and the real daemon. The wire still lacks queue wait time and safe full tool output. Native performance and VoiceOver await QA.

## M2-T13 + M2-T16c · Composer and desktop with the real daemon (TL covering for Dev-7, 2026-12-01 21:30)

- **T13 SUBMITTED (awaiting A-IME).** Composer uses a native Rune input (no web view): multiline, Enter sends / Shift+Enter inserts a newline, sending disabled during an active run (typing still allowed), Stop → `run.interrupt`, displays `run.failed` errors, and suppresses sending during IME preedit. 15 headless tests PASS; tests caught all 4 mutations (busy guard, IME guard, 2 focus retention points). T13 evidence (`docs/delivery/runs/M2/evidence/T13/README.md`).
- **T16c SUBMITTED.** One command, `scripts/dev-desktop.sh`, builds and runs the real daemon (dev channel + mock) on a socket in a 0700 temporary directory, then opens the app in live mode. Release is always live; debug requires `EMZA_DESKTOP_SOURCE=live`. Missing token/context values display "Unknown". T16c evidence (`docs/delivery/runs/M2/evidence/T16c/README.md`).
- Real-daemon testing found that the input lost focus after Enter. Fixed by calling `TextEdit::clear()` / `replace_text()` instead of creating a new `TextEdit`.
- Commands (`CARGO_TARGET_DIR=target/tl-t02b`):
  - `scripts/ci-local.sh` exit 0, 251 test pass, 0 fail, 1 ignored (log (`docs/delivery/runs/M2/evidence/T13/ci-local-20261201.txt`)).
  - `scripts/dev-desktop.sh --check` exit 0, 3/3 scenarios `usage`, `no_usage`, and `slow` with the real daemon (log (`docs/delivery/runs/M2/evidence/T16c/dev-desktop-check-20261201.txt`)).
  - `cargo test --offline --locked -p emza-desktop` exit 0, 79 pass, 1 ignored (real-daemon test, run via `--check`).
  - Opened a native window: daemon, mock, and app running; SIGTERM → rc 130, with no leftover processes or temporary directories.
- Files changed:
  - `apps/desktop/src/chat/{composer.rs,state.rs,live.rs,mod.rs,tests_composer.rs,tests_live_daemon.rs}`
  - live integration points in `apps/desktop/src/main.rs`, `apps/desktop/src/shell/{mod,state,actions,view}.rs`
  - `scripts/dev-desktop.sh` (new)
  - `docs/delivery/runs/M2/{break-task.md,test-checklist.md}`, `docs/delivery/runs/M2/evidence/{T13,T16c}/`, `STATUS.md`
- Blockers and unverified items:
  - A-IME-1…4 require a person to type with a real input method (BLOCKED-USER). Headless tests only simulate preedit.
  - Sending by physical keyboard in the native window has yet to be checked by a person.
  - Outstanding: S4-3 attachments, S4-4 drafts per thread and across restart, NFC normalization, the "Stop then send" dialog, and reloading history when the UI reopens. The sidebar still has the sample "research" group.

## M2-T14-F01 + T16c native screenshots (TL covering for Dev-7, 2026-12-01 21:50)

- **T14-F01 FIXED** (Major, awaiting Dev-5 confirmation). Chat run errors show only known codes with fixed messages (`chat/view.rs` `safe_error`). Wire messages and unknown codes never appear on screen or in a11y labels. Regression test `t14_f01_error_text_from_the_wire_is_never_shown` (3 cases, FAKE values). The 2 mutations both exit 101.
- **Native window screenshots with the real daemon** (`screencapture -l`) in `docs/delivery/runs/M2/evidence/T16c/`:
  - `native-streaming.png`: `slow` scenario, streaming, Stop button;
  - `native-done-usage.png`: `usage` scenario, completed, `tokens: 14 (observed)`, Read tool;
  - `native-error-masked.png`: `error` scenario, masked `provider_quota`.
  - Input used synthetic mouse/keyboard events in the background (clicking the input, typing text, Return) through the app's real send path. No mock hooks or human typing. This does not replace A-IME.
- **T16c-F01 (new, Minor) FIXED**: the first screenshot showed an unbroken string overflowing the window. Added `.wrap_anywhere()` in `chat/view.rs` and `chat/format.rs`. Test `t16c_long_unbroken_token_wraps_inside_the_transcript` fails when either fix is removed. Before screenshot: `native-streaming-overflow-before-fix.png`.
- Commands (`CARGO_TARGET_DIR=target/tl-t02b`):
  - `cargo test -p emza-desktop --offline --locked`: exit 0, 81 pass, 1 ignored.
  - `scripts/ci-local.sh`: exit 0, 253 pass (log (`docs/delivery/runs/M2/evidence/T16c/ci-local-20261201-f01.txt`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T16c/dev-desktop-check-20261201-f01.txt`)).
  - After each app launch: SIGTERM, leaving 0 processes and 0 `/tmp/emza-desktop.*` directories.
- Files changed:
  - `apps/desktop/src/chat/{view.rs,format.rs,tests_composer.rs}`
  - `docs/delivery/runs/M2/{review.md,break-task.md,test-checklist.md}`
  - `docs/delivery/runs/M2/evidence/{T13/README.md,T16c/}`
  - `STATUS.md`
  - `crates/design-system` unchanged (attempted a `StreamText` edit and reverted it; the remaining diff in the file is a pre-existing font change).
- Open:
  - A-IME-1…4 BLOCKED-USER.
  - Dev-8: share `safe_error` with Inspector (currently maps only 3 codes); move `.wrap_anywhere()` into `StreamText`; table cells in `format.rs` still need a fix.

## M2-T13/T16c rework for 4 PO findings (TL covering for Dev-7, 2026-12-01 ~22:00)

- **1. T14-F01:** regression test `t14_f01_error_text_from_the_wire_is_never_shown` now includes the exact case supplied by the PO: `provider_quota` + `"Bearer abc123 /Users/demo/.ssh"`. The original string appears in neither text nor labels. At the time, the label was `provider_quota · Provider báo đã hết hạn mức.`. Replacing `safe_error` with the original message in a mutation exits 101.
- **2. Keystrokes do not reach the input in the real window:**
  - Cause: after opening the app, no element had focus, so keystrokes (CGEvent or a person typing before clicking) went nowhere.
  - Fix: `chat/live.rs` calls `tx.focus_when_shown(composer::INPUT, false)` when bootstrap transitions to Ready.
  - Test `t16c_composer_has_focus_after_bootstrap_without_a_click`; mutation exit 101.
  - Native: type without clicking → Enter → user bubble and mock reply appear.
- **3. Titlebar:**
  - `App::titlebar(Titlebar::new(40))`, padding follows `Cx::chrome_insets()` (`shell/mod.rs`, `shell/view.rs`).
  - Test `titlebar_keeps_clear_of_the_window_controls`; 2 mutation exit 101.
  - Native screenshot: macOS controls no longer overlap text.
- **4. Header, footer, and sidebar:**
  - The chat header uses Design's `Breadcrumb` (with `Avatar`); the window footer uses `StatusBar` (`Unknown` until connection status is available).
  - In live mode, the sidebar shows only the daemon group (`general`). "research" is gone.
  - 3 tests, 5 mutations, all exit 101.
  - `crates/design-system` and `sidebar/` unchanged.
- **Native screenshots** (real daemon, final build) in `docs/delivery/runs/M2/evidence/T16c/`:
  - `native-idle-breadcrumb-statusbar.png`
  - `native-streaming.png` (reply in progress)
  - `native-done-slow.png` (completed)
  - `native-done-usage.png`
  - `native-error-masked.png`
  - `native-typed-no-click.png`
- Commands (`CARGO_TARGET_DIR=target/tl-t02b`):
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 257 pass, 1 ignored (log (`docs/delivery/runs/M2/evidence/T16c/ci-local-20261201-rework.txt`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T16c/dev-desktop-check-20261201-rework.txt`)).
  - `cargo fmt --all -- --check`: exit 0.
  - `cargo test -p emza-desktop --offline --locked`: exit 0, 85 pass, 1 ignored.
  - After capture: 0 emza processes, 0 `/tmp/emza-desktop.*` directories.
- Files changed:
  - `apps/desktop/src/shell/{mod.rs,view.rs,tests.rs}`
  - `apps/desktop/src/chat/{live.rs,view.rs,tests.rs,tests_composer.rs}`
  - `docs/delivery/runs/M2/{review.md,break-task.md,test-checklist.md}`
  - `docs/delivery/runs/M2/evidence/T16c/`
  - `STATUS.md`
  - `slice_tests.rs` unchanged.
- Open:
  - A-IME-1…4 and physical typing remain BLOCKED-USER; T13 is not DONE.
  - Connection status appears in 2 places (titlebar badge + `StatusBar`). Design/Dev-8 needs to choose one.
  - The left side of `StatusBar` shows the project name. Workspace path is not yet shown.
  - History does not reload when the app reopens.
  - Dev-8: share `safe_error` with Inspector; `.wrap_anywhere()` in `StreamText`; table cells in `format.rs`.

## M2-T17 follow-up: fix open review findings (Dev-8, 2026-12-02)

- **Fixed and covered by regression tests:**
  - Sidebar: centered the "Search threads…" placeholder (`.align_y(Align::Center)`); T12-F01 blocks unsafe control/`Cf` characters and invisible names; T12-F02 counts graphemes instead of code points; T12-F03 normalizes both sides to NFC during search; T12-F04 `rename` on a deleted ID returns `false` and keeps the dialog open.
  - Shell: removed the English "Connected" titlebar badge, leaving the Vietnamese `StatusBar`; updated the S1 test.
  - Inspector/chat: common `safe_error` in `src/safe_error.rs` (all 10 `error_code` values + `disconnected`/`protocol`); T15-F01 `timestamp_us` validates the day against the month and leap year; T15-F02 prevents a repeated `run.started` from resetting the clock and `Usage` Estimate/Unknown from overwriting Provider numbers (in both Inspector and the chat footer).
  - Design-system/chat: `wrap_anywhere` moved into `StreamText`; table cells in `chat/format.rs` use wrap_anywhere + test `s3_9b`.
- **New dependencies:** `unicode-normalization =0.1.26`, `unicode-segmentation =1.13.3` (desktop only; updated allowlist in `dependency-graph.md` and new `Cargo.lock`).
- **Commands:**
  - `cargo test -p emza-desktop`: exit 0, 95 pass, 1 ignored.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T17-fixes/ci-local.txt`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T17-fixes/dev-desktop-check.txt`)).
  - Dark/light `--snap` screenshots: `docs/delivery/runs/M2/evidence/T17-fixes/native-inspector-search-{dark,light}.png` (`screencapture` unavailable because the terminal lacks Screen Recording permission).
- **Main files changed:** `apps/desktop/src/{sidebar/{state,view}.rs, shell/{view,tests}.rs, inspector/state.rs, chat/{view,state,format,tests}.rs, safe_error.rs (new), main.rs}`, `crates/design-system/src/components/stream_text.rs`, `Cargo.toml`, `apps/desktop/Cargo.toml`, `Cargo.lock`, `docs/architecture/dependency-graph.md`, `docs/delivery/runs/M2/{review.md,evidence/T17-fixes/}`, `STATUS.md`.
- **Open:** T14-F02/F03/F04, T15-F03/F04, and the "0.000 ms observed" part of T15-F05 (English badge removed). See the T17 section of `review.md`.

## M2-T18: design system (Design, 2026-12-02)

- **Completed (crate `emza-design-system` + docs):** 37 Lucide v0.468.0 icons (ISC) + `Icon`/`IconButton` (accessible name and tooltip required); `Appearance` (Contrast/Density/reduce_motion), AAA high-contrast palette, focus ring token, static `Spinner` with reduced motion; rune-kit re-exports via `kit` (+ sidebar/titlebar/split_pane presets); `--example gallery` (dark/light/HC/compact, `--snap`). Existing component signatures were preserved.
- **Commands:** `cargo test -p emza-design-system --locked --offline`: exit 0, 49 pass; `cargo clippy --workspace --all-targets -D warnings`: exit 0; `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T18-design-system/ci-local.txt`)).
- **Evidence:** `docs/delivery/runs/M2/evidence/T18-design-system/gallery-{dark,light,hc-dark,dark-compact}.png`; audit `docs/ui/design-system-audit.md`.
- **Dependency:** no new crates. New assets: `crates/design-system/assets/lucide/` (SVG + ISC LICENSE), `scripts/gen-lucide-icons.py`.
- **Outstanding:** the app (`apps/desktop`) does not yet use `IconButton`/`kit`/density/HC (Dev-7); Inter/JetBrains Mono are not bundled; responsive breakpoints and command palette are missing; reduced motion is not tied to macOS settings; screen reader unverified; primary IconButton is not emerald.

## M2-T19: design system in the app (TL covering for Dev-7/Dev-8, 2026-12-02)

- **Completed (`apps/desktop/src`):**
  - Titlebar `kit::titlebar` + IconButton (⌘K, Inspector ⌘⇧I, Settings ⌘,).
  - Sidebar: disabled Inbox/My Work/Calendar kit rows, project heading, group header with icon button.
  - Thread header: `Breadcrumb` + tabs (only Chat enabled).
  - Composer: toolbar icons (Attachment disabled, Send/Stop), focus ring.
  - Theme from `Appearance` + system reduced motion; Settings saves density/contrast preferences.
  - ⌘K palette (new thread, settings, switch thread), ⌘N, ⌘⇧I, Tab order.
  - Copy/Retry/Inspect on hover over bot bubbles.
- **Minimal design-system changes:** `kit.rs` re-exports `KitState`; disabled `IconButton` reports its state to the kit (audit section 4).
- **Commands:**
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 296 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/dev-desktop-check.log`)).
  - `--snap` screenshots, 13 PNGs + tree: `docs/delivery/runs/M2/evidence/T19-app-design-system/`.
- **Files changed:**
  - `apps/desktop/src/`:
    - `shell/{actions,mod,prefs,state,tests,view}.rs`, `shell/header.rs` (new), `shell/tests_t19.rs` (new);
    - `sidebar/view.rs`, `chat/{view,composer,tests,tests_composer}.rs`, `inspector/view.rs`;
    - `slice_ui.rs`, `slice_playback.rs`, `slice_tests.rs` (only the title assertion, with rationale).
  - `crates/design-system/src/{kit.rs,components/icon.rs}`.
  - Docs: `docs/ui/design-system-audit.md` (sections 1, 4, 5), `docs/delivery/runs/M2/{break-task.md,review.md,evidence/T19-app-design-system/}`, `STATUS.md`.
- **Outstanding:**
  - `kit::split_pane` and `kit::sidebar` container (intentional deviation, rationale in audit section 4).
  - ⌘P; palette has no search input yet.
  - Project switcher, `@` button.
  - Persisting Dark/Light selection across launches.
  - Content in tabs other than Chat.
- **Unverified:** VoiceOver, real IME, keyboard and reduced motion in a real window, real-window screenshots (no Screen Recording permission).
- **No commit or push** (per the PO request).

## M2-T20: UI polish based on the opencode demo (TL, 2026-12-02)

- **Completed (all 8 PO points done headless):**
  - Removed the boxed layout: sidebar blends into the window background, traffic-light controls sit above it, and content is a thin-bordered panel with radius 12 and an inset of 8; ⌘K/Inspector/Settings moved into the panel header; sidebar collapse button sits at the top of the sidebar (saves the `sidebar_collapsed` preference).
  - Center chat column ≤760 (list + composer), user bubble ≤560.
  - Composer is 2 lines, with "Enter a message…" placeholder, Enter/Shift+Enter hint in the tooltip, and emerald Send.
  - Sidebar: removed "Coming soon", Personal/Groups labels, and persistent counts/times; metadata appears only on hover or when selected.
  - Flat tabs on the same row as the breadcrumb; moved "Mock data" to the panel footer.
  - Bot messages no longer show "Completed"; the collapsed "Used N tools ›" row opens details on click.
  - Text tokens 14/22, 13/20, 11/16; new size tokens `USER_BUBBLE`, `TAB_INDICATOR`, `CAPTION_ICON`, `PANEL_INSET`.
  - Fixed an issue found in screenshots where the `main` pane background covered the panel border (T20-F01).
- **Commands:**
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 310 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check.log`)).
  - `--snap` screenshots: 9 PNGs + tree at 1440x900 and 2 comparison composites with the opencode demo: `docs/delivery/runs/M2/evidence/T20-ui-polish/`.
- **Files changed:**
  - `apps/desktop/src/`:
    - `shell/{view,header,mod,prefs,layout,tests,tests_t19}.rs`, `shell/tests_t20.rs` (new);
    - `sidebar/view.rs`, `chat/{view,composer,state,mod,tests,tests_composer}.rs`, `chat/tests_t20.rs` (new);
    - `slice_tests.rs` (only the s5_9 assertion, with rationale).
  - `crates/design-system/src/{lib.rs,components/{mod,icon,thread_row,breadcrumb,message_bubble,composer_frame}.rs}`, `components/tab_bar.rs` (new).
  - Docs: `docs/ui/design-system-audit.md` (lines 6, 11; sections 4, 5), `docs/delivery/runs/M2/{break-task.md,review.md,evidence/T20-ui-polish/}`, `STATUS.md`.
- **Outstanding / unverified:**
  - Traffic-light placement in a real macOS window. In rail mode (< 800) the controls overlap the panel corner.
  - VoiceOver, real IME, and keyboard input in a real window.
  - Full Markdown/code blocks and model/agent selection in the composer (outside slice 1).
  - Independent review (Dev-6 proposed).
- **Blocker:** none.

## M2-T20-fix: obscured traffic-light controls (TL, 2026-12-02)

- **Root cause:**
  - In rail mode, the rail was fixed at 48 pt, so the content panel began at x = 56, inside the 3 macOS controls' span (x 16–76). The panel edge and rounded corner ran beneath the zoom button.
  - T20 tests only checked header content and missed this issue.
- **Completed:**
  - Rail width is `max(48, chrome_insets.leading)`: 76 in a window on macOS, 48 in fullscreen.
  - In drawer mode (< 560, including the minimum width of 420), the header row sits on the window background.
  - Added a transparent full-width `titlebar-drag` area 52 high for window dragging and double-click.
  - Shell shifts down by `insets.top` in fullscreen.
  - Added the `EMZA_DEV_DRAWER` dev variable (debug only) for snap captures.
- **Commands:**
  - `cargo test -p emza-desktop --bin emza-desktop -- tests_lights`: 4/4 pass. Reversed each part of the fix across 4 checks, observed a failing test each time, then restored the changes.
  - `cargo clippy -p emza-desktop --all-targets -- -D warnings`: clean. `cargo fmt --check`: clean.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 315 pass / 0 fail / 1 ignored; `emza-desktop` 124 pass, 1 ignored (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local-fix.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check-fix.log`)).
  - 6 dark snaps with `--chrome`, 6/6 exit 0, all "0 overlapping elements": 1440x900 sidebar expanded and collapsed, 700 rail, 420 (drawer closed, drawer open, collapsed preference). Added a before/after composite at 700.
- **Files changed:**
  - `apps/desktop/src/shell/{view,layout,mod,tests}.rs` (only a comment changed in `tests.rs`), `apps/desktop/src/shell/tests_lights.rs` (new), `apps/desktop/src/slice_playback.rs`.
  - Docs: `docs/delivery/runs/M2/{break-task.md,review.md,evidence/T20-ui-polish/{README.md,ci-local-fix.log,dev-desktop-check-fix.log,snap-commands.log,compare-lights-*.png,snaps/fix-lights-*}}`, `STATUS.md`.
- **Unverified:**
  - Real macOS window, actual fullscreen, double-click zoom, and dragging. Checks so far use numeric assertions and offscreen snaps. The project owner needs to rerun `scripts/dev-desktop.sh`.
  - Independent review pending (Dev-6 proposed).
  - UX has yet to confirm deviations from the spec (rail 76 on macOS, header outside the panel in drawer mode).
- **Blocker:** none.

## M2-T21: control polish pass 3 (TL, 2026-12-02)

- **Context:** the project owner said "The UI still looks too rough", with 2 real-window screenshots (composer + footer, Settings popover). The PO assigned 10 points a–j against Rune demos `opencode/session-bottom.png` and `settings-light/dark.png`.
- **Completed** (10/10 points a–j, checked headless and with offscreen `--snap`):
  - Flat composer: `field` fill, border 1, radius 16, no shadow.
  - Chip caption "Context: Unknown".
  - Disabled Send is muted, emerald only when enabled.
  - Paperclip 16, secondary ink, no dimming. Every Ghost glyph uses `text_secondary`.
  - Footer has a folder icon.
  - Settings uses the kit `popover` anchored below the Settings button, width 320.
  - Segmented control height 28, text 13.
  - "High contrast" row + flat switch with white knob.
  - Caption-style section headings; Reduce motion is read-only; removed redundant copy.
  - Grid 16/16/8.
  - Beyond a–j: ⌘K uses the same popover surface; the inspector dock has only 1 border line.
  - New tokens and presets recorded in `docs/ui/design-system-audit.md` §4 "T21 additions".
- **Commands:**
  - `cargo test -p emza-design-system t21`: 6/6 pass.
  - `cargo test -p emza-desktop --bin emza-desktop -- t21`: 7/7 pass.
  - Checked that using an enabled Ghost for hover test (d) makes it fail, then restored the fix.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 328 pass / 0 fail / 1 ignored; `emza-desktop` 131 pass + 1 ignored, `emza-design-system` 56 pass (log (`docs/delivery/runs/M2/evidence/T21-control-polish/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T21-control-polish/dev-desktop-check.log`)).
  - 12 snaps @2x 1440x900 (dark/light/HC dark × chat, Settings, ⌘K, Inspector): 12/12 exit 0. There are 3 before/after/demo composites (composer, Settings, footer).
- **Assertion changed:** `apps/desktop/src/chat/tests_t20.rs` (Send). Before: always emerald. Now: muted with an empty draft, emerald with text + active connection. Rationale recorded in the comment.
- **Files changed:**
  - `crates/design-system/src/{theme,kit,lib,icons}.rs`
  - `crates/design-system/src/components/{composer_frame,unknown,status_bar,icon,tests}.rs`
  - `crates/design-system/assets/lucide/folder.svg` (new), `scripts/gen-lucide-icons.py`
  - `apps/desktop/src/chat/{composer,tests_t20}.rs`
  - `apps/desktop/src/shell/{view,mod}.rs`, `apps/desktop/src/shell/tests_t21.rs` (new)
  - `apps/desktop/src/slice_playback.rs`
  - Docs:
    - `docs/ui/design-system-audit.md`
    - `docs/delivery/runs/M2/{break-task.md,review.md}`
    - `docs/delivery/runs/M2/evidence/T21-control-polish/` (README, log, snaps, composites, scripts)
    - `STATUS.md`
- **Unverified:**
  - A real macOS window: the project owner needs to rerun `scripts/dev-desktop.sh`.
  - Shadow and contrast of the dark popover on a real compositor.
  - VoiceOver.
  - Independent review pending (Dev-6 proposed).
- **Open findings:**
  - T21-F01: pre-existing pixel values in `overlay_box`.
  - T21-F02: disabled Ghost is not dimmed, needs UX confirmation.
- **Blocker:** none. No commit.

## M2-T22: dedicated Settings screen following Rune (TL, 2026-12-02)

- **Context:** the project owner requested "settings like Rune … give them 1 separate screen". The PO assigned T22 using Rune demos `settings-light/dark.png` and `examples/settings`.
- **Completed** (requirements 1–5, checked headless and with offscreen `--snap`):
  - Settings is a content-panel route (`settings_open`) replacing main + inspector. The header becomes a back button (Esc) + centered title. Sidebar and traffic lights stay in place. Removed the T21 popover.
  - Opens via ⌘, , header button, sidebar row, or ⌘K entry. Esc or back returns to the previous thread, preserves the draft, and restores focus. Selecting a thread, creating a new thread, or pressing ⌘⇧I also leaves Settings. The "Settings" sidebar row is selected while this screen is open.
  - Only real settings: Theme (Auto/Light/Dark), Density, High contrast, Reduce motion (read-only, follows system), Connection (Runtime, Status; read-only, "Unknown" when unavailable, no socket path).
  - Theme is saved in prefs (`theme=`) and loaded on launch.
  - Grouped layout per the demo: gray throughout the panel, centered column ≤640, secondary captions, card radius 12, rows 44 (compact 36), inset dividers.
  - New tokens and presets recorded in `docs/ui/design-system-audit.md` §4 "T22 additions".
- **Commands:**
  - `cargo fmt --all --check`: exit 0.
  - `cargo test -p emza-desktop --bin emza-desktop -- t22 prefs --nocapture`: 19/19 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/t22-tests.log`)).
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 336 pass / 0 fail / 1 ignored; `emza-desktop` 139 pass + 1 ignored, `emza-design-system` 56 pass (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/dev-desktop-check.log`)).
  - 5 snaps @2x (1440x900 dark/light/HC dark, 420x800 dark/light): 5/5 exit 0. There are 2 [T21 popover | T22 | Rune demo] composites at the same @2x scale.
- **Assertions changed** (rationale in comments):
  - `apps/desktop/src/shell/tests.rs` s1_4: theme segment order matches the demo.
  - `apps/desktop/src/shell/tests_t19.rs`: Esc replaces `close_overlays` (removed).
  - `apps/desktop/src/shell/tests_t21.rs`: removed 5 popover tests; checks f–j moved to `tests_t22.rs`.
- **Files changed:**
  - `apps/desktop/src/shell/settings.rs` (new), `apps/desktop/src/shell/tests_t22.rs` (new)
  - `apps/desktop/src/shell/{view,actions,state,prefs,mod,tests,tests_t19,tests_t21}.rs`
  - `apps/desktop/src/sidebar/view.rs`, `apps/desktop/src/slice_playback.rs` (comment)
  - `crates/design-system/src/{lib,theme,kit,icons}.rs`, `crates/design-system/assets/lucide/chevron-left.svg` (new)
  - Docs:
    - `docs/ui/design-system-audit.md`
    - `docs/delivery/runs/M2/{break-task.md,review.md,test-checklist.md}`
    - `docs/delivery/runs/M2/evidence/T22-settings-screen/` (README, log, snaps, composites, scripts)
    - `STATUS.md`
- **Unverified:**
  - Real macOS window, physical keyboard (`on_key_capture` path), and VoiceOver. The project owner needs to run `scripts/dev-desktop.sh` and press ⌘, .
  - System theme changes while running with "Auto" selected.
  - Independent review pending (Dev-6 proposed).
- **Open findings:**
  - T22-F01: when opened from ⌘K, there is no focus return target on exit.
  - T22-F02: `size::POPOVER` is now unused.
  - T21-F01, T21-F02 remain open.
- **Blocker:** none. No commit.

## M2-T23: sidebar dialogs using Rune kit presets (TL, 2026-12-02)

- **Context:** the project owner asked "Are things like creating a group using modals or something else? They look too rough." At the time, Create group, Rename, Archive, and Thread actions all used custom `dialog_panel` UI: anchored at the top, no scrim, stacked full-width buttons, no ✕. The PO assigned T23.
- **Completed** (requirements 1–5, checked headless and with offscreen `--snap`):
  - Create group, Rename, and Archive now use the kit `Dialog`: scrim, centered, `.fit()`, width ≤ 400, ✕ "Close".
    - Layout: title, secondary-color description, kit input, right-aligned buttons with Cancel (ghost) and emerald primary. Primary is disabled when the name is empty.
    - Archive uses a Danger button.
    - Errors appear under the input as danger captions with role `alert`.
  - Right-click on a row opens the kit `Menu` at the pointer (Pin/Unpin, Rename… F2, Archive… danger), per S2. Archive still uses a confirmation dialog.
  - Preserved behavior:
    - Enter submits; Esc / ✕ / outside click / Cancel closes.
    - Focus enters the input on open and returns to the trigger on close (`El::focus_return`).
    - Creating a group scrolls to and focuses the new group.
    - IME, traffic lights, Settings, keyboard shortcuts.
  - Shared design-system presets: `kit::{overlay, dialog, dialog_body, dialog_actions, primary, primary_button, dialog_button, root}`, `size::{DIALOG, PALETTE}`. Recorded in audit §4 "T23 additions".
  - Closed T22-F01 (Settings opened via ⌘K returns to the composer on exit) and T21-F01 (removed hardcoded pixel values from ⌘K).
- **Commands:**
  - `cargo test -p emza-desktop --bin emza-desktop -- t23 s2_ clamp_title --nocapture`: 23/23 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/t23-tests.log`)).
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 350 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/ci-local.log`)).
    - `emza-desktop`: 153 pass + 1 ignored; `emza-design-system`: 56 pass.
    - Initial run exit 1 due solely to `fmt`; ran `cargo fmt --all` and reran.
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/dev-desktop-check.log`)).
  - 15 snap @2x 1440x900 (light, dark, HC dark × group, group-text, rename, archive, menu): 15/15 exit 0.
  - 2 [owner | after | kit demo] composites at the same @2x scale.
- **Assertion changed** (rationale in comment): `apps/desktop/src/slice_tests.rs` s2_3. Focus is in the child editor `input` of the kit's `TextInput` inside `rename-title`.
- **Files changed:**
  - `apps/desktop/src/shell/tests_t23.rs` (new)
  - `apps/desktop/src/sidebar/{view,state}.rs`, `apps/desktop/src/shell/{view,actions,mod}.rs`, `apps/desktop/src/chat/mod.rs`, `apps/desktop/src/slice_tests.rs`, `apps/desktop/src/slice_playback.rs` (hook dev `EMZA_DEV_DIALOG`)
  - `crates/design-system/src/{lib,kit}.rs`, `crates/design-system/src/components/icon.rs`
  - Docs:
    - `docs/ui/design-system-audit.md`
    - `docs/delivery/runs/M2/{break-task.md,review.md,test-checklist.md}`
    - `docs/delivery/runs/M2/evidence/T23-dialog-polish/` (README, log, snaps, composites, scripts)
    - `STATUS.md`
- **Unverified:**
  - Real macOS window: scrim, shadow, animation, trackpad click outside, and right-click via ctrl-click or two fingers.
  - VoiceOver reading the dialog and error; real Telex IME in the name input.
  - Independent review pending (Dev-6 proposed).
- **Open findings:**
  - T23-F01: context menu cannot be opened by keyboard yet.
  - T23-F02, T23-F03: description and title fonts use kit defaults and differ from the spec.
  - T23-F04: "Archive" cannot be undone yet.
  - T22-F02, T21-F02 remain open.
- **Blocker:** none. No commit.

## M2-T24: Rune kit as the UI foundation (TL, 2026-12-02)

- **Context:** the project owner requested "bring in the whole Rune kit … update all of Emza to use it now and going forward". The PO assigned T24 for the foundation, with broad migration deferred.
- **Completed:**
  - ADR-0017 (accepted): kit first. Boundary A: design-system is a thin layer with `pub use rune_kit::*`; the app has no direct `rune-kit` dependency. Custom UI is allowed only when missing from the kit and requires `GAP-NN` plus a `// kit-gap:` marker.
  - Updated standards: `docs/engineering/{ui-conventions,review-checklist,testing-ci,architecture-rules}.md`.
  - `docs/ui/rune-kit-catalog.md`: 89 entries (147 types/traits, 10 functions, 16 modules), 34 demo screenshots.
  - `docs/ui/rune-kit-gap-audit.md`: 38 rows, including 23 fully custom, 8 hybrid, 4 using the kit, 1 core, and 1 missing. 11 GAPs. Guard baseline is 26 lines in 12 files.
  - Kit features: `cargo deny` exit 0 under all 5 configurations. `markdown` (pulls in `syntax`) to be enabled in T26, `mermaid` deferred, `math` awaiting Security review, `frame-profile` disabled. T24 enables no features.
  - Guard `cargo xtask check-ui-kit` (5 patterns, per-file ratchet, 7 unit tests). Added 2 gates, `kit-guard` / `kit-guard-selftest`, to `scripts/ci-local.sh`.
  - T25–T31 plan in `plan.md` and `break-task.md`. "Current" snaps plus 7 [current | after | kit example] composites.
- **Commands:**
  - `cargo test -p xtask`: 11 pass.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 357 pass / 0 fail / 1 ignored. `kit-guard` 0/0, `kit-guard-selftest` 1/1 (log (`docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/dev-desktop-check.log`)).
  - `evidence/T24-rune-kit-foundation/scripts/snap.sh`: 6/6 exit 0. `compose.sh`: exit 0.
- **Files changed:**
  - `xtask/src/ui_kit.rs` (new), `xtask/src/main.rs`, `xtask/{Cargo.toml,README.md}`, `scripts/ci-local.sh`
  - `crates/design-system/src/kit.rs` (overlay docs rewritten to match source; `pub use rune_kit::*`), `crates/design-system/README.md`
  - `docs/adr/ADR-0017-rune-kit-ui-foundation.md` (new), `docs/adr/decisions.md`, `docs/engineering/*` (4 files), `docs/ui/rune-kit-{catalog,gap-audit}.md` (new)
  - `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/`
- **Unverified:** build cost of `rune-highlights`; IME preedit in `TextArea::plain`; `SplitView` with traffic lights and `GAP-09` (early T25 POC); `math` blobs/fonts. Independent review pending.
- **Blocker:** none. No commit or push yet.

## M2-A2: run 1 backend findings (TL covering for Dev-2, Dev-4, Dev-3, 2026-12-02)

- **Completed:**
  - T02-F01 (Major): `type` in `Event`, `Command`, `ThreadCommand`, and `Reply` must be a string (`strict_tag!` in `crates/protocol`); `{"type":7}` no longer becomes `run.completed`. Valid JSON is unaffected.
  - T02-F02: `is_rfc3339_utc` validates calendar dates; added `EventEnvelope::validate()`. The client drops and counts invalid envelopes. Client-side only (PARTIAL).
  - T03-F02: the run event log is contiguous from `seq` 1 and closes after a terminal state (`E_SEQ_GAP`, `E_INVALID_STATE`).
  - T09-F01…F04: cursors only for runs already covered by `subscribe` or with a received `ack` for `start_run`; `RunLost` is terminal; `replay_unavailable`/`invalid_request` errors from `run.subscribe` become `RunLost`; cursors never move backward; `checked_add`. The connection still retries indefinitely (spec §7) with no "lost" connection state.
  - T16b: `scripts/e2e-slice.sh` adds mid-run interrupt, `no_interrupt`, kill -9 and daemon restart on the same socket and DB, and SIGTERM followed by restart with a durable DB. The example adds `interrupt`, `watch-reconnect`, and `replay`. `Client::interrupt` returns a request ID.
- **Commands:**
  - `cargo test -p emza-protocol -p emza-client -p emza-storage`: exit 0 (protocol 18 + 10, client 2 + 14 + 3, storage 13).
  - `scripts/e2e-slice.sh --real`: exit 0, 36 PASS, `leftover=0`; `--self-check`: exit 0, 4 sections SKIPPED.
  - `python3 docs/delivery/runs/M2/evidence/A2-backend-findings/scripts/mutate.py`: 21 mutations (12 for A2), each causing a regression test to fail.
  - `scripts/ci-local.sh`: exit 0, 389 pass / 0 fail / 1 ignored; `scripts/dev-desktop.sh --check`: exit 0, 3/3. One run for both A2 and T25 (evidence (`docs/delivery/runs/M2/evidence/A2-backend-findings/README.md`)).
- **Files changed:** `crates/protocol/{src/lib.rs,src/control.rs,tests/fixtures.rs}`, `crates/client/{src/lib.rs,tests/client.rs,examples/e2e_client.rs}`, `crates/storage/{src/lib.rs,tests/store.rs}`, `crates/application/src/ports.rs` (doc comments only), `scripts/e2e-slice.sh`, `docs/delivery/runs/M2/{break-task,review}.md`, `docs/delivery/runs/M2/evidence/A2-backend-findings/`.
- **TL covered for:** Dev-2 (`crates/protocol`), Dev-4 (`crates/client/**`, `crates/storage`, `scripts/e2e-slice.sh`), Dev-3 (`ports.rs` comment).
- **Existing tests changed:** 7 tests in `crates/client/tests/client.rs` call `subscribe` before feeding events (assertions unchanged).
- **Blocker:** T05-F01 awaits parent approval for `nix` in `crates/plugin-host`; T08a (peer UID) awaits approval of the `socket` feature of `nix` (both sent to parent in batch 1). T16c (reviewing history) awaits parent approval of wire changes and migration v2 (submitted). No commit.

## M2-T25: migrate shell, sidebar, and header to Rune kit (TL, 2026-12-02)

- **Status: SUBMITTED after batch 2** (see "UI track" at the end of the file. Gate figures below are from the initial run. Rerun: 401 pass, `size::HEADER` 48 pt).

- **Completed:** `SplitView` POC (10 tests, conclusions in `evidence/T25-shell-sidebar/POC.md`), then shell layout with `SplitView` and `PaneState` for sidebar and Inspector: docked, custom rail (`GAP-12`), custom drawer and floating Inspector (`GAP-09`), and drag regions at the window edges (`GAP-13`). Sidebar uses kit `Sidebar` + `SidebarRow` (groups are clickable `listitem` elements with a selection cursor for ↑/↓); search uses `TextInput`; header uses `Toolbar` + `SegmentedControl::as_tabs`. Removed DS `TabBar` and stopped using DS `ThreadRow` in the app. S2-3 follows the kit (↑/↓ selects, Home/End, Enter/Space, no →/←). Rune core's Menu key / Shift+F10 closes T23-F01.
- **Commands:**
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 389 pass / 0 fail / 1 ignored; `emza-desktop` 174 pass + 1 ignored (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/dev-desktop-check.log`)).
  - `cargo xtask check-ui-kit`: OK, baseline 26 → 13 lines.
  - `snap.sh`: 24/24 exit 0; `--chrome` 6/6 "0 overlapping elements"; `compose.sh`: 2 composites.
  - All 9 T25 mutations made the intended tests fail.
- **`kit-baseline`:** `sidebar/view.rs` hand-role 3 → 0 and raw-text-input 1 → 0; `shell/view.rs` abs-overlay 4 → 1, hand-modal 3 → 1, hand-role 4 → 2 (palette, T28); `tab_bar.rs` 2 → 0 (deleted); `thread_row.rs` 1 (T31).
- **New GAP/ADR items:** `GAP-12` (rail), `GAP-13` (dragging at window edges) in `kit-gaps` and the "Approved exceptions" section of ADR-0017, **awaiting TL approval**.
- **Files changed:**
  - `apps/desktop/src/shell/{view,header,state,actions,settings,mod}.rs`, `shell/{tests,tests_lights,tests_t19…t23}.rs`, `shell/tests_t25.rs` (new), `shell/tests_t25_poc.rs` (new)
  - `apps/desktop/src/sidebar/{view,state}.rs`, `inspector/view.rs`, `slice_playback.rs`, `slice_tests.rs`, `chat/tests.rs`
  - `crates/design-system/src/{kit.rs,lib.rs,components/mod.rs}`, `components/tab_bar.rs` (deleted)
  - docs: `docs/ui/rune-kit-gap-audit.md`, `docs/adr/ADR-0017-*.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `docs/delivery/runs/M2/evidence/T25-shell-sidebar/`
- **TL covered for:** Dev-7 (`shell/**`), Dev-8 (`sidebar/state.rs`, `inspector/view.rs`, `slice_playback.rs`, `crates/design-system`).
- **Assertions changed (rationale in the tests and T25 in `review.md`):** S1-3 resize, kit row `listitem` role, disabled tab, collapse button, Tab order, single Inspector border, Settings title, Settings background, 6 T23 dialog/menu tests (focus), S2-3 rewritten, S2-5 scroll lock, mechanical key renames in 10 files. `tests_lights.rs` changes keys only.
- **Unverified:** real macOS window (drag, zoom, fullscreen, 8 pt margin), trackpad, VoiceOver (particularly `ShowContextMenu`), real IME, `SplitView` frame cost, `sync_prefs` in `poll` in a real window. Independent review pending.
- **Open findings:** T25-F01 (Tab reaches collapse button last), T25-F02 (focus returns to the selected thread after right-click menu, new group does not get focus), T25-F03 (48 pt strip vs 44 in `workspace.md`, awaiting parent), T25-F04 (1 pt HC border), T25-F05 (✕ shows when search is empty), T25-F06 (headless `titlebar_inset`).
- **Blocker:** awaiting parent on the 48 pt strip, GAP-12/13, and UX consequences of T25-F01/F02. No commit.

## M2-T26: migrate chat and composer to Rune kit (TL covering for Dev-7, 2026-12-02)

- **Completed:** enabled the `markdown` feature of `rune-kit` (ADR-0017 #5); replies use `Markdown` (streaming, unclosed fences, horizontally scrolling tables, copy-code button, ▍ cursor, links rendered as text); composer uses `TextArea::plain().auto_grow(2, 8)`; "Used N tools" uses `Collapsible`; run errors use `Card::accent(danger)`; `RunFooter` uses `Button`; context chip uses `Badge`. Removed `chat/format.rs`. Closed T14-F02 (truncate replies at 512 KiB), T14-F03 (drop events from other runs), T14-F04 (leave the "running a tool" state when text arrives).
- **Commands:**
  - `cargo deny check`: exit 0 after enabling `markdown` (log (`docs/delivery/runs/M2/evidence/T26-chat-composer/cargo-deny.log`)); `Cargo.lock` adds 4 crates (`pulldown-cmark`, `rune-highlights`, `unicase`, `wasmparser`).
  - Debug build `cargo build -p emza-desktop --offline` after cleaning `rune-kit`/`emza-design-system`/`emza-desktop`: 6,0 s → 23,5 s (before (`docs/delivery/runs/M2/evidence/T26-chat-composer/build-time-before.log`), after (`docs/delivery/runs/M2/evidence/T26-chat-composer/build-time-after.log`)).
  - `scripts/ci-local.sh`: exit 0, 395 pass / 0 fail / 1 ignored; desktop 180 pass + 1 ignored (log (`docs/delivery/runs/M2/evidence/T26-chat-composer/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: initially exit 1 (2/3, `tests_live_daemon` looked for standalone "Unknown" and the chip now says "Context: Unknown"), then fixed and reran with exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T26-chat-composer/dev-desktop-check.log`)).
  - `cargo xtask check-ui-kit`: OK, baseline 13 → 10 lines. `snap.sh` 5/5 exit 0, `compose.sh` exit 0. All 5 T26 mutations failed as expected.
- **Baseline:** `chat/composer.rs` raw-text-input 1 → 0; `chat/view.rs` hand-role 1 → 0; `run_footer.rs` hand-role 1 → 0.
- **Existing assertions changed (rationale in tests and T26 in `review.md`):** read reply text through nested blocks, "Xin chào,▍", copy-code button and table keys, long words in table cells, reply a11y labels, composer focus on the `input` editor, composer viewport, tool row (`group` + button), reply typography 14/22,4 and tool row 13/19,5, "Context: Unknown" chip, `tests_live_daemon`.
- **Files changed:** `Cargo.toml`, `Cargo.lock`, `apps/desktop/src/chat/{view,composer,state,mod}.rs`, `chat/format.rs` (deleted), `chat/{tests,tests_composer,tests_t20,tests_live_daemon}.rs`, `shell/{tests_t22,tests_t23}.rs`, `crates/design-system/src/components/{run_footer,unknown,tests}.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/adr/ADR-0017-*.md`, `docs/delivery/runs/M2/{break-task,review,test-checklist,plan}.md`, `docs/delivery/runs/M2/evidence/T26-chat-composer/`.
- **TL covered for:** Dev-7 (`chat/*`), Dev-8 (`crates/design-system`).
- **Unverified:** A-IME-1…4 with a real input method (BLOCKED-USER), VoiceOver, long-stream performance with `Markdown`, release build. Independent review pending.
- **Open findings:** T26-F01 (tool row and chip text larger than T20 captions), T26-F02 (chip lacks ⓘ), T26-F03 (table width is not fixed and long words in cells scroll horizontally).
- **Blocker:** no new items; awaiting parent (T05-F01, T08a, T16c, 48 pt strip, GAP-12/13). No commit.


## M2-T27: migrate Inspector to Rune kit (TL covering for Dev-7/Dev-8, 2026-12-02)

- **Completed:** tabs use `SegmentedControl::as_tabs` (DS `InspectorTab` removed); Overview uses two `Card` components + `Divider`; tool details use `Collapsible::ghost`; Timeline/Raw retain kit `Button`. Closed T15-F03 (count and report dropped events), T15-F04 (64 KiB limit with a note), T15-F05 (a single delta has no stream duration). Tab label "Raw Events" → "Raw" + tooltip (deviates from wireframe; parent opted to keep it temporarily, pending Design screenshot review).
- **Commands:**
  - `scripts/ci-local.sh`: exit 0, 399 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T27-inspector/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T27-inspector/dev-desktop-check.log`)).
  - `cargo xtask check-ui-kit`: OK, baseline 10 → 8 lines (`inspector/view.rs`, `inspector_tab.rs` reduced to 0). `snap.sh` 6/6 exit 0, `compose.sh` exit 0. All 4 T27 mutations failed as expected (log (`docs/delivery/runs/M2/evidence/T27-inspector/mutation.log`)).
- **Existing assertions changed (rationale in tests and T27 in `review.md`):** tab keys `inspector-overview|timeline|tools|raw` → `inspector-tabs/segment0…3` (`s5_5`…`s5_8`); removed DS test `disabled_tab_is_not_focusable` along with `InspectorTab`.
- **Files changed:** `apps/desktop/src/inspector/{view,state}.rs`, `slice_tests.rs`, `slice_playback.rs` (dev hook `EMZA_DEV_INSPECTOR_TAB`), `crates/design-system/src/components/{mod,tests}.rs`, `gallery.rs`, `crates/design-system/README.md`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{break-task,review,test-checklist,plan}.md`, `docs/delivery/runs/M2/evidence/T27-inspector/`. Removed `inspector_tab.rs`.
- **TL covered for:** Dev-7 (`inspector/*`), Dev-8 (`crates/design-system`).
- **Unverified:** real macOS window, VoiceOver reading tabs and `Collapsible`. Independent review pending.
- **Open findings:** T27-F01 ("Raw" label: parent opted to keep it temporarily; awaiting Design screenshot review), T27-F02 (spacing between heading and `Card`), T27-F03 (T24 screenshot does not allow content comparison).
- **Blocker:** no new blockers for T28 and no questions still open with the parent. No commit.


## M2 — passing checkpoint before splitting tracks (TL, 2026-12-02)

- **Backend:**
  - T02-F01: **done** (awaiting Dev-5 confirmation). T02-F02: **partially done** (only client calls `validate()`). T03-F02: **done**. T09-F01, F02, F04: **done**. T09-F03: **done, with connection behavior left unchanged** (spec §7: retry indefinitely). T16b: **done** (`e2e-slice.sh --real` 36 PASS).
  - T05-F01: **untouched** (parent approved `nix`). T08a: **untouched** (`socket` feature approved). T16c: **untouched** (option A approved with 3 required fixes).
- **UI:** T25 **in progress** at the time, since finished in the "UI track" section. T26 **SUBMITTED**. T27 **SUBMITTED**. T28 **untouched** (no code changes; parent's option (a), design note in the shared notes directory). T29–T31 **untouched**.
- **Final gate:** see `docs/delivery/runs/M2/evidence/T27-inspector/ci-local.log` and `…/dev-desktop-check.log` (exit 0).
- **Parent decisions:** `review.md`, "Decisions by the parent session acting for TL".
- **No commit.** HEAD remains `add2035`.


## UI track (branch `m2/ui`)

### M2-T25 completed after the parent's batch 2 (TL, 2026-12-02)

- **Status: SUBMITTED.** Reran the full suite after `size::HEADER` changed from 44 → 48 pt.
- **Completed:** `size::HEADER` 48 and `docs/ui/workspace.md`; "Create group" focuses the new group header without selecting a thread (including a long virtualized list, test `t23_a_new_group_in_a_long_list_still_takes_focus`); GAP-14 (declared in the gap audit and ADR-0017 with a marker on the group row); measured requests with ↓ held (1 frame at bootstrap, 0 after 30 × ↓); collapse-button tab order: trying the regular flow did not work (see `review.md`), so reverted to A, tightened the assertion (last Tab stop), and left T25-F01 open.
- **Commands:** `scripts/ci-local.sh` exit 0, 401 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/dev-desktop-check.log`)); `snap.sh` 27/27 exit 0 (added Settings dark/light/HC); `--chrome` 6/6 "0 overlapping elements"; `compose.sh` exit 0; `check-ui-kit` OK, 14 gaps.
- **Files changed:** `crates/design-system/src/lib.rs`, `apps/desktop/src/sidebar/view.rs`, `shell/{tests_t20,tests_t23,mod}.rs`, `shell/tests_t25_requests.rs` (new), `docs/ui/{workspace,rune-kit-gap-audit}.md`, `docs/adr/ADR-0017-*.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/T25-shell-sidebar/`.
- **Unverified:** real macOS window, VoiceOver, Design screenshot review of 48 pt / HC 1 pt / Inspector dock / gray Settings background.

### M2-T28: migrate ⌘K palette to Rune kit (TL covering for Dev-8, 2026-12-02)

- **Status: SUBMITTED.**
- **Completed:** kit `Dialog` (mounted via `kit::root`) + filter `TextInput` + `PopupList::build_list`; `Keybind` displays shortcuts; client-side NFC filtering across all threads (including in collapsed groups and threads hidden by sidebar search); ↑/↓/Home/End/Enter are handled by the filter input and ignored during IME preedit; focus enters the input on open and returns to the trigger on close. New `shell/palette.rs`; removed palette code from `shell/view.rs`; `size::PALETTE_H` token and `kit::palette` preset. Removed "Switch thread" group heading; kit handles vertical centering.
- **Commands:** `scripts/ci-local.sh` exit 0, 417 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T28-palette/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T28-palette/dev-desktop-check.log`)); `check-ui-kit` OK, baseline 8 → 4; `snap.sh` 5/5 exit 0; `compose.sh` exit 0; all 8 mutations failed as expected (log (`docs/delivery/runs/M2/evidence/T28-palette/mutation.log`)).
- **Existing assertions changed (rationale in tests and T28 in `review.md`):** keys `cmd-*` → `palette-list-option-*` (tests, t19, t22, t23); surface (t21) and vertical geometry (t23) follow the kit.
- **Files changed:** `apps/desktop/src/shell/{palette(new),view,state,actions,mod}.rs`, `shell/{tests,tests_t19,tests_t21,tests_t22,tests_t23,tests_t28(new)}.rs`, `slice_playback.rs` (dev hook), `crates/design-system/src/{lib,kit}.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T28-palette/`.
- **TL covered for:** Dev-8 (`shell/palette.rs` and its call site in `shell/view.rs`), Dev-7 (`crates/design-system`).
- **Unverified:** real IME in the filter input, VoiceOver, a real macOS window, and Design screenshot review (centered position, removed group heading).
- **Open findings:** T28-F01…F04 (see `review.md`).

### M2-T29: migrate Settings to Rune kit (TL covering for Dev-8, 2026-12-02)

- **Status: SUBMITTED.**
- **Completed:** the "High contrast" row uses the kit `Switch` as the entire row (preset `kit::switch_row`, `press_on_return`, `justify_between`); `settings.rs` hand-role reduced to 0. `Page`/`grouped` were already using the kit and remain unchanged.
- **Commands:** `scripts/ci-local.sh` exit 0, 419 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T29-settings/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T29-settings/dev-desktop-check.log`)); `check-ui-kit` OK, baseline 4 → 3; `snap.sh` 5/5 exit 0; `compose.sh` exit 0; all 5 mutations failed as expected (log (`docs/delivery/runs/M2/evidence/T29-settings/mutation.log`)).
- **Existing assertion changed (rationale in test and T29 in `review.md`):** switch key `settings-contrast-switch` → `settings-contrast/control` (`t22_controls_segmented_switch_and_motion`).
- **Files changed:** `apps/desktop/src/shell/{settings,tests_t22}.rs`, `crates/design-system/src/kit.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T29-settings/`.
- **TL covered for:** Dev-8 (`shell/settings.rs`, `crates/design-system`).
- **Unverified:** VoiceOver, real macOS window, Design screenshot review.
- **Open findings:** T29-F01 (preset overrides kit label style), T29-F03/F04 (Info). **T29-F02 closed:** switch knob contrast in HC was below 3:1 (from T21), fixed in `kit::switch`.

### M2-T30: migrate banner, status bar, and toast to Rune kit (TL covering for Dev-7, 2026-12-02)

- **Status: SUBMITTED.**
- **Completed:** connection banner uses kit `Card::accent` + `Button` (hand-role reduced to 0); status bar connection text uses kit `Badge`; the "Copied" toast (kit `Toast` + `ToastRegion`, `shell/toast.rs`, anchored top-right, no ✕) covers three copy actions and appears only after the clipboard responds (`copy_then`); if denied, shows "Could not copy".
- **Commands:** `scripts/ci-local.sh` exit 0, 434 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/dev-desktop-check.log`)); `check-ui-kit` OK, baseline 3 → 2; `snap.sh` 9/9 exit 0; `compose.sh` exit 0; all 8 mutations failed as expected (log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/mutation.log`)).
- **Existing assertions changed:** `slice_tests` s6 (`"lần 1"` → `"Đang thử lại"`) and renamed design-system test `reconnecting_says_it_is_retrying_…` (banner copy no longer includes the retry count, a TL condition); tightened assertions in three copy tests.
- **Files changed:** `crates/design-system/src/components/{connection_banner,status_bar,tests}.rs`, `apps/desktop/src/{banner/mod,chat/view,chat/tests,inspector/view,slice_playback,slice_tests}.rs`, `shell/{toast(new),tests_t30(new),mod,state,view}.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T30-banner-status-toast/`.
- **TL covered for:** Dev-7 (`banner/*`, three copy lines in `chat/view.rs`, `inspector/view.rs`), Dev-8 (`crates/design-system`).
- **Unverified:** VoiceOver (live region), reduced motion on a real machine, Design screenshot review.
- **Open findings:** T30-F01…F03 (see `review.md`); TL's batch 6 condition was applied in the follow-up fix commit.

### M2-T31: clean up design-system and empty `kit-baseline` (TL covering for Dev-7, 2026-12-02)

- **Status: SUBMITTED**; awaiting Design/owner review and acceptance of T25–T30 composites.
- **Completed:** removed DS `ThreadRow` (data moved to `apps/desktop/src/sidebar/row.rs`) and `StreamText`; the ✕ button in `AttachmentChip` uses the kit `IconButton`; gallery updated (switch row preset, toast); the guard accepts an empty `kit-baseline` block; baseline **0 lines**.
- **Commands:** `scripts/ci-local.sh` exit 0, 432 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/dev-desktop-check.log`)); `check-ui-kit` OK, 0 lines; `snap.sh` 4/4 exit 0 (gallery).
- **Existing assertions changed:** four design-system tests (two removed with their components, two preserve their intent against a different target), with rationale in T31 in `review.md`.
- **Files changed:** `crates/design-system/src/{components/{mod,attachment_chip,tests},gallery,system_tests}.rs` (+ `thread_row.rs`, `stream_text.rs` removed), `apps/desktop/src/sidebar/{row(new),mod,state,view}.rs`, `inspector/state.rs`, `slice_tests.rs`, `xtask/src/ui_kit.rs`, `crates/design-system/README.md`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/T31-ds-cleanup/`.
- **TL covered for:** Dev-7 (`crates/design-system`, `sidebar/*`).
- **Unverified:** Design/owner review of composites; GAP-12/13/14 await TL approval.
- **Open findings:** T31-F01, T31-F02.

### Headless acceptance for T13/T14/T15 and T20/T21 findings (TL covering for Dev-7/Dev-8, 2026-12-02)

- **None of this work moves T13/T14/T15 to DONE.** The table of individual cases (done, PASS headless, outstanding, BLOCKED) is in the evidence (`docs/delivery/runs/M2/evidence/T13-acceptance/README.md`).
- **Completed:** "Stop then send" dialog (kit `Dialog` modal, sends the exact confirmed text after a normal run completion and otherwise declines unsafe sends with an explanation); NFC on send; T20-FIX-F01 (Inspector dock rule uses actual rail width). Headless tests: first half of S4-4, UI portion of S3-7, S3-10.
- **Outstanding / blocked:** S4-3 (attachments), S4-4 restart (drafts are not saved to disk), S3-2 performance (needs native measurements), S3-8 and history (T16c backend track), T15 queued timestamp (requires new event) and full output, VoiceOver, real IME (BLOCKED-USER).
- **Proposed, pending changes (needs Design):** T20-FIX-F02 (update spec: rail 48 pt, 76 pt to cover the full traffic-light region), T21-F02 (dim disabled Ghost to 50%).
- **Commands:** `scripts/ci-local.sh` exit 0, 446 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T13-acceptance/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3; `cargo check -p emza-desktop --release` exit 0; all 11 mutations failed as expected (log (`docs/delivery/runs/M2/evidence/T13-acceptance/mutation.log`)); `snap.sh` 3/3 exit 0.
- **Files changed:** `apps/desktop/src/chat/{state,composer,mod,tests_t13(new),tests_composer}.rs`, `shell/{actions,layout,mod,view}.rs`, `slice_playback.rs` (dev hook), `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `STATUS.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T13-acceptance/`.
- **TL covered for:** Dev-7 (`chat/*` composer and state), Dev-8 (`shell/layout.rs`). File boundaries: `chat/state.rs` adds only composer fields and functions, without changes to the history/reload path; `chat/view.rs` and `live.rs` unchanged.

## M2 backend track (worktree branch `claude/awesome-tharp-7eb0fc`, cut from `m2/run1-baseline` `d99be2c`, 2026-12-02)

Implemented by the backend track (TL covering for Dev-2, Dev-1, Dev-4). No push or merge. Commit gate: `scripts/secret-scan.sh` exit 0 before each commit.

| Item | Status | Command → exit | Evidence |
|---|---|---|---|
| T05-F01 host kills the whole process group | **SUBMITTED** | `cargo test -p emza-plugin-host --offline --locked` → 0 (2 new `descendants` tests fail without `killpg`) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 | T05-F01-T08a (`docs/delivery/runs/M2/evidence/T05-F01-T08a/`) |
| T08a verifies peer UID | **SUBMITTED** (macOS `LOCAL_PEERCRED` ran; Linux `SO_PEERCRED` **NOT RUN**) | `cargo test -p emza-transport --offline --locked` → 0 (13 tests; `a_peer_of_another_uid_is_refused…` fails without the check) | same directory |
| T02-F02 `validate()` in transport | **SUBMITTED** | `cargo test -p emza-transport` → 0 (`an_event_that_fails_validation_is_never_sent` fails without validation) | T02-F02 (`docs/delivery/runs/M2/evidence/T02-F02/`) |
| T03-F01 storage creates the DB with 0600 / directory with 0700 | **SUBMITTED** | `cargo test -p emza-storage --offline --locked` → 0 (3 `private_files` tests fail without `prepare`) | T03-F01 (`docs/delivery/runs/M2/evidence/T03-F01/`) |
| T16c history and run status when reopening the UI (includes server-side T09-F03) | **SUBMITTED** (includes the `chat/view.rs` scroll hook per batch 5; manual macOS checks and A-IME remain BLOCKED-USER) | `cargo test -p emza-desktop tests_t16c` → 0 (10) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (kill -9: run `lost`, no fake event) · all 8 mutations failed as expected | design (`docs/delivery/runs/M2/evidence/T16c/design.md`), evidence (`docs/delivery/runs/M2/evidence/T16c-backend/`) |

Merge detail: `nix` adds only the approved `socket` feature. Default UID comes from the socket file owner, without using `geteuid`. No crates are added directly; `memoffset` appears in the lockfile because `socket` pulls it in. `Cargo.lock` changes only the `nix` entries for `emza-plugin-host` and `emza-transport` and the `memoffset` dependency of `nix`.

### 2-level threads, phase 1 (backend track, 2026-12-02)
[ADR-0022](docs/adr/ADR-0022-two-level-threads.md) · Finalized contract 8 (break-task). Data and wire **SUBMITTED**; UI (phase 2) outstanding.
- Migration v3 (`thread.parent_id`, index, 2 triggers, rollback v3→v2), optional protocol `parent_id` (existing fixtures unchanged), storage (`create_child_thread`, parent activity in same transaction, flat `thread.list` with `parent_id`, parent before child on ties), ports, transport, daemon, client (`create_thread_in`, mismatched ack → `unsupported`).
- Commands: `scripts/ci-local.sh` → 0 (473 pass) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0. Evidence: ADR-0022-threads (`docs/delivery/runs/M2/evidence/ADR-0022-threads/`).
- Checked `DROP COLUMN` with SQLite 3.54.1: works, including columns with `REFERENCES` after dropping the index/trigger. Corrected the inaccurate T16c rationale about `message.run_id`.
- Minimal changes in `apps/desktop` (required to compile, adding `parent_id: None` to two `ThreadSummary` literals in tests): `chat/tests_composer.rs`, `chat/tests_t16c.rs`.

## Integration branch `m2/integration` (2026-12-02, TL covering for TL)

- **Merge:** branched from `m2/ui` `6a4e926`; merged backend track `195afef` (merge `84450f1`) and documentation track `cbf94a1` (merge `c0bc875`). Conflicts affected only three shared documentation files. Retained both sides.
- **Gate:** `scripts/ci-local.sh` exit 0, 488 pass, 0 fail, 1 ignored. `scripts/dev-desktop.sh --check` exit 0.
- **Integration fix:** `shell/tests_t25_requests.rs` expects one additional `thread.history` at startup (T16c contract). Holding ↓ still makes 0 requests.
- **Evidence:** integration-1 (`docs/delivery/runs/M2/evidence/integration-1/README.md`).
- **Round 2:**
  - Merged `m2/ui` `90defeb` (T31, T13), merge `cdd0f3f`; then phase 1 of 2-level threads `74851ca` (ADR-0022), merge `f1d3512`.
  - Added a "Reply not loaded" row (batch 7) for old runs that have not replayed. "Load reply" loads that specific run; if the watchdog gives up, late events are still accepted.
  - `target/` no longer points to another worktree through a symlink because cargo used the wrong artifacts. The new figures replace round 1's.
  - Final gate: `scripts/ci-local.sh` exit 0, 528 pass, 0 fail, 1 ignored. `--check` exit 0. `cargo check --release` exit 0. Batch 7 mutations: 9/9 failed as expected.
  - Evidence: integration-2 (`docs/delivery/runs/M2/evidence/integration-2/README.md`).
- **Round 3:**
  - Merged `thread.list` pagination (contract 9) from `6ccbfe9`, merge `7b6cfa4`, with no conflicts.
  - Gate: ci-local exit 0, 565 pass, 0 fail, 2 ignored. `--check` exit 0. e2e `--real` exit 0.
  - Evidence: integration-3 (`docs/delivery/runs/M2/evidence/integration-3/README.md`).
- **Round 4:**
  - Merged slice 1 of contract 10 (data types and client API for the feed) from `2e0832f`, merge `1bc9d5c`, with no conflicts. At that point the daemon returned `unsupported` for every new call.
  - Gate: ci-local exit 0, 588 pass, 0 fail, 2 ignored. `--check` exit 0. `cargo check --release` exit 0.
  - Evidence: integration-4 (`docs/delivery/runs/M2/evidence/integration-4/README.md`).
- **Round 5:**
  - Merged the daemon portion of contract 10 (storage `a2fc68d`, transport and server `25879c6`), merge `96c5552`, with no conflicts. The daemon now serves `group.list`, `group.create`, and `thread.list` by `kind`. New edge `emza-server → unicode-normalization`.
  - Gate: ci-local exit 0 (including `cargo deny`), 619 pass, 0 fail, 3 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - Evidence: integration-5 (`docs/delivery/runs/M2/evidence/integration-5/README.md`).
- **Round 6 (2026-12-03):**
  - Merged the remainder of contract 10 from `74ec729` (merge `19ddcc4`), then feed UI batch 12 / M2-T32 from `m2/feed` `ab7e51b` (merge `779dfad`). Only `STATUS.md` conflicted. Retained both sections.
  - Gate: ci-local initially exited 1 only because `cargo deny` lacked cached `jiff-static` (`deny.toml` enables `all-features`). After `cargo fetch --locked`, ci-local exit 0: 690 pass, 0 fail, 3 ignored, `cargo deny` ok. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0, includes `[feed]`.
  - Evidence: integration-6 (`docs/delivery/runs/M2/evidence/integration-6/README.md`).
- **Round 7 (2026-12-03):**
  - Merged UI polish batch 13 / M2-T33 from `m2/polish` `f2c36d8`, merge `63deeac`, with no conflicts. Changes: lighter scrim in light theme, primary button always accent, removed placeholder entries, revised copy, compact feed cards, 12px captions.
  - Gate: ci-local exit 0 (including `cargo deny`), 703 pass, 0 fail, 3 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - Evidence: integration-7 (`docs/delivery/runs/M2/evidence/integration-7/README.md`).
- **Round 8 (2026-12-03):**
  - Merged slice 1 of contract 11 (project data types and client API, batch 14) from `m2/project-wire` `5b0e713`, merge `69fd6b0`, with no conflicts. The daemon does not yet serve `project.*` (returns `unsupported`).
  - Gate: ci-local exit 0 (including `cargo deny`), 723 pass, 0 fail, 3 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - Evidence: integration-8 (`docs/delivery/runs/M2/evidence/integration-8/README.md`).
- **Round 9 (2026-12-03):**
  - Merged the daemon portion of contract 11 (schema v4 with projects, `project.list`, `project.create`, `project_id` on `group.*`) and `project.rename` data types from `m2/project-wire` `1ebda0f`, merge `a189d2a`, with no conflicts. The daemon does not yet serve `project.rename`.
  - Gate: ci-local exit 0 (including `cargo deny`), 752 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0, includes `[project]`.
  - Evidence: integration-9 (`docs/delivery/runs/M2/evidence/integration-9/README.md`).
- **Round 10 (2026-12-03):**
  - Merged the remainder of contract 11 (end-to-end `project.rename`, one message and exit 78 for a newer DB) from `61630ce`, merge `fb71903`; then `m2/shell-native` `cb62f13` (batch 15 UI based on the opencode demo, batch 14.2 project switcher, batch 14.3 project rename), merge `d27ebf0`. Only `STATUS.md` conflicted (kept the newer backend section and all three UI-track sections).
  - Gate: ci-local exit 0 (including `cargo deny`), 811 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - The rename phase of `--check` accepts success or rejection, so UI success on the real daemon is unproven. Assigned to the UI track to tighten the check.
  - Evidence: integration-10 (`docs/delivery/runs/M2/evidence/integration-10/README.md`).
- **Round 11 (2026-12-03):**
  - Merged `m2/rename-check` `5a70bea` (M2-T36: the rename phase of `--check` must succeed on the real daemon; 3/3 UI mutations make `--check` fail), merge `9fa0872`. No conflicts.
  - Gate: ci-local exit 0 (including `cargo deny`), 811 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (39 PASS).
  - Round 10's limitation, "UI success on the real daemon is unproven", is closed.
  - Evidence: integration-11 (`docs/delivery/runs/M2/evidence/integration-11/README.md`).
- **Round 12 (2026-12-03):**
  - Merged `m2/attachments-wire` `1705d8a`, merge `a3beb1c`, with no conflicts. Includes slice 1 of contract 12 (real attachments: five `attachment.*` commands, `attachment_ids` in `run.start`, client `AttachmentUpload`, ADR-0025) and mock scenario `demo` (batch 17.2).
  - Gate: ci-local exit 0 (including `cargo deny`), 861 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (47 PASS, includes `[demo]`).
  - The real daemon does not yet serve attachments (slice 2); the UI does not yet have attachments (batch 18).
  - Evidence: integration-12 (`docs/delivery/runs/M2/evidence/integration-12/README.md`).
- **Round 13 (2026-12-03):**
  - Merged `m2/composer-polish` `c3d4adb`, merge `2f9e1dd`: batch 16.1 (subdued "New thread" button, single composer toolbar), batch 19 (Rune OpenCode theme as baseline, ADR-0026), batch 20 (Slack-style thread). Only `docs/adr/decisions.md` conflicted (retained both ADR-0025 and ADR-0026).
  - Gate: ci-local exit 0 (including `cargo deny`), 879 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (47 PASS).
  - Letter badges still differ from the demo (solid background, white text), and batch 17.1 layout work still awaits the UI track.
  - Evidence: integration-13 (`docs/delivery/runs/M2/evidence/integration-13/README.md`).
- **Round 14 (2026-12-03):**
  - Merged `m2/attachments-wire` `73b01eb` (slice 2 of contract 12: daemon, storage v5, provider reads bytes via host, e2e `[attachments]`), merge `78dd5f0`. Merged `m2/composer-polish` `51bdb9f` (batch 17.1: badges, header, and feed match the demo), merge `d7c2a25`. Conflicts only in `STATUS.md` and `docs/adr/decisions.md`.
  - Gate: ci-local exit 0 (including `cargo deny`), 947 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS, includes `[attachments]`).
  - The 1 MiB upload buffer is now client-only (correcting round 12's note). DB v5 migration is one-way. The machine's `~/.emza` has not been touched.
  - Evidence: integration-14 (`docs/delivery/runs/M2/evidence/integration-14/README.md`).
- **Round 15 (2026-12-03):**
  - Merged `m2/composer-polish` `6905832` (batch 21: thread screen follows the owner-approved mockup in `docs/ui/mockups/owner-1x/`; content anchored at top, composer pinned to bottom, child threads as flat Slack-style links, one row per child), merge `6b8dfc0`. No conflicts.
  - Initial run: `cargo deny` failed because the author yanked `pin-project-lite 0.2.18` (soundness issue fixed in 0.2.19). `1a14f3b` raised the lockfile to 0.2.19 without adding an exception.
  - Gate on `1a14f3b`: ci-local exit 0 (including `cargo deny`), 963 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS).
  - Evidence: integration-15 (`docs/delivery/runs/M2/evidence/integration-15/README.md`).
- **Round 16 (2026-12-03):**
  - Merged `m2/composer-polish` `8d16c68` (batch 18: attachments in thread and feed composers; `rfd 0.17.2` via Rune's `native-file-dialog` feature), merge `366cabf`, with no conflicts.
  - Merged `m2/ui-copy-corner` `0cd2356` (batch 21.1: code block copy button at top right), merge `e2f1b8b`. Conflicts in `components/tests.rs`, `break-task.md`, and `mutate.py`. Retained both sides.
  - Gate on `e2f1b8b`: ci-local exit 0 (including `cargo deny`), 1015 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4, includes `attachments`). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS).
  - Evidence: integration-16 (`docs/delivery/runs/M2/evidence/integration-16/README.md`).
  - ADR-0027 (owner removes child threads from the UI and adds a Leader row) is in `c17ff33`; UI track batch 22 has yet to merge.
- **Round 17 (2026-12-03):**
  - Merged `m2/ui-no-child-threads` `8ce571a` (batch 22, ADR-0027: UI does not create child threads; "Leader takes this thread" row; "New group" prefilled with date; bot name in one place), merge `c93febb`, with no conflicts.
  - Gate on `c93febb`: ci-local exit 0 (including `cargo deny`), 1018 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS).
  - Evidence: integration-17 (`docs/delivery/runs/M2/evidence/integration-17/README.md`).
  - The horizontal file-card mockup (selected by owner) is in `e0bab16`; UI track batch 18.1 has yet to merge.
- **Round 18 (2026-12-03): M2 run 2 batch 1 and the M3 plan** (ADR-0028: code first, tests later; written by a Sonnet subagent).
  - Merged seven chains:
    - CI `f00aa15` → `c1af818`;
    - registry `e147181` → `f284663`;
    - M3 plan `f6b9f6f` → `7884d41`;
    - settings `fea6319` → `e0eaff3`;
    - vault `dfac139` → `b1b7fff`;
    - foundation `da2964c` → `9221521`;
    - supervisor `4e0d72c` → `8f2c259`.
  - Parent session commit `4cf9bf5`: `E_SCHEMA_MISMATCH` exits 78; added the ADR-0019 row.
  - Review sent back two defects before merge:
    - settings lock widened the `intersect` value;
    - vault allowed users with `grant` to grant themselves permissions they lacked.
  - Gate on `4cf9bf5`: ci-local exit 0 (including `cargo deny`), 1044 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS). secret-scan exit 0.
  - Tasks R2-01, 02, 03, 10, 11, 12, 20, 30, 31, 40, 41, 50, 53: **SUBMITTED, code complete, acceptance tests outstanding**. R2-51, R2-52: BLOCKED-USER.
  - Evidence: integration-18 (`docs/delivery/runs/M2/evidence/integration-18/README.md`); per-task status in [run2/break-task.md](docs/delivery/runs/M2/run2/break-task.md).
- **Round 19 (2026-12-03): five M3 ADRs and batch 18.1.**
  - Merged `m3/adrs` `2a6075a` (ADR-0029..0033 proposed), merge `cfbdffa`.
  - Merged `m2/ui-attachment-cards` `9b4fbc8` (batch 18.1: horizontal two-line file cards per screen 3 of the mockup; dark border uses `border`, approved), merge `ce4034b`. No conflicts.
  - Gate on `e6c7f06`: ci-local exit 0 (including `cargo deny`), 1058 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS). secret-scan exit 0.
  - Evidence: integration-19 (`docs/delivery/runs/M2/evidence/integration-19/README.md`).
- **Round 20 (2026-12-04): run 2 batch 2, M3-T21, and final M3 plan decisions.**
  - Merged:
    - `m3/i18n` `5d7395f` (M3-T21), merge `33f3aa6`;
    - `m2/r2-store` `1fefabe` (R2-21 v8, R2-42 v9, R2-32 v10, DB-open error codes), merge `f5e1b7d`;
    - `m2/r2-settings-wire` `6622016` (R2-22, contract 14), merge `51b6e55`;
    - `m2/r2-pkg-lifecycle` `3c1a9d1` (R2-43), merge `3309c20`.

    No conflicts.
  - Parent session:
    - wired R2-22 into the daemon and smoke-tested against the real daemon;
    - finalized the `emza.core.locale` key (ADR-0033);
    - finalized membership-to-account linking, the `run_snapshot` table, and per-session health (ADR-0032 sections 10 to 12, ADR-0029 section 5).
  - Gate on `fa8523f`:
    - ci-local exit 0 (including `cargo deny`), 1071 pass, 0 fail, 5 ignored;
    - `--check` exit 0 (4/4);
    - `cargo check --release` exit 0;
    - e2e `--real` exit 0 (53 PASS);
    - secret-scan exit 0.
  - R2-21, 22, 32, 42, 43: **SUBMITTED, code complete, acceptance tests outstanding**. R2-44 implementation in progress.
  - Evidence: integration-20 (`docs/delivery/runs/M2/evidence/integration-20/README.md`).
- **Round 21 (2026-12-04): M3 backend batch 1, R2-44, M3-T22.**
  - Merged:
    - `m3/store` `04f387d` (M3-T04 v11, T05 v12, T06 v13), merge `b20d7a6`;
    - `m3/provider-base` `e58df8c` (M3-T02, T03, T09), merge `3324f18`;
    - `m3/pkg-claude-code` `0bdf799` (M3-T12), merge `b367622`;
    - `m2/r2-pkg-select` `cde7bd8` (R2-44, contract 15 `package.*`), merge `c63324b`;
    - `m3/i18n-strings` `8780dc5` (M3-T22), merge `a6fb5c4`;
    - `m3/pkg-codex` `25082c9` (M3-T13), merge `be5e34b`.
  - Conflicts:
    - R2-44: `plugin-host/src/env.rs` and `apps/server/src/wiring.rs`. Kept both sides: per-account env injection, dev/test-only env, and a redactor on both spawn paths.
    - M3-T13: `Cargo.toml` (kept both new members), `Cargo.lock` (cargo added the Codex entry offline, exactly 8 lines).
  - Gate on `be5e34b`:
    - ci-local exit 0 (including `cargo deny`), 1240 pass, 0 fail, 5 ignored;
    - `--check` exit 0 (4/4);
    - `cargo check --release` exit 0;
    - e2e `--real` exit 0 (55 PASS, including 2 new `package` lines);
    - secret-scan exit 0.
  - Awaiting owner or Security:
    - the two first-party package manifests differ in channel support (`claude-code` enables `stable`, `codex` disables it) and hash placeholders; M3-T14 will align them once Q4 is settled;
    - R2-44 security review.
  - After the merge, the owner pinned Codex CLI to 0.173.0 (2026-12-04, M3 plan section 10.2) and authorized remeasurement without login (evidence (`docs/delivery/runs/M3/evidence/codex-pin-0.173.0/README.md`); `probe.py` exit 0 for both runs, 7 cases):
    - P03 observations O used by the Codex package still hold on 0.173.0; `model/list` 11 entries; `account/read` adds `userId` and `workspaceRouting` (null);
    - app-server syncs plugins from GitHub on each startup (`github.com`; `api.github.com`, `chatgpt.com` when GitHub is blocked); disabling four feature flags gave 0 connections within the measurement window;
    - owner approved: the Codex package now creates new profiles with those four flags off (`config.rs`, 2 new tests, 59 package tests passed; configuration matches byte for byte what was measured on the real binary; `scripts/ci-local.sh` exit 0, 1242 pass, 0 fail, 5 ignored; secret-scan exit 0). Enforcement for existing profiles and the egress allowlist await Security (P03-F01, M3-T14).
  - Incident: disk filled mid-run. The owner approved deleting `target/` from 6 merged subagent worktrees. The T13 subagent deleted its own `target/` through the owner's terminal panel without asking.
  - Tasks merged in this round: **SUBMITTED, code complete, acceptance tests outstanding**.
  - Evidence: integration-21 (`docs/delivery/runs/M2/evidence/integration-21/README.md`).
- **Remaining:**
  - Owner to review UI (batches 13, 15, project switcher) with `scripts/dev-desktop.sh` on a 1x display and approve the copy table (default project name "Emza" is proposed and can be changed via "Rename project"). Manual macOS/VoiceOver/A-IME checks remain BLOCKED-USER, including the "not loaded" row.
  - Batch 12 still open: list requests lack a dedicated timeout (L12-F06); unread state does not persist across sessions; child cards are silently truncated at the 20-page ceiling.
  - `main` remains at `add2035`.

### `thread.list` pagination (backend track, 2026-12-02)
Finalized contract 9 (break-task) · **SUBMITTED**, not DONE (desktop does not yet load multiple pages). Branch `claude/exciting-kowalevski-5531f9` was cut from `m2/integration` `fd06738`; no push or merge yet.
- `thread.list` accepts `before`/`limit` and returns `next_before`; removed `MAX_THREADS = 256` and "select a group with fewer threads". Order unchanged (descending activity, parent before child, then id); the cursor is a position `<ms>:<0|1>:<id>` rather than an ID lookup; each page fits in 64 KiB even with titles containing 512 control characters; bad cursor returns one `invalid_request` "invalid cursor"; compatibility in both directions (fixture, test).
- Storage `list_local_thread_page`, ports `ThreadCursor`/`ThreadPage`, changed signature for `Backend::thread_list(group, before, limit)`, client `list_threads_page` + `ThreadPager`. No migration or new crates, `Cargo.lock` unchanged. `apps/desktop`: 0 files changed.
- Commands (source commit `4139580`): `scripts/ci-local.sh` → 0 (565 pass, 2 ignored; additional ignored test is a measurement) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (`[paging]` section: 300 threads, 2/3/43 pages) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · 20/20 mutations failed as expected. Evidence: thread-list-paging (`docs/delivery/runs/M2/evidence/thread-list-paging/README.md`).
- Merge detail for `m2/threads`: `Client::list_threads` still returns only the first page, so `chat/live.rs` (which builds the sidebar from one ack) must switch to `list_threads_page` + `ThreadPager`. A child can arrive without its parent if the parent jumps above the cursor between pages. Measurement: 20 000 threads, ~1,2 ms per page (release), no additional index.

### Group feed (backend track, 2026-12-02)
[ADR-0023](docs/adr/ADR-0023-group-feed-layout-and-wire.md) · Finalized contract 10 (break-task) · **SUBMITTED** for wire, storage, daemon, and client. UI (m2-impl, `m2/feed`) does not use it yet. Branch `claude/exciting-kowalevski-5531f9` on `6ccbfe9`; no push or merge yet.
- `group.list` (position cursor, sorted by activity), `group.create` (NFC in daemon, ID `g-<32 hex>`, one error message), `thread.list` adds `kind` `roots`/`children` (newest first, card fields, `list_kind` echoed); `ThreadSummary` adds `created_at`, `last_activity_at`, `run_count`, `child_count`, `last_run_state`; one 64 KiB frame-size limiter for all three lists. Old daemon: client reports `unsupported` without inventing a result. No migration (10 ms threshold set beforehand; slowest page 4,6 ms with 20 000 threads).
- Beyond the batch: new external edge `emza-server → unicode-normalization` (allowlist, `Cargo.lock` +1 line); `apps/desktop` test changes only (one `match` arm, `ThreadSummary` literal).
- Commands (source commit `d0a9b85`, also adds NFC for thread titles in the daemon at the parent session's request): `scripts/ci-local.sh` → 0 (622 pass, 3 ignored) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (`[feed]` section) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · mutations 38/38 (contract 10) and 20/20 (contract 9). Measurements with 20 000 threads: slowest page 4,6 ms (`group.list`), roots hit 8,9 ms once (one outlier page, normally 2,8 ms), under the 10 ms threshold but with little margin. Evidence: group-feed-wire (`docs/delivery/runs/M2/evidence/group-feed-wire/README.md`).
- For the UI: construct `ThreadSummary`/`GroupSummary` with `..Default::default()`; `all` mode does not populate card fields; use the `thread.create` ack for new cards; on "invalid cursor", refresh from the first page.

### Group feed UI (UI track, batch 12, 2026-12-02)
T32 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/feed` was cut from `m2/integration` `8586f27`, with `m2/integration` `c181870` (contract 10 daemon) merged in.
- Sidebar lists groups; feed shows root-thread cards; thread replaces the screen (breadcrumb, preserves scroll when returning via button/Esc/⌘); chat interleaves child-thread cards by creation time; feed composer creates a thread and then a run; New group / New thread / + Child thread dialogs. Removed `Tree` and the sidebar thread tree.
- Review fixes: Esc defers to IME; child cards appear even if history fails to load and are reachable with Tab; breadcrumb trims the stack; late acks leave new dialogs alone (`ticket`).
- Commands (HEAD `2a58fd4`): `EMZA_CI_DENY=0 scripts/ci-local.sh` → 0 (687 pass, 3 ignored; cargo-deny SKIPPED) · `scripts/dev-desktop.sh --check` → 0 (3/3, includes child threads) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 (0 baseline lines) · 52/52 mutations failed as expected · 14 offscreen snaps · 2 independent review rounds (20 fixes, 1 issue recorded: list requests lack a timeout).
- Evidence: [group-feed-ui (`docs/delivery/runs/M2/evidence/group-feed-ui/README.md`); review: `review.md` section "UI track — batch 12".
- Unverified: real macOS window, VoiceOver, A-IME (BLOCKED-USER); real daemon with multiple pages. Merge risk: rewrites `chat/live.rs` and removes `sidebar/`; do not merge `m2/threads` (WIP `887b0d6`) alongside it.

### UI polish after owner review (UI track, batch 13, 2026-12-03)
T33 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/polish` was cut from `m2/integration` `846bb78`.
- Per assessment 13.1: lighter scrim (12 % in light mode), primary button always accent (reverses T21/T23), removed placeholder Inbox/My Work/Calendar items, revised copy (before → after table), empty states, conditional search ✕, dot + text in footer, compact feed cards (one metadata row, hide 0, focus ring only for keyboard), caption 12, white dialog background in light mode.
- Commands: `EMZA_CI_DENY=0 scripts/ci-local.sh` → 0 (703 pass; cargo-deny SKIPPED) · `scripts/dev-desktop.sh --check` → 0 (3/3) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 · 17/17 mutations failed as expected · before/after screenshots at 1x and 2x · independent review (6 fixes).
- Evidence: ui-polish (`docs/delivery/runs/M2/evidence/ui-polish/README.md`). Still unreviewed on a physical 1x display; 1x text is softer than 2x (Rune renders like CoreText, outside scope).

### Native UI following the opencode demo (UI track, batch 15, 2026-12-03)
T34 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/shell-native` was cut from `m2/integration` `b228848`.
- Sidebar: "Search" (opens the ⌘K palette) and "New group" rows with icons, replacing the search field; one row per group (letter badge colored by ID, name, unread dot). Header: one "Project / Group / Thread" breadcrumb, with the tab bar removed. Feed: one line per thread, relative times, date labels. Chat: child threads as link rows, lighter bot messages, "(observed)", "Context: unknown".
- Commands: `scripts/ci-local.sh` → 0 (718 pass; **actual cargo deny** ok) · `scripts/dev-desktop.sh --check` → 0 (3/3) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 (0 baseline lines) · 21/21 mutations failed as expected · 24 snaps + 4 demo composites · independent review (1 confirmed defect and 4 risks, addressed).
- Evidence: shell-native (`docs/delivery/runs/M2/evidence/shell-native/README.md`). Not yet seen on a physical display. "Unknown" in footer and Inspector remains untranslated (awaiting owner).

### Project (backend track, 2026-12-03)
[ADR-0024](docs/adr/ADR-0024-project-minimal-in-m2.md) · Finalized contract 11 (break-task) · **SUBMITTED** for wire, storage, daemon, and client, including `project.rename` and a clear error message if the DB was created by a newer build. UI (project switcher, "Rename project") does not use it yet. Branch `m2/project-wire` cut with `--no-track` from `m2/integration` `b228848`; no push or merge yet.
- Hierarchy: project → group → thread → child thread. Migration **v4** (`project` table, `grp.project_id NOT NULL REFERENCES project`, existing groups move to default project `p-default` with the constant name "Emza"; migration runner has a `rebuilds_tables` flag: foreign keys disabled while rebuilding `grp`, `foreign_key_check` before commit, re-enabled on all paths; rollback and forward/backward tests). `project.list` / `project.create` / `project.rename`, `project_id` on `group.list` / `group.create` (omitted = default project) with `result.project_id` echoed; one error message per command; client `list_projects`, `create_project`, `rename_project`, `list_groups_in`, `create_group_in`, `ProjectPager`; old daemon: `unsupported`, no fabricated results.
- **Two partial indexes on `thread` in v4** for the contract 10 feed, after measurement under machine load following v4 exceeded the preset 10 ms threshold (roots page 31 ms, children 15 ms); afterwards roots 0,075 ms per page, slowest 0,21 ms. The new contract 11 query shape is under the threshold.
- Beyond the batch: `apps/desktop` tests only (two exhaustive `match` expressions on `ThreadCommand` add three variants). `Cargo.lock`, `Cargo.toml`, and architecture allowlist unchanged.
- **`project.rename{request_id, project_id, title}`** (added at the parent session's request so the machine owner can rename the default "Emza" project without migration v5): acks the stored `project`; validates project before title ("invalid project" then "invalid project title", no third message); NFC; **does not count as activity** (`last_activity_at`, order, and `group_count` remain unchanged); when the daemon does not know the command, the client reports `unsupported` "the daemon cannot rename projects". E2E `[project]` renames the default project over real UDS.
- **DB v4 is one-way for older binaries, with two distinct cases. The clear message depends on the build:**
  - **Builds before `7bdcda2`** (all earlier compiled binaries) encountering a v4 DB only print **`internal error`** and exit **70**. Measured by running the real `emza-server` on a DB with `user_version` 99 from code immediately before the fix. Behavior for `b228848` is inferred from identical startup code and was not run separately. Existing binaries cannot be fixed in place.
  - **Builds from `7bdcda2` onward** print one fixed message (cause and next step, no path/code/SQL), exit **78**, do not bind the socket, and leave the file byte-for-byte unchanged. Tests exercise the real binary (`apps/server/tests/db_lock.rs`) and `open_locked`. All 4 mutations failed as expected.
  - **Running this daemon against the real `~/.emza/emza.sqlite` upgrades the DB to v4 and locks out every older build** (to revert, restore a DB copy; `migrate_down_to(3)` rollback exists only in code and removes group-project links). **The machine owner should copy the DB before the first run.** `scripts/dev-desktop.sh` and `scripts/e2e-slice.sh` use temporary directories and leave `~/.emza` untouched, so running them does not affect the trial app.
  - Outstanding: how desktop displays a daemon startup exit of 78 (UI track). R2-11/HLT-11 (`schema_newer_exits_78`) remains NOT RUN; only the newer DB case is tested.
- Commands (source unchanged since `7bdcda2`, gate run on `491411d`): `scripts/ci-local.sh` → 0 (759 pass, 4 ignored; includes actual `cargo deny`) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (`[project]` section includes rename) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · `cargo check --release --workspace --locked` → 0 · mutations 55/55 (contract 11, 18 new), 37/37 (10), 20/20 (9), with each line naming the failing test. Evidence: project-wire (`docs/delivery/runs/M2/evidence/project-wire/README.md`).
- Rename batch commits since `1ebda0f`: `1ebda0f` (protocol + client + fixture), `9e8c7ef` (storage, transport, daemon, e2e), `7bdcda2` (newer DB: one message, exit 78), `491411d` (mutations, ADR, break-task), and the final evidence commit. Merge the entire chain through the final hash. A DB migrated by an intermediate commit will lack the v4 indexes.
- **Integration details:** `list_groups(None)` now returns only groups in the default project. Against a contract 10 daemon, `create_group_in` creates a group before reporting `unsupported`, so the UI calls `list_projects` first. The UI should also only show `rename_project` when `list_projects` succeeds and should handle `unsupported`.

### Project switcher (UI track, batch 14.2, 2026-12-03)
T35 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/shell-native` has `m2/integration` `c5c2ace` (contract 11 daemon) merged via `d05ef8b`.
- First sidebar row is a project switcher when the daemon can list projects: menu (✓ on active project, "New project" opens a dialog with a required name, creating a project opens it empty); sidebar only shows groups in the active project; "New group" creates one there; breadcrumb starts with the project; prefs remember the project. Old daemon: no switcher, groups work as before (never calls `*_in`).
- Commands: `scripts/ci-local.sh` → 0 (798 pass; **actual cargo deny** ok) · `scripts/dev-desktop.sh --check` → 0 (3/3, each scenario creates a project, creates a group in it, then returns to the default project) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 (0 baseline lines) · 20/20 mutations failed as expected · 18 snaps + 4 composites · independent review (4 confirmed defects and 2 risks, addressed).
- Evidence: project-ui (`docs/delivery/runs/M2/evidence/project-ui/README.md`). Not reviewed on a physical display. Sidebar has no switcher in rail mode and uses `menuitemcheckbox` in place of radio (kit gap).

### Rename project (UI track, batch 14.3, 2026-12-03)
T36 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/shell-native`.
- "Rename project" at the end of the project menu: name dialog with the current name selected, `Client::rename_project`, and updates to the button/menu/breadcrumb. Blank or unchanged names are not submitted. Rejections have distinct messages, including "Runtime does not support renaming projects" when the daemon does not serve the command.
- Commands: `scripts/ci-local.sh` → 0 (804 pass; **actual cargo deny** ok) · `scripts/dev-desktop.sh --check` → 0 (3/3, rename phase exercised the rejection path because the daemon did not yet serve it; **tightened in `41e4c63`**, see below) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 · 7/7 mutations failed as expected.
- Evidence: rename-ui (`docs/delivery/runs/M2/evidence/rename-ui/README.md`). From `41e4c63` (branch `m2/rename-check`), the live phase **requires** a successful rename on the real daemon and checks the new name in the button/menu/breadcrumb, persistence on the daemon, and unchanged `last_activity_at`: real-daemon (`docs/delivery/runs/M2/evidence/rename-ui/real-daemon/README.md`).

### "New thread" button and composer (UI track, batch 16.1, 2026-12-03)
T37 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/composer-polish` cut from `m2/integration` `96b091e`.
- "New thread" (and "Child thread") is a subdued action like "New session" in the demo; one `ComposerToolbar` for feed and thread composers (Attach disabled in both, context only in thread); neutral white composer fill in light theme; disabled Send has a muted background and arrow. No mode/model picker. Real attachments (16.2) await the owner.
- Commands: `scripts/ci-local.sh` exit 0 (819 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L16` 8/8 failed as expected, `check-ui-kit` 57 files with 0 baseline hits.
- Evidence: composer-polish (`docs/delivery/runs/M2/evidence/composer-polish/README.md`).

### Rune OpenCode theme as the baseline (UI track, batch 19 spike, 2026-12-03)
T38 · **SUBMITTED** (spike), not DONE, not pushed or merged. Branch `m2/composer-polish`, commit `4e4b618` (code, tests, ADR-0026) and one evidence commit. Revert `4e4b618` to undo.
- `Kit` and `Palette` come from `rune-theme-opencode` (same repo and rev as `rune`), InterVariable + IBM Plex Mono via `AppSpec`, badges use `avatar-*` tokens, accent follows theme (blue), separate `success` token; text below 4.5:1 uses Emza's previous colors. High contrast, scrim, focus ring, and "Unknown" are unchanged. Dropped the token-only 17.1 items; 17.1 layout work follows parent session screenshot approval.
- Commands: `scripts/ci-local.sh` exit 0 (827 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L19` 9/9 failed as expected, `check-ui-kit` 58 files with 0 baseline hits.
- Evidence: opencode-theme (`docs/delivery/runs/M2/evidence/opencode-theme/README.md`); [ADR-0026](docs/adr/ADR-0026-opencode-theme-as-ui-base.md).

### Slack-style thread screen (UI track, batch 20, 2026-12-03)
T39 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/composer-polish`, commit `77355da` (code, tests) and one evidence commit, based on the batch 19 spike.
- Owner: "Make the thread look like a Slack or mausbot thread." User and bot messages use flat left-aligned rows (avatar, name + time, content); child threads are small chips aligned with the text. Feed unchanged.
- Commands: `scripts/ci-local.sh` exit 0 (829 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L20` 6/6 failed as expected, `check-ui-kit` 58 files with 0 baseline hits.
- Evidence: slack-thread (`docs/delivery/runs/M2/evidence/slack-thread/README.md`).

### Real attachments (contract 12) and mock `demo` (batch 17.2) (backend track, 2026-12-03)
[ADR-0025](docs/adr/ADR-0025-attachments.md) · Finalized contract 12 (break-task) · **SUBMITTED** for wire, client, transport, daemon, storage v5, SDK, plugin host, mock, and e2e. UI (Attach button, drag and drop, paste image, chip) does not use it yet. Branch `m2/attachments-wire` cut with `--no-track` from `m2/integration` `96b091e`; no push or merge yet.
- Bytes go over the wire in base64 chunks (32 KiB raw). Daemon never opens a path sent by the client. Five commands `attachment.limits|begin|chunk|finish|cancel`, `attachment_ids` on `run.start` with echo, `thread.history` returns per-message attachments, and `capabilities.attachments` has three states (absent = unknown). Client: `AttachmentUpload` (8-chunk window, incremental hashing), `attachment_limits`, `start_run_with`, shared 640 KiB upload budget.
- Storage **v5** (`attachment` table) and file store `<DB>.attachments/` (blobs keyed by hash, write temporary file then rename, 0700/0600, one directory per DB); provider reads bytes via host (`read_attachment` / `attachment_data`), which only serves files from the message being processed; mock reads and hashes, then emits `Đã nhận N tệp:` with the name, size, and first 8 sha256 digits. Daemon: limits via `EMZA_ATTACH_*` (invalid values exit 78), name sanitization, cleanup of unfinished sessions, unattached files older than 24 hours, and orphan blobs.
- **Cap of 16 files per message due to frame size** (ADR-0025 section 10a): worst case is 13 195 / 62 598 / 62 233 bytes for ack, history page, and provider startup line. The batch initially capped at 100. Review caught it before running the gates.
- **Measurements** (`measure.log`, macOS, debug, shared machine): 20 MiB uploaded in 103 to 111 frames at 60 Hz (1299 before a larger client buffer; buffer is client-only: **daemon unchanged**); ten concurrent files uploaded in full with a slow daemon, with no connection drops; provider read 20 MiB back in about 0,9 seconds. Linux unmeasured.
- Commits since `96b091e`, one per line:
  - `52b8b08` mock `demo` (three turns, Markdown, tools), used by `dev-desktop.sh` without `--check`, e2e `[demo]`
  - `5b8fba4` protocol and transport: attachment wire, fixtures, `MemoryBackend`, ADR-0025, contract 12 (slice 1)
  - `5579cf5` client: `AttachmentUpload`, `attachment_limits`, `start_run_with`, socket buffer (slice 1)
  - `1705d8a` client: shared send budget for all uploads (slice 1; merged into `m2/integration`)
  - `04bf29d` SDK, plugin host, mock: provider reads bytes via host
  - `5ef34d4` storage: schema v5 and file store
  - `d18f120` runtime, server: daemon accepts attachments, e2e `[attachments]`
  - `85d946a` slice 2 docs and mutation script
  - `6016f55` fixes gaps in slice 2 (16-file cap, host serves a sequence of reads, client-only buffer, flaky existing contract 11 test)
  - final evidence commit (README, six gate logs, mutations, measurements, STATUS, checklist)
- Commands (source unchanged since `6016f55`): `scripts/ci-local.sh` → 0 (923 pass, 4 ignored; includes actual `cargo deny`) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (53 PASS, `[demo]` and `[attachments]` sections) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · `cargo check --release --workspace --locked` → 0 · mutations 65/65 (contract 12), 55/55 (11), 37/37 (10), 20/20 (9), with each line naming the failing test. Evidence: attachments-wire (`docs/delivery/runs/M2/evidence/attachments-wire/README.md`).
- **DB v5 is one-way for older binaries, with two distinct cases:** builds from `7bdcda2` print one clear message for DB v5 and exit **78**; older builds only print **`internal error`** and exit **70** (measured in the preceding batch). Running this daemon against the real `~/.emza/emza.sqlite` upgrades it to v5 and locks out every older build. **The machine owner should copy `emza.sqlite` and `emza.sqlite.attachments/` (if present) before the first run.** `scripts/dev-desktop.sh` and `scripts/e2e-slice.sh` use temporary directories and leave `~/.emza` untouched.
- `SDK_PROTOCOL_VERSION` remains 1: older providers ignore `attachments` in `Start` (consistent with "unknown") and never send `read_attachment`.
- Beyond the batch: `apps/desktop` tests only (two exhaustive `match` expressions on `ThreadCommand` add five variants; `RunSummary` literals add `attachments`); `Cargo.lock` +56 lines, `dependency-graph.md` allowlist (`base64: protocol sdk`, `sha2: protocol storage`, `nix: … client`, edge `providers-mock → protocol`); contract 11 test `groups_are_per_project_…` no longer flakes.
- **Integration details:** UI shows attachments only when `attachment_limits` succeeds (older daemons run the message without files if sent `attachment_ids`); `AttachmentLimits.max_per_message` is at most 16; unattached files expire after 24 hours; there is no aggregate quota for unattached files (known risk); `RunService` requires nonempty `text`, so file-only messages cannot be sent yet.

### Batch 17.1: align badges, header, and feed with the Rune demo (UI track, 2026-12-03)
T40, T41, T42 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/composer-polish`, each part with its own commit (`5bc7c22`, `95c894e` and `f10add5`, `5a4d47d`), tests, and screenshot hooks; then merged `m2/integration` `a2dcf63` (`12bab06`) and added an evidence commit.
- Badges have solid backgrounds, borders, and white text from `v2-avatar-*` tokens (≥ 4.5:1 for all 14 colors); header shows only Inspector and observed token count (no "$"); rail has a search button; feed: group label, short time, 32 pt rows, no count row, slim "New thread" bar, one muted empty-state line.
- Commands: `scripts/ci-local.sh` exit 0 (885 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L17` 13/14 failed as expected (1 survivor explained), `check-ui-kit` 58 files with 0 baseline hits.
- Evidence: demo-parity (`docs/delivery/runs/M2/evidence/demo-parity/README.md`).

### M3-T22: migrate strings to keys, VI (UI track, 2026-12-04)
**SUBMITTED**, not DONE, not pushed or merged. Branch `m3/i18n-strings` (from `m2/integration` `e302414`, `--no-track`): `248bc27` (key lookup core in design system, DS, shell, banner, errors, Inspector), `518e782` (workspace), `0b3dee7` (chat, attach), and one evidence commit. Three Sonnet subagents wrote the code, and I reviewed each diff. ADR-0028: no new tests.
- 348 VI keys (`ds.*` 28, `shell.*` 58, `banner.*` 2, `error.*` 17, `inspector.*` 51, `workspace.*` 84, `chat.*` 79, `attach.*` 29), with no text changes: 23 before/after snaps match pixel for pixel, 23 accessibility trees match byte for byte. Lookup order: selection, en, vi, key. DS labels: key lookup moved into DS (rationale in `runs/M3/review.md`). Fixed text stored in state now stores a key and renders with `t(..)`; a few places still freeze text (J-2).
- Commands (on the tree before the final commit): fmt, `clippy -D warnings`, `cargo test -p emza-desktop -p emza-design-system` (80 + 469 pass, 2 ignored), `check-ui-kit` (78 files, 0 baseline hits), `check-architecture`, `secret-scan`: all exit 0. 18 existing test assertions had to change, each with a rationale (none deleted or relaxed). `ci-local`, `--check`, and e2e did not run (outside the gates for this batch).
- Evidence: i18n-strings (`docs/delivery/runs/M3/evidence/i18n-strings/README.md`). Outstanding: T23 (complete EN and JA, measure JA fonts); choosing `ja` or `en` still shows Vietnamese outside Settings.

### M3-T21: i18n infrastructure (UI track, 2026-12-04)
**SUBMITTED**, not DONE, not pushed or merged. Branch `m3/i18n` (from `m2/integration` `e6c7f06`, `--no-track`). ADR-0033 remains **proposed** (Q8 and Q9 defaults apply); ADR-0028: no new tests or mutations in this batch.
- `apps/desktop/src/i18n/` (new): `Locale`/`LocalePref`, `t(key)` (selected language, then en, then the key itself), catalogs `vi` (source), `en` (fallback), and `ja` (unreviewed machine translation); `Prefs::locale` (`locale=system|vi|ja|en`, temporary until R2-22); "Language" picker in Settings; the entire Settings screen uses keys (28 keys). System language comes from Rune's `Cx::locale()` with no new crate. Language changes redraw on the next frame without restarting.
- Commands: fmt, `clippy -D warnings` (desktop, design-system), `cargo test -p emza-desktop -p emza-design-system` (80 + 469 pass), `check-ui-kit` (67 files, 0 baseline hits), `check-architecture`, `secret-scan`: all exit 0 on the pre-commit tree. `ci-local`, `--check`, and e2e did not run (outside this batch's gates).
- Evidence: i18n-infra (`docs/delivery/runs/M3/evidence/i18n-infra/README.md`). Outstanding: T22 (migrate all strings), T23 (complete JA); `crates/design-system` labels untouched (open T22 question in the README).

### Batch 18.1: attachments as horizontal two-line cards (UI track, 2026-12-03)
T48 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/ui-attachment-cards` (from `m2/integration` `e0bab16`): `35356b2` (code, tests), `776fdfa` (white card background per mockup, tested at 1108 x 716), `8a97d39` (docs), merge `23120a6` (merged `m2/integration` `c93febb`, batch 22), and one evidence commit.
- Horizontal 196 x 44 cards (3 per row in composer 640 and feed 760, wrapping, gap 8): icon tile 28 (file, red warning if it cannot be sent), name 13/600, line 2 shows size / "Uploading N%" / "25 MB, over 20 MB" / the reason without "Error:", one thin border across states, full text in the tooltip, ✕ 24 always visible. Provider warning has one line beneath the cards instead of one on each card. Sent messages use the same cards without ✕, with only the file size on line 2. Receiving, uploading, and sending are unchanged.
- Commands (on `23120a6`): `scripts/ci-local.sh` exit 0 (1032 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (4/4 with the real daemon), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `check-ui-kit` 63 files with 0 baseline hits, `mutate.py LAC` 33/33 failed as expected, `mutate.py L18` 36/36 failed as expected.
- Evidence: attachment-cards (`docs/delivery/runs/M2/evidence/attachment-cards/README.md`).
- Intentional deviation from mockup: border in dark mode uses `border` instead of `border_weak` (see ADR-0025 section 34). Untested: hover tooltip, VoiceOver, physical display.

### Batch 21.1: move the code block copy button to the top-right corner (UI track, 2026-12-03)
T46 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/ui-copy-corner` (from `m2/integration` `c17ff33`): `0e42e90` (code, tests), `9f7d21e` (additional tests), and one evidence commit.
- "Copy code" button at the top right inside the block appears when hovering over the block or tabbing to the button, with the block background covering code beneath it. Removed the row below the block. Name, key, toast, and Tab order are unchanged.
- Commands: `scripts/ci-local.sh` exit 0 (968 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py LCC` 7/7 failed as expected, `check-ui-kit` 59 files with 0 baseline hits.
- Evidence: code-copy-corner (`docs/delivery/runs/M2/evidence/code-copy-corner/README.md`).

### Batch 22: remove child-thread controls from the UI and add a Leader row to every thread (UI track, 2026-12-03)
T47 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/ui-no-child-threads` (from `m2/integration` `c17ff33`): `f227219` (code, tests), a `--check` test commit, and one evidence commit.
- Removed the "Child thread" button, dialog, `begin_child`, `child` mode, and all child-thread counts (feed rows, labels, subtitles). Existing child-thread links remain in the timeline. "New group" is prefilled with a date, "New thread" opens blank; "Leader takes this thread" row heads every thread; bot name and avatar live in `chat/bot.rs`.
- Commands: `scripts/ci-local.sh` exit 0 (966 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L22` 17/17 and `L21` 19/19 failed as expected, `check-ui-kit` 60 files with 0 baseline hits.
- After merging `m2/integration` (batch 18, batch 21.1) into the branch (`cb675e7`, merge, no rebase): ci-local exit 0 (1018 tests), `--check` 4/4, e2e `--real` exit 0, release check, `check-ui-kit` 62 files with 0 baseline hits, `mutate.py L22` 17/17 and `LCC` 7/7 failed as expected.
- Evidence: no-child-threads (`docs/delivery/runs/M2/evidence/no-child-threads/README.md`).

### Batch 21: thread screen layout from the owner-approved mockup (UI track, 2026-12-03)
T44 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/composer-polish`: `68ad142` (code, tests), `55b8fa2`, and one evidence commit. The top-anchoring spike and its revert (`9f28391`, `b97bcf5`, `b225635`) stay as-is.
- One layout for every thread: title and subtitle, opening event row, child threads as flat Slack-style links with one row each, composer 640 pinned at the bottom. Top bar has no back button; "GROUP", mock-data note on the left, and the run metrics row follows the mockup. Content is anchored at the top.
- Commands: `scripts/ci-local.sh` exit 0 (963 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L21` 21/21 failed as expected, `check-ui-kit` 59 files with 0 baseline hits.
- Evidence: thread-form (`docs/delivery/runs/M2/evidence/thread-form/README.md`).

### Batch 18: attachments in the thread and feed composers (UI track, 2026-12-03)
T45 · **SUBMITTED**, not DONE, not pushed or merged. Branch `m2/composer-polish`, after batch 21 (`6905832`); batch commits: `fbd0991` (bumped `pin-project-lite`, later yanked), `c9c3299` (`rfd`), `d35156d` (code), `ce6e0a0` (focus after Stop), `d2b160b` (`--check`), `9754438`, `854fcdc`, `495eba7`, `dd8c7c5` (additional tests, 32-chip cap, surviving mutant), `20f5deb` (chip status text color), `cb59ac8` (release build `cfg` error), `5643c90` (poll each frame, focus when Stop disappears), `663e812` (test for the last mutant), and two evidence commits.
- `Live` probes `attachment.limits` on each connection and sends no IDs before the response. "Attach" opens a multi-file dialog, with file drop and image/file paste also supported. Chips show name, size, ✕, progress, red state for over size/count limit, empty files, or errors, and "The provider may be unable to read this". Send waits for all chips to finish saving; IDs follow chip order through `start_run_with` in both thread and feed. Chips appear below messages and in history. "Retry" re-uploads; a rejected `run.start` restores the files.
- Commands: `scripts/ci-local.sh` exit 0 (1010 tests, actual `cargo deny`), `scripts/dev-desktop.sh --check` exit 0 (4/4, `attachments` scenario sends a dropped file, pasted image, and selected file to the real daemon), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L18` 36/36 failed as expected, `check-ui-kit` 61 files with 0 baseline hits.
- Evidence: attachments-ui (`docs/delivery/runs/M2/evidence/attachments-ui/README.md`).
- Untested: native dialog, drag and drop from Finder, pasting a real screenshot, VoiceOver.


### Remove dev-machine paths and personal names from the repo (2026-12-04)
**SUBMITTED**. String changes only, with no behavior changes.
- Logs/evidence: `/Users/user/emza` became `<repo>`, `/Users/user/.openmausbot` and `~/.openmausbot/workspaces/…` became `<scratch>`, and remaining `/Users/user/` became `~/` (250 files, none referenced by SHA-256 in the repo).
- T21/T23 `compose.sh`: owner screenshots no longer point to the dev machine and must be supplied through `OWNER_C`/`OWNER_S`/`OWNER`.
- Test fixtures: `C:\Users\hoa`, `/Users/ann`, `/Users/user/.ssh` changed to `demo`; docs quoting the PO string (T14-F01) were updated accordingly.
- Unchanged: neutral dummy fixtures (`/Users/someone`, `/Users/x`, `/Users/fixture`, `/home/me`), `/private/tmp/p02-…` in a captured real stream, `boykioyb` account, and machine description in ADR-0003.
- Commands: `cargo test -p emza-telemetry -p emza-server -p emza-protocol` exit 0, `cargo test -p emza-desktop -- t14_f01 inspector` exit 0 (19 pass), `cargo build -p emza-client --examples` exit 0, `scripts/secret-scan.sh` exit 0, `bash -n` on both `compose.sh` scripts exit 0.

### Raw evidence removed from git (ADR-0034, 2026-12-04)
**SUBMITTED**. Owner decision: raw evidence is not committed.
- Removed `docs/delivery/runs/M2/evidence/`, `docs/delivery/runs/M3/evidence/`, `poc/P01-rune-ui/evidence/`, `poc/P11-multinode/evidence/`, `poc/P15-lifecycle/evidence/`, `poc/P16-browser/evidence/` (1743 files, ~179 MB) and git-ignored `docs/delivery/runs/**/evidence/`, `poc/**/evidence/`.
- 291 Markdown links to evidence became inline paths; the files stay in git history.
- Commands: `scripts/secret-scan.sh`, dependency-graph check, `rg` for links to `evidence/` (0 left); results in the PR.

## English as the source and default UI language (owner, 2026-12-04)
Owner decision: English is the default and source language; Vietnamese and Japanese stay selectable (ADR-0033 amendment). Branch `devin/1796357780-english-default` was rebased onto `main` `d1e46a9` after ADR-0034 merged.
- Catalogs: app `apps/desktop/src/i18n/en/` (one file per area, 320 keys, mirrors `vi/`), components `crates/design-system/src/i18n/en.rs` (28 keys). Lookup is the chosen language, then `en`, then the key; "Auto" is English unless the system is Vietnamese or Japanese; the design-system current language starts as `en`; the daemon's `emza.core.locale` defaults to `en`.
- Plurals: `t_args` with `count` = 1 uses `<key>.one` when the current language has it (`Translator::singular`); English has `.one` forms for counts of replies, threads, groups, messages, tokens, tools, steps, fields and times ("1 hour" / "2 hours"). The feed's short time is now the word form ("1 hour") so the row's name ("active 1 hour ago") still contains what the row shows.
- New tests: `english_is_the_source_of_every_app_key`, `english_is_the_source_of_every_component_key` (`Translator::catalog_gaps`), `auto_is_english_unless_the_system_is_vietnamese_or_japanese`, `a_count_of_one_takes_the_singular_only_where_the_language_has_it`.
- Hardcoded Vietnamese in desktop code (run error messages in `chat/live.rs`, the fixture prompt) and doc comments quoting UI text are English. Vietnamese and Japanese test inputs (titles, file names, IME/NFC/NFD cases) are kept on purpose.
- Not in this change: translating Markdown docs, and a CI gate for Vietnamese text.
- Checks (Linux VM, 2026-12-04): `cargo fmt --all -- --check` exit 0; `cargo test -p emza-design-system -p emza-desktop` exit 0 (82 and 471 passed, 2 ignored); `cargo test --workspace --locked --no-fail-fast` exit 101: 1245 passed, 1 failed, 5 ignored; `scripts/ci-local.sh` exit 1 with every gate as expected except `test` (fmt, check, clippy, doctest, architecture, kit-guard, graph and their self-tests, cargo-deny all pass); `scripts/secret-scan.sh` PASS (0 findings).
- Blocker (not from this change): `emza-plugin-host` `attachments::the_largest_file_is_read_without_waiting_a_poll_for_every_chunk` takes ~3.5 s on this VM against its 3 s bound; it fails the same way on `main` `1f91f26`. No file under `crates/plugin-host` or `packages/` changed here.

## Markdown documentation translated to English (2026-12-04)
**SUBMITTED**. Scope: repository Markdown documentation outside `.git`, `target`, and the vendored `poc/rune-upstream` tree.
- Translated 109 Markdown files containing Vietnamese prose to English while preserving Markdown structure, tables, links, commands, file paths, numeric evidence, verdicts, and uncertainty states.
- Kept only exact technical or historical strings where translation would change meaning: UI/test oracles, fixture input, provider output, embedded validation-script diagnostics, test identifiers, and link anchors.
- `docs/delivery/runs/M2/review.md` was translated with machine assistance after the parallel documentation worker ran out of quota, then scanned and corrected for leftover Vietnamese prose.
- Commands: `git diff --check 89a0c91..HEAD` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); Vietnamese-letter scan found only intentional exact strings; focused scan for common unaccented Vietnamese prose found 13 lines in 11 files, each an exact fixture/output/test identifier or embedded script diagnostic.
- Docs-only change after the already validated UI localization merge; no Rust source or behavior changed in this branch.

## M4-T01 scheduler/governance crate skeletons (2026-12-05)
**SUBMITTED**, not DONE: the control-plane crates now exist with tested invariant boundaries, but no schema, DAG scheduler, delegation runtime, worktree execution, or quality/quota integration exists yet.
- Added `emza-scheduler` and `emza-governance` workspace crates with the architecture-approved `application`/`domain` edges only; no SQLite, transport, UI, provider, or telemetry dependencies.
- `emza-scheduler` now owns initial task/worker lifecycle invariants, lease-epoch fencing semantics, and a pure dependency-DAG validator/readiness primitive with unit tests.
- `emza-governance` now owns initial evidence/verification contracts, the rule that self-report alone is insufficient for acceptance, and the TC-T09-01a self-approval denial primitive with unit tests.
- Commands: `cargo test -p emza-scheduler -p emza-governance --locked` exit 0 (3+2 passed); `cargo run --quiet --locked -p xtask -- check-architecture` exit 0 (23 crates, 38 internal edges, 36 external edges); focused clippy `-D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `git diff --check` exit 0.

## M4-T02 goal schema and repository (2026-12-05)
**SUBMITTED**, not DONE: the Goal control-plane schema and storage port exist, but Task/Worker/Worktree storage, wire contracts, scheduler placement, delegation, quality gates and M4 exit-gate evidence do not exist yet.
- Added schema v14 `goal` with project/thread scope, immutable-at-port original request, opaque versioned contract text, lifecycle status, optimistic version and bounded indexes. No credential or secret columns.
- Added `application::goal` port and `SqliteStore` implementation: create/get/list scoped by project, contract revision CAS, status CAS, and audit rows in the same transaction. Audit payloads omit request/contract text.
- Added focused tests for create/read/list/revise/status, stale-version failure, invalid input atomicity, missing-project foreign-key atomicity, and audit count/actor.
- Commands: `cargo test -p emza-storage --locked` exit 0 (107 passed, 0 failed, 3 ignored); `cargo clippy -p emza-application -p emza-storage -p emza-scheduler -p emza-governance --all-targets --locked -- -D warnings` exit 0; `cargo run --quiet --locked -p xtask -- check-architecture` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `git diff --check` exit 0.

## Attachment read pipelining and short-read handling (2026-12-04)
## M4 workforce/governance planning baseline (2026-12-05)
**SUBMITTED**, planning only: no M4 implementation or acceptance evidence exists yet.
- Added `docs/delivery/runs/M4/plan.md`, `break-task.md`, `test-checklist.md`, and `review.md` covering M4-01…M4-08 plus the hard M4-03a self-approval/append-only-audit gate.
- The plan keeps M4 local-only, defers remote/cluster evidence to M5, reserves `crates/scheduler` and `crates/governance` as the control-plane boundary, and marks real provider handoff/quota validation `BLOCKED-USER` because it needs real accounts/cost authorization.
- Delegation is planned as feature-flag-disabled until TC-T09-01a passes: storage-layer audit immutability, self-approval/self-escalation denial, and audited denial evidence.
- Commands: documentation-only change; `git diff --check` and `scripts/secret-scan.sh` run before commit (results in PR body). No code paths changed.

## M2 query-boundary static gate slice (G5 incremental) (2026-12-04)
**SUBMITTED**, incremental evidence only; this does not complete the G5 scoped/bounded query matrix or the M2 exit gate.
- Added `scripts/check-query-boundaries.py` and wired it into `scripts/ci-local.sh`: no `LIMIT -1`, raw FTS `MATCH` only inside `crates/storage`, and no database-path literals in provider packages.
- Added a synthetic positive/negative self-test (`scripts/test-check-query-boundaries.sh`) and wired it into `scripts/ci-local.sh`.
- Commands: `python3 scripts/check-query-boundaries.py` exit 0 (`QUERY-BOUNDARIES: PASS`); `scripts/test-check-query-boundaries.sh` exit 0 (`QUERY-BOUNDARIES-SELFTEST: PASS`); `bash -n scripts/ci-local.sh scripts/test-check-query-boundaries.sh` exit 0; `git diff --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Not covered: method-by-method repository/gateway scope inventory, cross-scope behavior tests, proof that every list query is bounded, or full `scripts/exit-gate-m2.sh`; G5 remains partial.

## M3 account/leader protocol, client, and daemon slice (M3-T10/T11 partial, M3-T20 interface) (2026-12-04)
**SUBMITTED**, not DONE: daemon account/leader commands are now served over storage and runs carry Leader snapshots, but per-account runtime execution, successful real-provider model discovery, and UI remain pending.
- Added additive `account.*` and `leader.*` protocol families with round-trip fixtures, fixed typed error codes, unknown-forward compatibility, strict string tags, actor-field rejection-by-omission, explicit null Leader semantics, and no profile paths or credential material in replies.
- Added M3-T20 client calls `account_list/create/check/remove`, `account_models`, `leader_get`, and `leader_set`; they are one-shot bounded connections, map old daemons to `Unsupported`, pass typed errors through, and require the `account_id`/`project_id` echo so an answer cannot be applied to the wrong object.
- Added transport parsing, dispatch, page fitting, actor derivation from the peer uid, and old-backend `unknown command type` behavior for `account.*`/`leader.*`.
- Added storage-backed daemon behavior: account CRUD/list/model pages, unpredictable account ids, 0700 profile/config/home directories, removal preserving profiles, account-in-use refusal, provider account/model probes through per-account env injection, and no credential material in the database or wire DTOs.
- Added atomic solo-Leader create/edit in one SQLite transaction, explicit empty-vs-missing project behavior, compare-and-swap bot versions, stable membership/bot identity across edits, and fail-closed `account_required` for providers that do not declare `account = "none"`.
- Added the first runtime Leader slice: dev/test seed Leader for a no-account provider, `run.start` preflight (`no_leader`/`account_required` before any row or process), immutable `run_snapshot` written in the run-creation transaction, snapshot package identity/version values, and history preservation across Leader edits. Providers that need accounts remain fail-closed at runtime because the M3-T07 per-account session pool is not implemented yet.
- Commands: `cargo test -p emza-server wiring::tests::accounts --locked` exit 0 (7 passed); `cargo test -p emza-server -p emza-runtime -p emza-storage --locked --no-fail-fast` exit 0 (server 80/80, runtime 14/14, storage suites passed); focused clippy for server/runtime/storage exit 0; `cargo test -p emza-transport account_and_leader_frames_parse --locked` exit 0 (1 passed); `cargo test -p emza-plugin-host package::manifest --locked` exit 0 (2 passed); earlier affected multi-crate test command exit 101 only because the pre-existing mock attachment performance test took 3.675s on this branch (the independent PR #5 branch contains that baseline fix); in the same run transport UDS 45/45, protocol 23/23 plus account/leader fixtures 8/8, client suites, and other affected suites passed; clippy on `emza-server`, `emza-transport`, `emza-plugin-host`, `emza-storage`, `emza-protocol`, and `emza-client` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Not covered here: M3-T07 per-account provider session pool (so account-bearing providers cannot actually run yet), provider respawn/lifecycle, native resume, model use at provider start, real-provider successful account/model discovery, multi-provider runtime selection, UI, or M3-T46 end-to-end evidence. Real Claude/Codex account validation remains `BLOCKED-USER` because it needs real accounts/credentials and may incur external cost.

## M3-T07 provider session pool core and per-session health (2026-12-05)
**SUBMITTED**, not DONE: the pool now runs Leader-selected account sessions independently, but respawn/idle-close, a true daemon-wide waiting queue, real-provider validation, and full M3-T46 end-to-end evidence remain open.
- Replaced the fixed startup provider process with on-demand sessions keyed by `(package_id, account_id)`; accountless providers use `(package_id, none)`. The daemon no longer spawns a provider before a run needs it.
- Added a shared single-SQLite-store adapter so every per-session runtime uses the same writer while provider processes remain isolated. Account profile config paths are injected only into that account's provider process environment.
- Wired the Leader snapshot/account into admission: `account_required` still writes and spawns nothing; a valid account-backed Leader starts the matching pooled session. There is no automatic routing across accounts.
- Added the provisional daemon-wide cap of 4 sessions. A fifth distinct session is refused as typed `queue_full` without spawning a process. This is fail-closed evidence for the cap, but not yet the full bounded waiting-queue lifecycle of ADR-0029.
- Added per-session health rows (`provider_sessions`) with a short daemon-local id (`s-1`…), status, `alive`, `active_runs`, and `queued_runs`; no package/account identity, path, or environment. The protocol test verifies maximum-row output remains within `HEALTH_MAX_BYTES`; aggregate provider health is unknown with no session and down if any live session is down.
- Commands: `cargo test -p emza-server --locked --no-fail-fast` exit 0 (82 passed, plus db_lock 3 passed); account/pool tests 9 passed including two independent account sessions and the 4-session cap; `cargo test -p emza-protocol --test system_health --locked` exit 0 (5 passed); focused clippy for server/protocol/runtime/transport exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `git diff --check` exit 0.
- Still missing for M3-T07 acceptance: concurrent-use evidence beyond mock sessions, per-session FIFO saturation behavior, bounded waiting queue at the daemon-wide cap, respawn/idle-close lifecycle, real-provider runs, UI surfacing, and end-to-end M3-T46 evidence. Real Claude/Codex validation remains `BLOCKED-USER` because it requires real accounts/credentials and may incur external cost.

## M3 model/resume admission slice (M3-T15 partial, ADR-0030) (2026-12-05)
**SUBMITTED**, not DONE: Leader-selected model and stored native session handles now cross the runtime boundary, but no real provider has validated a successful resume yet.
- Added `StartOptions` to queued/active runs so `model_id` from the immutable Leader snapshot is sent to the provider at start instead of being only persisted. Providers that cannot honor options fail the run rather than silently starting the wrong session.
- `run_placement` now reads `thread_session(thread, membership)` and passes its opaque native handle as `StartOptions.resume`; absence remains a new session. No native handle is parsed or exposed on the wire.
- Runtime `SessionBound` events are captured and the pool persists them through `bind_native_session`, so a later run of the same thread/membership can resume the provider-native session.
- Mock behavior is used as a negative oracle: a Leader `default_model` makes the mock fail the run because the mock truthfully supports no models, proving the option was not silently dropped. Positive model/resume execution remains provider-dependent.
- Commands: `cargo test -p emza-runtime --locked` exit 0 (15 passed); `cargo test -p emza-server wiring::tests::accounts --locked` exit 0 (10 passed); focused clippy for server/runtime/protocol/transport exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `git diff --check` exit 0.
- Still missing: positive resume evidence with a provider that emits `SessionBound`, real Claude/Codex model/resume validation (`BLOCKED-USER` for real accounts/cost), respawn/idle-close lifecycle, bounded waiting queue at the daemon-wide cap, UI, and M3-T46 end-to-end evidence.

## M3-T08 partial provider respawn and queue saturation evidence (2026-12-05)
**SUBMITTED**, not DONE: noticed idle process death now respawns with bounded on-demand backoff, but clean idle-close, orphaned-grandchild SIGKILL evidence, and full lifecycle validation remain open.
- Sessions remember the account profile used for their spawn. When a session has no active/queued run and its provider process is known dead, the next admission respawns that same `(package, account)` session instead of permanently failing the daemon or routing elsewhere.
- Respawn is bounded: at most 3 attempts, with exponential backoff between attempts; exceeding the bound returns typed `provider_failed` rather than looping. There is no background retry loop.
- Added integration evidence that the disconnect scenario fails the first run, drops the dead child, and the next run starts under a different provider child process.
- Added pool-level evidence that a full per-session FIFO rejects the next same-session run as `queue_full` without spawning another session.
- Commands: `cargo test -p emza-server -p emza-runtime --locked --no-fail-fast` exit 0 (server 85 passed, db_lock 3 passed, runtime 15 passed); `cargo test -p emza-server wiring::tests::accounts --locked` exit 0 (12 passed); focused clippy for server/runtime exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `git diff --check` exit 0.
- Limitations: a process that dies idle but has not yet been observed by the host is still only noticed on the next provider I/O; there is no polling reaper. Idle-close timeout is still unimplemented because ADR-0029 marks the value unmeasured. Grandchild cleanup on daemon SIGKILL remains PARTIAL/Unknown. Real CLI lifecycle validation remains `BLOCKED-USER` because it requires real accounts and may incur external cost.

## M3-T07 idle provider-session close (2026-12-05)
**SUBMITTED**, not DONE: idle lifecycle evidence is improved, but M3 still lacks the full daemon-cap waiting queue, positive real-provider resume/model evidence, grandchild SIGKILL evidence, UI, and M3-T46 end-to-end validation.
- Provider sessions now track when they become empty and are dropped after a PROVISIONAL 300-second idle bound; dropping the service drops `PluginHost`, whose process guard SIGKILLs the provider process group. Active/queued/routed runs are never closed by this path.
- Added daemon evidence that an empty session closes after terminal completion and a later run respawns a fresh provider session.
- Commands: focused idle-close test exit 0 (1 passed); `cargo test -p emza-server -p emza-runtime --locked --no-fail-fast` exit 0 (server 86+3 passed, runtime 15 passed); focused clippy `-D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `git diff --check` exit 0.

## M3 positive native-resume fixture evidence (2026-12-05)
**SUBMITTED**, not DONE: positive native resume now has deterministic mock/daemon evidence, but real-provider resume remains unverified and `BLOCKED-USER`; M3 still lacks the daemon-cap waiting queue, grandchild SIGKILL evidence, UI, and M3-T46 E2E.
- Added mock `resume` scenario: capabilities declare resume supported; turn 1 binds `native-0`; each later turn must carry the exact prior handle or is rejected as `E_OPTIONS_UNSUPPORTED`.
- Added daemon evidence that turn 1 persists `native-0` in `thread_session`, turn 2 resumes successfully and persists `native-1`.
- Commands: focused daemon resume test exit 0 (1 passed); `cargo test -p emza-providers-mock --test scenarios --locked` exit 0 (26 passed); server tests reached 87 passed / 0 failed in the combined run before fixing the scenario invariant; clippy `-D warnings` exit 0; fmt, secret scan and diff check pass.

## M3-T07 daemon-wide bounded waiting queue (2026-12-05)
**SUBMITTED**, not DONE: the daemon-cap queue now exists and is tested, but M3 still lacks grandchild SIGKILL evidence, UI/M3-T46, mutation evidence, real-provider validation, and final exit-gate review.
- A fifth distinct `(package, account)` session no longer fails immediately. Its run/message/snapshot are persisted once in SQLite and enter a bounded daemon-wide FIFO; when a slot frees, only the matching key adopts the row, with no cross-account routing.
- Waiting capacity is bounded (`capacity`, 1 in current wiring tests, 32 in production wiring). Beyond the bound, admission returns typed retryable `queue_full` and spawns no process.
- Waiting work closes already-empty idle sessions immediately when all 4 slots are occupied, preventing the long idle timeout from starving the queue; active/queued/routed sessions are never closed.
- Added evidence that a fifth distinct run reaches a terminal event after earlier runs finish, while the next distinct waiting run is refused by the bounded FIFO.
- Commands: focused cap queue test exit 0; `cargo test -p emza-server -p emza-runtime --locked --no-fail-fast` exit 0 (server 87+3 passed, runtime 15 passed); focused clippy `-D warnings` exit 0; fmt/secret scan/diff check exit 0.

## M3-T08 provider grandchild cleanup evidence (2026-12-05)
**PARTIAL**, not DONE: graceful composition-root cleanup now has daemon-level fixture evidence; daemon SIGKILL cannot perform cleanup by itself, so the escaped-process-group boundary remains explicitly PARTIAL/Unknown rather than claimed solved.
- Added a daemon wiring fixture whose shell provider leaves a `sleep` grandchild behind. Dropping the daemon wiring drops the pooled `PluginHost`, SIGKILLs the provider process group, reaps the provider, and the grandchild disappears (`dropping_the_daemon_wiring_kills_provider_grandchildren`, exit 0).
- Existing `crates/plugin-host/tests/descendants.rs` separately covers host drop and run timeout killing descendants in the provider process group.
- Not claimed: descendants that call `setsid`/`setpgid`, or grandchildren after the daemon itself is SIGKILLed. ADR-0029 already leaves that boundary open.

## M3 provider fixture suite and attachment throughput baseline (2026-12-05)
**SUBMITTED**, not DONE: adapter fixture suites are green in this branch, but they are fixture/schema evidence, not real signed-in Claude/Codex evidence.
- `cargo test -p emza-plugin-host -p emza-providers-claude-code -p emza-providers-codex --locked --no-fail-fast` exit 0: plugin-host 13+4+2+27 passed; Claude adapter 46+6+14+19 passed; Codex adapter 24+12+4 passed.
- The pre-existing 20 MiB attachment host test was consistently at about 3.45 s on this VM (threshold 3 s). Profiling showed the debug-build byte codec dependencies, not the host polling loop, dominated the fixture. `base64`, `sha2`, and `serde_json` now use opt-level 2 in dev profile only; the same test is about 2.04 s. Release profiles are unchanged.
- Commands: focused 20 MiB host test exit 0; provider fixture suite exit 0; fmt/secret scan/diff check exit 0.

## M3-T45 recovery e2e and checklist evidence remap (2026-12-05)
**SUBMITTED/PARTIAL**, not DONE: fixture recovery evidence is green; real-provider evidence remains BLOCKED-USER and UI evidence is still missing.
- `scripts/e2e-slice.sh --real` exit 0 (`E2E-SLICE: PASS`, cleanup leftover 0): client kill/resume contiguous without duplicates, daemon SIGKILL restart marks run lost without invented terminal, SIGTERM restart replays byte-identically, registry-backed provider runs from the hashed package directory, interrupt and no-interrupt paths pass, attachments and demo scenarios pass.
- Core suites also exit 0: storage/protocol/client/transport/sdk; plugin-host/Claude/Codex fixture suites. M3 checklist rows A/B/C/D were remapped only where those tests directly provide evidence; mutation, UI, secret-negative-control, real-machine and real-account rows remain open or BLOCKED-USER.

## M3-T20 streaming transport account/leader methods (2026-12-05)
**SUBMITTED/PARTIAL**, not DONE: additive transport plumbing only; desktop account/Leader screens are still missing.
- Added nonblocking `Transport::send_account` and `Transport::send_leader` to the UDS transport and desktop `AnyTransport`, so live UI code can use the persistent connection instead of blocking one-shot calls. Validation: `cargo check -p emza-desktop --locked` exit 0; `cargo test -p emza-client --locked` exit 0; secret scan and `git diff --check` exit 0.

## M3-T48 exit-gate harness draft (2026-12-05)
**SUBMITTED/PARTIAL**, not DONE: the harness exists and is bounded, but its full one-command run has not completed yet in this worktree.
- Added `scripts/m3-exit-gate.sh`: prints every G3 row as PASS/PARTIAL/NOT RUN/BLOCKED-USER, marks real-machine/real-account/owner gates BLOCKED-USER, and never reports M3 DONE while UI, sentinel-negative-control, mutation, or real-provider evidence is missing. Constituent e2e/provider/server evidence has passed separately; full harness evidence is still pending.
- Extended `Client` with nonblocking `account_list` and `leader_get` request helpers over the live connection. Validation: `cargo test -p emza-client --test uds --locked` exit 0 (5/5).

## M3-T48 bounded exit-gate validation (2026-12-05)
**SUBMITTED/PARTIAL**, not DONE: the harness runs and truthfully reports M3 as conditional only; it does not manufacture missing UI/real-account evidence.
- `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib scripts/m3-exit-gate.sh` exit 0. Results: G3-2 PASS, G3-3 PASS, G3-4 PASS, G3-6 PASS, G3-11 PASS; G3-5 PARTIAL (planted-sentinel negative control missing), G3-7 PARTIAL (fixture/schema evidence only), G3-8 NOT RUN (M3 desktop UI evidence not implemented); G3-1/G3-9/G3-10/G3-12 BLOCKED-USER. Final verdict: `CONDITIONAL-PASS-ONLY`, not M3 DONE.
- Canonical command compatibility: added `scripts/exit-gate-m3.sh` as the M3-T48 entry point delegating to the bounded implementation. The M3 checklist exit-gate table now reflects the harness output without upgrading missing evidence.
- Corrected the exit-gate row semantics to match plan.md section 8 exactly: G3-3/G3-11 are PARTIAL even when their automated subsets pass, G3-9 is localization/IME, G3-10 is real-window accessibility, and G3-12 is ADR status reconciliation. The previous completed validation still covers the same commands; semantic-only row labels were corrected after it.

## M3-T26 live Leader retrieval plumbing (2026-12-05)
**SUBMITTED/PARTIAL**, not DONE: the daemon-backed Leader is now queried over the live connection, but rendering/onboarding is not yet wired.
- Desktop live mode sends `leader.get` for the project on screen, caches the answered solo Leader by project, clears it on link loss/refusal, and stores no fabricated fallback name. Validation: `cargo check -p emza-desktop --locked` exit 0; secret scan and `git diff --check` exit 0.
- Follow-up: live mode now uses the daemon-provided Leader name in bot bubbles, the thread leader row, and the empty-state hint; fixture mode keeps its fixture bot. Unknown stays `Unknown` when the daemon has not answered or no Leader exists. Validation: `cargo check -p emza-desktop --locked` exit 0.
- Desktop regression evidence for the Leader-name rendering slice: `cargo test -p emza-desktop --locked --no-fail-fast` exit 0, 472 passed / 0 failed / 2 ignored.

## M3 live-client account/Leader mutation helpers (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: protocol/client plumbing only; desktop screens are still being implemented.
- Added nonblocking live-client helpers for `account.create/check/remove/models` and `leader.set`; UDS wire-shape regression now covers all mutation commands. Validation: `cargo check -p emza-client --locked` exit 0; `cargo test -p emza-client --test uds --locked` exit 0 (6/6); secret scan and diff check exit 0.

## M3-T23/T24 desktop account settings slice (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: Settings now exposes account references over the live daemon connection, but provider selection is still a free-text provider name, account pagination is not implemented, and no real-provider validation exists.
- Added a live Accounts section in Settings: bounded first-page load, empty/loading/failure states, account label/provider/status rows, typed safe error display, check action, two-step remove confirmation, and compare-and-swap removal using the version last shown. No profile path, token, secret, or credential material is rendered.
- Added live nonblocking `package.list` transport plumbing and its UDS wire-shape regression. This is groundwork for provider discovery; the current create form still asks for the provider name as text rather than inventing or hardcoding package metadata.
- Added headless coverage for the empty/create controls, populated account row, no path/secret leakage, and the two-step remove gate. Existing T22 Settings acceptance expectations were updated because Accounts is now a real M3 setting, while the banned-row/unknown checks remain.
- Commands: `cargo check -p emza-desktop --locked` exit 0; `cargo clippy -p emza-client -p emza-desktop --all-targets --locked -- -D warnings` exit 0; `cargo test -p emza-desktop -p emza-client --locked --no-fail-fast` exit 0 (desktop 475 passed / 0 failed / 2 ignored; client suites passed); `cargo test -p emza-client package_list_is_sent --locked` exit 0 (1/1); `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `git diff --check` exit 0.

## M3-T25 assistant setup/edit settings slice (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: Settings now has a daemon-backed solo-assistant form, but provider/model discovery and a full live-daemon e2e flow are still missing.
- Added daemon-backed assistant read state in the live client cache and a Settings form for name, provider, optional default model, and account reference. `leader.set` uses the compare-and-swap bot version read by `leader.get`; explicit absence renders as no configured assistant, never as a fabricated one.
- Account references are selectable from the daemon-loaded account list. Unknown/refused data stays Unknown or empty; typed safe errors are rendered without wire free text.
- Headless coverage now checks daemon-shaped assistant data, explicit absence, account-reference display, and absence of paths/credential material. Validation: focused M3 account/assistant tests 5/5 pass; clippy desktop `-D warnings`, fmt and diff check pass; full desktop regression exposed missing Japanese catalog keys, fixed and rechecked.


## M3 session-not-found recovery action (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: a provider-reported stale native session now invalidates the persisted `(thread, membership)` binding in the daemon, and the desktop offers a localized user-initiated "Start a new session" action. This is not automatic retry and does not yet implement every ADR-0030 error action.
- Added `SessionRepository::unbind_native_session`; runtime marks typed `session_not_found` for invalidation and the provider pool deletes the binding. The mock resume fixture now emits typed `session_not_found` for a wrong resume handle. The wire error map now preserves ADR-0030 typed provider codes instead of collapsing them to `internal` (an implementation gap found by this test).
- Commands: `cargo test -p emza-runtime --locked` exit 0 (17/17); `cargo test -p emza-server session_not_found_clears --locked` exit 0 (1/1); `cargo test -p emza-server --locked` exit 0 (89/89 plus integration suites); `cargo test -p emza-providers-mock --locked` exit 0 (31/31); `cargo test -p emza-storage --locked` exit 0; `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test -p emza-desktop session_not_found_error_can_start --locked` exit 0 (1/1); full desktop regression exit 0 (484 passed, 0 failed, 2 ignored); clippy for touched crates exit 0.
- Follow-up in the same slice: `no_leader` now has a localized Configure-assistant action opening Settings. Focused command `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test -p emza-desktop no_leader_error_opens --locked` exit 0 (1/1). Retryable typed errors (`rate_limited`, `network`, `cli_exited`) are covered for fixed localized message plus user-initiated Retry: `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test -p emza-desktop retryable_typed_errors --locked` exit 0 (1/1).

## M2 run-2 checklist evidence remap (partial) (2026-12-04)
**SUBMITTED**, documentation/evidence mapping only. This does not close the M2 gate.
- Re-ran existing main-branch test suites and updated run-2 checklist rows that already had executable evidence: migration fresh/upgrade/rollback/newer-schema/schema-ledger cases, settings wire fixtures, and pure vault ACL default-deny/deny-precedence/unknown-layer cases.
- Commands: `LIBRARY_PATH=target/syslib cargo test -p emza-storage --locked` exit 0; `LIBRARY_PATH=target/syslib cargo test -p emza-protocol --test settings --locked` exit 0 (8 passed); `LIBRARY_PATH=target/syslib cargo test -p emza-vault --locked` exit 0 (7 passed); `git diff --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Rows left `NOT RUN` are not evidence of missing implementation by themselves; they still need implementation, a correct command mapping, or gate-time execution.## Attachment read pipelining and short-read handling (2026-12-04)**SUBMITTED**. Backend/test-provider change; no UI or wire contract change.
## Audit storage acceptance tests (M2-R2-02 partial) (2026-12-04)
**SUBMITTED**, partial test-phase evidence only. Mid-transaction process-kill recovery and the full audit/security evaluation remain pending.
- Added storage integration tests for audit append/list ordering, newest-first bounded pagination across pages, scope isolation, empty scope and page-cap refusal, SQL-layer `UPDATE`/`DELETE` trigger rejection preserving the row, and atomic refusal of over-limit or secret-looking payloads without writing an event.
- Commands: `cargo test -p emza-storage --test audit --locked` exit 0 (4 passed); `cargo clippy -p emza-storage --test audit --locked -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Not covered here: audit behavior under process kill, corruption, disk-full, concurrent writers, cross-capability event volume, or independent Security review; affected AUD rows must not be treated as fully accepted until the run-2 gate evaluation maps this evidence.

## Settings service policy tests (M2-R2-33 partial) (2026-12-04)
**SUBMITTED**, partial test-phase evidence only. Wire/process-level settings acceptance and the full run-2 evaluation remain pending.
- Added `SettingsService` unit tests with an in-memory port: widening a security setting is denied, audited as denied and not written; narrowing is written and combined; clearing a restriction is denied as widening; a lower lock blocks an override write above it; secret references are redacted in audit payloads while the reference itself is stored; unsupported apply modes are stored but report `NotApplied`; duplicate chain scopes are invalid; reset of an absent layer is a no-op.
- Commands: `cargo test -p emza-settings --locked` exit 0 (8 passed); `cargo clippy -p emza-settings --all-targets --locked -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Not covered here: real storage transactionality, actor binding at the socket boundary, settings wire round trips, queue caps, process-kill recovery, UI behavior, or independent Security review; affected SET rows must not be treated as fully accepted until the run-2 gate evaluation maps this evidence.

## Vault gateway security tests (M2-R2-33 partial) (2026-12-04)
**SUBMITTED**, partial test-phase evidence only. The full VAU/SEC-V matrix and independent Security review remain pending.
- Added cross-crate `vault_security` tests over the real SQLite store and gateway: cross-vault `read` is uniform `NotFound`, a revoked grant applies to the next action, stale update is a conflict without overwrite, search/list cannot cross the vault boundary, FTS operator text is treated as a plain query and cannot escape the vault filter, project/thread scope narrowing and covering deny behavior, and missing versus unauthorized documents are indistinguishable.
- Commands: `cargo test -p emza-tests-harness --test vault_security --locked` exit 0 (6 passed); `cargo clippy -p emza-tests-harness --test vault_security --locked -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings); `cargo run -p xtask --quiet -- check-architecture` exit 0.
- Not covered here: plugin DB-path canary, log-content scan, concurrent connections, corrupt/full DB behavior, Vietnamese diacritic search observation, audit append-only negative SQL, pagination edge cases, or Security approval; affected VAU/SEC-V rows must remain open until separately evidenced.## Attachment read pipelining and short-read handling (2026-12-04)## Settings storage acceptance tests (M2-R2-33 partial) (2026-12-04)
**SUBMITTED**, partial test-phase evidence only. Service/wire settings behavior and process-kill recovery remain pending.
- Added storage integration tests for settings compare-and-swap (`E_STALE_VERSION` leaves the value unchanged), scope isolation and layer order, audit rows written with a change, secret-looking audit payloads aborting the whole write without a value or audit row, rollback from audited `before_json` with a new version and audit row, clear CAS/`E_NOT_FOUND`, and ordered bounded pagination.
- Commands: `cargo test -p emza-storage --test settings --locked` exit 0 (5 passed); `cargo clippy -p emza-storage --test settings --locked -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Not covered here: mid-transaction process kill, service apply modes, wire actor binding, queue bounds, UI inspector, or independent Security review; affected SET rows must not be treated as fully accepted until the run-2 gate evaluation maps this evidence.
## Settings resolver and declaration tests (M2-R2-33 partial) (2026-12-04)
**SUBMITTED**, partial test-phase evidence only. Storage/service/wire settings acceptance rows remain pending.
- Added deterministic pure tests for the settings resolver and declarations: override precedence across the chain (including the implicit default), Membership over TeamInstance, `intersect` narrowing, `union_deny` union, lock behavior with inspector/reset data, rejection of security/spend `override`, secret-reference validation, invalid namespace/type/range/length, and the separate device dimension.
- Commands: `cargo test -p emza-settings --locked` exit 0 (10 passed); `cargo clippy -p emza-settings --all-targets --locked -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Not covered here: persisted CAS/rollback/audit behavior, service apply modes, wire commands, queue bounds, process-kill recovery, or independent Security review; affected SET rows must not be treated as fully accepted until the run-2 gate evaluation maps this evidence.

## Supervisor policy unit tests (M2-R2-13 partial) (2026-12-04)
**SUBMITTED**, partial test-phase evidence only. The process-level SUP acceptance matrix remains pending.
- Added 11 deterministic unit tests for `emza-supervisor`: exit-code restart classification, exponential backoff with jitter/cap/reset, sliding crash-window breaker, never-bound/unresponsive/stall/start-timeout/provider-down/draining judgement, non-fatal unknown or unsupported health states, CLI threshold floor, `--unsafe-thresholds`, and malformed arguments.
- Commands: `cargo test -p emza-supervisor --locked` exit 0 (11 passed); `cargo clippy -p emza-supervisor --all-targets --locked -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Not covered here: process restart integration, SIGSTOP/SIGKILL cleanup, log-canary scan, same-name process safety, disk-full behavior, provider grandchild behavior, or end-to-end `scripts/supervisor-check.sh`; those SUP rows must remain NOT RUN/PARTIAL until separately evidenced.## Attachment read pipelining and short-read handling (2026-12-04)**SUBMITTED**. Backend/test-provider change; no UI or wire contract change.- The mock provider now keeps up to eight 32 KiB attachment reads in flight instead of waiting for every chunk round-trip, bounded to 256 KiB of requested file data. The plugin host coalesces short `AttachmentSource` reads into contiguous chunks and answers end-of-file reads inside the declared file span without an extra source read.
- This fixes the pre-existing Linux performance failure in `attachments::the_largest_file_is_read_without_waiting_a_poll_for_every_chunk` (about 3.5–3.7 s before, about 2.1 s after against a 3 s bound) and preserves short-read correctness.
- Commands: `cargo test -p emza-providers-mock --locked` exit 0 (31 passed); `cargo test -p emza-plugin-host --locked` exit 0 (28 `mock_provider` tests passed); `cargo clippy -p emza-plugin-host -p emza-providers-mock --all-targets --locked -- -D warnings` exit 0; `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test --workspace --locked --no-fail-fast` exit 0 (1249 passed, 0 failed, 5 ignored); `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Commands: `cargo test -p emza-providers-mock --locked` exit 0 (31 passed); `cargo test -p emza-plugin-host --locked` exit 0 (28 `mock_provider` tests passed); `cargo clippy -p emza-plugin-host -p emza-providers-mock --all-targets --locked -- -D warnings` exit 0; `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test --workspace --locked --no-fail-fast` exit 0 (1249 passed, 0 failed, 5 ignored); `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Commands: `cargo test -p emza-providers-mock --locked` exit 0 (31 passed); `cargo test -p emza-plugin-host --locked` exit 0 (28 `mock_provider` tests passed); `cargo clippy -p emza-plugin-host -p emza-providers-mock --all-targets --locked -- -D warnings` exit 0; `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test --workspace --locked --no-fail-fast` exit 0 (1249 passed, 0 failed, 5 ignored); `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
- Commands: `cargo test -p emza-providers-mock --locked` exit 0 (31 passed); `cargo test -p emza-plugin-host --locked` exit 0 (28 `mock_provider` tests passed); `cargo clippy -p emza-plugin-host -p emza-providers-mock --all-targets --locked -- -D warnings` exit 0; `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test --workspace --locked --no-fail-fast` exit 0 (1249 passed, 0 failed, 5 ignored); `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
## M3 provider discovery metadata in Settings (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: provider choices now come from daemon package metadata rather than client hardcoding, but model discovery/picker and full live-daemon e2e remain open.
- Extended additive `package.list` summaries with optional manifest-derived `package_type`, `provider_name`, and `needs_account`; absent values remain explicit unknown and old daemons simply omit the fields. Protocol fixtures cover presence/absence, and daemon evidence verifies the seeded mock provider reports `provider`/`mock`/no-account-needed.
- Desktop Settings loads the first bounded package page over the live connection and renders enabled provider packages as selectable rows in both account creation and assistant setup. The rows name the daemon-provided provider, package id, and account requirement; unknown or missing metadata is not invented.
- Commands: `cargo test -p emza-protocol --test package --locked` exit 0 (10/10); `cargo test -p emza-server wiring::tests::packages --locked` exit 0 (11/11); focused daemon metadata test exit 0; `cargo test -p emza-desktop shell::tests_m3_accounts --locked` exit 0 (5/5); `cargo clippy -p emza-server -p emza-protocol -p emza-client -p emza-desktop --all-targets --locked -- -D warnings` exit 0; `cargo test -p emza-desktop --locked --no-fail-fast` exit 0 (477 passed / 0 failed / 2 ignored).
- Commands: `cargo test -p emza-providers-mock --locked` exit 0 (31 passed); `cargo test -p emza-plugin-host --locked` exit 0 (28 `mock_provider` tests passed); `cargo clippy -p emza-plugin-host -p emza-providers-mock --all-targets --locked -- -D warnings` exit 0; `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test --workspace --locked --no-fail-fast` exit 0 (1249 passed, 0 failed, 5 ignored); `cargo fmt --all -- --check` exit 0; `scripts/secret-scan.sh` exit 0 (0 findings).
## M3 Settings live-transport headless flows (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: UI actions are now covered through the persistent live-client transport against a scripted daemon, but this is still not the full real-daemon M3-T46 end-to-end gate.
- Extended the desktop mock transport with account, assistant, and package command capture. New headless tests cover the initial account/package/assistant load, account check/create/two-step remove with exact wire commands and echo application, assistant save compare-and-swap fields, and typed conflict handling without rendering raw daemon error text.
- Commands: `cargo test -p emza-desktop chat::tests_m3_settings --locked` exit 0 (3/3).

## M3 account model refresh UI (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: the Settings account row can now refresh provider-reported model snapshots over live transport and renders only the returned model id, entitlement text, and source. It does not yet provide a model picker in the composer/onboarding, and real-provider discovery remains `BLOCKED-USER`.
- Commands: `cargo test -p emza-desktop chat::tests_m3_settings --locked` exit 0 (4/4); `cargo test -p emza-desktop shell::tests_m3_accounts --locked` exit 0 (5/5); `cargo test -p emza-desktop shell::tests_t22 --locked` exit 0 (12/12); `cargo test -p emza-desktop i18n --locked` exit 0 (3/3); `cargo check -p emza-desktop --locked` exit 0.

## M3 account timestamp and composer identity (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: Settings account rows now show the last daemon-reported check timestamp in UTC, and the live composer shows `provider · account · model` from the project's daemon-provided Leader plus the account label after a bounded account lookup. Unknown fields remain `Unknown`; the raw account id is not rendered. This still uses the current Leader configuration, not a per-run snapshot inspector view, and capability-aware steering controls remain incomplete.
- Commands: `cargo test -p emza-desktop chat::tests_m3_settings --locked` exit 0 (5/5); `cargo test -p emza-desktop shell::tests_m3_accounts --locked` exit 0 (5/5); `cargo test -p emza-desktop --locked --no-fail-fast` exit 0 (482 passed, 0 failed, 2 ignored).

## M3 typed provider failure propagation (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: runtime failure staging now preserves the typed provider codes `session_not_found`, `rate_limited`, `billing`, `network`, `cli_unsupported_version`, and `cli_exited` with fixed messages instead of collapsing them to `provider_failed`; desktop `safe_error` has fixed localized text for those codes and `no_leader`. Provider text/stderr is still not rendered. Action routing (for example opening the account screen from `auth_required`) remains incomplete.
- Commands: `cargo test -p emza-runtime --locked` exit 0 (16/16); `cargo test -p emza-desktop i18n --locked` exit 0 (3/3).

## M3 sentinel negative-control unit evidence (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: the plugin-host stderr redaction test now includes a negative control proving that the planted fixture sentinel is still detected when the redactor is the identity function. This makes the zero-match redaction assertion non-vacuous at unit scope, but it is not the full M3-T42 end-to-end scan of daemon logs, event store, database, evidence, and client messages.
- Commands: `cargo test -p emza-plugin-host --test account_env --locked` exit 0 (4/4).

## M3 ADR status reconciliation slice (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: stale `no code yet` status text for ADR-0029…ADR-0033 now says implementation is partial and acceptance evidence is incomplete instead of falsely implying no implementation exists. ADR-0002, ADR-0003, and ADR-0013 remain `proposed`/not accepted because owner decisions and real evidence are still missing. ADR-0027 section 8 remains open because fixture code still contains the historical `Leader` constant.
- Command: documentation-only reconciliation; no runtime behavior changed.
## M3 auth-required error action (2026-12-06)
**SUBMITTED/PARTIAL**, not DONE: an `auth_required` run failure now renders a localized "Sign in again" action that opens Settings and triggers the bounded account-list load; raw provider error text remains hidden. Other ADR-0030 error kinds still need explicit action routing or documented evidence, so M3-T30 remains partial.
- Commands: `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test -p emza-desktop auth_required_error_opens_settings_and_loads_accounts --locked` exit 0 (1/1); `LIBRARY_PATH=/home/ubuntu/repos/emza/target/syslib cargo test -p emza-desktop --locked --no-fail-fast` exit 0 (483 passed, 0 failed, 2 ignored); `cargo fmt --all -- --check` exit 0; `git diff --check` exit 0.
