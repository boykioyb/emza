# Emza P06 — Parallel workers and Git worktrees

POC M1-T11 runs two mock provider processes, one per Git worktree. Each test case creates a separate repository under `/tmp/emza-p06-*`. The test coordinates the two workers through readiness signals and stdin pipes, commits the two edits to separate branches, and merges them in a third worktree used for integration. The fixture repository's `main` can only fast-forward to the exact revision that just passed the tests.

```sh
cd poc/P06-worktrees
cargo test --locked -- --nocapture --test-threads=1
```

Requires Rust 1.99.1, `/usr/bin/git` and `/bin/sh`. The suite was verified with Apple Git 2.54.0 on macOS arm64. You can add `--offline` before `--` if the Cargo cache already contains the dependencies. Each command runs in the fixture environment with system and user Git configuration disabled, hooks off, and a mock commit identity. The three cases cover a clean merge, a same-line conflict, and a clean merge that introduces a regression, in that order. After each case, Git removes the worktrees using `git worktree remove`, and the harness closes the fixture directory.

[P06 results and verification commands](../../docs/poc/results/P06.md)
