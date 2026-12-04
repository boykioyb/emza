# emza-providers-claude-code

- **Purpose:** first-party provider package for the Claude Code CLI (M3-T12). A process that speaks the Emza SDK (`emza-sdk`) over stdio; one `claude -p` process per turn.
- **Run:** `emza-providers-claude-code --claude-bin /abs/path/claude [--models id1,id2]`. The host does not pass `EMZA_CLAUDE_BIN` or `EMZA_CLAUDE_MODELS` (not in its env allowlist), so the arguments are the normal route; the environment variables are for running it by hand. Exit codes: 0 ok / 64 bad arguments / 70 internal.
- **Per turn:** `claude -p --output-format stream-json --verbose --include-partial-messages --setting-sources user --settings '{"disableAllHooks":true}' --strict-mcp-config [--model M] [--resume S] -- <prompt>`. Never `--bare`. Interrupt is SIGINT, then SIGKILL after 5 s.
- **Environment of the CLI:** `PATH LANG LC_ALL LC_CTYPE TZ TMPDIR CLAUDE_CONFIG_DIR` only. No `HOME`. Without an absolute `CLAUDE_CONFIG_DIR` the run is refused (`E_NO_ACCOUNT_PROFILE`): the CLI would otherwise use the person's own login. A credential-like name in this process's environment (`ANTHROPIC_*`, `*_KEY`, `*_TOKEN`, `*_SECRET`, `*_PASSWORD`, `*_PROXY`) refuses the run (`E_FORBIDDEN_ENV`).
- **Capabilities:** interrupt supported; usage supported (source `Estimate`); steer, queue, attachments unsupported; resume, compact, quota, model discovery unknown. `ReadAccount` is `unsupported` (sign-in checks are M3-T10, `claude auth status`). `ListModels` returns only the configured models with `entitlement: "unknown"`.
- **Flags:** `fixtures/help/help.txt` is `claude --help` of 2.1.322 and the only source; `tests/flags.rs` checks every emitted flag against it.
- **Allowed deps:** internal: sdk only. No network, no credentials; tests use fixtures and a fake shell binary.
- **Tests:** `cargo test -p emza-providers-claude-code --locked --offline`.
