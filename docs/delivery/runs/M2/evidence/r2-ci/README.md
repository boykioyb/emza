# Evidence: CI chain (R2-50, R2-53; R2-51 and R2-52 blocked)

Base 861a708, branch `m2/r2-ci`.

## R2-50 — workflow written, not enabled: DONE with open TODOs
- `ci/gha/ci.yml` and `ci/gha/README.md`. Outside `.github/`, so it never runs.
- Check: `yaml.safe_load` parses it; jobs `macos-ui`, `linux-headless`. Exit 0.
- Open: actions pinned by tag, not SHA (`TODO(pin)`, no network); `cargo-deny` version unpinned; macOS runner label unverified; `scripts/check-ci-parity.sh` not written. The workflow has never executed anywhere (no remote), so its correctness on GitHub is Unknown.
- Linux headless buildability: Unknown.

## R2-53 — temporary local merge gate: DONE, limits below
- `scripts/merge-gate.sh [--dry-run]`, `scripts/git-hooks/pre-merge-commit`; `scripts/install-hooks.sh` already copies every file in `scripts/git-hooks/`, so it installs the new hook (not run here, nothing was installed into `.git/hooks`).
- Log: `docs/delivery/runs/M2/evidence/merge-gate/merge-<HEAD>+<MERGE_HEAD>-tree-<tree>.log`. The merge commit does not exist during `pre-merge-commit`, so its hash cannot be in the log; the log holds both parents and the tree hash, and the integrator records `git log -1` after committing.
- Tests run: `bash -n` on both scripts exit 0; `--dry-run` exit 0 (log to a temp dir, marked DRY-RUN); `EMZA_MERGE_GATE_FORCE_FAIL=1` exit 1 with log. Real `ci-local` run through the gate and a real merge blocked by the hook were NOT exercised (the brief forbids running ci-local); the hook is untested inside an actual merge.
- Setup: `scripts/install-hooks.sh`, then `git config merge.ff false`.
- Known limits (plan 5.6):
  - `pre-merge-commit` does not run on fast-forward merges (hence `merge.ff=false`).
  - It does not run when a merge stops on conflicts and is finished with `git commit` (the `pre-commit`/`commit-msg` path applies instead); run `scripts/merge-gate.sh` by hand before that commit.
  - `--no-verify` skips the hook: that is a gate bypass.
  - Hooks are per clone and unversioned in effect; the shared-branch check stays in `pre-push`.
  - This is not independent CI.

## R2-51 — BLOCKED-USER (not attempted)
Waiting for owner decision Q13: permission to pull a Linux container image (network egress, third-party code; Security must approve per ADR-0016 #4) and the OrbStack/Docker licence question. Until then Linux buildability stays Unknown.

## R2-52 — BLOCKED-USER (not attempted)
Waiting for owner decision Q3: where the repo lives, public or private, monthly cost cap, GitHub-hosted vs self-hosted runner (security risk of running PR code on the Mac mini). No remote, runner or branch protection was created.
