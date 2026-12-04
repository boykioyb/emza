# M0-T01 — Audit requirements & traceability matrix

Task owner: M0-T01 (BA-1) · Date: 2026-12-01 · Read-only audit with no changes to the original requirements and no code written.

## 1. Overview

**Audit scope**: All agreed requirements in `docs/product/requirements.md` (R01–R17), checked against `docs/product/mvp-scope.md`, `docs/product/glossary.md`, 9 architecture documents, `docs/delivery/milestones.md`, `docs/delivery/backlog.md`, `docs/delivery/test-strategy.md`, `docs/poc/plan.md`, 2 UI documents, and `docs/adr/decisions.md`, with a brief look at `docs/engineering/README.md` (detailed comparison belongs to T06).

**Method**: Read each file in full and assign IDs REQ-0xx in the order R01–R17 appear in `requirements.md`. For each REQ, identify (a) the architecture document describing the implementation mechanism, (b) the relevant backlog work package by milestone, (c) the applicable milestone gate, and (d) Covered/Partial/Gap status based on whether the mechanism, backlog item, and milestone are clearly documented. Then list document conflicts, gaps (missing mechanism/backlog/milestone), and items that cannot be verified from existing internal documentation (Unverifiable → UNKNOWN).

**Documents read in full**: CLAUDE.md, README.md, AGENTS.md, STATUS.md, docs/product/requirements.md, docs/product/mvp-scope.md, docs/product/glossary.md, docs/architecture/{system,domain,execution,providers-context,vault-learning,cluster,security,reliability,plugins-settings,self-development}.md, docs/delivery/{milestones,backlog,test-strategy}.md, docs/delivery/runs/M0/{plan,break-task}.md, docs/poc/plan.md, docs/ui/{workspace,composer-workbench}.md, docs/adr/decisions.md, docs/engineering/README.md (skimmed).

At the time of the audit, `docs/architecture/threat-model.md` already existed (the expected output of M0-T03, Security). Since T01 did not require reading it, this audit records its existence for T07 without reviewing its contents.

## 2. Requirements traceability matrix

