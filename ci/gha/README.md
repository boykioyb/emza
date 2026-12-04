# CI workflow (written, NOT enabled) — M2-R2-50

`ci.yml` is a GitHub Actions workflow kept here on purpose: GitHub only runs files under `.github/workflows/`, so nothing runs today. The repo has no remote; creating one, choosing a runner and setting branch protection are BLOCKED-USER (R2-52, plan 5.6).

## Jobs
- `macos-ui`: runs `scripts/ci-local.sh` unchanged (fmt, check, clippy, test, doctest, architecture + self-test, kit guard + self-test, dependency graph + self-test, cargo-deny). Network is enabled in CI (`CARGO_NET_OFFLINE=false`).
- `linux-headless`: fmt, check, clippy, test, architecture, deny for the workspace minus `emza-desktop` and `emza-design-system`. **Unknown** whether this builds on Linux (Rune/winit/wgpu libraries are excluded, but OS-specific code in transport and plugin-host is unverified). R2-51 would settle it; do not make this job a required check before then.

## Not done yet (marked `TODO(pin)` in the file)
- Actions are referenced by tag (`actions/checkout@v4`, `actions/cache@v4`), not by commit SHA, because no network was available to look up SHAs. Replace each with the full 40-char SHA of the checked upstream release before enabling.
- `cargo install cargo-deny` is unpinned; pin a version.
- The macOS runner label (`macos-latest`) is an assumption; GitHub's pricing page does not list arm64 labels.
- `scripts/check-ci-parity.sh` (auto-compare of ci-local gates against the workflow) is listed in break-task R2-50 but not written here; the two job lists were matched by hand.

## Enabling (owner, after deciding Q3)
1. Create the remote and decide public or private, cost cap, GitHub-hosted or self-hosted runner.
2. Resolve every `TODO(pin)`.
3. `mkdir -p .github/workflows && cp ci/gha/ci.yml .github/workflows/ci.yml`, commit, push.
4. Add branch protection requiring `macos-ui` (and `linux-headless` once R2-51 passes).
5. Self-test: push a commit that breaks fmt and confirm the merge is blocked.

Security notes: `permissions: contents: read`, no `pull_request_target`, no secrets, `persist-credentials: false`. A self-hosted runner would execute PR code on the owner's machine; do not use one for untrusted forks.
