# M3 — Review

Under ADR-0016 #3 and ADR-0028, the minimum merge gate is defined in ADR-0028 section 2 (at the top of `break-task.md`). Independent QA review is deferred to the **test phase** (batch 4). Each review records a PASS/FAIL/BLOCKED verdict, findings (severity + file:line + evidence + impact + fix), tests run, remaining risks, and next steps (`docs/engineering/review-checklist.md`).

No implementation tasks had run at this point. The sections below provide a self-review of the **plan** and space for later reviews.

## 0. Plan self-review (2026-12-03, author: M3 planning subagent)

**Verdict:** PROPOSED, independent review pending. Commands were limited to reading documentation and code.

### 0.1 Items checked by inspection
| Item | Source | Notes |
|---|---|---|
| M3 scope and exit gate | `docs/delivery/milestones.md`, `backlog.md` M3-01…M3-07 | Matches verbatim |
| ADR-0002, 0003, and 0013 are still `proposed` and say "close before M3" | beginning of each ADR | Included in M3-T00 with defaults |
| The Leader constant in `bot.rs` expires in M3 | `apps/desktop/src/chat/bot.rs`, ADR-0027 section 8 | M3-T26 |
| One session, one run, and provider selected at startup | `crates/runtime/src/service.rs`, `apps/server/src/wiring.rs` | Starting point for ADR-0029 |
| Env allowlist excludes `HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME` | `crates/plugin-host/src/env.rs` | M3-T03 |
| T05-F01 (kill the child process group) is implemented | `evidence/T05-F01-T08a/test-plugin-host-descendants.log`, `nix` in `Cargo.toml` | Only SIGKILL of the daemon and grandchild, and respawn, remain |
| P05 has not run | `docs/delivery/runs/M1/test-checklist.md` P05 row `NOT RUN`, `.real` BLOCKED-USER | Later status **Unknown**. There is no `P05.md`. M3-T43 env/method tests cover "adapter rejects groups (2),(3)" on fixtures |
| Sign-in commands for both CLIs | `help.txt` lists only the names `auth`, `setup-token`; P03 only has `codex login status` | **Unknown**. Step 1 of M3-T12/T13 reads `--help` at no cost |
| Handwritten `recorded/mock-*.jsonl` fixtures | P02, "Unverified" | Mark as handwritten mocks in the test checklist |

### 0.2 Items that cannot be verified from documentation (Unknown)
- Claude event shapes with an account (stream, tool, delta, compact), real CLI SIGINT behavior, successful resumption, and real interrupts.
- Real Codex payloads for `thread/start` and `turn/start`, real `thread/resume` behavior, and per-account entitlements.
- Keychain behavior per `CLAUDE_CONFIG_DIR` and whether two real accounts are isolated.
- Whether `--max-budget-usd` applies to subscriptions and whether `DISABLE_NONESSENTIAL_TRAFFIC` inadvertently blocks egress needed for inference.
- Egress while signed in and Claude Code versions newer than the pin (2.1.330). Pinned Codex 0.173.0 has not run app-server (all Codex O observations were on 0.167.0).
- Fonts with Japanese glyphs in Rune and a reasonable number of concurrent sessions.
- Whether Rune offers a system locale API (unverified).

### 0.3 Known weaknesses in the plan for reviewers to check
1. **The session pool assumption (ADR-0029 A)** could enlarge the `RunService` diff. Fallback: a pool of only two sessions (Claude, Codex) for M3.
2. **Tasks and backlog items do not map 1-1** (M3-05 is largely covered on the mock, with M3-T14 and M3-T27 remaining). Reviewers should check whether any tasks should be combined.
3. **The critical path runs through three sequential migrations and R2-44**. If run 2 slips, M3 slips. Section 6.1 describes a fallback, which does not count as a "registry".
4. **The 11 sequential UI tasks in one workstream** are a bottleneck. Only M3-T21 through T23 can start early.
5. **Time is unestimated.** Avoid inventing a deadline (git-delivery). S/M/L estimates can be added after owner approval.
6. **Q2 (Claude as the first provider)** is the planner's choice, based on the amount of observed evidence. The owner can choose Codex.

## 1. TL / parent session review
_Pending._ Confirm batch scope, proposed ADRs, Q1–Q11 defaults, migration number assignment, and the separate UI workstream.

