# ADR-0030: Additive SDK extensions, typed errors, and adapter responsibilities

- **Status:** proposed (pending the owner; until the owner answers, default Q5 in `docs/delivery/runs/M3/plan.md` section 10.2 applies: warn and continue with unpinned CLIs, record Unknown, and block if contract tests detect schema drift). Implementation under this ADR has yet to begin.
- **Owner:** TL · decision maker: owner, via the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 4, 5.2, 8.1 (G3-6, G3-7), 10.1 (R1 through R3); `docs/poc/results/P02.md`, `P03.md`; tasks M3-T02 and M3-T12/T13 in `break-task.md`.
- **Related:** [ADR-0002](ADR-0002-provider-protocol-auth-model-quota.md) (chooses `claude -p` stream-json and Codex `app-server` stdio), [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md), [ADR-0015](ADR-0015-m0-convention-resolutions.md) section 3, [ADR-0021](ADR-0021-package-registry-and-manifest.md), [ADR-0025](ADR-0025-attachments.md) (additive pattern used for `attachments`), [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Existing contracts:** the meaning of all current fields and variants in `sdk/src/lib.rs`, the 5 s interrupt deadline (S3), and the plugin spawn mechanism (process, stdio) stay the same.

## Context
- SDK v1 (`sdk/src/lib.rs`, `SDK_PROTOCOL_VERSION = 1`) has `Hello{sdk, provider, capabilities{interrupt, steer, queue, resume, usage, attachments}}`, `HostCommand{Start, AttachmentData, AttachmentUnavailable, Interrupt, Tick, Shutdown}`, `ProviderEvent{Started, Delta, ToolStarted/Finished, Usage, Completed, Failed, Interrupted, InterruptUnsupported, ReadAttachment, Unknown}`.
- **Missing capabilities:** model parameters, resume handles, native session IDs, account status, model lists, and typed errors. `capabilities.resume` has a flag, but the `Start` command carries no resume information.
- The M3 engineering requirements include "typed provider errors" and "real provider contract tests".
- Evidence for the two CLIs (from P02 and P03; **O** = observed, **D** = docs or `--help` only, **U** = Unknown):
  - Claude Code 2.1.322: an unauthenticated error is **O**, but detection relies on matching `Not logged in` with `is_error:true` and `terminal_reason:"api_error"` (`api_error_status` is `null`; exit 1). `--resume <unknown id>` returning `SessionNotFound` and exit 1 is **O**. Successful resumption that preserves context is **U**. Interrupt by SIGINT is **D** (17,7 ms in the mock, pending measurement on the real CLI). `--help` lists no control-protocol interrupt. Model discovery, remaining quota, and headless compaction are **U**.
  - Codex app-server 0.167.0 (marked `[experimental]`): unauthenticated `account/read` and `model/list` (9 entries, offline) are **O**. An unauthenticated `account/rateLimits/read` returning `-32600` with "authentication required" is **O**. Because `-32600` alone is generic, classify it using the **pair** of code and message. `thread/start`, `turn/start`, and `thread/resume` appear in the schema generated from the binary, but their real payloads are **U**. Only `turn/interrupt` and `thread/resume` have mock fixtures (8 frames).
- P02 has two kinds of fixtures: real output from only the unauthenticated path, and handwritten `recorded/mock-*.jsonl` (`stream_event` and `compact_boundary` field names remain unconfirmed on 2.1.322). Adapters run against those fixtures are **PROVISIONAL-mock**.

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Keep `SDK_PROTOCOL_VERSION = 1`** and make only additive changes: mark new fields `#[serde(default)]` and have old receivers handle new variants as `Unknown` | Existing mocks and providers keep working, follows the proven `attachments` pattern, and avoids coordinating upgrades | The host must always treat every new field as optional, and compatibility is checked with fixtures rather than a version number |
| B | Bump to `SDK_PROTOCOL_VERSION = 2` | Clear boundary | Requires upgrading every provider (including mocks) and handshaking across two versions. No *breaking* change justifies it yet |
| C | Separate channel for accounts and models (CLI commands outside the SDK) | Leaves the SDK untouched | Two ways to communicate with providers, adapters do not encapsulate account state, and mock testing is harder |

## Decision
Choose **A**. If an M3 change turns out to break compatibility, bump the version to 2 under a separate ADR. A version bump requires an explicit decision.

1. **Add to the SDK** (Emza's proposed names, **independent of** the CLI APIs):
   - `HostCommand::Start` carries `model` (optional) and `resume` (an optional opaque string the host does not interpret).
   - `ProviderEvent::SessionBound{native_session}`: the adapter reports the native session ID for the host to persist (in ADR-0032's `thread_session`).
   - A command/event pair for **reading account status**: `signed in` / `signed out` / `unknown`, with a typed error if the status cannot be read.
   - A command/event pair for **listing models**: each entry includes its source, time fetched, entitlement label (if reported by the provider), and cost notes (if available).
   - If the provider lacks support, report `Unsupported` or `Unknown` **without guessing**. The mock reports `resume` and model listing as `Unsupported`.
2. **Typed errors in `ProviderErrorKind`**: `auth_required`, `session_not_found`, `rate_limited`, `billing`, `network`, `cli_unsupported_version`, `cli_exited`, `unknown`. Each kind carries a fixed code and a fixed message and excludes raw stderr, paths, and env (wired to M3-T09 redaction). Each is marked **observed** or **docs-only**:

   | Kind | Claude Code | Codex app-server |
   |---|---|---|
   | `auth_required` | observed (string + `is_error` + `terminal_reason`; sensitive to CLI and locale changes) | observed (pair of `-32600` + message) |
   | `session_not_found` | observed (`--resume` with an unknown ID) | docs-only (real payload not yet seen) |
   | `rate_limited` | docs-only (`system/api_retry`) | docs-only |
   | `billing` | docs-only (`billing_error`) | docs-only |
   | `network` | docs-only | docs-only |
   | `cli_unsupported_version` | computed by Emza (checks the version against the pinned list), rather than returned by the CLI | same |
   | `cli_exited` | observed (process exit, code 1) on the unauthenticated path | not observed |
   | `unknown` | safe default: avoid unbounded retries and never assume the user is signed in | same |

   The docs-only kinds are tested only on handwritten fixtures and marked "no real evidence yet" (G3-6). Correct discrepancies in this table and reserve the observed label for cases actually seen.
3. **Adapters are process plugins** using SDK stdio (ADR-0008, ADR-0015 section 3). The `emza/claude-code` and `emza/codex` packages depend on `emza-sdk` and `emza-protocol`, and **do not** import the POC crates. Copy POC code selectively (the generic parser in `poc/P02-claude-code/src/lib.rs`, `poc/P03-codex/src`). The parser avoids panics on unfamiliar events, preserving and counting them and displaying Unknown.
4. **Claude interrupts use SIGINT** to the adapter's child process (`--help` lists no control-protocol interrupt, so the control-protocol status is *unsupported-by-docs*). Keep the 5 s deadline from S3. On timeout, the host kills the process group (T05-F01). The effect of SIGINT on the real CLI has not been measured.
5. **Codex calls only the methods listed** in the adapter. Unknown methods are denied by default, as are methods with side effects (`account/rateLimitResetCredit/consume`, `account/sendAddCreditsNudgeEmail`), each with a test (ADR-0002 decision 6, ADR-0013 section 1).
6. **Flags that block Claude repo configuration** (`--setting-sources`, `--strict-mcp-config`, `--settings`) are part of M3-T12 acceptance. They are **D** (listed in `--help`), and their actual effectiveness remains unverified.
7. **CLI versions:** the package manifest lists pinned versions. An unpinned version triggers a warning and continues (Q5). Contract tests detecting schema drift trigger a block (`cli_unsupported_version`). The two thresholds are intentionally different.

## Consequences
- **Code:** M3-T02 (SDK, `crates/application/src/provider.rs`, `crates/plugin-host`, mock), M3-T12, M3-T13.
- **Migration:** no separate step. `native_session` is stored in ADR-0032's `thread_session` (v11 onward, assigned at merge time, with `persistence.md` tests in the same commit).
- **Wire:** typed errors and account status use new wire commands/events in M3-T11, with a round-trip fixture per command in `crates/protocol/tests/fixtures` in the same commit (ADR-0028 section 3).
- **Tests:** existing providers (mock) retain their behavior, old lines still decode, unfamiliar events remain `Unknown`, and missing `Usage` values remain `None` rather than 0. Contract tests target pinned CLI versions (M3-T40) with a "Data type" column (real / handwritten mock / schema).
- **Risks:** R1 (Claude event shapes not yet observed on the real CLI), R2 (auth error detection by string matching), R3 (Codex is experimental). Mitigations follow plan section 10.1.
- **Non-goals:** compact, steer, and queue via the SDK (M4/M7); in-app login; reading quotas outside Codex group (1).

## Rollback
All new fields and variants are optional, so stop sending them and revert M3-T02. Any stored `native_session` is harmless because nothing reads it without a resume command.

## Unknowns
- All real Claude payloads when **signed in**: `stream_event`, tool events, deltas, and `compact_boundary` have only appeared in handwritten fixtures.
- The `claude auth` sign-in command (`claude auth --help` has not been captured). Codex's `account/login/start` has not been run.
- Successful resumption and context preservation on both CLIs.
- Whether SIGINT ends a real Claude turn within 5 s.
- Claude model discovery and Codex model lists by entitlement.
- Real `thread/start`, `turn/start`, and `thread/resume` payloads for Codex 0.167.0. Candidate 0.172.0 has not been run, and app-server is still `[experimental]` and may change.
- The actual effectiveness of `--setting-sources`, `--strict-mcp-config`, and `--settings` with a malicious repo.
- Real observations for the docs-only kinds in the table above are still pending.
- CLI version warning and blocking thresholds await Q5.
