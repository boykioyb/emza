# `emza.v1` fixtures (M2-T02)

Each file is a JSON array of events in send order. Each element is one wire frame.
Used by T04 (mock provider), T10a (desktop mock event source), and T03/T09 (storage/client).
Fixtures are **stable**. Add new files only. Changing an existing file changes the contract and requires notifying the T02 owner.

| File | Case | What to check |
|---|---|---|
| `normal-run.json` | Normal run with a tool and usage from the provider | Complete sequence, with `duration_ms` present |
| `missing-usage.json` | Usage has no numeric values | `input`/`output` = `None`, display Unknown instead of 0 |
| `failed-run.json` | Tool fails, then `run.failed` | `ErrorBody{code,message,retryable}`; missing `duration_ms` on `tool.finished` = `None` |
| `interrupted-run.json` | Stop midstream | `run.interrupted` is terminal |
| `no-interrupt-support.json` | `interrupt:false` | UI hides Stop |
| `duplicate-events.json` | Duplicate `(run_id, seq)` (at-least-once delivery) | Consumer drops duplicates, resulting in seq 1..5 |
| `unknown-event.json` | Unrecognized event with an extra field | `Event::Unknown`, preserves `seq` without crashing |

Slow events use the same sequence with different `occurred_at` values or replay timing (handled by the mock, no separate file needed).

## Contract 7: `thread.history` (T16c)
The files below **do not** contain event arrays. Each file contains a request/reply frame or an array of such frames. Test: `crates/protocol/tests/fixtures.rs` (`thread_history_*`).

| File | Case |
|---|---|
| `thread-history-request.json` | First page (no `before`/`limit`) and subsequent page (`before`, `limit`) |
| `thread-history-ack.json` | Three runs, newest first: a run with `duration_ms`, a `lost` run without `duration_ms`, and a run predating migration v2 without `user_text`, plus `next_before` |
| `thread-history-last-page.json` | No more runs: empty `runs` and no `next_before` |
| `thread-history-unknown-state.json` | Unrecognized `state` → `RunStatus::Unknown`, extra fields ignored (older client with a newer server) |
| `thread-history-old-server-error.json` | Newer client with an older server: `error` `invalid_request` instead of an ack |

## Contract 8: 2-level threads (ADR-0022)
Adds optional `parent_id` without changing existing frames. When absent, it must be omitted from serialization (`skip_serializing_if`), so all previous fixtures and frames still decode and re-encode unchanged. Test: `fixtures.rs` (`two_level_threads::*`).

| File | Case |
|---|---|
| `thread-create-child.json` | `thread.create` without `parent_id` (root thread) and with `parent_id` (child thread) |
| `thread-list-with-parent.json` | Flat `thread.list`: root thread without `parent_id` and child thread with `parent_id` |
| `thread-create-ack-old-daemon.json` | Older daemon's ack to `thread.create` with `parent_id`: returned thread has **no** `parent_id`. The client must treat this as unsupported |

## Contract 9: `thread.list` pagination
Adds `before?`/`limit?` to requests and `next_before?` to `result`, all with `skip_serializing_if = none`, so previous frames and fixtures still decode and re-encode unchanged. Test: `fixtures.rs` (`paged_thread_list::*`). The existing fixture `thread-list-with-parent.json` represents an older daemon returning the full list without `next_before`.

| File | Case |
|---|---|
| `thread-list-request.json` | First page (no `before`/`limit`, the exact frame an older client sends) and subsequent page (`group_id`, `before`, `limit`) |
| `thread-list-page-ack.json` | Page with more results: flat `threads` (parent before child) + `result.next_before` |
| `thread-list-last-page-ack.json` | Last page: no `next_before` |
| `thread-list-old-daemon-too-many.json` | Older daemon with more than 256 threads: `invalid_request` "select a group with fewer threads" (the newer client must not retry) |
| `thread-list-invalid-cursor.json` | Newer daemon with an unrecognized or malformed `before`: `invalid_request` "invalid cursor", with the same message in every case |

## Contract 10: group feed (`group.list`, `group.create`, `thread.list` by `kind`)
Adds `kind?`/`parent_id?` to `thread.list`, optional card fields to `ThreadSummary`, and `groups`/`group`/`list_kind` to `result`, all with `skip_serializing_if = none`. Previous frames and fixtures still decode and re-encode unchanged. Test: `fixtures.rs` (`group_feed::*`).

