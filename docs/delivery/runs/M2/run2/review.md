# M2 — Review (run 2: plan for the remaining exit gates)

Reviewed: [plan.md](plan.md), [break-task.md](break-task.md), [test-checklist.md](test-checklist.md). This is a **review of the planning documents**. There is no code to review yet. Per `docs/engineering/review-checklist.md`, record a PASS/FAIL/BLOCKED verdict, findings with severity, location, evidence, impact, and remedy, tests run, remaining risks, and next steps.

## 1. Self-review (plan author, 2026-12-02)

### Commands run
Read-only inspection and research. **No** build or `ci-local` run, per the brief.
| Activity | Method | Result |
|---|---|---|
| Starting point | `git rev-parse HEAD` = `git rev-parse m2/run1-baseline` = `d99be2ca…`; `git status` clean | Matched, no `reset` needed |
| Read baseline code | `apps/server`, `crates/{storage,runtime,plugin-host,transport,application,domain}`, `sdk`, `packages/providers/mock` | Queue figures, exit codes, schema v1, `admission_error` gap (plan section 3) |
| Look up crates.io APIs | `toml`, `semver`, `sha2`, `nix`, `proptest`, `ed25519-dalek`, `jsonschema`, `rusqlite`, `fs2`, `fd-lock` | Versions, licenses, and MSRVs recorded in plan sections 5.5 and 13 |
| Consult Rust docs | `std::fs::File::try_lock` (1.89.0), `CommandExt::process_group` (1.64.0) | Plan sections 5.1 and 13 |
| Check pricing | docs.github.com "about billing for GitHub Actions" | Plan section 5.6. The macOS arm64 runner label is **absent** from the page: Unknown |
| Cross-check cache | `~/.cargo/registry/src` has `semver-1.0.28`, `sha2-0.11.3`, `toml-0.9.8`. The product `Cargo.lock` has `semver` 1.0.28 and does not yet have `sha2`/`toml` | Plan section 5.5 |

### `review-checklist.md` checklist
| Item | Result | Notes |
|---|---|---|
| Goal, task ID, acceptance criteria, and non-goals are linked and stay within scope | Yes | Each `M2-R2-xx` task has Backlog, Depends, Acceptance, Evidence, and Non-goals. File scope is limited to `run2/` and a one-line pointer. Task code is created only after owner approval |
| Correct crates/modules, valid graph, no duplicate local/remote logic | Yes, with 3 points for xtask to verify | (1) Settings validation goes in `crates/settings` (generic through ports), and storage persists opaque JSON because F3 forbids `storage→settings`. (2) Settings declared by packages go through the composition root because F3 forbids `plugin-host→settings`. (3) `supervisor: client protocol telemetry` is already in the graph, and `nix` needs an `allow` line |
| Typed invariants, error mapping, cancellation, bounded resources, retry | Yes (at design level) | Package state machine in domain/application. All threshold values are PROVISIONAL. Queue inventory in G6 |
| Authorization at the boundary, vault/node isolation, no secret leaks, external effects | Yes | Default deny, principal derived from the connection, no grant caching, and no content in audit logs. **No new egress yet**. Vault requires Security approval (R2-30) |
| DB constraints/indexes/transactions/migrations + rollback | Yes | v3–v6 allocation ledger. Covers interruption, DB corruption, and a full disk. `down` is dev/test only (Q10) |
| Protocol compatibility, idempotency, replay, stale lease | Required parts covered | Additive commands, fixture round-trips, replay in G2, stale lease N/A (M4/M5) |
| UI tokens/layout/a11y | **N/A** | Run 2 has no UI changes |
| UI uses the kit (ADR-0017) | **N/A** | Same as above |
| Plugin contract, capability, version, uninstall | Yes | Manifest v1, grants, `pending_approval`, quarantine, and uninstall with data retention |
| Unit/integration/negative tests + CI gates, real evidence for capability claims | Yes | `test-checklist.md` has a `P` type column. No sandbox/quota/resume claims |
| Hot-path performance, no unbounded queues/caches/processes, cleanup protects references | Partial | Queues are bounded. Performance has yet to be measured (out of scope, values PROVISIONAL) |
| Docs, ADRs, STATUS, changelog, evidence, explicit limitations | Yes | 4 new ADRs have tasks (ADR-0018 in R2-01, ADR-0019 in R2-10, ADR-0020 in R2-30, ADR-0021 in R2-40). The implementation track updates `STATUS.md`. It is **not** updated in this run. See Unknown in plan section 13 |
| Reviewer checks requirements coverage and regressions | See section 2 | |

