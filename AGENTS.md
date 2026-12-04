# Shared agent rules
These rules apply to Claude, Codex, and all agents. Read CLAUDE.md and docs/delivery/milestones.md. Do not change goals or acceptance criteria on your own. Every task must define its scope, output, evidence, dependencies, and stop conditions. Use separate worktrees for parallel work and avoid overwriting others' changes. Do not escalate privileges, increase costs, or change policies on your own. Keep secrets out of context. Prefer deterministic tools, minimal context, and structured reporting. Preserve history, checkpoints, and audit records. Test and review every change, and update STATUS.md.

## Engineering contract
Follow docs/engineering/README.md and all applicable standards. No forbidden dependency edges, unbounded execution, secret leakage, or unverified completion. Run relevant CI gates; report actual results. Follow repository-layout.md and review-checklist.md. Do not scaffold future milestones unnecessarily.