| File | Case |
|---|---|
| `group-list-request.json` | First and subsequent pages of `group.list` (`before`, `limit`), and `group.create` |
| `group-list-ack.json` | Two groups, one with `latest_thread_title` and one with no threads or title field, plus `next_before` |
| `group-create-ack.json` | `group.create` returns `result.group` |
| `group-old-daemon-unknown-type.json` | Older daemon replies to `group.*` with `invalid_request` "unknown command type" (client maps it to `unsupported`) |
| `group-create-invalid-title.json` | Newer daemon rejects the title: `invalid_request` "invalid group title" (client does **not** map it to `unsupported`) |
| `thread-list-feed-request.json` | `thread.list` with `kind` `roots` (with `group_id`, `limit`) and `children` (with `parent_id`, `before`) |
| `thread-list-roots-ack.json` | Card with `created_at`, `last_activity_at`, `run_count`, `child_count`, `last_run_state`; `list_kind` `roots`; `next_before` |
| `thread-list-roots-old-daemon-ack.json` | Older daemon ignores `kind` and returns the legacy flat list with **no** `list_kind`. The client must treat root listing as unsupported and must not interpret the result as a list of root threads |
| `thread-create-ack-card.json` | `thread.create` ack with card fields (0 runs, 0 children) |

## Contract 11: projects (`project.list`, `project.create`, `project.rename`, `project_id` on `group.*`)
Adds `project_id?` to `group.list`/`group.create`, `projects`/`project`/`project_id` to `result`, and three new commands. Absent fields must be omitted from serialization, so previous frames and fixtures still decode and re-encode unchanged. Test: `fixtures.rs` (`project_wire::*`). The existing fixture `group-list-ack.json` (without `project_id`) represents a contract 10 daemon replying to `group.list` with `project_id` in the request. The client must treat projects as unsupported.

| File | Case |
|---|---|
| `project-list-request.json` | First and subsequent pages of `project.list` (`before`, `limit`), and `project.create` |
| `project-list-ack.json` | Two projects (one with a group, one without) and `next_before` |
| `project-create-ack.json` | `project.create` returns `result.project` |
| `project-rename-request.json` | `project.rename` (`project_id`, `title`) |
| `project-rename-ack.json` | `project.rename` returns the persisted `result.project`. `last_activity_at` stays the same because renaming does not count as activity |
| `project-rename-invalid-project.json` / `project-rename-invalid-title.json` | `project.rename` is rejected with exactly the two messages from `project.create`/`group.create`, with no third message |
| `project-old-daemon-unknown-type.json` | Older daemon replies to `project.*` with `invalid_request` "unknown command type" (client maps it to `unsupported`) |
| `project-create-invalid-title.json` | Newer daemon rejects the title: `invalid_request` "invalid project title" (client does **not** map it to `unsupported`) |
| `group-project-request.json` | `group.list` and `group.create` with `project_id` |
| `group-list-project-ack.json` | `group.list` echoes `result.project_id` |
| `group-create-project-ack.json` | `group.create` echoes `result.project_id` |
| `group-create-invalid-project.json` | `group.create` with an unrecognized project: `invalid_request` "invalid project" (distinct from the invalid-title message) |

## Contract 12: attachments (`attachment.*`, `attachment_ids` on `run.start`)
Adds five commands `attachment.limits|begin|chunk|finish|cancel`, `attachment_ids?` to `run.start`, `attachment_limits`/`upload`/`received`/`attachment`/`attachments` to `result`, `attachments` to `RunSummary` (key omitted when empty), and `attachments?` to `provider.capabilities` (absence means "unknown" rather than "no"). Previous frames and fixtures still decode and re-encode unchanged. Tests: `fixtures.rs` (`attachments_wire::*`) and `src/attachment.rs` (codec, sha256). ADR-0025.