| ID | Short description | Source | Related architecture document | Backlog item | Milestone | Status |
|---|---|---|---|---|---|---|
| REQ-001 | Native Rust + Rune, macOS first. Core has no Node/Electron dependency. External CLIs are allowed. Optional web runtime is undecided | requirements.md:R01 | system.md (workspace layout); adr/decisions.md (Rune maturity & fallback, open web runtime ADR) | M1-01 Rune resize/IME/stream; M2-01 Rust workspace | M1, M2 | Partial — Rune fallback and web runtime decisions remain open |
| REQ-002 | Desktop delegates work and reviews results only. Local/remote/cluster/hybrid support. Closing the client does not stop the runtime | requirements.md:R02 | system.md (control plane independent of UI); cluster.md ("Client disconnect does not stop jobs") | M2-05 daemon/supervisor; M1-05 IPC/remote two nodes; M5-01..08 | M2, M5 | Covered |
| REQ-003 | Each project has ≥1 Leader, with 1 proposed Primary Leader. Solo or team operation. The Leader is the point of contact and users can communicate with the Leader directly | requirements.md:R03 | domain.md (Project.primary_leader_membership_id); execution.md (Leader decides solo vs delegation) | M3-04 solo project leader; M4-01 reusable team/membership; M4-03 leader delegation | M3, M4 | Covered |
| REQ-004 | Define a bot/team 1 time and reuse it across projects and threads. Separate membership and context. Workers scale by task | requirements.md:R04 | domain.md (BotDefinition/TeamDefinition/TeamInstance/Membership/Worker) | M4-01 reusable team/membership | M4 | Covered |
| REQ-005 | MausBot-style group thread: reply/mention/quote/fork/attachments/multi-message, task/changes/artifact/member tabs | requirements.md:R05 | ui/workspace.md (thread tabs); ui/composer-workbench.md (composer, fork) | M3-05 group/thread/chat/composer | M3 | Covered |
| REQ-006 | Claude Code/Codex through provider plugins, multiple accounts/models, discovery by engine/account, native resume/compact where supported, and portable handoff | requirements.md:R06 | providers-context.md (Provider plugin contract; "verify exact protocol/version"; entitlement unknown) | M1-02 CLI adapters/auth/model/usage (POC P02–P05); M3-03 account login/discovery | M1, M3 | Partial — actual protocol/version and entitlement remain unverified |
| REQ-007 | Bots learn and create or update personal/bot/project skills and memory, with evidence, versioning, evaluation, rollback, and policy | requirements.md:R07 | vault-learning.md (learning loop execute→observe→reflect→propose→evaluate→activate→monitor/rollback) | M7-01 Skill/memory proposals/version/evidence | M7 | Covered |
| REQ-008 | Goal-driven adaptive execution without a mandatory hard token budget per task. Resolve blockers autonomously, prevent loops, and respect quota, cost, and permission limits | requirements.md:R08 | execution.md (Adaptive governance) | M4-06 adaptive recovery; M4-08 quota | M4 | Covered |
| REQ-009 | Local-first vault, isolation, encrypted sync, backup, resource registry, and bot access through a gateway | requirements.md:R09 | vault-learning.md (MCP gateway vault.*; "Sync later: record/event changes, not live SQLite... E2EE key rotation") | M2-07 vault ACL; M7-05 backup; M11-01 encrypted multi-device sync | M2, M7, M11 | Partial — "encrypted sync" is in M11 (post-MVP), while R09 does not distinguish MVP from post-MVP scope (see Conflict/Gap #2) |
| REQ-010 | Dynamic marketplace for skill/bot/team/workflow/provider/MCP/plugin/theme/template/knowledge/policy/bundle resources. Optional Slack/GitHub/Sheets/PM Cockpit/Log Time/Artifact Studio integrations | requirements.md:R10 | plugins-settings.md (package emza.toml, Resource Studio) | M10-01 Marketplace/private registry (P1); M6-05 local packages (P0, MVP) | M6 (local), M10 (public marketplace) | Partial — apparent conflict with the MVP non-goal of building no public marketplace (see Conflict/Gap #3) |
| REQ-011 | Permissions by bot/project/resource/action, approval for sensitive external writes, and no shell/browser bypass | requirements.md:R11 | security.md (default deny, effective permission intersection; threats incl. shell curl bypass) | M1-04 OS isolation (POC P08); M6-04 MCP gateway | M1, M2, M6 | Covered |
| REQ-012 | Native adaptive layout, resize/dock/split, file explorer/editor/viewer, multi-tab terminal, remote workbench | requirements.md:R12 | ui/workspace.md (Dynamic layout tree); ui/composer-workbench.md (Workbench explorer, Terminal) | M6-01 Remote/local file/editor/diff/preview; M6-02 multi-tab PTY; M6-03 layout | M6 | Covered |
| REQ-013 | Execution Inspector with progressive disclosure for tool I/O, timing, tokens, changes, traces, and redacted raw events | requirements.md:R13 | ui/composer-workbench.md (Inspector Overview/Timeline/Requests/Tools/Context/Usage/Files/Raw Events) | M3-06 streaming/resume/inspector | M3 | Covered |
| REQ-014 | Dynamic settings, account onboarding, scope/inheritance, effective config, plugin contributions | requirements.md:R14 | plugins-settings.md (Settings registry; precedence Defaults→User→Vault→Project→Team/Membership→Thread→Task/Run) | M2-06 settings schema; M3-02 onboarding | M2, M3 | Covered |
| REQ-015 | My Work/Inbox/Calendar, reminders and a durable scheduler, integration through plugins | requirements.md:R15 | ui/workspace.md (Sidebar Personal Inbox/My Work/Calendar); domain.md (WorkItem/Job) | M7-03 My Work/reminders | M7 | Covered |
| REQ-016 | Self-development: isolated dev instance, diagnostics, UI automation, approval for update/rollback | requirements.md:R16 | self-development.md ("MVP diagnostics and manual dev loop, full self-development later") | M7-06 diagnostics (P0, MVP); M11-03 self-dev UI automation and stable update supervisor (P1, post-MVP) | M7 (diagnostics), M11 (automation) | Partial — mvp-scope.md omits self-development/diagnostics from the MVP list even though M7 (P0, on the M0–M8 critical path) includes diagnostics (see Conflict/Gap #4) |
| REQ-017 | System health, process lifecycle, cleanup, cache, memory hygiene, archive, recovery, resource governor | requirements.md:R17 | reliability.md (Process supervisor, Cache registry, Resource governor, GC) | M7-04 health/cleanup/archive | M7 | Covered |

The MVP non-goals and the "Success" section of requirements.md are used to cross-check the conflicts and gaps below. They have no REQ IDs because they are not individual implementation requirements.

## 3. Conflicts and gaps (Conflict/Gap)

| ID | Type | Description | Location | Severity | Proposed resolution |
|---|---|---|---|---|---|
| CG-01 | Unverifiable | The actual Claude Code (stream-json) and Codex app-server protocols/APIs, including resume/compact/model-list, have yet to be verified against upstream. providers-context.md specifies "verify exact protocol/version" and "entitlement unknown" | docs/architecture/providers-context.md; docs/poc/plan.md (P02, P03, P04 critical) | Critical | Blocked by POC P02/P03/P04 in M1. Wait for real fixtures before writing adapter code that fixes the protocol. If verification is impossible before M1, document capability limits in an ADR (for example, support only basic non-interactive streaming) |
| CG-02 | Gap | R09 (requirements.md) lists "encrypted sync" as part of the agreed vault requirements without distinguishing MVP and post-MVP scope. vault-learning.md says "Sync later" and the milestones/backlog put "Encrypted multi-device sync" in M11 (post-MVP, after the M8 MVP gate) | docs/product/requirements.md:R09; docs/architecture/vault-learning.md; docs/delivery/milestones.md (M11); docs/product/mvp-scope.md (no "encrypted sync" in the MVP list) | Medium | Add a note in requirements.md or mvp-scope.md that encrypted sync is M11 and MVP vault scope is local-first + backup/restore. T01 leaves requirements.md unchanged and proposes that T02 record the clarification in an ADR |
| CG-03 | Conflict (documentation only) | R10 lists "Dynamic marketplace" under "Agreed requirements" without a scope note. The MVP Non-goals section in requirements.md excludes a public marketplace. The backlog puts Marketplace in M10 (P1, after the M8 MVP gate) | docs/product/requirements.md:R10 and the Non-goals section; docs/delivery/backlog.md (M10-01) | Medium | Clarify that R10 covers the general "dynamic resource" architecture (applicable from M2/M6 local packages), with the public marketplace in M10. Propose adding 1 cross-reference line in requirements.md when T02 updates the ADR |
| CG-04 | Gap | self-development.md defines the MVP as diagnostics + a manual dev loop, without automation. Backlog item M7-06 "diagnostics" is on the critical path (P0), but mvp-scope.md omits self-development/diagnostics from its MVP list | docs/architecture/self-development.md; docs/product/mvp-scope.md; docs/delivery/backlog.md (M7-06) | Medium | Add "basic diagnostics/self-development" to the MVP list in mvp-scope.md so M7 planning includes it |
| CG-05 | Unverifiable | No actual POC evidence yet for Rune (UI framework) maturity in multiwindow support, Vietnamese/Japanese IME, resize, or docking. decisions.md lists an open ADR requiring "user approval for material stack change" if a replacement is necessary | docs/adr/decisions.md; docs/poc/plan.md (P01, critical); docs/ui/workspace.md | Critical | Block the UI architecture gate until P01 produces measurable evidence. If P01 fails seriously, do not switch to Electron/web independently. Stop and ask the user (per CLAUDE.md, see open question Q3) |
| CG-06 | Unverifiable | SQLite vs PostgreSQL deployment is an open ADR (candidates, not pinned). domain.md/system.md describe "Local SQLite single owner, server PostgreSQL optional" but give no criteria for when Postgres is needed | docs/adr/decisions.md; docs/architecture/system.md; docs/architecture/domain.md | Medium | M0-T02 (TL) owns the proposed ADR. T01 flags the issue and leaves the decision open |
| CG-07 | Unverifiable | IPC/RPC transport and candidate crates (Tokio, SQLx, Axum, tonic, rustls, portable-pty/alacritty_terminal/vte, Tailscale/WireGuard) have yet to be pinned, and license/maturity checks are pending | docs/architecture/system.md; docs/architecture/cluster.md; docs/ui/composer-workbench.md | Medium | M0-T04 (DevOps, version-candidates.md) owns this review. T01 records it as Unverifiable without duplicating the audit |
| CG-08 | Unverifiable | Plugin isolation remains undecided between WASM/WIT and process isolation. The guidance is to "avoid unstable Rust dynamic ABI", with no benchmark or POC yet for performance and safety | docs/architecture/plugins-settings.md; docs/adr/decisions.md | Medium | M0-T02 (ADR) and POC P13 own this. T01 flags the issue |
| CG-09 | Gap | POC P11 (Two Mac Mini nodes) requires physical hardware (2 macOS ARM64 machines). No document confirms hardware availability, budget approval, or acceptance of an alternative (macOS VM/cloud) | docs/poc/plan.md (P11, critical); docs/delivery/runs/M0/break-task.md (M0-T04 test-hardware.md) | Critical | Block the M1/M5 cluster POC pending a hardware/budget decision. ONLY THE USER DECIDES (see Q1) |
| CG-10 | Unverifiable / Gap | For strict subscription-only policy, providers-context.md says "verify extra usage/credits/auto reload protection; fail closed for unverifiable paid execution if strict". Whether strict mode is the default and who approves over-quota spend remain unconfirmed | docs/architecture/providers-context.md; docs/poc/plan.md (P05, critical) | Critical | ONLY THE USER DECIDES the billing policy (see Q4). If there is no answer, default to fail-closed for user safety |
| CG-11 | Gap | In backlog.md, the "Acceptance" column repeats verbatim for every work package within 1 milestone. Acceptance is defined at the milestone level, with individual criteria still pending. backlog.md says "Split each item into implement/test/review tasks". The gap is intentional and needs to be noted when breaking down later milestones | docs/delivery/backlog.md | Low | When creating break-task.md from M1 onward, write acceptance criteria for each work package in place of copying the milestone criteria. This does not block M0 |
| CG-12 | Gap | mvp-scope.md includes "Claude/Codex if the POC passes" but leaves the constrained MVP undefined for a partial provider POC pass (for example, Claude Code passes but Codex fails, or resume passes but compact fails). It only says to limit capabilities and record blockers | docs/product/mvp-scope.md; docs/poc/plan.md (P02–P05) | High | Proposal: M0-T05 (QA-1) defines a pass/partial-pass matrix per provider/capability in test-checklist.md and maps each result to the corresponding "constrained MVP" so M3 does not have to interpret it |
| CG-13 | Gap | No approval evidence exists for real Claude Code/Codex accounts for POC P02–P05, even for separate non-production test accounts. CLAUDE.md prohibits real credentials in fixtures/logs/commits and does not prohibit local use. The cost and risk still require prior confirmation under its instruction to stop sensitive actions or unauthorized spending | CLAUDE.md; docs/poc/plan.md (P02–P05, critical) | Critical | ONLY THE USER DECIDES (see Q2). If there is no answer, run P02–P05 with mock fixtures only and record that real verification is pending in every related ADR |

## 4. Open questions

1. **Is the cost of buying or renting 2 Mac Minis (or equivalent macOS ARM64 machines) for POC P11 (cluster) acceptable?** A) Buy/rent 2 physical machines B) Use macOS VM/cloud instances C) Defer P11.
   If unanswered: defer P11 by default, explicitly mark the M1/M5 cluster blocker in STATUS.md, and purchase no equipment or cloud instances without authorization.
   **[ONLY THE USER DECIDES]** — cost.

