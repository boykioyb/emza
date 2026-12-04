# Shared agent rules
Applies to Claude, Codex and every agent. Read CLAUDE.md and docs/delivery/milestones.md. Do not change goals or acceptance criteria on your own. Every task has a scope, output, evidence, dependencies and stop conditions. Use a separate worktree when working in parallel; do not overwrite other people's changes. Do not raise your own permissions or spend, or change policy. Do not put secrets into context. Prefer deterministic tools, minimal context and structured reports. Keep history, checkpoints and audit trails intact. Every change is tested and reviewed; update STATUS.md.

## Engineering contract
Follow docs/engineering/README.md and all applicable standards. No forbidden dependency edges, unbounded execution, secret leakage, or unverified completion. Run relevant CI gates; report actual results. Follow repository-layout.md and review-checklist.md. Do not scaffold future milestones unnecessarily.