| File | Case |
|---|---|
| `attachment-requests.json` | Six frames: `limits`, two `begin` (with and without `media_type`), `chunk` ("hello" in base64 at offset 0), `finish` (sha256 of "hello"), `cancel` |
| `attachment-limits-ack.json` | Default `attachment_limits`: 20 MiB, 10 files, 32 KiB chunks |
| `attachment-begin-ack.json` | `upload {upload_id, chunk_bytes}` |
| `attachment-chunk-ack.json` | `received` |
| `attachment-finish-ack.json` | Persisted `attachment` (sanitized name, hash matches "hello") |
| `attachment-cancel-ack.json` | Empty ack |
| `run-start-attachments-request.json` | A `run.start` with two `attachment_ids` and one without (same frame as before contract 12) |
| `run-start-attachments-ack.json` | Ack with `run_id` and `attachments` (echoed in the correct order). A missing echo indicates an older daemon |
| `thread-history-attachments-ack.json` | History page: one run with an attachment, one run without the `attachments` key |
| `provider-capabilities-attachments.json` | Three events: `attachments` true, false, and absent (unknown) |
| `attachment-old-daemon-unknown-type.json` | Older daemon replies to `attachment.*` with "unknown command type" (client maps it to `unsupported`) |
| `attachment-errors.json` | Thirteen fixed error messages in the order specified in ADR-0025 section 6 |

## Contract 13: `system.health` (R2-10, ADR-0019)
Adds the `system.health` command and optional `health` field in `result`. Previous frames and fixtures still decode and re-encode unchanged. Fields with unknown values are **omitted** (never `0`). `provider` has an explicit `unknown` value. Reply ≤ 1 KiB (`HEALTH_MAX_BYTES`), with no paths, environment variables, provider names, account identity, or run text. M3-T07 adds optional `provider_sessions` rows (`alive`, `active_runs`, `queued_runs`) and `provider_sessions_omitted`; both are additive/optional. Test: `system_health.rs`.

| File | Case |
|---|---|
| `system-health-request.json` | `system.health` command (only `request_id`) |
| `system-health-ack.json` | Daemon ready: `phase` `ready`, `provider` `up`, all numeric values present |
| `system-health-starting-ack.json` | Starting: `phase` `starting`, `provider` `unknown`, **no** `schema_version`, `queue_*`, or `last_tick_age_ms` |
| `system-health-draining-ack.json` | Draining, `provider` `down`, `admitting` false |
| `system-health-future-ack.json` | Newer daemon: unknown `phase`/`provider` values decode as `Unknown` and extra fields are ignored |
| `system-health-old-daemon-unknown-type.json` | Older daemon: `invalid_request` "unknown command type" (client maps it to `Unsupported`) |


## Contract 14: `settings.*` (R2-22, ADR-0011)
Adds `settings.get_effective`, `settings.set`, and `settings.reset` (a separate `SettingsCommand` enum that leaves `Command` / `ThreadCommand` unchanged) and optional `setting` in `result`. Previous frames and fixtures still decode and re-encode unchanged. **The actor is absent from the wire contract.** The daemon derives it from the connection's peer UID and ignores the request's `actor` field. A `secret` key omits the value (`redacted: true`, no `value`). `apply` = `not_applied` when the apply mode has yet to be executed. `chain` allows up to 16 scopes and values allow up to 16 KiB of JSON. Test: `settings.rs`.

| File | Case |
|---|---|
| `settings-get-effective-request.json` | `settings.get_effective` with a single-scope `chain` |
| `settings-set-request.json` | `settings.set` with an extra `actor` field, ignored during decoding and never re-encoded |
| `settings-reset-request.json` | `settings.reset` without `chain` (empty by default) |
| `settings-get-effective-ack.json` | No scope has set a value: `source` `default`, `reason` `default` |
| `settings-set-ack.json` | After `set`: `version`, `changed`, `apply` `applied`, one layer `used` |
| `settings-reset-ack.json` | After `reset`: back to default, no `version` |
| `settings-secret-ack.json` | `secret` key: `redacted` true, no `value`, and `apply` `not_applied` |
| `settings-future-ack.json` | Newer daemon: unrecognized `source.kind`, `reason`, `outcome`, `apply` values decode as `Unknown`, and extra fields are ignored |
| `settings-errors.json` | Eight fixed error messages in `setting_error::*` order |
| `settings-old-daemon-unknown-type.json` | Older daemon: `invalid_request` "unknown command type" (client maps it to `unsupported`) |