2. **May POC P02–P05 use real Claude Code/Codex subscription accounts (separate test accounts outside production and customer environments)?** A) Yes, with separate test accounts supplied by the user B) No, use only mock fixtures C) Defer.
   If unanswered: use only mock fixtures by default. Record P02–P05 as "mock-verified, real verification pending" in each related ADR/POC evidence record.
   **[ONLY THE USER DECIDES]** — cost and real credentials.

3. **If POC P01 (Rune) fails seriously (for example, unstable multiwindow or IME support on macOS), may the team propose a native alternative in the Rust ecosystem (excluding Electron/web), or must it wait for a decision?** A) Allow an alternative proposal via ADR, pending user approval before switching B) Keep Rune with a limited UI C) Defer the decision until actual POC results are available.
   If unanswered: the team writes a proposed ADR without implementing the alternative and waits for user approval before changing the main stack, as specified in CLAUDE.md.
   **[ONLY THE USER DECIDES]** — changes to the Rust/Rune stack.

4. **Under strict subscription-only billing policy, if provider auto-reload/overage protection cannot be verified, is a fail-closed default (block execution when cost is unknown) acceptable?** A) Yes, default to fail-closed B) Permit quota overage with a warning, with the user accepting the cost risk C) Specify another option.
   If unanswered: default to fail-closed for safety and record the assumption explicitly in an ADR.
   **[ONLY THE USER DECIDES]** — cost and spending authority.

