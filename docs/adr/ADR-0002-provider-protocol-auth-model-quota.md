# ADR-0002: Provider protocol, auth, model discovery, quota and compact (Claude Code, Codex)

- **Status:** proposed · needs-POC (P02, P03, P04, P05)
- **Owner:** TL · proposed POC executor: Dev-1 (Backend integration) · Related: ADR-0003 (sandbox), ADR-0013 (account terms/cost)
- **Sources:** decisions.md (open ADR #2), R06, R08, `docs/architecture/providers-context.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closed before M3 (real provider end-to-end); the quota part in M4

## Context
Providers are plugins (`packages/providers/{claude-code,codex}`) following a contract: auth, profile isolation, model discovery, start/resume/stream/interrupt/compact/fork, tool approval, usage/quota, health, normalized events; unsupported operations must be shown clearly. No TUI parsing, no hardcoded models, no silent expensive fallback.

Upstream facts (from docs + `--help` + locally generated schemas, **not run with a real account**):

**Claude Code** — local `claude --version` = `2.1.322`; code.claude.com docs checked 2026-12-01. Latest upstream at check time: npm latest `2.1.333`, dist-tag `stable` `2.1.330` (per `version-candidates.md` §6) → P02 must pin a version and record fixtures for it.
| Capability | Status | Notes |
|---|---|---|
| Headless stream | Yes | `-p --output-format stream-json`, `--input-format stream-json`, `--include-partial-messages` |
| Session metadata | Yes | `system/init` event (model, tools, MCP servers, plugins) |
| Resume / fork | Yes | `--resume <session-id>`, `--continue`, `--fork-session` |
| Interrupt | Yes, conditional | SIGINT ends the turn; SIGTERM → exit 143, an unfinished turn has no result; `CLAUDE_CODE_RESUME_INTERRUPTED_TURN=1` |
| Retry/errors | Yes | `system/api_retry` event with `error` including `rate_limit`, `billing_error`, `authentication_failed`, … |
| Cost | Estimated | `total_cost_usd` is a client-side estimate and may differ from the bill |
| Model discovery | **UNKNOWN** | No machine-readable API found; only `--model` |
| Remaining quota | **UNKNOWN** | No headless endpoint for reading quota found |
| Headless compact | **UNKNOWN** | Dev-7: the headless documentation does not describe it |
| Multi-account | Yes (isolation not checked) | `CLAUDE_CONFIG_DIR` (settings, session history, plugins); where credentials live per config dir → P04 |
| Headless auth | Yes | `CLAUDE_CODE_OAUTH_TOKEN` (from `claude setup-token`) takes priority over the keychain |

Risks found in the docs:
1. In `-p`, `ANTHROPIC_API_KEY` **is always used if present in the env**, replacing the subscription → risk of unintended API spend. The adapter must spawn with an env allowlist.
2. `--bare` drops hooks/plugins/MCP/CLAUDE.md but **does not read OAuth/keychain** → API key only (usage-billed), contradicting the subscription-only policy.
3. Without `--bare`, `-p` **runs hooks in the project's `.claude/settings.json` and connects to servers in `.mcp.json` without asking**, even in untrusted folders → a malicious repo can run commands on the node. Candidate mitigations: `--setting-sources`, `--strict-mcp-config`, `--settings`; must be checked in P02/P08.

**Codex** — local `codex-cli 0.167.0`. Latest upstream at check time: npm `0.172.0` (per `version-candidates.md` §6). The method list below is generated from 0.167.0; it may differ in 0.172.0 → P03 regenerates the schema with the pinned version.
| Capability | Status | Notes |
|---|---|---|
| App-server | Yes, **experimental** | `codex app-server` is marked "[experimental]" in `--help`; some features need `initialize.capabilities.experimentalApi` |
| Transport | Yes | stdio JSON-RPC; the docs mention a "WebSocket mode" |
| Machine-readable contract | Yes | `codex app-server generate-json-schema --out <dir>` generates the schema (`v1`, `v2` directories), 106 client methods |
| Initialize / model list | Yes | `initialize`, `model/list`, `modelProvider/capabilities/read` |
| Thread/turn | Yes | `thread/start`, `thread/resume`, `thread/fork`, `thread/compact/start`, `turn/start`, `turn/interrupt`, `turn/steer` |
| Account (auth) | Yes | `account/read`, `account/login/start` |
| (1) Read quota, no side effects | Yes | `account/rateLimits/read` (rate limits + a `rateLimitResetCredits` list), `account/usage/read` → **allowed** |
| (2) Consume an earned reset | Yes, **side effect** | `account/rateLimitResetCredit/consume`: params `idempotencyKey` (required), `creditId` (optional); outcomes `reset` / `nothingToReset` / `noCredit` / `alreadyRedeemed`. Consumes a granted rate limit reset (with `expiresAt`), non-refundable. Upstream does not say whether it is billed → billing **UNKNOWN**. **Denied by default** |
| (3) Email the workspace owner | Yes, **side effect** | `account/sendAddCreditsNudgeEmail`: params `creditType` = `credits` / `usage_limit`; status `sent` / `cooldown_active`. Asks ChatGPT to email the workspace owner when credits run out or a usage limit is hit, i.e. external contact on the user's behalf. Upstream does not say whether it is billed → billing **UNKNOWN**. **Denied by default** |
| Multi-account | Yes (isolation not checked) | `CODEX_HOME` (config.toml, profiles, log, sqlite_home) → P04 |

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Claude: a long-lived bidirectional stream-json `claude -p` process per session; Codex: `codex app-server` stdio JSON-RPC | Uses the official machine-readable interfaces; streaming; native resume | Codex app-server is experimental; Claude lacks model/quota APIs |
| B | Call the Anthropic/OpenAI HTTP APIs directly (API provider) | Stable, standard usage | Does not use CLI subscriptions; loses the CLI's tool/agent loop; against R06's direction |
| C | Agent SDK (TypeScript/Python) as a bridge | Higher-level API | Adds a Node/Python runtime to the core — contradicts R01 (external CLIs only) |
| D | Drive the TUI through a PTY | No API dependency | Forbidden (no TUI parsing), fragile |

## Trade-offs
A stays true to R06 and "external CLIs are allowed", at the cost of pinning CLI versions per node with per-version contract tests. B could become a separate provider plugin later (API provider) but does not replace A.

## Proposed decision
1. Choose **A**. Each provider plugin declares a three-state capability map `supported | unsupported | unknown` per operation; the core treats `unknown` as `unsupported` for operations affecting cost/safety.
2. Pin CLI versions per node; each version has fixtures: Codex = the schema generated by `generate-json-schema` + sample transcripts; Claude = sample event streams (redacted). A CLI version change → contract tests rerun before enabling.
3. Spawn with a **clean env + allowlist**: only the per-account `CLAUDE_CONFIG_DIR`/`CODEX_HOME` and necessary variables; `ANTHROPIC_API_KEY`, `OPENAI_API_KEY` removed unless the account is declared an API-key account and policy allows paying.
4. Claude: block self-running repo content (hooks, `.mcp.json`) with explicit setting-sources/strict MCP/settings; if P02 shows it cannot be blocked while still using the subscription → run Claude only inside the ADR-0003 sandbox, recording a blocker.
5. Models: Codex uses `model/list`; Claude uses a user-configured list labelled `entitlement unknown` until a supported API exists.
6. Usage/quota: Codex = measured (after `P05.real` confirms the semantics); Claude = estimated + quota unknown. Strict fail-closed policy (ADR-0013 is the authoritative source): group (1) allowed; groups (2) and (3) denied by default because they have side effects, not because they are known to be billed. Real quota and zero spend stay UNKNOWN until there is real evidence.
7. Compact: Codex `thread/compact/start`; Claude unknown → use a portable summary/checkpoint (ADR-0006).

## Consequences
Provider adapters are process plugins (ADR-0008), running in the sandbox (ADR-0003). The UI clearly shows measured/estimated/unknown. No commitment on resume/compact/quota until P02–P05 have evidence.

## POC to close
- **P02** Claude: bidirectional stream-json, init/result events, resume/fork, SIGINT interrupt, compact (unknown), blocking repo hooks/MCP.
- **P03** Codex: initialize, `model/list`, thread/turn stream, resume, interrupt, compact; store the schema version as a fixture. Regenerate the schema with the pinned version and reconfirm the 3-group account/quota contract above (method names, params, outcomes).
- **P04** Two accounts per provider: isolation of `CLAUDE_CONFIG_DIR`/`CODEX_HOME`, keychain, headless login.
- **P05** Quota/billing: prove the env allowlist blocks API-key billing; the adapter refuses groups (2) and (3), with a test per method (run on the mock in M1). `P05.real` (before M3): compare reported vs estimated on a real account. Quota/zero spend may only be recorded as measured with evidence.

## Evidence (checked 2026-12-01)
- https://code.claude.com/docs/en/headless.md — bare mode, SIGTERM/SIGINT, stream-json, `system/api_retry`, `system/init`, `total_cost_usd`.
- https://code.claude.com/docs/en/cli-reference.md, https://code.claude.com/docs/en/env-vars.md — `ANTHROPIC_API_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`, `CLAUDE_CONFIG_DIR`.
- https://code.claude.com/docs/en/permissions.md — section "What runs before you trust a folder".
- Local: `claude --version` → `2.1.322 (Claude Code)`; `claude --help`.
- https://developers.openai.com/codex/app-server (checked 2026-12-01): the account method list, the section "Notify a workspace owner about a limit" (`account/sendAddCreditsNudgeEmail`) and the consume reset credit section (`account/rateLimitResetCredit/consume`); no sentence says these two methods are billed.
- Local schema 0.167.0: `v2/ConsumeAccountRateLimitResetCreditParams.json`, `…Response.json`, `v2/SendAddCreditsNudgeEmailParams.json`, `…Response.json` (generated with the command on the next line).
- Local: `codex --version` → `codex-cli 0.167.0`; `codex app-server --help`; `codex app-server generate-json-schema --out /tmp/emza-upstream/codex-schema` (exit 0, 39 files; methods taken from `ClientRequest.json`).
- https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md, https://developers.openai.com/codex/app-server, https://developers.openai.com/codex/config-reference.