### Self-check against the brief
| Brief requirement | In the plan? |
|---|---|
| Goals, scope, non-goals, constraints | Sections 1 and 2 |
| Options and trade-offs for each item, with a proposal | Sections 5.0–5.7 |
| Dependency graph, including backend track dependencies, and run 2 migrations from v3 | Sections 6.1–6.3 |
| Risks, failure modes, security | Section 7 |
| Exit gate scored per criterion with evidence | Section 9 (G0–G10) and section 10 |
| S/M/L estimates | Section 11 |
| Open questions (Security for vault ACL) | Section 12 (Q5, Q6) |
| Check upstream and record versions. New crates must pass allowlist/`cargo deny` without changing the allowlist | Sections 5.5 and 13. Task breakdown "Finalized contracts" #7 |
| M2-01b: options and BLOCKED-USER for remote/runner | Section 5.6, R2-52 |
| One-line pointer in run 1 `plan.md` | Yes (see commit history) |

### Weaknesses identified during self-review (passed to independent review)
1. Some queue figures (section 10) were only read from constants, with behavior at capacity still unverified (Q-01, Q-03, Q-09 say "not observed / needs confirmation").
2. G0 (M1 closure, 7 accepted ADRs) is outside run 2's authority, so the best possible outcome is a conditional PASS. The owner needs to confirm that interpretation.
3. S/M/L estimates have yet to be calibrated against the backend track's actual pace.
4. The decision "in-process vault only, no wire exposure" is slightly narrower than "vault ACL" in `vault-learning.md` (MCP gateway belongs to M6-04). Security needs to confirm.

## 2. Independent review (`opus` subagent, 2026-12-02)
The review covered the three planning files, `docs/engineering/review-checklist.md`, and the brief's requirements table. The reviewer did not receive the author's conclusions, only read code at `d99be2c`, and did not build or run cargo. The reviewer used `rg` to confirm that all 17 test names the plan listed as existing are present.

**Reviewer verdict: conditional PASS. Address 10 Major findings before handing the plan to the owner.** There were no Critical findings (no code yet). The author cross-checked findings M1, M2, and M7 against the source before applying corrections. All three were correct (`stage_failure` returns `Ok` for provider errors; `backend()` returns 70 for all initialization errors other than `provider_failed`; `list_threads`/`replay_run_events` pass `-1` as the limit, and `list_messages` has no `LIMIT`).

**Verified correct (reviewer confirmed):** `Wiring::start` fails to check `admission_error` (though the reported trigger was wrong, see M1); queue constants; exit codes 0/64/69/70/73/75/78; the DB opens before `bind`; `migrate_to` requires consecutive steps; plugin-host kills only the PID and does not yet check peer UID; `nix` pin 0.28.0 with feature `signal`, `semver` 1.0.28 in the lockfile, and `toml-0.9.8`/`sha2-0.11.3` in the cache; the graph has `supervisor: client protocol telemetry`; package settings through the composition root comply with F3/F7; task counts/sizes agree.