5. **Is encrypted vault sync (R09) part of MVP scope (M0–M8), or is it deferred to M11 (post-MVP) as described in vault-learning.md/milestones.md?**
   Proposal: keep it post-MVP (M11). MVP requires only a local-first vault and backup/restore, since mvp-scope.md omits "encrypted sync" from the MVP list.
   If unanswered: the team applies that proposal (sync = M11) and records it in requirements.md/mvp-scope.md when T02 updates the ADR.
   **[TEAM DECIDES]**

6. **Should requirements.md label the public marketplace (R10) as "post-MVP (M10)" to make its scope clear?**
   Proposal: add 1 line cross-referencing mvp-scope.md/Non-goals when T02 updates the ADR.
   If unanswered: the team adds the note in the next documentation edit without blocking M0.
   **[TEAM DECIDES]**

7. **Should self-development/diagnostics (the MVP portion of R16) be added explicitly to the MVP list in mvp-scope.md (currently omitted even though M7-06 is P0)?**
   Proposal: add "basic diagnostics" to the MVP list.
   If unanswered: the team adds the reference note and keeps the M7 (diagnostics)/M11 (automation) scope.
   **[TEAM DECIDES]**

8. **When should the "constrained MVP" matrix for a partial provider POC pass (CG-12) be defined?**
   Proposal: have M0-T05 (QA-1) define it in test-checklist.md/fixtures.md before M1 runs the POCs, so M3 has an explicit matrix.
   If unanswered: the team applies the proposal when writing test-checklist.md.
   **[TEAM DECIDES]**

