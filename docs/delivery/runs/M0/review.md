# M0-T07 — Independent review of the Emza architecture

**M0 exit gate verdict: FAIL — M0 cannot close yet.** T01–T06 submitted all required files. The declared graph passed structural checks, and all 16 POCs have fixtures and a valid sequential execution order. Three sets of blockers remain: the critical path and POC execution policy, threat verification coverage, and engineering gate traceability. The PO consolidates the results in STATUS after T07.

Reviewer: QA-2 · 2026-12-01 (Vietnam time). Scope: M0 documentation, the declared graph, and a scan for credential patterns in the project tree. Criteria: [M0 plan, exit gate and DoD](plan.md#exit-gate-từ-milestonesmd), [break-task](break-task.md), [engineering review checklist](../../../engineering/review-checklist.md). Build, workspace CI, `cargo deny`, and P01–P16 were all **NOT RUN**. M0 covers documentation review, M2 covers the workspace and CI, and M1 covers POC execution.

## Verdict by deliverable

| Task and deliverable | Verdict | Evidence and findings | Severity · Fix owner |
|---|---|---|---|
| T01 · `audit-requirements.md` | PASS | Lines 15–35 match R01–R17 in `requirements.md:3–19`. Lines 39–98 record 13 conflicts or gaps, severities, proposals, and 9 open questions. CG-01 reflects the state at the time of the audit. T02 collected local and documentary upstream evidence, with actual behavior still to be verified in M1. CG-12 moves to F04. | — |
| T02 · 15 ADRs + `decisions.md` | Conditional PASS | The index at `decisions.md:14–28` points to the correct 15 files and includes status, owner, and a POC section or rationale for omitting a POC. ADR-0001/0002 include dated upstream evidence. ADR-0002/0013 combine the email action with the credit-consuming action. ADR-0006/0007 move the remote work into M4. | High (F01, F05) · TL |
| T02 · `dependency-graph.md` | Conditional PASS | Crate and rule blocks at `82–157` and delivery graph at `224–283`. The independent check exited 0, and both controls exited 1. The skeleton and QA run table still interpret the blocking relationships for M1/M2/M4 differently when hardware or accounts are missing. | High (F01, F03) · TL, QA-1 |
| T02 · `architecture-skeleton.md` | Conditional PASS | Lines 13–81 contain the target tree, creation schedule, and allowlist. Lines 83–128 cover naming, data, protocol, and ADRs for conflicts. Lines 130–138 record upstream sources, dates, and UNKNOWN values. Line 127 still needs to reflect the actual dependency path in the graph. | High (F01) · TL |
| T03 · `threat-model.md` | FAIL | Lines 5–44 describe assets, trust boundaries, and data flows. Lines 50–66 cover 17 threats with mitigations and UNKNOWN status. T03 acceptance requires a verification POC or test for each threat. Some mappings are missing or partial, and the headless fallback on line 73 conflicts with ADR-0013 line 33. | Critical (F02), High (F05) · Security, QA-1, TL |
| T04 · `version-candidates.md` | Conditional PASS | Lines 3–85 record dates, sources, license and maturity data, and UNKNOWN values for most entries. Line 70 groups four crates but cites only one repository. Line 25 treats the upstream toolchain as a minimum while the MSRV remains UNKNOWN. The release age on line 51 is inconsistent with the check date. | Medium (F06) · DevOps |
| T04 · `test-hardware.md` | Conditional PASS | Lines 24–39 cover all 16 POCs and state that the Mac Mini hardware and accounts are unconfirmed. Lines 45–48 record UNKNOWN for the OS and runner. Line 49 attributes a pm-cookpit deployment decision to Emza. | High (F07) · DevOps |
| T05 · `fixtures.md`, `test-checklist.md` | FAIL | All 16 base fixtures and acceptance criteria are present, with environments and evidence formats (`fixtures.md:6–29`, `test-checklist.md:18–43`). All 9 critical POCs are covered. The dependency column differs from the graph, the documents still say T02/T04 are missing, and some acceptance criteria do not cover the original POC or its safety conditions. | High (F02–F05) · QA-1, TL, Security |
| T06 · `engineering-backlog-map.md` | FAIL | The document contains tables for the standards, 12 DoD rows (`10–200`), and 5 proposed items (`206–210`). Acceptance requires at least one backlog item or milestone that verifies each MUST. Some rows point only to other documents or rules, or have no mapping. The totals do not match. | Medium (F08) · BA-2, TL, PO |
| T07 · `review.md` + `STATUS.md` | Conditional PASS | This document contains the independent review, verdict, findings and owners, and execution evidence. `STATUS.md:2–8,20–27` still shows M0 as NOT STARTED and T07 as pending. The PO consolidates the results as assigned. | Medium (F09) · PO |

## Findings to resolve before closing M0

| ID | Severity · Fix owner | Evidence, impact, and closure criteria |
|---|---|---|
| F01 | High · TL + PO, QA-1 to cross-check | `dependency-graph.md:180–183,225–244,246–270`: the graph treats a blocker with an accepted mitigation as an outcome. USER edges remain hard dependencies for P02/P03/P11. P11/P12 feed into M2 via M1 and into M4 via ADR-0006/0007. `architecture-skeleton.md:127` and the PO report say the remote work blocks M5 only. Specify what satisfies M1 and each subsequent gate: mock/provisional evidence, a blocker with an accepted mitigation, or real evidence. Separate the local and remote gates in the graph, ADRs, and checklist accordingly. M5 still requires two physical Mac Mini machines under `milestones.md:45–48`. |
| F02 | Critical · Security + QA-1, TL to confirm gates | `threat-model.md:54,58–65,72–89`: T09/T13 (Critical) have no specific test or gate. T10 has partial P12 coverage (`test-checklist.md:118–121`) and still needs a replay test using the same identity across retry and reconnect. T14/T16 lack specific acceptance criteria. `test-strategy.md:2` mentions malicious packages only in general. T05 (path/archive) has a general mapping to P08 and no path/archive case. T06 (node impersonation) covers only the enrollment token, and P11 still lacks mTLS/revocation acceptance criteria. Map each threat to a test/POC or backlog item/gate, with an owner, pass/fail criteria, and expected evidence. Self-update can map to M11-03 and packages to M6-05/M10-01, with verification required before enabling each capability. T09 needs a gate at the first milestone that allows bots to approve or adjust permissions. Proposed M7-07 is useful only if the enabling milestone already has an earlier gate. Keep UNKNOWN until evidence is available. |
| F03 | High · QA-1 + TL | `test-checklist.md:3–14,24–45,63,147–156` and `fixtures.md:4,14–29,31–37` still list submitted files as pending. The current sequential order is valid. The dependency column differs directly for 10 POCs (table below). Update it from the machine-readable graph block, distinguish hard and soft edges and conditional waves, and replace stale statuses with available candidates. M1 pins and actual capabilities remain UNKNOWN. |
| F04 | High · QA-1 + TL + Security | Comparing `poc/plan.md:6–10,15,21–23` with `test-checklist.md:49–79,107–109,142–145`: P01 lacks multiwindow observations, P02/P03 need auth/protocol outcomes from the versions actually run, P04 needs redaction evidence across logs, transcripts, and artifacts, P10 needs explicit local/remote scope, and P16 lacks a semantic automation case specific to Rune. P05 line 79 could imply that a warning suffices, although strict mode requires blocking when cost is UNKNOWN. Add acceptance criteria and evidence, distinguish mock from real runs, and record pass/partial/unavailable by provider and capability (audit CG-12). `fixtures.md:21` needs a browser fixture for P08 and a controlled environment. `fixtures.md:26` needs isolation criteria that work for both proposed variants. |
| F05 | High · Security + TL, QA-1/DevOps to align the documents | `threat-model.md:73` suggests API keys are the only headless option. `ADR-0013:25–38` specifies LaunchAgent → disable provider OAuth → use an API key only with an approved budget. `test-hardware.md:28` and P05 need the same conditions. `ADR-0002:42–43`, `ADR-0013:25`, and skeleton line 135 need to distinguish reading quota, consuming an earned reset, and emailing the workspace owner. Upstream sources do not establish that both of the latter two actions incur charges. Deny actions with side effects by default, verify version-specific contracts in P03/P05, and keep actual quota and zero spend UNKNOWN. [Codex App Server](https://learn.chatgpt.com/docs/app-server#9-notify-a-workspace-owner-about-a-limit) |
| F06 | Medium · DevOps | `version-candidates.md:25,51,70,76–83`: call 1.99.1 the “upstream toolchain at the commit” and keep actual MSRV and compatibility UNKNOWN. Align `test-hardware.md:24` and skeleton line 34. Add separate version and license links for the four crates, use UNKNOWN consistently for unverified licenses, and correct the portable-pty release age (2025-02 to 2026-12 is about 22 months). Record the exact source and version for facts from the package registry. `man sandbox-exec` is local evidence specific to the OS. [Rune toolchain at the recorded commit](https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/rust-toolchain.toml) |
| F07 | High · DevOps + TL | `test-hardware.md:49` presents Docker Compose web/worker/Caddy/PostgreSQL as a settled deployment decision. The cited decision belongs to pm-cookpit. Emza's SQLite/PostgreSQL decision remains proposed in ADR-0005. Correct the attribution, state Emza's actual status, and link the ADR. |
| F08 | Medium · BA-2 + TL + PO | `engineering-backlog-map.md:30–31,49–55,118–122,134,149,164–170,206–226`: counting labeled rows yields **139 MUST + 1 SHOULD**, with **11** rows marked “KHÔNG CÓ — đề xuất mới” (the summary says 140 MUST and 10 gaps). UI-12 points only to RV-9 and PC-8 only to SO-9. Identify the final gate or backlog item. Reconcile the counts, map gaps to proposed gates or IDs, and record the proposal status. T06 does not require editing the original backlog. Cross-check the five items below. |
| F09 | Medium · PO | `STATUS.md:2–8,20–27` and `plan.md:19–23`. Update the M0 verdict, link T07, and record blockers with owners and the graph and credential evidence. The reviewer only creates `review.md`. The PO consolidates status. |

### QA run order and graph comparison

Compared the POC column in `test-checklist.md:26–43` with `deps delivery` in `dependency-graph.md:225–244`. The sequential order `P01 P14 P08 P10 P09 P02 P03 P04 P05 P06 P07 P11 P12 P13 P15 P16` respects all direct POC edges. For parallel execution in waves, use the hard edges and the hardware and account conditions agreed in F01/F03.

| POC | Edges only in the checklist | POC edges only in the graph |
|---|---|---|
| P02, P03 | P10 | — |
| P06 | P09 | — |
| P07 | — | P06 |
| P09 | P08 | — |
| P10 | P08 | — |
| P12 | — | P07 |
| P13 | P10 | — |
| P15 | — | P09, P10 |
| P16 | — | P08 |

### BA-2's 5 proposals compared with ADR-0014

| Proposal | Comparison result |
|---|---|
| M1-07 · pin toolchain | Matches the M1 engineering gate (`milestones.md:113`) and `decisions.md:7`. Keep POC pins and evidence in M1 and the workspace lockfile and `cargo deny` CI in M2, per skeleton lines 34–35 and `testing-ci.md:4–15`. The Rune git rev belongs in the manifest and the Rust toolchain in `rust-toolchain.toml`. |
| M2-10 · xtask/allowlist | Overlaps ADR-0014 lines 19–28, which already assign xtask to M2-01. If tracked as a sub-item, keep the requirement to add xtask before the third crate and distinguish reviewed rules from observations from `cargo metadata`. |
| M2-11 · CI | Matches the workspace lint/CI baseline and uses the M2-10 results for the architecture gate. Tie it to M2-01 or a sub-item with explicit ownership so CI and xtask share a delivery milestone. Keep all gates in `testing-ci.md`. |
| M3-07 · localization/IME | Has separate scope and matches UI-8. P01 verifies Rune's IME capabilities, and M3 verifies Emza's UI and resource keys. |
| M7-07 · audit trail | Has separate scope, matches SO-8, and adds T09 coverage. Define the anti-self-approval gate at the first milestone that enables the corresponding permission (F02). |

## Decisions for the owners

This combines audit Q1–Q4 (`audit-requirements.md:57–73`), hardware §4, the ADR index, and the T02 summary. The defaults below are planning assumptions. Spending, permissions, and scope changes require approval.

| Decision | Default pending approval · impact |
|---|---|
| Accept the risks of pre-release Rune, limit the UI, or change the stack if P01 fails (ADR-0001) | Keep Rust/Rune, record an ADR, and await approval before changing the stack. The identity of Rune is confirmed. Actual IME, docking, and multiwindow behavior remain UNKNOWN. |
| Authorize dedicated Claude/Codex test accounts and maximum spending for P02–P05 (ADR-0013) | Use mocks only, and record that actual provider behavior remains unverified. |
| Provide, buy, or rent two Mac Mini machines, or approve an alternative for P11/P12 | Defer the work that requires physical machines. Label any simulation PROVISIONAL. Record blockers for P11/P12 in M1. Under the current gate, M5 still needs evidence from two physical machines. |
| Strict subscription policy and authorization to incur charges beyond quota (ADR-0013) | Fail closed when cost is undetermined. Deny credit consumption and email actions by default. Any exception that incurs a cost requires separate approval. |
| Application-layer DB encryption in the MVP (ADR-0010) | Use FileVault + Keychain for secrets on macOS. If application-layer DB encryption is selected, update the P14 scope and M2 gate. |
| Add a web runtime to the MVP or change the post-MVP scope (ADR-0009) | Keep the native viewer in the MVP and revisit in M9. |
| Enable account pooling after legal review (ADR-0013) | Keep pooling disabled. Legal reviews the terms before proposing authorization. |
| Git organization and remote for M2 | No default has been assigned. `git status --short` in the Emza directory returned exit 128 because the directory was not yet a Git repository. |
| macOS runner costs or later cloud budget (`test-hardware.md:48,58`, `ADR-0013:27`) | Wait for approval before creating billable resources. If reusing existing hardware or runners, record actual capabilities and costs. |

## Independent execution evidence

Recorded environment: Darwin 27.0.0 arm64, Python 3.12.10, ripgrep 15.2.0. The review checked upstream sources on 2026-12-01. The Rune README confirms its pre-release status and workspace patches at the same rev. The file at that commit specifies Rust 1.99.1. Claude Code documentation describes headless streaming and initialization behavior. Codex documentation confirms the account and rate-limit groups and each method's side effects. The review sampled upstream sources. Full version and license re-verification, running the CLI with an account, and demonstrating enforcement remain outstanding. [Rune upstream](https://github.com/anomalyco/rune) · [Rune toolchain](https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/rust-toolchain.toml) · [Claude Code headless](https://code.claude.com/docs/en/headless) · [Codex App Server](https://learn.chatgpt.com/docs/app-server)

### Graph

The review ran the script verbatim from the Python block in §3 of `dependency-graph.md`, from the Emza root. The graph records its evidence in §4.

```sh
python3 -I -c "$(sed -n '/^```python check-graph/,/^```$/p' docs/architecture/dependency-graph.md | sed '1d;$d')" docs/architecture/dependency-graph.md
```

| Run | Exit code | Result |
|---|---:|---|
| Verbatim command above | 0 | `RESULT: PASS`. Crate graph: 30 nodes, 89 edges, 13 forbidden rules, max depth 3. Delivery graph: 55 nodes, 140 edges. No cycles or forbidden edges under the declared rules. |
| Same command + `--inject-crate desktop:runtime` | 1 | `FORBIDDEN desktop -> runtime` as expected. |
| Same command + `--inject-delivery P08:P02` | 1 | Reported a P02/P08 cycle and an invalid QA order as expected. |

Waves printed by the script: **1** P01 P08 P10 P14 · **2** P02 P03 P09 P11 P13 · **3** P04 P06 P15 P16 · **4** P05 P07 · **5** P12. The script checks the declared internal graph and the syntax and targets of external rules. Cargo graph, license, and external rule enforcement checks are deferred to M2. The review also cross-checked the order directly from the checklist because the script uses a hardcoded list.

### Credential

From the Emza root, the review scanned text files, including hidden and ignored files and excluding Git metadata and .DS_Store. Before this review was created, 64 files were in scope. Patterns included private-key headers, cloud and provider tokens, Bearer/JWT, quoted secret or password assignments, and URLs with embedded credentials. The command masks all matched strings before printing them.

```sh
rg --hidden --no-ignore -n -o --replace '[ĐÃ ẨN]' --glob '!.git/**' --glob '!**/.git/**' --glob '!**/.DS_Store' -e '-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY-----' -e '\b(AKIA|ASIA)[A-Z0-9]{16}\b' -e '\b(gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-(proj-|ant-)?[A-Za-z0-9_-]{20,}|xox[baprs]-[A-Za-z0-9-]{10,}|AIza[A-Za-z0-9_-]{35}|glpat-[A-Za-z0-9_-]{20,}|(sk|rk)_live_[A-Za-z0-9]{12,})\b' -e '(?i)\b(bearer +[A-Za-z0-9._~+/=-]{20,}|(api[_-]?key|access[_-]?token|refresh[_-]?token|client[_-]?secret|password|passwd|secret)[\x22\x27]? *[:=] *[\x22\x27][^\x22\x27\r\n]{8,}[\x22\x27])' -e '\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b' -e '(?i)\b(postgres(ql)?|mysql|redis|mongodb(\+srv)?|https?)://[^/[:space:]@:]+:[^/[:space:]@]+@' .
```

**Exit 1, 0 matching lines, and no read errors reported.** The scan detected no credentials matching the patterns in scope. The result covers only the patterns used and data within the project tree.

## Re-review criteria

1. **Critical decisions have owners and POCs** — The index includes these. F01, F05, and F07 require aligning gate interpretations and proposed decisions.
2. **P01–P16 have acceptance criteria, fixtures, hardware, and a reviewed order** — FAIL on F02–F05. Update the verification design. M1 results may remain UNKNOWN.
3. **Engineering gate** — The target tree, allowlist, conventions, and ADRs for conflicts are in place. F08 requires completing traceability. F06 completes candidate evidence.
4. **Consolidated DoD** — This file contains the independent review evidence. The PO updates STATUS (F09) and requests re-review of the fixes before closing M0.

## Re-review — 2026-12-01

**M0 exit gate verdict: FAIL.** The graph now separates the resource gates correctly, and the QA execution table matches 16/16 base POCs. The T09 gate still lacks an agreed milestone. The checklist has missing or conflicting pass/fail conditions needed in M1.

Reviewer: QA-2. Scope: compare F01–F08 in the rework against the DoD and rerun the static checks. The opening table and verdict record the initial review.

| Finding | Status | Evidence and closure criteria | Severity · Owner |
|---|---|---|---|
| F01 | Resource gate issue closed | `dependency-graph.md:179–214,289–324`, `architecture-skeleton.md:127`, ADR-0006/0007 lines 7–9, and `STATUS.md:32–35` agree: M1/M2 accept branches with missing resources as BLOCKED-USER + mitigation. Real accounts are hard dependencies starting in M3, and two physical Mac Mini machines starting in M5. ADR-0006 local also requires real provider evidence that passed the M3 gate. ADR-0007 local uses one machine. Both remote branches are in M5. The script and controls confirm the hard and soft relationships. See F10 for conditions beyond resource gating. | High · TL, PO |
| F02 | Open | `threat-model.md:52–68` covers all 17 threats with owners, gates, pass/fail criteria, expected evidence, and UNKNOWN status. T13/T14/T16 match M11-03/M6-05/M10-01 in `backlog.md:79,53,72`. TC-T05/T06/T10 appear in both the checklist and fixtures. T09 still has two gate proposals: threat model lines 60, 89 use only M7-07 and say no earlier gate is needed, while map lines 149, 212 separate the audit in M7 and list M4 as an earlier candidate. `vault-learning.md:4` describes Leader permissions without assigning a milestone. `milestones.md:37–40,61–64` distinguishes M4 delegation from M7 learning but leaves the milestone that enables the corresponding approval endpoint unconfirmed. Agree on a blocking gate before the permission is first enabled, and assign an owner and backlog ID for both parts of TC-T09-01. The checklist also lacks the four cases deferred until after M1 (TC-T09/T13/T14/T16) under the rework assignment. Keep the other three cases intact. | Critical · Security, TL, BA-2, PO. QA-1 to update the checklist |
| F03 | Open | `test-checklist.md:28–45` matches 16/16 sets of direct edges and 16/16 wave assignments in `dependency-graph.md:268–288`. The linear order is valid. Both QA documents have removed the notes about missing T02/T04. However, `test-checklist.md:128` lists only P11 for P12 and omits P07, line 165 lists off-graph node `P14.real-account` and omits `P02.real`, and line 59 and `fixtures.md:14` present the Rune rev as selected despite the UNKNOWN pin in `fixtures.md:4`. Use the correct nodes and describe the rev as a candidate. Cite a clear source for all direct edges of the .real/.remote branches, including `P12.remote → P12 + P11.remote`. | High · QA-1, TL |
| F04 | Open | P01 multiwindow has before/after evidence (checklist line 56), P05 fails closed when cost is UNKNOWN (85–89), P10 separates local and remote (118–121), P16 has a dedicated Rune case (153–157), and the fixtures include a controlled browser and process/WASM criteria (21, 26, 29). P02/P03 still lack auth pass/fail outcomes for the pinned versions. Lines 61–73 describe the protocol and login blocker but omit the no-account case from graph line 194 and the auth criteria for an authorized account. P04 line 77 says to redact and continue, while line 80 fails when evidence is unredacted. Distinguish leaking a secret in the original output from masking it when storing evidence, and record results separately by provider and capability. P13 line 139 still requires a process list/log and needs to accept WASM trap/isolation evidence per fixture line 26. | High · QA-1, Security, TL |
| F05 | Open | ADR-0002 lines 42–45, 65, ADR-0013 lines 17–21, 32–37, and skeleton line 135 now separate reading quota, consuming earned resets, and sending email. ADR-0013 lines 45–51, threat model line 75 (after rework), and hardware line 28 agree on LaunchAgent → disable OAuth if it still fails → use an API key with an approved budget. Actual quota, billing, and zero spend remain UNKNOWN. P04 checklist line 79 omits LaunchAgent, which fixture line 17 includes. P05 checklist line 86 and hardware line 28 still call the mechanism a denylist, while ADR-0013 line 34 requires a method allowlist for the pinned version. Document and test default rejection for methods outside the allowlist in addition to the two side-effect cases already listed. | High · QA-1, DevOps, TL |
| F06 | Open | `version-candidates.md:25,51,70–73,86,99–128` and `test-hardware.md:24` correctly describe Rust 1.99.1 as the upstream toolchain at the given rev, the MSRV as UNKNOWN, and portable-pty as about 22 months old. They also include separate links and licenses for four crates and a local source for `man sandbox-exec`. `STATUS.md:27` is aligned. `architecture-skeleton.md:34` still says “≥ Rune toolchain, currently 1.99.1,” implying an unverified minimum. Update this wording and table entries still marked license UNKNOWN where the appendix verifies the exact version (`version-candidates.md:97,128`). | Medium · TL, DevOps |
| F07 | Closed | `test-hardware.md:49` links Emza's ADR-0005 in proposed status and correctly attributes the Docker Compose decision to pm-cookpit. | High · DevOps |
| F08 | Traceability issue closed | An independent count found 139 MUST, 1 SHOULD, 11/11 original gap rows now pointing to proposed IDs, and 0 rows still labeled “KHÔNG CÓ”. `engineering-backlog-map.md:122,134,208–212,225–239` has targets for UI-12/PC-8 and 5 proposed IDs. M2-01a/b are sub-items of M2-01. Requiring xtask before the third crate matches ADR-0014 lines 19–25. POC pins are in M1, and the lockfile and `cargo deny` are in M2. M7-07 remains proposed, with anti-self-approval gate timing tracked in F02. | Medium · BA-2, PO |

### Additional finding

| Finding | Severity · Owner | Evidence, impact, and closure criteria |
|---|---|---|
| F10 · M1 gate sufficiency and ADR-0003 index | High · TL, PO | `STATUS.md:33` and `milestones.md:13–16` describe the gate in terms of critical POCs. `dependency-graph.md:209,320` requires all 16 base nodes to be completed via hard edges. It remains unclear whether a non-critical POC with FAIL/PARTIAL blocks M1 or whether a reproducible result suffices. Agree on one interpretation across the graph, checklist, and STATUS. Additionally, `decisions.md:16` lists P04 and P11, while graph lines 300–301 require `P04.real` before M3 and `P11.remote` before M5. Update the index and ADR-0003 lines 3, 7 so the person running the tests can identify the required evidence. |

### Independent verification

Ran from the Emza root on Darwin arm64, with Python 3.12.10 and ripgrep 15.2.0. Extracted the Python block verbatim from §3, ran each command separately, and read exit codes directly. Control cases added edges to the graph in memory.

```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"
python3 -I -c "$script" "$g" --inject-delivery P11:USER-hardware-p11
python3 -I -c "$script" "$g" --inject-delivery P02:USER-accounts-spend
python3 -I -c "$script" "$g" --inject-crate desktop:runtime
```

| Run | Exit | Result |
|---|---:|---|
| Current version | 0 | RESULT: PASS. Crate graph: 30 nodes, 89 edges, 13 forbidden rules. Delivery graph: 64 nodes, 171 edges (6 soft). M3 is the earliest hard gate for accounts, and M5 for hardware. |
| Inject the old edge P11:USER-hardware-p11 | 1 | Reported that M1–M4 depend on hardware too early via hard edges. |
| Inject the old edge P02:USER-accounts-spend | 1 | Reported that M1/M2 depend on accounts too early via hard edges. |
| Inject desktop:runtime | 1 | Reported FORBIDDEN under the crate boundary rules. |

Python comparison of the actual dependency column in the checklist against `deps delivery`: **16/16 base edge sets, 16/16 wave assignments, valid topological order**, exit 0. The five waves were P01/P08/P10/P14, P02/P03/P09/P11/P13, P04/P06/P15/P16, P05/P07, and P12. Scanning the docs for `rune-rs` found only notes distinguishing it from `anomalyco/rune`.

Counts using `rg -c` on MUST/SHOULD rows: **139 / 1**, respectively, exit 0 for each run. Checking the 11 original gap IDs for a proposed ID in the mapping column yielded **11**, exit 0. The search pattern for rows still labeled “KHÔNG CÓ” yielded **0**, exit 1.

Reran the verbatim `rg` command from Credential above on 65 files in scope, including hidden and ignored files and excluding Git metadata and .DS_Store. **Exit 1, 0 matches**, with no read errors reported. The conclusion is limited to the scanned patterns.

**Re-review criteria:** agree on the T09 gate, address the open items in the table, clarify M1 gate conditions, and align the index. F09 hands off the new results to the PO for `STATUS.md`. Lines 38–39 are still a snapshot from before the re-review. Build, CI, and P01–P16 were all NOT RUN. This review was the only document updated.

## Re-review 2 — 2026-12-01

**M0 exit gate verdict: FAIL.** The review agreed to gate T09 before enabling delegation in M4. The acceptance criteria for two critical POCs can still produce incorrect results: P02 requires an auth error even for commands that do not require login, and P04's overall grading can imply that recording the correct error type suffices even when a secret leaks.

Reviewer: QA-2. Scope: recheck F02–F06 and F10 on disk under the PO decision in `STATUS.md:53–54,60`. Evidence consists of document comparisons and static checks. The review ends with a recorded verdict and check results. The PO decides whether to close M0 after the blocking findings are resolved.

| Finding | Status | Evidence and closure criteria | Severity · Owner |
|---|---|---|---|
| F02 | Critical issue closed, stale note remains | `threat-model.md:60,89–90`, `engineering-backlog-map.md:149,212–213`, `test-checklist.md:166–180`, and `STATUS.md:53` agree: **M4-03a** must PASS before delegation is enabled, and **M7-07** reruns when Leader permissions expand. The threat model has pass/fail criteria and evidence for both parts, and the status remains UNKNOWN. The checklist retains TC-T05/T06/T10 and adds TC-T09/T13/T14/T16 after M1. Both T09 IDs remain proposed in the engineering map at line 240. The summary in `threat-model.md:96` still omits M4/M4-03a, which the detailed table records. | Low · Security to fix the summary, PO to add both proposed IDs to the backlog before the relevant milestones |
| F03 | Edge discrepancies fixed, stale references remain | Checklist lines 30–47 match 16/16 direct edge sets and 16/16 wave assignments. P12 has P07 + P11 at lines 47,135. The incorrect nodes and missing T02/T04 notes are gone. Rune is a candidate (`test-checklist.md:63`, `fixtures.md:4,16`). The seven relationships in checklist line 51 match the graph, including `P12.remote: P12 P11.remote`, but cite lines 290–296 instead of 301–307, as does fixture line 6. Update the references to §2.4 and list both P07 + P11 in the P12 fixture note at line 27. | Low · QA-1 |
| F04 | **Open, blocks M0** | `test-checklist.md:78` now separates P03 operations that need no login from those that need an account. Line 146 accepts a WASM trap log. **P02 line 71** groups `--version`/`--help` under the requirement to “return a clear auth error,” conflicting with the no-account scope at `dependency-graph.md:197`. Separate the success condition for metadata commands from the clear rejection required for operations that need auth, and keep outcomes specific to the pinned version. **P04 lines 83–84** now separate two layers of FAIL, but line 87 includes the two errors in the overall failure condition only when they are “not recorded separately,” and line 84 also says to leave them out of the P04 verdict. Make clear that the affected case/provider/capability still receives FAIL even after classification or evidence redaction. Attach evidence only after redaction. The overall result must reflect any mandatory case that receives FAIL. | High · QA-1, Security to cross-check |
| F05 | Closed | `ADR-0013:17–21,32–37,45–50` separates reading quota, consuming earned resets, and sending nudge emails, and keeps actual quota and zero spend UNKNOWN. The fallback agrees across `threat-model.md:75`, `test-hardware.md:28`, `test-checklist.md:86`, and `fixtures.md:19`: LaunchAgent in the user session → disable OAuth if it still fails → API key only with an approved budget. Checklist lines 92–95 test fail-closed behavior when cost is UNKNOWN, two methods with side effects, and one unknown method outside the allowlist. Hardware line 28 also defaults to rejecting methods outside the allowlist. | — |
| F06 | Documentation follow-up, non-blocking | `architecture-skeleton.md:34,136`, `version-candidates.md:25`, and `test-hardware.md:24` agree that 1.99.1 is the upstream toolchain at `71add23e`. The actual MSRV is UNKNOWN. The target license cells on lines 43,63,67,69 have data for the exact versions in the appendix. The postcard RC remains UNKNOWN. Line 128 still describes the table as “not yet cross-checked.” An internal comparison for the same version also found that `interprocess` 2.4.11 at line 64 lists only 0BSD, while appendix line 114 lists `0BSD OR Apache-2.0`. Align both places with the saved registry evidence. | Low · DevOps |
| F10 | Main gate and ADR issues closed, QA instructions still need alignment | `dependency-graph.md:182–187,212,221–225,332`, `test-checklist.md:16`, and `STATUS.md:54,60` agree that 16/16 need recorded outcomes, critical POCs need PASS or a scoped BLOCKED-USER + mitigation, and non-critical FAIL/PARTIAL requires follow-up with the capability disabled. Graph line 225 still labels the policy proposed after PO acceptance. Checklist line 16 does not specify that non-critical POCs with only PROVISIONAL-mock/BLOCKED-USER are handled as PARTIAL. The table on lines 30–47 could still be misread as allowing a critical PARTIAL to close M1. Update the label and instructions to match the recorded decision. `decisions.md:16–18,23` and ADR-0003 Status/Gate agree with graph lines 311–312 that P04.real, P08, and P16 are required before M3, and P11.remote before M5. The ADR-0004/0005/0010 index also names the correct remote branches. | Medium, non-blocking once the PO decision is applied · TL, QA-1 |

The remaining issues are recorded under their existing finding IDs. F01, F07, and F08 remain closed from the previous review. F09 hands off the review results to the PO for updating STATUS.

### Independent verification

Ran from the Emza root on Darwin arm64 with Python 3.12.10 and ripgrep 15.2.0. Two controls injected edges in memory.

```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P05'
python3 -I -c "$script" "$g" --inject-crate desktop:runtime
sed -n '/^rg --hidden --no-ignore -n -o --replace /p' docs/delivery/runs/M0/review.md | sh
```

| Run | Exit code | Result |
|---|---:|---|
| Current graph | 0 | PASS. Crate graph: 30 nodes, 89 edges, 13 forbidden rules. Delivery graph: 64 nodes, 171 edges, 6 soft edges. Account hard dependencies start in M3, hardware in M5. |
| Inject `M1:~P05` | 1 | Rejected the soft edge to base P05 because no USER-* node blocks it. |
| Inject `desktop:runtime` | 1 | Rejected the crate edge under the FORBIDDEN rule. |
| Credential scan | 1 | Ran the verbatim rg command from Credential. The listing contained 65 in-scope paths, with 0 matches and no read errors reported. The conclusion is limited to the scanned patterns. |

Compared the checklist dependency column with `deps delivery` in Python, taking the edge list before parenthetical annotations. The result was 16/16 edge sets, 16/16 wave assignments, and a valid topological order, exit 0. Recounting the engineering map yielded 139 MUST and 1 SHOULD.

**Re-review criteria:** correct the P02/P04 grading in F04 and recheck both critical cases. Build, CI, P01–P16, and deferred threat cases were all NOT RUN in this documentation review. Pins, real provider behavior, and runtime gate enforcement still await evidence in the corresponding milestones. Updated only `review.md`.

## Re-review 3 — 2026-12-01

**M0 exit gate verdict — Conditional PASS.** F04 closed. The remaining findings have owners and do not block M0. The PO updates `STATUS.md` when closing M0 and tracks the remaining work before the records are used in the corresponding milestones.

Reviewer: QA-2. Scope: recheck F04 acceptance criteria, the F10 M1 gate rules, and outstanding work from Re-review 2. Inputs were the reworked checklist, the graph, and the PO decision in `STATUS.md`. The review ends when the verdict and static check evidence are recorded in this document.

| Finding | Status | Evidence and remaining work | Severity · Owner |
|---|---|---|---|
| F04 | **Blocking issue closed** | `test-checklist.md:71–72`: `--version`/`--help` must exit 0 and print correct information while logged out. Operations that require an account must return a clear auth error. `P02.real` requires a test account and is mandatory before M3. Lines 74–79 keep the P03 metadata case and assess auth against observed behavior on the pinned version. Lines 83–87 separate evidence-handling FAIL from provider/capability FAIL. A secret leak in the original output of a mandatory case causes FAIL for the case, the corresponding provider/capability, and P04 overall, even after classification and evidence redaction. Attach evidence only after redaction. The P02 heading says “2 mandatory cases” but lists (a), (b), (c). Each case and its scope are clear. Update the label to two M1 cases and one `P02.real` case before M3. | Low · QA-1 to fix the P02 label before running M1 |
| F10 | **QA criteria issue closed** | `test-checklist.md:16,32–49`, `dependency-graph.md:182–187,212,221–225,332`, and `STATUS.md:54,60` agree on 16/16 reproducible, recorded outcomes. Critical POCs meet the gate only with PASS or BLOCKED-USER + mitigation for resources only the user can provide. All 9/9 critical rows explicitly say PARTIAL is insufficient. Non-critical POCs with only PROVISIONAL-mock/BLOCKED-USER are treated as PARTIAL: update an ADR or add a backlog follow-up and keep the capability disabled. The “TL proposal” label at graph line 225 is stale. Graph line 222 also says the script checks all 16 hard edges. Removing `M1 → P13` from a temporary copy still yielded exit 0. Independent verification found that the current graph has all 16/16 hard edges. Align the label with the PO decision and correct either the script or its description before using it as an automated gate for M1. | Low · TL |
| F02 | Critical issue closed, note and backlog follow-up remain | `threat-model.md:60,89–90`, `engineering-backlog-map.md:149,212–213`, and `test-checklist.md:172–173` keep M4-03a before delegation is enabled and M7-07 for rerunning when permissions expand. The summary at `threat-model.md:96` still omits M4. Both IDs remain proposed in the engineering map. | Low · Security to fix the summary, PO to add the IDs to the backlog before the relevant milestones |
| F03 | Edge discrepancies fixed, references and fixture note remain | `test-checklist.md:51,135` and `fixtures.md:6` still cite old line numbers. Use §2.4 of the graph: base P12 at line 299 and .real/.remote edges at lines 301–307. List both P07 + P11 in the P12 fixture notes column at `fixtures.md:27`. | Low · QA-1 |
| F06 | Documentation follow-up, non-blocking | `version-candidates.md:128` still contains a stale note about the “not yet cross-checked” table. For `interprocess` 2.4.11, line 64 says 0BSD and line 114 says 0BSD OR Apache-2.0. Align with the saved registry data before pinning. | Low · DevOps |
| F09 | Pending PO consolidation | `STATUS.md:2,6,30` still has the old verdict. Record the current verdict and follow-up owners when closing M0. | PO · PO |

F01, F05, F07, and F08 remain closed from previous reviews.

### Independent verification

Ran from the Emza root on Darwin arm64 with Python 3.12.10 and ripgrep 15.2.0.

```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P05'
python3 -I -c "$script" "$g" --inject-crate desktop:runtime
```

| Run | Exit code | Result |
|---|---:|---|
| Current graph | 0 | PASS. Crate graph: 30 nodes, 89 edges, 13 forbidden rules. Delivery graph: 64 nodes, 171 edges, 6 soft edges. Account hard dependencies start in M3, hardware in M5. |
| Inject `M1:~P05` | 1 | Reported an invalid soft edge because USER-* does not block base P05. |
| Inject `desktop:runtime` | 1 | Reported a FORBIDDEN crate edge. |
| Control with `M1 → P13` removed | 0 | Removed only `P13` from the `M1:` line in a temporary copy outside the repo, then ran `python3 -I -c "$script" "$graph_copy"`. The script still reported PASS, reproducing the check limitation in F10. |
| Separate Python cross-check | 0 | 16/16 sets of direct edges and 16/16 wave assignments match the checklist, with a valid topological order. M1 has all 16/16 direct hard edges to P01–P16. All 9/9 critical rows reject PARTIAL at the M1 gate. |
| Credential scan | 1 | Ran the exact rg argument list from Credential, splitting arguments with `shlex.split` before direct execution. 65 in-scope paths, 0 matches, 0 error lines. The conclusion is limited to the patterns and scan scope. |

Updated only `review.md`. Build, CI, P01–P16, and deferred threat cases were all NOT RUN. Pins, provider behavior, and runtime gate enforcement await verification at the corresponding milestones.
