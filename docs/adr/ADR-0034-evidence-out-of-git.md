# ADR-0034: Raw evidence is not committed

- **Status:** accepted (owner, 2026-12-04)
- **Owner:** TL · decided by: owner
- **Date:** 2026-12-04
- **Related:** [ADR-0028](ADR-0028-features-first-then-tests.md), `docs/engineering/git-delivery.md`, `docs/engineering/testing-ci.md`

## Context
- Raw evidence (build and test logs, screenshots, accessibility dumps, helper scripts) was committed under `docs/delivery/runs/<milestone>/evidence/` and `poc/<poc>/evidence/`.
- At the time of this decision it was 1743 files and about 179 MB, roughly 95% of the tracked bytes (632 PNG, 523 TXT, 388 LOG).
- The logs embed machine-specific paths and tool output; they are noisy in review and in diffs, and they grow with every run.
- The facts a reviewer needs (command, exit code, counts, verdict) are already written in `STATUS.md`, `review.md`, `test-checklist.md` and the POC results.

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Stop committing raw evidence**; keep the results in the delivery docs | Small, readable repo; no machine paths in history going forward | The raw files are only in git history before this change |
| B | Archive evidence per milestone as a release asset | Raw files stay downloadable | Extra release step; docs point outside the repo |
| C | Git LFS for images | Keeps the layout | Text logs still committed; LFS quota and tooling |

## Decision
1. Option A. `docs/delivery/runs/**/evidence/` and `poc/**/evidence/` are git-ignored and removed from the tree.
2. Delivery docs keep what proves a result: the exact command, exit code, environment, counts and verdict. A doc may cite an evidence path as plain text; it is not a link.
3. Raw evidence stays on the machine that produced it. A reviewer who needs it asks the author or reruns the command.
4. Files committed before this change remain in git history; recover one with `git log --diff-filter=D -- <path>` then `git show <commit>^:<path>`. History is not rewritten.

## Consequences
- The rule "keep history, checkpoints and audit" (`AGENTS.md`) is met by the delivery docs and git history, not by raw files in the tree.
- Scripts that write evidence (`poc/P11-multinode/scripts/run-local.sh`, `poc/P16-browser/run.py --evidence`) keep working; their output is ignored.
- References in docs that used to be links to evidence are now inline paths.