### Findings and resolutions
| # | Severity | Finding | Resolution |
|---|---|---|---|
| M1 | Major | A provider crash does **not** set `admission_error` (`stage_failure` swallows the error). In the actual failure mode, the daemon still admits runs, every run fails, and nothing respawns the provider. Conversely, `invalid_provider_event` sets `admission_error` immediately, so "exit 70" would let a single bad provider event take down the daemon and stop the breaker, contrary to G1 | **Fixed.** Plan sections 3 (actual behavior) and 5.1 (separate provider errors from storage/invariant failures, `provider=down`, and extend R2-11 to runtime/plugin-host). Rewrote R2-11. HLT-05, HLT-09, HLT-10 |
| M2 | Major | Exit code 70 has too many meanings (newer DB, corrupt DB, and missing migration steps all produce 70), causing a deterministic restart loop. Code 75 is `EX_TEMPFAIL` in `sysexits.h`. There is no ADR for the exit-code contract yet | **Fixed.** Assigned ADR-0019 to R2-10. Table 5.1 records each code's source: newer/corrupt DB → 78, permissions/path → 73. HLT-11, SUP-02. Documented the discrepancy for code 75 |
| M3 | Major | The supervisor's `killpg` does not reach the provider because T05-F01 puts it in a separate group. The mock exits on stdin EOF, so SUP-09 received a PASS "by chance". macOS lacks `PDEATHSIG`, but other approaches may exist | **Partially fixed.** Plan 5.1, "Cleaning up child processes and orphaned daemons", proposes a lifeline pipe/kqueue for supervisor→daemon and daemon `killpg` for the provider group. Cleanup after daemon SIGKILL with a real provider and grandchild processes **still has no verified solution** and is PARTIAL/Unknown until M3. SUP-09b requires a PARTIAL result, disallows a mock-based PASS, and carries forward to the M3 gate so the verdict rule still permits a conditional PASS (corrected after the final self-check, as G1's earlier "no orphans" requirement conflicted with the expected PARTIAL). The specific mechanism remains open in ADR-0019/Q7 and is **unverified** |
| M4 | Major | Two `allow nix` lines are intersected, causing xtask to fail. `transport` is missing | **Fixed.** The integrator owns the single combined line `allow nix: server transport plugin-host supervisor` (plan 5.5, R2-12, finalized contract #7) |
| M5 | Major | The verdict rule allows "conditional PASS" even if G0 is unmet | **Fixed.** Opening conclusion and plan section 9: unmet G0 → BLOCKED. Updated the G0 row in the test checklist |
| M6 | Major | The migration ledger allows renumbering even though storage compares only integers. Placing v5 vault before v6 package blocks the registry on vault approval. Sequential dependency edges are missing | **Fixed.** Plan 6.2: v3 `schema_step` (check step names, `E_SCHEMA_MISMATCH`), assign numbers at merge, move vault to v7. Mermaid notes the sequence. R2-01, MIG-11/12 |
| M7 | Major | G5/G6 overclaim. They omit unbounded queries, unbounded `subs`, and `list_local_threads(None)`. The three rows marked "not observed" can be answered from the code | **Fixed.** Plan sections 3, 9 (G5 "partial"), and 10 (new rows and actual behavior from code). **New task R2-03** (bound queries and `subs`). BND-01…06, Q-14/15 |
| M8 | Major | "The plugin has no path to the DB" is unverifiable for a provider process running under the same UID. The registry opens the door to third-party packages | **Fixed.** Plan 5.3 explicitly states the limitation (P13 covers WASM and does not apply to processes). Plan 5.4 treats process packages as trusted at the user's privilege level and limits `package.install` to dev/test. SEC-V-03 and SEC-P-05 now show Unknown/residual risk. Q6 |
| M9 | Major | The `starting` phase cannot be reported during migration because the DB migrates before `bind` | **Fixed.** R2-11 changes startup order (coordinate T16c #2), or the supervisor tolerates "connection refused" within the `starting` window. HLT-07, SUP-10 |
| M10 | Major | Registry-based provider selection breaks the stable channel. No way yet to add the mock to the registry. The script is outside scope, and the mock gate is weakened | **Fixed.** Plan 5.4 retains the env path in stable, seeds first-party packages from the built-in directory, reserves publisher `emza`, and keeps the build/profile gate intact (the manifest adds only an AND condition). R2-44 adds the script and `env.rs` to scope. Q15, PKG-25 |
| m1 | Minor | The health threshold could kill a healthy daemon (worker can block up to 30 s + 5 s, 64 connections) | **Fixed.** Minimum > 35 s, dedicated slot/socket for health (plan 5.1, R2) |
| m2 | Minor | `SQLITE_FULL` is not retryable, so it can wedge the daemon and cause repeated restarts | **Fixed.** R2-01 maps it as retryable. The supervisor does not restart when the disk is full. MIG-08, SUP-16 |
| m3 | Minor | No way to validate the vault principal. If it lives in `crates/vault`, other capabilities cannot use it | **Fixed.** Principal in `application`/`domain`, constructed only by the composition root. Removed the T08a dependency from R2-31. VAU-06, SEC-V-06 |
| m4 | Minor | G10 is narrower than the required work (`EMZA_MOCK_SCENARIO`, `"usage"`, ID↔`hello.provider` mapping, `env.rs`) | **Fixed.** R2-44, ADR-0021, scan all `crates/*` and `apps/*` |
| m5 | Minor | Quarantine and circuit breaker are not aligned. The uninstall settings case cannot be observed in plugin-host | **Fixed.** Persistent error counter (R2-42, R20). Moved the case to R2-44 (PKG-24) |
| m6 | Minor | SQLite connection ownership is undecided | **Fixed.** ADR-0018 specifies a single write connection (plan 6.2 item 6, R2-01) |
| m7 | Minor | Missing fake adapter in G8, state machine/ACL property tests, manifest fuzzing, and ADR-0011 #5 | **Fixed.** Updated G8, added exhaustive tests for R2-31/R2-42, and added a table of malformed cases + PRNG seed for R2-41 (no new fuzz crate). SET-15 rejects all extensions |
| m8 | Minor | The `pre-merge-commit` hook does not run on fast-forward or conflicted merges | **Fixed.** R2-53 `merge.ff=false` + check in `pre-push`. CI-04, risk R21 |
| m9 | Minor | Pulling a container image is egress and requires Security approval | **Fixed.** Plan 5.6, Q13, R2-51 |
| m10 | Minor | Mermaid omits edges and R2-53. Suggested order conflicts with Depends. R2-20 lacks R2-00 | **Fixed.** Added edges `R2-00 → …`, `BE → R2-41/51/31`, `R2-51 → R2-52`, and R2-53. Add R2-20/R2-31/R2-41 to `Cargo.toml` only after `BE`. Removed `T08a → R2-31` because R2-31 no longer depends on T08a |
| m11 | Minor | Some acceptance criteria have no cases | **Fixed.** Added ENT-01, HLT-08, SET-19, PKG-23, and extended SET-05, PKG-02, CI-01, CI-07 |
| m12 | Minor | Cargo does not automatically discover `tests/security/*.rs` | **Fixed.** R2-33, R2-45, R2-60 add `tests/Cargo.toml` with `[[test]] path`. See test checklist section H |
| m13 | Minor | A `lost` run may never end on the client if T16c does not record a terminal event | **Passed to the backend track.** Plan 5.1 and G1 (REC-01) flag this for verification with T16c, with no assumptions made |
| m14 | Minor | A default implementation of `Backend::health` is dangerous | **Fixed.** No default implementation (R2-10, HLT-03) |
| Nit | — | "4 new ADRs", but ADR-0019 is blank | **Fixed:** ADR-0019 is the exit-code contract (R2-10) |
| Nit | — | The dependency list for `sha2` is missing crates. `toml` 0.9.8 duplicates `toml_datetime` | **Fixed:** Marked the full list Unknown and documented the `multiple-versions` warning |
| Nit | — | "Self-hosted runners are free" has not been independently verified | **Fixed:** Added Unknown |
| Nit | — | The comment at the top of `apps/server/src/main.rs` omits codes 70 and 78 | **Outside the plan** (code in the backend track's scope): passed to the backend track, see report |

### Risks remaining after review
1. **Cleanup when the supervisor/daemon dies (M3)** remains unverified. The expected result is PARTIAL (SUP-09b). Requires ADR-0019 and possibly a small POC on macOS 27.0 for the lifeline pipe/kqueue.
2. **Backend track dependencies** (T16c: startup order, DB-lock exit code, and terminal event for a `lost` run; T05-F01) remain the biggest scheduling risk. The plan has no dates.
3. **G0 is outside run 2's authority:** M2 remains BLOCKED if the owner does not close M1 and the 7 ADRs.
4. S/M/L estimates remain uncalibrated. The reviewer raised no objection and did not verify them.

### Verdict after corrections
**Conditional PASS for the plan.** The owner must answer Q1–Q4 and Q14 (plan section 12), and Security must approve R2-30 before vault coding starts. Security and TL review sections 5.1 (cleanup mechanism) and 5.4 (stable transition path, process packages). A second review has yet to run. The independent reviewer has **not** confirmed the corrections above.
