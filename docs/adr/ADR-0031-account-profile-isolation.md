# ADR-0031: Accounts, profiles and isolation

- **Status:** proposed (awaiting the owner; the Q1, Q3, Q7 defaults from `docs/delivery/runs/M3/plan.md` section 10.2 apply while the owner has not answered: do not run logged-in CLIs; users run login themselves in Terminal; removing an account does not delete its profile). The env, profile and egress parts **need Security approval** (break-task M3-T01). No code follows this ADR yet.
- **Owner:** TL; security part: Security · decided by: owner, through the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 4, 5.3, 8.1 (G3-3, G3-5), 10.1 (R4 to R6, R11); `docs/poc/results/P02.md`, `P03.md`, `P04.md`; `docs/architecture/threat-model.md`; tasks M3-T03, T04, T10 in `break-task.md`.
- **Related:** [ADR-0002](ADR-0002-provider-protocol-auth-model-quota.md) (decision 3: env allowlist), [ADR-0003](ADR-0003-macos-sandbox-headless-keychain-browser.md) (decision 4: LaunchAgent), [ADR-0010](ADR-0010-encryption-key-management.md), [ADR-0013](ADR-0013-cloud-cost-account-terms.md) (subscription-only, pooling off, egress), [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0030](ADR-0030-sdk-additive-extension.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Unchanged:** plugin-host's static `ALLOWED_ENV` (`PATH, LANG, LC_ALL, LC_CTYPE, TZ, TMPDIR, EMZA_CHANNEL, EMZA_MOCK_SCENARIO`); plugin-host's "secrets never go through env" rule; no copying of credentials between accounts (`providers-context.md`).

## Context
- Today there is no account concept in code or DB (schemas v1 to v5 have no account table). Plugin-host does not pass `HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME` (`crates/plugin-host/src/env.rs`). P04 only isolates with fake secrets.
- Account isolation needs the host to **inject** variables per account, not inherit them from the daemon.
- Basis (O = real observation, D = documentation, U = Unknown):
  - Claude: setting `CLAUDE_CONFIG_DIR` makes `claude auth status` report `loggedIn:false` even when the machine has a real login (O, at the error level). Whether real credentials live in the Keychain or in a file per config dir: **U**. `--bare` drops OAuth and the keychain, API key only (against policy); `ANTHROPIC_API_KEY` in the env is always used in `-p` if present (D, ADR-0002 risks 1, 2).
  - Codex: `CODEX_HOME` isolates the auth store file, `--strict-config` turns analytics off, `auth.json` absent before and after with a fake account (O). Real account: **U**.
  - Egress when not logged in: Claude only `api.anthropic.com:443`, and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` brings the CONNECT count from 4 to 0 (O, P02-F01); Codex `chatgpt.com:443`, `github.com:443`, both 403 while RPC still works (O, P03-F01). Egress when logged in: **U**.
- The in-app login flow is **U** for both CLIs (plan section 4.3).

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **The account is a reference record**; the profile dir is owned by Emza, 0700; the host injects variables per spawn, with fixed names; users run login themselves in Terminal | No credentials in the DB; the static allowlist is unchanged; no need to know the CLIs' login commands | Users must run one command by hand; the Keychain is still U |
| B | Emza runs login for the user inside the app | Seamless experience | Both CLIs' login commands are U; may touch credentials and the browser; beyond M3 scope |
| C | Store account tokens in the vault or DB and inject them through env | Highly automated | Contradicts "secrets never go through env" and ADR-0002 decision 3; widens the secret exposure surface |
| D | Use the user's default profile (`~/.claude`, `~/.codex`) | No need to log in again | No isolation; two "accounts" share credentials; contradicts G3-3 |

## Decision
Choose **A**.
1. **The `account` table holds only references and state:** id, provider, label, mode (`subscription` | `api_key`), `profile_ref` (a **relative** path), status, last check time, creation time, version. **No column holds tokens, API keys or credential content**; a table structure test asserts this. The `account_model` table keeps discovered models (source, time, entitlement, cost notes).
2. **Profile dir `0700`** at `<data>/accounts/<id>/{config,home}`, created by the daemon. Injected paths must be under the data directory, be real 0700 directories, and have no symlink escaping outside.
3. **Env injection per spawn, a fixed list of names.** `SpawnSpec` accepts a named injection array: `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, and `HOME`/`TMPDIR` pointing into the profile **only if** experiments show the CLI needs them (U, chosen in M3-T12/T13 and recorded in the evidence). Names outside the list are rejected. The static `ALLOWED_ENV` is unchanged. Two spawns for different accounts have different envs; cwd does not mix.
4. **Never in the env:** `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, any `*_TOKEN`, `*_KEY`, arbitrary `HTTP(S)_PROXY` (ADR-0002 decision 3, ADR-0013). The adapter checks the env itself before spawning the CLI (R6). Negative tests in M3-T43.
5. **Cost mode.** An account is `subscription` or `api_key`. **M3 default: subscription only.** `api_key` only when the owner grants an explicit budget for that account (ADR-0013 item 3, `USER-accounts-spend`). Without a grant, an `api_key` account cannot be created.
6. **`CLAUDE_CODE_OAUTH_TOKEN` is not supported** (the token produced by `claude setup-token`) in M3: passing a token through env contradicts "secrets never go through env". Recorded as **Unknown** whether a safer alternative exists; reopened with another ADR if the owner wants it.
7. **Login (Q3 default).** The app does **not** log in by itself. Onboarding creates the account (profile dir), shows exactly **one command** for the user to run in Terminal with variables pointing at the profile, then a "Check again" button calls the observed command (`claude auth status`; Codex `account/read`). Step 1 of M3-T12 and M3-T13 runs `claude auth --help` and `codex login --help` (no account needed, no cost) to record the real login commands in the evidence **before** writing the instruction text.
8. **Removing an account** drops the record and **does not delete the profile dir**: it is marked orphaned. Deleting the directory is a separate confirmed action (outside this ADR). An `audit_event` (R2-02) is written when an account is created, linked or removed; if R2-02 is not merged yet, a structured log with a code is written and append-only audit is **not** claimed.
9. **`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` is a candidate**, enabled by default only after re-measuring in the BLOCKED-USER run (its effect on real inference is U). Egress allowlist per ADR-0013; M3 has no mandatory egress proxy.
10. **Remaining boundary, stated plainly.** Plugins run with the **same uid** as the daemon, so 0700 permissions do **not** stop a malicious process from reading another account's profile if it can guess the path. Strong isolation needs an OS sandbox (P08, Unknown). M3's isolation tests prove **env and cwd do not mix**; they do not prove sandboxing or Keychain isolation.
11. **Keychain.** Behaviour per config dir with a real login is **U** (P04 only used a temporary Keychain with a fake secret). Keychain isolation is not claimed; the UI warns. Codex's file auth store is preferred (P03). ADR-0003 decision 4 (LaunchAgent in the user session) is unchanged; M3 only runs on the owner's MacBook.

## Consequences
- **Code:** M3-T03 (plugin-host env), M3-T04 (migration + `AccountRepository`), M3-T10 (account service), M3-T09 (redacting profile paths and account ids).
- **Migration:** adds `account` and `account_model` (M3-T04), v11 onwards, number assigned at merge; with `persistence.md` tests (fresh install, upgrade from the previous step, newer DB refused, interrupted midway) in the same commit. A later merge keeps the preceding number.
- **Wire:** new account commands in M3-T11 with round-trip fixtures in the same commit.
- **Docs:** `docs/engineering/plugin-conventions.md` records the deliberate exception of the injection array (M3-T03).
- **Tests:** G3-3 on P04-style sentinels (two accounts of the same provider do not mix env, cwd or profile); G3-5 sentinels in the account dir and fake stderr.
- **Non-goals:** in-app login; account pooling or routing; storing secrets; deleting profiles; OS sandboxing; a mandatory egress proxy.

## Rollback
Removing the injection array from `SpawnSpec` and reverting M3-T10 returns plugin-host to the static allowlist. The `account` table can stay (it holds no secrets). Rollback does not delete profile dirs; users delete them if they want.

## Unknown
- The real login commands of `claude auth` and `codex login`; whether separate `HOME`/`TMPDIR` are needed.
- Whether real Claude credentials live in the Keychain or in a file per `CLAUDE_CONFIG_DIR`; whether two accounts are truly separate (R4, `P04.real`).
- Egress of both CLIs when logged in; the effect of `DISABLE_NONESSENTIAL_TRAFFIC` on real inference.
- A safer alternative to `CLAUDE_CODE_OAUTH_TOKEN` for long-lived tokens (if any).
- Whether `--max-budget-usd` applies to subscription logins.
- OS sandbox (P08) and ADR-0003: not closed; ADR-0002, 0003, 0013 are still `proposed`.
- How `codex login --help` and `account/login/start` behave with a separate `CODEX_HOME`.
