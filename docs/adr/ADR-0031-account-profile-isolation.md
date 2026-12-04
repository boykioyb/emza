# ADR-0031: Accounts, profiles, and isolation

- **Status:** proposed (pending the owner; until the owner answers, defaults Q1, Q3, and Q7 in `docs/delivery/runs/M3/plan.md` section 10.2 apply: do not run authenticated CLIs, have users sign in from Terminal, and keep profiles when removing accounts). The env, profile, and egress design **requires Security review** (break-task M3-T01). Implementation under this ADR has yet to begin.
- **Owner:** TL; security portion: Security · decision maker: owner, via the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 4, 5.3, 8.1 (G3-3, G3-5), 10.1 (R4 through R6, R11); `docs/poc/results/P02.md`, `P03.md`, `P04.md`; `docs/architecture/threat-model.md`; tasks M3-T03, T04, T10 in `break-task.md`.
- **Related:** [ADR-0002](ADR-0002-provider-protocol-auth-model-quota.md) (decision 3: env allowlist), [ADR-0003](ADR-0003-macos-sandbox-headless-keychain-browser.md) (decision 4: LaunchAgent), [ADR-0010](ADR-0010-encryption-key-management.md), [ADR-0013](ADR-0013-cloud-cost-account-terms.md) (subscription-only, pooling disabled, egress), [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0030](ADR-0030-sdk-additive-extension.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Existing constraints:** plugin-host's static `ALLOWED_ENV` (`PATH, LANG, LC_ALL, LC_CTYPE, TZ, TMPDIR, EMZA_CHANNEL, EMZA_MOCK_SCENARIO`); plugin-host's rule "secrets do not pass through env"; the prohibition on copying credentials between accounts (`providers-context.md`).

## Context
- The code and DB currently have no account concept (schemas v1 through v5 have no account table). Plugin-host does not allow `HOME`, `CLAUDE_CONFIG_DIR`, or `CODEX_HOME` (`crates/plugin-host/src/env.rs`). P04 only tested isolation with fake secrets.
- Account isolation requires the host to **inject** variables per account without inheriting them from the daemon.
- Evidence (O = observed, D = documentation, U = Unknown):
  - Claude: with `CLAUDE_CONFIG_DIR` set, `claude auth status` returned `loggedIn:false` despite a real login on the machine (O, failure case). Whether real credentials are in Keychain or in files per config directory is **U**. `--bare` bypasses OAuth and Keychain and only uses an API key (against policy). In `-p` mode, `ANTHROPIC_API_KEY` is always used if present in env (D, ADR-0002 risks 1 and 2).
  - Codex: `CODEX_HOME` isolates the auth store file, `--strict-config` disables analytics, and `auth.json` was absent both before and after work on a fake account (O). Real accounts: **U**.
  - Unauthenticated egress: Claude reached only `api.anthropic.com:443`, and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` cut CONNECT requests from 4 to 0 (O, P02-F01). Codex reached `chatgpt.com:443` and `github.com:443`. Both returned 403 and RPC still behaved correctly (O, P03-F01). Authenticated egress: **U**.
- The in-app login flow is **U** for both CLIs (plan section 4.3).

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Accounts are reference records**. Emza owns the 0700 profile directory. The host injects fixed variable names on each spawn. Users sign in through Terminal | Keeps credentials out of the DB, preserves the static allowlist, and does not depend on knowing the CLI sign-in command | Users must run a command manually. Keychain remains U |
| B | Emza runs sign-in from the app | Seamless experience | Sign-in commands for both CLIs are U, it may involve credentials and the browser, and it exceeds M3 scope |
| C | Store account tokens in the vault or DB and inject them through env | High degree of automation | Violates the rule against secrets in env and ADR-0002 decision 3 and increases the risk of secret exposure |
| D | Use the user's default profiles (`~/.claude`, `~/.codex`) | No need to sign in again | No isolation, two "accounts" share credentials, and it violates G3-3 |

## Decision
Choose **A**.
1. **The `account` table stores only references and state:** ID, provider, label, mode (`subscription` | `api_key`), `profile_ref` (**relative** path), status, last checked time, creation time, and version. **No column stores tokens, API keys, or credential contents**. A schema test asserts this. The `account_model` table stores discovered models (source, timestamp, entitlement, and cost notes).
2. **A `0700` profile directory** at `<data>/accounts/<id>/{config,home}`, created by the daemon. Injected paths must resolve to real 0700 directories under the data directory, with no symlinks escaping it.
3. **Inject env per spawn, from a fixed list of names.** `SpawnSpec` accepts named injections for `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, and `HOME`/`TMPDIR` pointing at the profile **only if** testing shows that the CLI needs them (U, decide in M3-T12/T13 and record in the evidence). Reject names outside the list. Keep the static `ALLOWED_ENV`. Spawns for different accounts receive different env values and keep their working directories separate.
4. **Never put these in env:** `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, any `*_TOKEN` or `*_KEY`, or arbitrary `HTTP(S)_PROXY` (ADR-0002 decision 3, ADR-0013). The adapter checks env before spawning the CLI (R6). Negative tests are in M3-T43.
5. **Spending mode.** An account is either `subscription` or `api_key`. **M3 default: subscription only.** `api_key` requires the owner to explicitly allocate a budget to that account (ADR-0013 section 3, `USER-accounts-spend`). Without a budget, an `api_key` account cannot be created.
6. **M3 does not support `CLAUDE_CODE_OAUTH_TOKEN`** (the token generated by `claude setup-token`) because putting a token in env violates the rule against secrets in env. Record safer alternatives as **Unknown** and revisit in another ADR if the owner requests it.
7. **Sign-in (default for Q3).** The app does **not** run sign-in itself. Onboarding creates the account (profile directory), shows exactly **one command** for the user to run in Terminal with variables pointing to the profile, and then lets the user select "Check again" to call a command that was observed (`claude auth status`; Codex `account/read`). Step 1 of M3-T12 and M3-T13 is to run `claude auth --help` and `codex login --help` (no account required and no cost) and capture the actual sign-in commands in evidence **before** writing the instructions.
8. **Removing an account** removes the record and **keeps the profile directory**, marking it orphaned. Deleting the directory is a separate action requiring confirmation (outside this ADR's scope). Write an `audit_event` (R2-02) when creating, linking, or removing an account. If R2-02 has not merged, write a structured log with a code and **do not** claim append-only auditing.
9. **`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` is a candidate.** Enable it by default only after measuring again in the BLOCKED-USER run (the effect on real inference is U). The egress allowlist follows ADR-0013. M3 has no mandatory egress proxy.
10. **Remaining isolation limits.** The plugin runs as the **same UID** as the daemon, so 0700 permissions **cannot** stop a malicious process from reading another account's profile if it guesses the path. Strong isolation requires an OS sandbox (P08, Unknown). M3 isolation tests demonstrate **separate env and working directories**. OS sandbox and Keychain isolation remain unproven.
11. **Keychain.** Behavior per config directory with a real login is **U** (P04 used only a temporary Keychain with fake secrets). The UI warns that Keychain isolation is unverified. Prefer the Codex file auth store (P03). ADR-0003 decision 4 (LaunchAgent in a user session) still applies. M3 runs only on the owner's MacBook.

## Consequences
- **Code:** M3-T03 (plugin-host env), M3-T04 (migration + `AccountRepository`), M3-T10 (account service), M3-T09 (redact profile paths and account IDs).
- **Migration:** add `account` and `account_model` (M3-T04), from v11 onward, with the number assigned at merge time and the `persistence.md` tests (fresh install, upgrade from the preceding step, reject a newer DB, interrupt midway) in the same commit. Merge after the task holding the previous number.
- **Wire:** new account commands in M3-T11 include round-trip fixtures in the same commit.
- **Documentation:** `docs/engineering/plugin-conventions.md` records the deliberate exception for the injection list (M3-T03).
- **Tests:** G3-3 uses P04-style sentinels (two accounts for the same provider keep env, cwd, and profiles separate). G3-5 uses sentinels in an account directory and fake stderr.
- **Non-goals:** in-app login; account pooling or routing; storing secrets; deleting profiles; OS sandboxing; mandatory egress proxy.

## Rollback
Remove the injection list from `SpawnSpec` and revert M3-T10 to return plugin-host to the static allowlist. The `account` table can stay because it contains no secrets. Rollback leaves profile directories in place. Users can remove them manually.

## Unknowns
- The actual sign-in commands for `claude auth` and `codex login`, and whether separate `HOME`/`TMPDIR` are needed.
- Whether real Claude credentials live in Keychain or in files per `CLAUDE_CONFIG_DIR`, and whether accounts are actually isolated (R4, `P04.real`).
- Egress for both CLIs after sign-in and the effect of `DISABLE_NONESSENTIAL_TRAFFIC` on real inference.
- Whether there is a safer alternative to `CLAUDE_CODE_OAUTH_TOKEN` for long-lived tokens.
- Whether `--max-budget-usd` applies to subscription sign-in.
- OS sandboxing (P08) and ADR-0003 remain open. ADR-0002, 0003, and 0013 are still `proposed`.
- How `codex login --help` and `account/login/start` behave with a separate `CODEX_HOME`.
