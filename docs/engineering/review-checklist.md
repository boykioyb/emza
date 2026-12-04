# Definition of Done / review gate
- [ ] Goal, task ID, acceptance and non-goals linked; no unauthorized scope expansion.
- [ ] Correct crate/module, dependency graph valid, no duplicated local/remote logic.
- [ ] Typed invariants, error mapping, cancellation, bounded resources and retry.
- [ ] Authorization at boundary; cross-vault/node isolation; no secret/log leak; external effects reconciled.
- [ ] Database constraints/indexes/transactions/migrations and rollback reviewed where relevant.
- [ ] Protocol compatibility, idempotency, replay and stale lease tests where relevant.
- [ ] UI design tokens, responsive layout, accessibility, loading/error/offline states where relevant.
- [ ] The UI uses Rune kit components via `emza_design_system::kit` (ADR-0017). Use kit controls, overlays, inputs, tabs, and lists where available. Each custom component has a `GAP-NN` entry in `docs/ui/rune-kit-gap-audit.md` and a `// kit-gap:` marker. The `check-ui-kit` baseline can only decrease. A UI slice includes a composite image [current | after | kit demo].
- [ ] Plugin contracts, capabilities, versions and uninstall behavior where relevant.
- [ ] Unit/integration/negative tests and CI gates pass; real POC evidence for capability claims.
- [ ] Performance measured for hot paths; no unbounded queue/cache/process; cleanup protects active references.
- [ ] Documentation, ADR, STATUS, changelog and evidence updated; known limitations explicit.
- [ ] Reviewer checks requirement coverage and regression; no unresolved critical issue.

N/A requires reason. No fabricated test results. A task can be submitted but not accepted until verification. Security blockers cannot be waived by agent. Review report: verdict PASS/FAIL/BLOCKED, findings severity + file:line + evidence + impact + fix, test results, residual risk, next action. Do not rewrite entire solution merely for stylistic preference.
