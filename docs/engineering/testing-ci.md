# Testing and CI
Unit tests colocated `#[cfg(test)]`; integration tests per crate `tests/`; cross-crate E2E in explicit harness workspace member. Names `rejects_stale_lease`, `resumes_after_ui_disconnect`; arrange-act-assert, deterministic fake clock/provider/transport, temp dirs, no real credentials or network in default suite. Test invariants and failure paths, not implementation internals. Real provider/macOS hardware tests opt-in with authorized account and no spend expansion. Fixtures sanitized/versioned. Avoid sleep-based flaky assertions; use barriers/controlled time. Property tests for state transitions, scope and serialization; fuzz parsers where risk warrants. No arbitrary coverage target until baseline; critical security and lifecycle branches require explicit cases.

CI gates (commands to establish in M2; not claimed executable yet):
```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --doc --locked
cargo run -p xtask -- check-architecture
cargo run -p xtask -- check-ui-kit   # ADR-0017, self-test --inject PATH:CODE must exit 1
cargo deny check
```
Feature matrix explicit; `--all-features` only if compatible. Separate macOS native UI and Linux headless jobs, supported architectures verified. Security/dependency/license scans pinned tooling, review exceptions with expiry. CI no real tokens in PRs; release secrets protected. Build reproducibility, signed packages/checksums, migration smoke test, rollback evidence. Test remote two-node, partition, stale fencing, duplicate events, quota unknown, loop recovery, UI reconnect, PTY, cleanup safety. M8 soak/stress targets defined after baseline, record hardware and workload. Failed gate blocks merge; flaky test tracked, never silently ignored. Evidence command, commit, environment, exit status, report path, known limitations.