## 2. Security review (Security)
_Pending._ Review before implementation: per-account env injection (M3-T03, ADR-0031), flags that block repo hooks/MCP (M3-T12), the allowed Codex method list (M3-T13), the `stable` channel policy for first-party packages (Q4), and the procedure for running real CLIs (plan.md 8.3). Security must review every task that opens the network, runs a real CLI, or handles credentials (ADR-0016 #4).

## 3. Per-task review
Template (fill in when the task reaches SUBMITTED, with independent QA in the test phase):

```
### M3-Txx — <title> (<reviewer>, <date>)
Verdict: PASS | FAIL | BLOCKED | PROVISIONAL-mock
Tests run: <command> → exit <n>, <pass/fail counts>
Data type: real | schema | handwritten mock | sentinel | synthetic
Finding: <ID> · <Major|Minor|Info> · <file:line> · <evidence> · <impact> · <fix>
Remaining risks:
Next steps:
```

| Task | Review | Verdict | Open findings |
|---|---|---|---|
| M3-T00…T50 | pending | — | — |

### M3-T21 — i18n infrastructure (TL, self-review, 2026-12-04)
Verdict: PROVISIONAL (no new tests in this batch under ADR-0028, existing tests passed, snapshots captured)
Tests run: `cargo test -p emza-desktop -p emza-design-system --offline --locked` → exit 0, 80 + 469 pass, 0 fail; fmt, clippy `-D warnings`, `check-ui-kit` (67 files), `check-architecture`, `secret-scan` → exit 0. Evidence (`docs/delivery/runs/M3/evidence/i18n-infra/README.md`)
Data type: synthetic (handwritten catalogs, machine-translated JA pending native-speaker review)
Finding: I-1 · Info · `apps/desktop/src/shell/settings.rs` · four language options do not fit next to the label at 420 (caught by `t22_minimum_width_fits_without_cut_text`) · the row only contains controls because the section heading already names it · done
Finding: I-2 · Info · `crates/design-system` · DS a11y labels are still hardcoded in Vietnamese and DS cannot call `apps/desktop::i18n` · T22 must choose between label parameters and moving `Locale`/`t` into DS · open
Remaining risks: JA is machine-translated (Q8), JA fonts and line breaking outside the dev machine are Unknown (R9), `locale` in prefs is temporary until R2-22, and views with `memo` must include the language in the version when moving to keys (T22).
Next steps: T22 (migrate all strings), T23 (complete JA).

### M3-T22 — Move strings to keys (VI) (TL, self-review, 2026-12-04)
Verdict: PROVISIONAL (no new tests in this batch under ADR-0028, existing tests passed, snapshots and accessibility trees matched the prior versions exactly)
Tests run: `cargo test -p emza-desktop -p emza-design-system --offline --locked` → exit 0, 80 + 469 pass, 0 fail (2 ignored: require a real daemon); fmt, clippy `-D warnings`, `check-ui-kit` (78 files), `check-architecture`, `secret-scan` → exit 0. Before and after snapshots (23 scenes, 1108 × 716, 1x, light and dark): 23/23 pixel-identical, 23/23 accessibility trees byte-identical. Evidence (`docs/delivery/runs/M3/evidence/i18n-strings/README.md`)
Data type: synthetic (VI catalog is the original copy, and EN and JA have keys only for Settings until T23)
**Label string lookup for `crates/design-system` (choice and rationale):** Move key lookup into DS (`emza_design_system::i18n`). Passing translated parameters for component-owned copy (connection banner, run footer, status bar, Unknown values, card ✕ label, paperclip) would require signature changes or label structs and changes to every DS caller and test. Omitting a parameter could silently drop a label. Lookup inside DS keeps signatures stable (two constants become functions) and gives components access to their strings. DS has no app dependency (architecture check passed), adds no dependencies, and prefixes DS keys with `ds.`. The evidence README compares both options in full.
Finding: J-1 · Info · `apps/desktop/src/i18n/mod.rs` · T21 lookup of "chosen language, en, key" rendered raw keys on every untranslated screen with nearly empty EN and JA catalogs · change it to chosen language, en, **vi**, key (the M3-T23 line already says "en, then VI") · done
Finding: J-2 · Minor · strings stored in state and rendered later retain the language used when stored · static copy is now stored as keys and rendered with `t(..)` (all `Stage` reasons, oversized-item details, the Unknown token label, and `Load::Failed`, `Feed::note`, `create_error`, and `composer_error` strings from chat constants). Still frozen: the message-too-long text (includes a number), fallback values from `safe_error(code).1` in `chat/live.rs` (used by `Load::Failed`, `Feed::note`, `create_error`, and `Feed::composer_error`), `title::display` (stores "(không tên)" for an empty title), pasted filenames and the "tệp" fallback (data sent to the daemon) · open · fix: introduce `safe_error::safe_key(code)` and update callers, store raw titles and substitute at render time, and decide whether pasted filenames should depend on the language
Finding: J-3 · Info · the Leader row splits its string around `{name}` with `gap(XS)`. The user's avatar name is hashed using `format!("message-{name}")`, so translating "Bạn" changes the avatar color with the language. The `, ` and ` · ` separators in accessibility names are hardcoded · open (T23)
Finding: J-4 · Info · `workspace/feed.rs` · the feed's `virtual_rows_version(epoch)` does not yet include the language (the thread already does). Switching languages rebuilds the feed because group labels are hashed, but this has not been measured · open
Existing assertions changed: 18 places, each with a rationale in `evidence/i18n-strings/test-changes-*.md` (1 in DS/shell/inspector, 0 in workspace, 17 in chat/attach; none removed or relaxed).
Remaining risks: EN and JA lack keys (T23), JA is machine-translated and unreviewed (Q8), JA fonts outside the dev machine are Unknown (R9), and numbers and dates still use Vietnamese formatting (`1,2 MB`, `dd-mm-yyyy`).
Next steps: T23 (complete EN and JA, measure JA fonts), and fix J-2 before or alongside T23.

## 4. Open findings
No findings at the time of the plan review (no code run). The Unknown entries in section 0.2 record known risks.

## 5. Exit gate assessment (fill in during M3-T50)
| ID | Verdict | Evidence | Notes |
|---|---|---|---|
| G3-1 … G3-12 | NOT RUN | — | See `plan.md` section 8 for the table and verdict rules |

**M3 verdict:** not assessed. Mark PASS only when evidence supports it (CLAUDE.md).

## 6. Milestone completion report (template from CLAUDE.md)
- Completed:
- Outstanding:
- Evidence (command, exit code, file):
- Risks:
- Next steps:
