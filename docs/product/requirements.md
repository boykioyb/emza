# Product requirements
## Agreed requirements
- R01 Rust native + Rune, macOS first; the core does not depend on Node/Electron. External CLIs are allowed. An optional web runtime still needs a decision.
- R02 The desktop only assigns and reviews work; runtimes are local, a remote server, a Mac Mini cluster, or hybrid cloud. Closing the client does not stop the runtime.
- R03 Every project has at least one Leader, with one proposed Primary Leader; a solo bot or a team/multi-team. The Leader is the point of contact; the user can also talk to others directly.
- R04 Bots/Teams are defined once and reused across many projects/threads; membership and context are per project; workers scale with tasks.
- R05 MausBot-style group threads; reply, mention, quote, fork, attachments, multi-message, and task/changes/artifact/member views.
- R06 Claude Code/Codex through provider plugins, multiple accounts/models, discovery per engine/account, native resume/compact where supported, portable handoff.
- R07 Bots learn on their own, create/update skills and personal/bot/project memory, with evidence, versions, evaluation, rollback and policy.
- R08 Goal-driven adaptive execution; the user is not forced to set a hard token budget per task; blockers are handled automatically and work continues while it makes progress; loops are prevented and quota, cost and permissions are kept.
- R09 A local-first vault with isolation, encrypted sync, backup and a resource registry; bots access it through a gateway.
- R10 A dynamic marketplace for skills/bots/teams/workflows/providers/MCP/plugins/themes/templates/knowledge/policies/bundles; Slack/GitHub/Sheets/PM Cockpit/Log Time/Artifact Studio are optional.
- R11 Permissions per bot/project/resource/action; sensitive external writes need approval; no bypass through the shell or browser.
- R12 Native adaptive layout, resize/dock/split, file explorer/editor/viewer, multi-tab terminal, remote workbench.
- R13 An Execution Inspector with progressive disclosure: tool I/O, timing, tokens, changes, trace, and raw events with redaction.
- R14 Dynamic settings, account onboarding, scope/inheritance, effective config, plugin contributions.
- R15 My Work/Inbox/Calendar, reminders and a durable scheduler, integrations through plugins.
- R16 Self-development with an isolated dev instance, diagnostics, UI automation, and approved updates/rollback.
- R17 System health, process lifecycle, cleanup, cache, memory hygiene, archive, recovery, a resource governor.

## MVP non-goals
No public marketplace, HA multi-control-plane, live process migration, cloud autoscaling, full IDE parity, full Office editing, distributed LLM inference or training our own weights. No promise of compatibility with every provider or with Claude Artifacts. Do not force a team when a solo bot is enough.

## Success
The user gives a goal from a MacBook, the Leader assigns work sensibly, two nodes execute independently, a client disconnect has no effect, results come with tests/evidence, quota and permissions are under control, work can be resumed/recovered, and no important data is lost.