## Contract 15: `package.*` (R2-44, ADR-0021)
Adds `package.list`, `package.install`, `package.enable`, `package.disable`, and `package.uninstall` (a separate `PackageCommand` enum that leaves `Command` / `ThreadCommand` unchanged) and three optional fields in `result`: `packages` (a page), `package` (a package), `package_removed` (removed ID). Previous frames and fixtures still decode and re-encode unchanged. **The actor is absent from the wire contract.** The daemon derives it from the peer UID and ignores the request's `actor` field. `package.install` is accepted only in the `dev`/`test` channels (Q6) and only from a local directory (absolute `path`, at most 1024 bytes). It is never accepted for publisher `emza`. Replies contain no paths, and each error code has a fixed message. `list` returns at most 50 packages (`PACKAGE_LIST_MAX_LIMIT`, default 20) and is truncated to fit one 64 KiB frame. `next_after` is the ID of the last retained package. `state` is an open set and unrecognized values decode as `Unknown`. Test: `package.rs`.

| File | Case |
|---|---|
| `package-list-request.json` | `package.list` with `after` and `limit` |
| `package-install-request.json` | `package.install` with an extra `actor` field, ignored during decoding and never re-encoded |
| `package-enable-request.json` | `package.enable` with `grant` |
| `package-disable-request.json` | `package.disable` |
| `package-uninstall-request.json` | `package.uninstall` |
| `package-list-ack.json` | Page with `next_after`, one `enabled` package, and one `pending_approval` package with `pending_version` |
| `package-list-last-ack.json` | Last page: no `next_after` |
| `package-install-ack.json` | After `install`: `installed`, empty `granted` |
| `package-enable-ack.json` | After `enable`: `enabled`, complete `granted` |
| `package-uninstall-ack.json` | `package_removed`, no `package` |
| `package-future-ack.json` | Newer daemon: unrecognized `state` decodes as `Unknown`, and extra fields are ignored |
| `package-errors.json` | Fourteen fixed error messages in `package_error::*` order |
| `package-old-daemon-unknown-type.json` | Older daemon: `invalid_request` "unknown command type" (client maps it to `Unsupported`) |

## Contract 16: accounts and the solo Leader (`account.*`, `leader.*`; M3-T11, ADR-0031/0032)
Adds separate `AccountCommand` and `LeaderCommand` families and optional `accounts`/`account`/`account_removed`/`account_models`/`leader` fields in `result`. Previous frames and fixtures still decode and re-encode unchanged. No profile path, token, credential, or secret travels in either direction. The actor is absent from the wire. `account.models` distinguishes a stored snapshot from a provider refresh. `leader` is a wrapper because `leader: null` inside it means “project has no Leader”, while the whole field absent means an older daemon does not support the family. Test: `account_leader.rs`.

| File | Case |
|---|---|
| `account-list-request.json` | `account.list` page request |
| `account-create-request.json` | `account.create` with an extra `actor` field, ignored and never re-encoded |
| `account-check-request.json` / `account-remove-request.json` / `account-models-request.json` | check, compare-and-swap remove, and refreshed model page requests |
| `account-list-ack.json` | Two accounts, one `auth_required`, one unknown; no profile paths |
| `account-create-ack.json` | New subscription account, status unknown, version 1 |
| `account-models-ack.json` | Refreshed model page; entitlement stays explicit `unknown` |
| `account-remove-ack.json` | Removed account id only; profile directory retention is not represented as a path |
| `account-future-ack.json` | Newer mode/status decode as `Unknown`; extra fields ignored |
| `account-errors.json` | Six fixed account error codes in `account_error::*` order |
| `leader-get-request.json` / `leader-set-request.json` | read and create/edit solo Leader; extra `actor` ignored |
| `leader-get-empty-ack.json` | project exists but `leader` is explicitly null inside the wrapper |
| `leader-set-ack.json` | solo Leader summary with bot definition version and no credentials |
| `leader-errors.json` | six fixed leader error codes in `leader_error::*` order |
| `account-old-daemon-unknown-type.json` / `leader-old-daemon-unknown-type.json` | older daemon: `invalid_request` "unknown command type" (client maps it to `unsupported`) |
