# ADR-0030: Additive SDK extension, typed errors and adapter responsibilities

- **Status:** proposed (awaiting the owner; the Q5 default from `docs/delivery/runs/M3/plan.md` section 10.2 applies while the owner has not answered: CLIs outside the pinned list only get a warning, keep running and record Unknown; blocked when contract tests report a schema mismatch). No code follows this ADR yet.
- **Owner:** TL · decided by: owner, through the parent session
- **Date:** 2026-12-03
- **Sources:** `docs/delivery/runs/M3/plan.md` sections 4, 5.2, 8.1 (G3-6, G3-7), 10.1 (R1 to R3); `docs/poc/results/P02.md`, `P03.md`; tasks M3-T02 and M3-T12/T13 in `break-task.md`.
- **Related:** [ADR-0002](ADR-0002-provider-protocol-auth-model-quota.md) (choosing `claude -p` stream-json and Codex `app-server` stdio), [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md), [ADR-0015](ADR-0015-m0-convention-resolutions.md) item 3, [ADR-0021](ADR-0021-package-registry-and-manifest.md), [ADR-0025](ADR-0025-attachments.md) (the additive pattern already used for `attachments`), [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Unchanged:** the meaning of every existing field and variant in `sdk/src/lib.rs`; the 5 s interrupt deadline (S3); how plugins are spawned (process, stdio).

## Context
- SDK v1 (`sdk/src/lib.rs`, `SDK_PROTOCOL_VERSION = 1`) has `Hello{sdk, provider, capabilities{interrupt, steer, queue, resume, usage, attachments}}`, `HostCommand{Start, AttachmentData, AttachmentUnavailable, Interrupt, Tick, Shutdown}`, `ProviderEvent{Started, Delta, ToolStarted/Finished, Usage, Completed, Failed, Interrupted, InterruptUnsupported, ReadAttachment, Unknown}`.
- **Missing:** a model parameter, a resume handle, a native session id, account state, a model list, typed errors. `capabilities.resume` has a flag but the `Start` command carries nothing to resume with.
- M3 engineering row: "typed provider errors" and "real provider contract tests".
- Basis for the two CLIs (from P02, P03; **O** = real observation, **D** = only in docs or `--help`, **U** = Unknown):
  - Claude Code 2.1.322: the not-logged-in error is **O** but recognised by matching the string `Not logged in` together with `is_error:true` and `terminal_reason:"api_error"` (`api_error_status` is `null`; exit 1); `--resume <unknown id>` gives `SessionNotFound`, exit 1 is **O**; a successful resume keeping context is **U**; interrupt via SIGINT is **D** (mock 17.7 ms, real CLI not measured); no control-protocol interrupt in `--help`; model discovery, remaining quota, headless compact are **U**.
  - Codex app-server 0.167.0 (marked `[experimental]`): `account/read` when not logged in, `model/list` (9 entries, offline) are **O**; `account/rateLimits/read` when not logged in returns `-32600` with the message "authentication required" (**O**); the code `-32600` alone is a generic error, so classification uses the **pair** of code and message; `thread/start`, `turn/start`, `thread/resume` are named in the schema generated from the binary but their real payloads are **U**; only `turn/interrupt` and `thread/resume` have mock fixtures (8 frames).
- P02's fixtures are of two kinds: real output only for the not-logged-in branch, and hand-written `recorded/mock-*.jsonl` (the field names `stream_event`, `compact_boundary` are unconfirmed on 2.1.322). Every adapter run on them is **PROVISIONAL-mock**.

## Options

| # | Option | Pros | Cons |
|---|---|---|---|
| A | **Keep `SDK_PROTOCOL_VERSION = 1`**, additive only: new fields `#[serde(default)]`, new variants go through `Unknown` on old receivers | The mock and old providers keep working; follows the proven `attachments` pattern; no coordination cadence to wait for | The host must treat every new field as optional forever; compatibility checked by fixtures, not a version number |
| B | Bump to `SDK_PROTOCOL_VERSION = 2` | Clear boundary | Every provider (the mock) must upgrade; two-version handshake; no *breaking* change yet to justify it |
| C | A separate channel for accounts and models (CLI commands outside the SDK) | Does not touch the SDK | Two paths to talk to a provider; the adapter does not own account state; hard to test with the mock |

## Decision
Choose **A**. If a change in M3 turns out to break compatibility, bump to 2 with its own ADR; this ADR does not allow a silent bump.

1. **Additions to the SDK** (names are Emza's proposal, **not** any CLI's API):
   - `HostCommand::Start` carries `model` (optional) and `resume` (an opaque optional string; the host does not interpret it).
   - `ProviderEvent::SessionBound{native_session}`: the adapter reports the native session id for the host to store (in ADR-0032's `thread_session`).
   - A command/event pair for **reading account state**: `logged in` / `not logged in` / `unknown`, with a typed error kind when it cannot be read.
   - A command/event pair for **listing models**: each entry has a source, a fetch time, an entitlement label (if the provider says) and a cost note (if any).
   - Providers without support return `Unsupported` or `Unknown`, **never invented values**. The mock reports `resume` and the model list as `Unsupported`.
2. **Typed errors `ProviderErrorKind`**: `auth_required`, `session_not_found`, `rate_limited`, `billing`, `network`, `cli_unsupported_version`, `cli_exited`, `unknown`. Each kind carries a fixed code and a fixed sentence; no raw stderr, paths or env (wired to the M3-T09 redactor). Each kind is flagged **observed** or **docs-only**:

   | Kind | Claude Code | Codex app-server |
   |---|---|---|
   | `auth_required` | observed (string + `is_error` + `terminal_reason`; fragile across CLI versions and locales) | observed (the `-32600` + message pair) |
   | `session_not_found` | observed (`--resume` with an unknown id) | docs-only (no real payload seen) |
   | `rate_limited` | docs-only (`system/api_retry`) | docs-only |
   | `billing` | docs-only (`billing_error`) | docs-only |
   | `network` | docs-only | docs-only |
   | `cli_unsupported_version` | computed by Emza (version compared with the pinned list), not a CLI error | same |
   | `cli_exited` | observed (process exit, exit 1) on the not-logged-in branch | not observed |
   | `unknown` | safe default: no infinite retry, never assumed logged in | same |

   Docs-only kinds are only tested on hand-written fixtures and marked "no real evidence yet" (G3-6). If this table is wrong, fix it here; never relabel a kind as observed without seeing it.
3. **Adapters are process plugins** over the stdio SDK (ADR-0008, ADR-0015 item 3). The `emza/claude-code` and `emza/codex` packages depend on `emza-sdk` and `emza-protocol` and do **not** import POC crates; POC code is copied selectively (the total parser in `poc/P02-claude-code/src/lib.rs`, `poc/P03-codex/src`). Parsers never panic on unknown events: unknown events are kept and counted, shown as Unknown.
4. **Claude interrupt = SIGINT** to the adapter's child process (no control-protocol interrupt in `--help`; status *unsupported-by-docs* at the control-protocol level). The 5 s S3 deadline is unchanged; past it the host kills the process group (T05-F01). SIGINT's effectiveness on the real CLI is not measured.
5. **Codex only calls the listed method set** in the adapter; unknown methods are denied by default; the side-effecting method group (`account/rateLimitResetCredit/consume`, `account/sendAddCreditsNudgeEmail`) is denied by default, each method with a test (ADR-0002 decision 6, ADR-0013 item 1).
6. **Flags blocking repo configuration for Claude** (`--setting-sources`, `--strict-mcp-config`, `--settings`) are part of M3-T12's acceptance. They are **D** (present in `--help`); their real effect is not verified.
7. **CLI versions:** a pinned list in the package manifest. Outside the list: warn and keep running (Q5); contract tests reporting a schema mismatch: block (`cli_unsupported_version`). The two thresholds differ on purpose.

## Consequences
- **Code:** M3-T02 (SDK, `crates/application/src/provider.rs`, `crates/plugin-host`, mock), M3-T12, M3-T13.
- **Migration:** no separate step. `native_session` is stored in ADR-0032's `thread_session` (v11 onwards, number assigned at merge, `persistence.md` tests in the same commit).
- **Wire:** typed errors and account state go through new wire commands/events in M3-T11, each with round-trip fixtures in `crates/protocol/tests/fixtures` in the same commit (ADR-0028 item 3).
- **Tests:** old providers (the mock) keep their behaviour; old lines still decode; unknown events are still `Unknown`; `Usage` with missing numbers is `None`, not 0. Contract tests per pinned CLI version (M3-T40) with a "Data kind" column (real / hand-written mock / schema).
- **Risks:** R1 (Claude event shapes never seen for real), R2 (auth errors recognised by string), R3 (Codex experimental). Mitigated as in plan section 10.1.
- **Non-goals:** compact, steer, queue through the SDK (M4/M7); in-app login; reading quota beyond Codex group (1).

## Rollback
New fields and variants are all optional, so rollback means no longer sending them and reverting M3-T02. Stored `native_session` data is harmless: without a resume command nobody reads it.

## Unknown
- Every real Claude payload when **logged in**: `stream_event`, tools, deltas, `compact_boundary` exist only in hand-written fixtures.
- The `claude auth` login command (`claude auth --help` not captured yet); Codex `account/login/start` not run.
- Successful resume with context kept, for both CLIs.
- Whether SIGINT ends a real Claude turn within 5 s.
- Claude model discovery; Codex model lists by entitlement.
- Real payloads of Codex 0.167.0 `thread/start`, `turn/start`, `thread/resume`; candidate 0.172.0 not run; app-server is still `[experimental]` and may change.
- The real effect of `--setting-sources`, `--strict-mcp-config`, `--settings` against a malicious repo.
- The docs-only error kinds in the table above have no real observation yet.
- The CLI version warn-or-block threshold awaits Q5.