9. **Must the open technical infrastructure ADRs (SQLite vs PostgreSQL — CG-06, IPC/RPC transport & crate versions — CG-07, plugin isolation WASM vs process — CG-08) be resolved before T01 closes, or can they pass as-is to M0-T02/T04?**
   Proposal: pass them as-is to M0-T02 (TL, ADR) and M0-T04 (DevOps, version-candidates.md). T01 hands over only the flagged items above.
   If unanswered: keep them as "open ADR". The T07 consolidated review checks if each ADR has an owner and POC.
   **[TEAM DECIDES]**

## 5. Counts

- Total requirements traced: **17** (REQ-001 → REQ-017)
- Covered: **12** (REQ-002,003,004,005,007,008,011,012,013,014,015,017)
- Partial: **5** (REQ-001,006,009,010,016)
- Gap: **0** (every requirement has a mapping, though several are Partial because their ADRs/POCs remain open)
- Total Conflict/Gap/Unverifiable items: **13** (CG-01 → CG-13)
  - Critical: **5** (CG-01, CG-05, CG-09, CG-10, CG-13)
  - High: **1** (CG-12)
  - Medium: **6** (CG-02, CG-03, CG-04, CG-06, CG-07, CG-08)
  - Low: **1** (CG-11)
- Total open questions: **9**
  - **[ONLY THE USER DECIDES]**: 4 (Q1, Q2, Q3, Q4)
  - **[TEAM DECIDES]**: 5 (Q5, Q6, Q7, Q8, Q9)

### Self-check
- Each REQ-0xx is unique and assigned in R01–R17 order from requirements.md. Review found no duplicate IDs.
- Every CG-xx has a populated Severity column (Critical/High/Medium/Low).
- Every open question (Q1–Q9) has an "If unanswered: ..." clause and a clear **[ONLY THE USER DECIDES]** or **[TEAM DECIDES]** label.
