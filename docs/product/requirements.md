# Product requirements
## Agreed requirements
- R01 Use native Rust + Rune, macOS first. The core has no Node/Electron dependency. External CLIs are allowed. The optional web runtime still requires a decision.
- R02 Use the desktop client only for assigning and reviewing work. Execution can run locally, on a remote server, on a Mac Mini cluster, or in a hybrid cloud. Closing the client does not stop the runtime.
- R03 Each project has at least one Leader, with one Primary Leader proposed, and supports a solo bot, one team, or multiple teams. The Leader serves as the point of contact, and users can communicate directly.
- R04 Define each bot or team once and reuse it across projects and threads. Keep membership and context separate. Scale workers by task.
- R05 MausBot-style group threads with replies, mentions, quotes, forks, attachments, multiple messages, and views for tasks, changes, artifacts, and members.
- R06 Claude Code/Codex through provider plugins, with multiple accounts and models, discovery by engine and account, native resume and compact when supported, and portable handoff.
- R07 Bots learn independently and create or update skills and personal, bot, and project memory, with evidence, versioning, evaluation, rollback, and policy.
- R08 Goal-driven adaptive execution. Users do not have to set a hard token budget for each task. Resolve blockers automatically, continue while making progress, prevent loops, and enforce quotas, cost limits, and permissions.
- R09 Local-first vault with isolation, encrypted sync, backup, and a resource registry. Bots access the vault through a gateway.
- R10 Dynamic marketplace for skills, bots, teams, workflows, providers, MCP, plugins, themes, templates, knowledge, policies, and bundles. Slack/GitHub/Sheets/PM Cockpit/Log Time/Artifact Studio are optional.
- R11 Permissions by bot, project, resource, and action. Sensitive external writes require approval. Shell or browser access cannot bypass permissions.
- R12 Native adaptive layout, resize/dock/split, file explorer/editor/viewer, multi-tab terminal, remote workbench.
- R13 Execution Inspector with progressive disclosure for tool I/O, timing, tokens, changes, traces, and redacted raw events.
- R14 Dynamic settings, account onboarding, scope and inheritance, effective configuration, and plugin contributions.
- R15 My Work/Inbox/Calendar, reminders and a durable scheduler, and integrations through plugins.
- R16 Self-development with an isolated development instance, diagnostics, UI automation, and approval for updates and rollbacks.
- R17 System health, process lifecycle, cleanup, cache, memory hygiene, archive, recovery, resource governor.

## MVP non-goals
Exclude a public marketplace, HA with multiple control planes, live process migration, cloud autoscaling, full IDE parity, full Office editing, distributed LLM inference, and training our own model weights. Universal provider or Claude Artifact compatibility is outside the commitment. A team is optional when a solo bot is sufficient.

## Success criteria
The user assigns a goal from a MacBook, the Leader delegates appropriately, and two nodes execute independently. Client disconnection does not interrupt execution. Results include tests and evidence, quotas and permissions are enforced, execution can resume or recover, and important data is preserved.
