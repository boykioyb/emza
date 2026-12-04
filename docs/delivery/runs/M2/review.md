# M2 — Review (run 1: vertical slice of UI on mock)

According to ADR-0016 #3: the blocking gate is `scripts/ci-local.sh`. Review QA and TL are recorded here **after** the task is DONE and not blocked, except for security finding Major. Each review must record: verdict PASS/FAIL/BLOCKED, finding (level + file:line + evidence + impact + fix), test run, remaining risks, next step (`review-checklist.md`).

## M2-T01 — Workspace skeleton (TL self-review, 2026-12-01)

**Verdict:** PASS (deterministic gate). Independent review: **not yet available** (DevOps verify later, no blocking).

### Test run (dev machine macOS 27.0, Rust 1.99.1, offline)
| Command | Exit |
|---|---:|
| `cargo generate-lockfile --offline` | 0 (458 package) |
| `cargo build --workspace --offline --locked` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 |
| `cargo test --workspace --offline --locked` | 0 (22 test) |
| `cargo xtask check-architecture` | 0 |
| `cargo xtask check-architecture --inject domain:storage` / `desktop:storage` / `providers-mock:storage` | 1 / 1 / 1 |
| `cargo xtask check-architecture --inject-ext domain:tokio` / `application:rusqlite` | 1 / 1 |
| `cargo xtask bogus` | 2 (usage) |
| check-graph `dependency-graph.md` / `--inject-crate domain:storage` | 0 / 1 |
| `scripts/ci-local.sh` | 0 (9/9 gates met expectations) |

### Checklist (`review-checklist.md`)
- Task ID, acceptance, non-goals: yes (`break-task.md` M2-T01).
- Dependency graph: correct. The actual 25 internal edges are all in `deps crate`; no forbidden edges, no cycles.
- Typed invariants: `RunState::transition` rejects false state transition; ID is validated. Cancellation and bounded resources: N/A (no IO yet).
- Security: `unsafe_code = forbid`; prohibit unwrap/expect/panic outside of testing; no secrets; `Redacted<T>`. Authorization: N/A (no transport yet).
- DB/migration: N/A (T03).
- Protocol: unknown event safety, missing usage is `None`. Replay: N/A (T08/T09).
- UI: token and contrast AA tested; headless shell has testing. Responsive, a11y: N/A (T10/T11).
- Plugin: capability tri-state; the mock declares `resume: unknown`.
- Documentation: README for each crate (xtask check), ADR-0016, STATUS.

### Finding (self-review, all Minor/Info, no blocking)
| # | Level | File | Finding | Processing direction |
|---|---|---|---|---|
| R1 | Minor | `crates/domain/src/run.rs:89` | `Interrupting` → `Disconnected` → `ResyncedStreaming` → `Streaming` loses the user's intention to stop | T07: keep flag `interrupt_pending` in run service, or add separate resync state; add test |
| R2 | Minor | `crates/protocol/src/lib.rs:30` | There are no envelopes yet (`event_id`, `occurred_at` for all events) and `provider.capabilities`; `Unknown` lost the type name | T02 |
| R3 | Minor | `crates/application/src/ports.rs:56` | Coincides with `emza_sdk::Support`. Intentionally, because F2 prohibits application → sdk | T05 map 1–1 with test |
| R4 | Minor | `xtask/src/main.rs:293` | Check `[lints]\nworkspace = true` by string comparison, easily incorrect when there is CRLF or white space | Change to parse TOML when T01b adds dependency `toml`, or accept |
| R5 | Info | `Cargo.lock` | Lock created offline takes "highest version in cache", may be different from `poc/P01-rune-ui/Cargo.lock`; Rune still builds and tests headless pass | T01b: diff with lock P01, record the reason for the difference |
| R6 | Info | `crates/storage`, `runtime`, `plugin-host` | New constant or re-export (exception ADR-0016 #5) | Task T03/T05/T07 filled; Any crate that has no content at exit M2 should be deleted |

### Not checked yet
- `cargo deny` (T01b), remote CI, Linux headless.
- Running `emza-desktop` has a window on the real screen: just tested headless `Runtime`, hasn't opened the window yet.
- IME (T00).

## Subsequent QA review (Dev-6, Dev-5)
_Not available yet._ Each DONE task adds an item according to the above pattern.

### M2-T17 · Dev-6 · Review UI T10, T10a, T11 · 2026-12-01

**PARTIAL for all three tasks. Review is not blocked.** The following four functional/UI findings are not security issues. Review on baseline `add2035` of `crates/design-system`, `apps/desktop/src/{dev_source.rs,shell/}` and fixture T02. These files match HEAD when compared. Module `live_source` is being added in parallel under T16. The acceptance sources are [break-task](break-task.md) and [Slice 1 specification](../../../ui/slice-1-screens.md#2-s1--shell-chính).

| Task | Verdict | Rerun command and exit code | Adverse case on copy from `git archive HEAD` at `/tmp/emza-t17-ui.NUob24` |
|---|---|---|---|
| T10 · Design system | **PARTIAL** | `cargo test -p emza-design-system --locked --offline` → **0**, 24 passes. Includes `UnknownValue`, main text contrast, a11y Rune level and no hex in desktop. | `cargo test -j 6 -p emza-design-system --locked --offline t17_` → **101**, 1 failure. Ca `t17_banner_action_contrast_light` tried contrasting the small text of the action banner on a realistic background. F01. |
| T10a · Dev event source | **PARTIAL** | `cargo test -p emza-desktop --locked --offline` → **0**, 33 passes including 7 dev-source tests. `cargo check -p emza-desktop --release --locked --offline` → **0**, 2 warning shell (`unused_mut`, `Loading` not built). `main.rs` protects `mod dev_source` with `cfg(debug_assertions)`. | `cargo test -j 6 -p emza-desktop --locked --offline t17_` → **101**. Ca `t17_tiny_positive_speed_returns_without_panicking` captures panic at a very small positive rate. F02. |
| T11 · Shell | **PARTIAL** | Same command test desktop → **0**, 26 test shell pass. Compare 9 PNG with S1. Loading has skeleton and notification, Empty has CTA, Down has banner and restart button, Ready has header/main/composer frame, 560 px image converts sidebar to rails and composer frame is still in the image. Photo T11 (`docs/delivery/runs/M2/evidence/T11/`) | Same command `cargo test -j 6 -p emza-desktop --locked --offline t17_` → **101**, two shell cases fail. `t17_nan_preference_keeps_default_widths` try prefs broken. `t17_tab_reaches_thread_header` sends a true Tab to Rune headless and records the focus string. F03, F04. |

`cargo clippy -p emza-design-system -p emza-desktop --all-targets --locked --offline -- -D warnings` → **0**. `EMZA_CI_DENY=0 CARGO_BUILD_JOBS=4 scripts/ci-local.sh` → **0**, 9 expected exit gates, including fmt/build/clippy/test and graph tests. `cargo deny` SKIPPED according to the scope of offline UI review. The negative shift resides separately in the copy, not in the CI workspace.

| Finding | Severity · Owner | Evidence, impact and treatment |
|---|---|---|
| F01 · T10 | **Minor · Dev-8** | [ConnectionBanner](../../../../crates/design-system/src/components/connection_banner.rs#L76) fills the background with `surface`, the action text uses [accent](../../../../crates/design-system/src/components/connection_banner.rs#L99). `LIGHT.accent.contrast(LIGHT.surface)` gives **3.33:1**, below **4.5:1** with lower case. Light theme users have difficulty reading action labels. Use text tokens with enough contrast and keep accent for borders or focus if appropriate. Add assertion for action on both themes. |
| F02 · T10a | **Minor · Dev-8** | [Playback](../../../../apps/desktop/src/dev_source.rs#L118) checks the finite and positive speed then divides the offset and calls `Duration::from_secs_f64`. `catch_unwind(|| Playback::new(Scenario::Normal, f64::MIN_POSITIVE))` ghi panic `cannot convert float seconds to Duration: value is either too big or NaN`. Caller debug can interrupt replays. Use conversions with error checking and return, or constrain speed and total time. |
| F03 · T11 | **Minor · Dev-7** | [Prefs::decode](../../../../apps/desktop/src/shell/prefs.rs#L42) successfully parse `NaN`, clamp holds `NaN`. With `sidebar_w=NaN\ninspector_w=NaN\ninspector_open=true`, the default assertion width receives `NaN` instead of `260.0`. Sidebars in wide layouts receive finite numbers, causing incorrect or unstable geometry when starting with broken prefs. Check `is_finite()` for both widths before clamping. |
| F04 · T11 | **Minor · Dev-7** | S1-5 requires sidebar → header → message list. [Thread header](../../../../apps/desktop/src/shell/view.rs#L309) has only text. Ca Tab on Ready 1100×720 says `palette-open → appearance → settings-open → sidebar-settings → sidebar-resize → message-list → composer-slot` then repeats, missing header. [Current test](../../../../apps/desktop/src/shell/tests.rs#L212) starts comparing the sidebar with the message list so this step is missed. When attaching header controls, put headers in focus order and check S1-5 for fullness; Previously kept the criteria at PARTIAL. |

**Untested:** S1-1 ≤1 s on native app with real runtime and real VoiceOver navigation. 560 px and headless images only confirm the composer framework; composer belongs to T13, the runtime source and the front-end project creation thread need to wait for integrations. Image T11 is saved evidence, no latency measurement. This entry is only recorded in `review.md` according to the assignment scope.

## Review QA backend M2-T17 (Dev-5, 2026-12-01) — T02, T03, T04, T05, T07, T09

**Conclusion:** no security Major, no blocking of M2. The running version is the working tree at ~21:00 (not yet committed). T03 and T04 PASS; T02, T05, T07, T09 PARTIAL because there is a finding that needs to be fixed before connecting T08/T16. Breakdown runs on copy `/tmp/m2qa` (rsync, removes `target` and `.git`); Do not edit the code in the repo. Run it on the repo using `CARGO_TARGET_DIR=/tmp/m2qa-target-real`.

| Task | Verdict | Short reason |
|---|---|---|
| T02 protocol (Dev-2) | PARTIAL | Acceptance reached; `"type":7` decodes to `run.completed` (T02-F01) |
| T03 storage (Dev-4) | PASS | Acceptance reached; DB mode 0644 (T03-F01), skip/post-terminal seq (T03-F02) |
| T04 mock (Dev-1) | PASS | 6 deterministic scenarios, channels are blocked correctly; Info only |
| T05 plugin-host (Dev-2) | PARTIAL | Drop survivor progression (T05-F01) |
| T07 runtime (Dev-3) | PARTIAL | Valid input at runtime is rejected by host, run as `failed` (T07-F01) |
| T09 client (Dev-4) | PARTIAL | Only mock transport; 3 Minor (T09-F01..F03) |

### Command to run again on the repo (exit code)
| Command | Exit | Results |
|---|---:|---|
| `cargo test -p emza-protocol --offline --locked` | 0 | 19 pass (10 unit + 9 fixture) |
| `cargo test -p emza-storage --offline --locked` | 0 | 11 pass |
| `cargo test -p emza-providers-mock --offline --locked` | 0 | 15 pass |
| `cargo test -p emza-plugin-host --offline --locked` | 0 | 17 pass (2 + 15) |
| `cargo test -p emza-runtime --offline --locked` | 0 | 8 pass |
| `cargo test -p emza-client --offline --locked` | 0 | 9 pass (1 + 8) |
| `cargo clippy` 6 packages above, `--all-targets -D warnings` | 0 | clean |
| `cargo xtask check-architecture` | 0 | |
| `cargo fmt -p <pkg> -- --check`, 5 packages (except client) | 0 | |
| `cargo fmt -p emza-client -- --check` | **1** | do `crates/client/src/uds.rs` (new file of T08/Dev-1), not `lib.rs` of T09. `cargo fmt --all` also exit 1 due to `apps/server`, `crates/transport`, `crates/telemetry` (T08 is in progress) |

### Ca break (temporary test in `/tmp/m2qa/**/tests/qa_break*.rs`, each `cargo test -p <pkg> --offline --locked --test qa_break -- --nocapture` command, exit 0, the result is printed for reading, not asserted)

**T02 protocol**
| Ca | Results | Reviews |
|---|---|---|
| Missing envelope (`event_id`), including strange events | error `missing field` | right |
| `seq` negative, 2^64, 1.5; `usage` negative; `source` strange; missing `type`; `type` null/bool/array/object; duplicate key | decoding error | right |
| `usage` is missing or null | `None` | right |
| `"type":""` | `Unknown` | right |
| **`"type":7`** (integer) | **decode to `RunCompleted`** | **sai**, T02-F01 |
| `seq:0` | decodeable (spec: starts from 1) | T02-F02 |
| `occurred_at:"hôm qua"` | decodeable; `is_rfc3339_utc("2026-13-45T99:99:99Z")` = true | T02-F02 (recorded as "shape check") |
| `Unknown` serialize again | `"type":"Unknown"` (original type name lost) | Old R2, Info |
| Command `run.nuke` | error `unknown variant` | right |

**T03 storage**
| Ca | Results |
|---|---|
| Event for run does not exist | `E_NOT_FOUND` (FK on) |
| `seq` 0 and `u64::MAX` | `E_INVALID_INPUT` |
| Payload 10 MB | `E_INVALID_INPUT` |
| Replay run of another thread | 0 events (scope correct) |
| Thread title `x'); DROP TABLE run;--` | saved as string, table `run` intact |
| Run `Completed` → `record_run_state(Streaming)` | `E_INVALID_STATE` |
| seq 1, then 9, then 3 | **all three Ok**, T03-F02 |
| Append event after run is `Completed` | **Ok**, T03-F02 |
| Permissions of the newly created DB file | **0644**, T03-F01 |

**T04 mock**
| Ca | Results |
|---|---|
| `EMZA_CHANNEL` = empty, `prod`, `production`, `DEV`, `dev ` (with spaces), not set | exit 78, does not print hello |
| `dev`, `test` | exit 0 |
| `--scenario nope`, `--bogus` | exit 64 |
| Each script (usage, no_usage, error, slow, disconnect, no_interrupt) runs 3 times, fake clock, stdout hash | The 3 hashes are the same in all 6 scenarios |
| garbage stdin + 10MB line + 2 `start` instructions | ignore trash; The second start command returns `failed E_BUSY`; Clear exit, 20 s alarm does not activate |

**T05 plugin-host** (fake provider using shell script)
| Ca | Results |
|---|---|
| The provider spawns a child process (`sleep 300`) and then the host is dropped | **child process is alive** (pgrep sees pid), T05-F01; I killed it manually |
| Provider sends `{"type":N,...}` with N = 0,1,5,6,7,8 | ignored, not an event (different from T02) |
| Line 70,000 bytes without line breaks | `Failed(provider_failed, "invalid frame")` |
| Provider silent, `idle_timeout` 700 ms | `Failed(timeout)` after 702 ms |
| Relative path `sh` | refuse ("must be an absolute path") |
| Hello is not JSON | refuse ("invalid hello") |
| `start` the second time when run is running | `invalid_state` |
| `SpawnSpec.env` contains `AWS_SECRET_ACCESS_KEY` (dummy value) | **provider sees that variable**; host just `env_clear` then transmits exactly what the caller gave, T05-F02 |

**T07 runtime** (add test to copy of `service/tests.rs`)
| Ca | Results |
|---|---|
| Two runs with the same run id | `E_ALREADY_EXISTS` (storage code), the queue is unchanged |
| Text 65 536 / 65 537 bytes / spaces only | Ok / `invalid_request` / `invalid_request` |
| Interrupt wrong thread, wrong run, before dispatch | `invalid_request` all three |
| `ToolFinished` does not have `ToolStarted` | `invalid_provider_event`, run is still alive, next delta seq is seamless |
| Delta arrived late while `Interrupting`, then ack | delta received, ack → `Interrupted` |
| Event after running is terminal | `None`, no echo |
| Provider sends `Completed` when `Started`/`Delta` is not available | **`run.completed` issued** (T07-F03) |
| Pair with host: text 65 000 / 65 530 / 65 536 bytes | Ok / **rejected** / **rejected** |
| Pair with host: 40,000 `"`, 33,000 carriage returns (double JSON), 20,000 emoji (80,000 bytes) | **rejected** (T07-F01) |

**T09 client** (fake transport)
| Ca | Results |
|---|---|
| 10,000 events from run that have never been subscribed | **all 10 000 applied**, 10 000 cursors, T09-F01 |
| Permanent gap (server sends seq 5.. never sends 1..4), 400 events | `RunLost` **7 times**, `RunSubscribe` **25 times**, T09-F02 |
| 200 failed reconnects (~66 minutes) | still `Reconnecting{attempt:200, 15000}`, no final state, T09-F03 |
| `subscribe(since_seq=0)` after applying 1..3 | Server sends back 1..3 → **apply all 3 again** (T09-F04) |
| `observe(0)` | `Duplicate`, skip |
| `from_last(MAX-1)`: `observe(MAX)` twice | `InOrder` both times (T09-F04, cannot be reached because storage blocks > i64) |

### Finding
| Code | Level · Owner | Finding · evidence | How to fix |
|---|---|---|---|
| T02-F01 | **Major (proper, not security) Dev-2** | [`Event`](../../../../crates/protocol/src/lib.rs#L67) use `#[serde(tag="type")]` and `#[serde(flatten)]` in envelope: integer tag is interpreted as variant index. `{"type":7,...}` outputs `RunCompleted`, violating the "run.completed is not falsified" invariant. Valid input not encountered; error or malicious peer is encountered. Same style may be available at `Command` (didn't try). `ProviderEvent` of SDK does not work (try type 0,1,5,6,7,8) | Decode envelope via `serde_json::Value`, get `type` which must be a string then dispatch; or `deserialize_with` for tag. Add fixture `type` number to `tests/fixtures/` |
| T02-F02 | Minor · Dev-2 | Unchecked decoding of `seq>=1` and `occurred_at`. `is_rfc3339_utc` received on month 13 (recorded "shape check"). The client itself removes seq 0 thanks to `SeqTracker`, but the other party using the protocol does not | Add `EventEnvelope::validate()` and call at the edge (client, transport) |
| T03-F01 | Minor · Dev-4 (Dev-1 when doing T08) | DB file created with mode **0644**, contains chat content; parent directory created by the caller. It is safe only if T08 creates the directory `0700`. Up **Security Major** if T08 doesn't do it | `open` put `umask 077` or `chmod 0600` file and `-wal`/`-shm`; T08 test mode folder |
| T03-F02 | Minor · Dev-4 | `append_run_event` accepts the jump seq (1, 9, 3) and the event after run is `Completed`. Recorded in "Unverified (3)". `replay` is still sorted by seq so it reads out in the correct order, but the client will see a fake gap | Reject `seq != max+1` in the transaction, or clearly state that this is runtime work (T07 has already guaranteed `+1`) and add the test in T07 |
| T04 | — | There is no finding at Minor level or higher. Info: channel port is just an environment variable (anyone who sets `EMZA_CHANNEL=dev` can run it); mock reads an entire 10 MB line into RAM. Acceptable because mocks are not released | Check with cargo feature/don't pack mock into release at T01c |
| T05-F01 | Minor for M2, **Major for M3 · Dev-2** | Host only `child.kill()` progresses directly. The real provider (CLI Claude/Codex) spawns child processes; they survive and keep resources. The descendant test in "Unverified" now has the result: **fail** | Run provider in separate process group (`process_group(0)`) and `killpg` on drop/timeout; Windows uses Job Object. Add pgrep test as above |
| T05-F02 | Info · Dev-2 → Dev-1 (T08) | The host does not filter the env itself: the "no env secret passed" acceptance becomes true only if the caller passes the allowlist. Existing test only proves `env_clear` | T08 builds a fixed allowlist; added test at `apps/server` |
| T07-F01 | **Minor→Major function Dev-3 + Dev-2** | Runtime receives text ≤ 65 536 bytes, host refuses when JSON frame ≥ 65 536 bytes (JSON bloom: `"`, newline, emoji). A valid message of ~32 K characters caused `run.failed` with a generic "provider failed" error (`invalid_input` was mapped to `provider_failed`). Users don't know why | Agree on a limit: runtime calculates length after JSON encoding (or lowers `MAX_TEXT_BYTES` ~ 16 KiB), returns `invalid_request` as soon as `start`; map `invalid_input` to `invalid_request`, not to `provider_failed` |
| T07-F02 | Info · Dev-3 | `RunService` returns storage tokens (`E_ALREADY_EXISTS`) and private tokens (`invalid_provider_event`, `queue_full`, `run_busy`) outside the set `protocol::error_code`. T08 needs mapping before wiring | Mapping table + test at T08 |
| T07-F03 | Info · Dev-3 (PO decision) | Provider sends `Completed` right after `Starting` (no `Started`/`Delta` yet) but still outputs `run.completed`. May be valid with empty run; purpose unknown | Record the decision in T07 or request `Started` first |
| T09-F01 | Minor · Dev-4 | `on_event` creates cursors for all `run_id` (`entry().or_default()`) and applies unsubscribed run events; map swells according to the run_id number sent by the server | Ignore run events not in `runs`; only `subscribe` creates cursors |
| T09-F02 | Minor · Dev-4 | Permanent gap: `RunLost` then the cursor is deleted, next event creates a new cursor (`expected=1`) → gap again → repeat cycle. 400 events: 7 `RunLost`, 25 `RunSubscribe`. `RunLost` is not the final state | Keep run in `Lost` state (tombstone), ignore subsequent events until UI calls `subscribe` again (Retry) |
| T09-F03 | Minor · Dev-4 | Acceptance "`disconnected` → `reconnecting` → `resumed`/`lost`": there is `Resumed`, but the connection never goes out to `lost` (200 failed attempts still `Reconnecting`), and `Transport` has no way for the server to report `replay_unavailable` or run does not exist → Lost (S3-8, `slice-1-screens.md` line 141) | Add `ClientEvent::RunLost` when receiving error `replay_unavailable`/`invalid_request` for subscribed run; Decide on the "loss" threshold (number of times or time) for the connection |
| T09-F04 | Info · Dev-4 | `subscribe(run, Some(s))` overwrites the cursor even if it is smaller than the existing cursor → reapplies the old event (UI needs dedupe, T10a's `Dedupe` does). `observe(u64::MAX)` twice pays `InOrder` (`saturating_add`) | `max(cursor, s)`; Use `checked_add` |

### Not verified
- **T09 and T07 with real UDS/SQLite:** mock transport and fake repository only; `crates/client/src/uds.rs` and `crates/transport` (T08) are new, I did not review them.
- **T05 on Linux/Windows**, OS sandbox, real provider (Claude Code/Codex); mock only runs on macOS 27.0.
- **T03:** `kill -9` mid-write, performance, DB partially corrupted.
- **T02:** `Command` with number tag (not tested yet); fixture of T10a in addition to existing fixtures.
- **Effect of break:** The test is temporarily located at `/tmp/m2qa` (outside the repo), the results are read from the printed output, not yet an automated test. If you want to keep it as a regression, Dev-2/Dev-4/Dev-3 convert cases T02-F01, T05-F01, T07-F01, T09-F01/F02 into tests in your crate.
- **`ci-local.sh` full:** can't run again because T08 (`apps/server`, `crates/transport`) is being changed during review; Just run test/clippy/arch according to each package in the table above.

## M2-Dec/T15 · Self-review 2026-12-01

Conclusion PASS for fixture scope, PARTIAL for acceptance needs to follow T13/T16c or native check. Do not add a dependency edge. Limit 10,000 threads, 256 groups, 256 events per run and 64 KiB text fixture in projection Inspector. Raw/clipboard shares a slide according to the allowlist, free text fields are covered before saving to the Inspector. Reviewed and paired the module plug points in the Dev-7 shell, along with the envelope/footer/read-state hook in Chat T14. Viewed 5 Rune images, full CI exit 0. Waiting for independent QA. T12 (`docs/delivery/runs/M2/evidence/T12/README.md`) · T15 (`docs/delivery/runs/M2/evidence/T15/README.md`).

## Finding status after editing (2026-12-01, Dev-1; appended, did not edit the above item)

Crate `runtime` of Dev-3 is edited according to PO's assignment (Dev-3 is stopped). `apps/server/src/wiring.rs` does not touch (Dev-2, T08b).

| Finding | Status | Change | Regression testing |
|---|---|---|---|
| T07-F01 | **FIXED** (waiting for Dev-5 to confirm) | `RunService::start` measures length **after JSON escape** (`json_escaped_len`, `MAX_TEXT_JSON_BYTES = 48 KiB`, leave 16 KiB for envelope + run id), returns `invalid_request` immediately with message "message is too large (limit 49152 bytes after encoding)"; Empty text has its own message; Do not create run row when rejected. `invalid_input` from host while running is now `invalid_request` "provider host rejected the input", no longer `provider_failed` | `emza-runtime` `start_limit_counts_json_escaped_bytes_and_says_why`; `tests/tests/limits.rs`: `json_escaped_len` matches serde_json, and the largest text received with 7 character sets (`"`, newline, emoji, control, `\`, é, a) still has frame host < 64 KiB |
| T07-F02 | **FIXED** | `emza_transport::error_map::{TABLE, port_to_wire}`: runtime/storage code → protocol set; add `QUEUE_FULL`, `RUN_BUSY`, `PROVIDER_QUOTA` to `protocol::error_code`; strange code to `internal` with fixed message (no path exposed) | `error_map::tests` (3): all destinations are in the protocol set; mapping recorded in table; Strange code does not reveal message |
| T05-F02 | **FIXED at tool level, NOT hooked into daemon** | `emza_plugin_host::env::{ALLOWED_ENV, allowlisted}` (PATH, LANG, LC_ALL, LC_CTYPE, TZ, TMPDIR, EMZA_CHANNEL, EMZA_MOCK_SCENARIO). Currently `ProviderConfig::new` only pushes `EMZA_CHANNEL`, so there is no leak yet; This function is a stopgap for adding env | `secret_env_is_dropped_by_the_daemon_allowlist` (real child process does not see `AWS_SECRET_ACCESS_KEY`/`OPENAI_API_KEY`; control case does not see filtering) |

**Remaining work for Dev-2 (wiring.rs, outside my region):** (1) `wire_error` uses `emza_transport::error_map::port_to_wire` instead of private match; (2) `ProviderConfig::new` wrap env with `emza_plugin_host::env::allowlisted`; (3) add test at `apps/server` for both. Until I do that, `queue_full`/`run_busy` still outputs wires under the old code of the runtime (which matches the new code name) and `E_ALREADY_EXISTS` is not mapped.

Command: `cargo test -p emza-runtime -p emza-transport -p emza-plugin-host -p emza-tests-harness --offline` exit 0; `scripts/ci-local.sh` exit 0 (log `evidence/review-fixes/ci-local-20261201.txt`).

## Review QA UI M2-T17 (Dev-5 thay Dev-6, 2026-12-01) — T12, T14, T15

Read code `apps/desktop/src/{sidebar,inspector,banner,chat}`, evidence T12/T14/T15, 2 images T12/T15 (sidebar-light, inspector-dark). Do not edit the code. The test runs on copy `/tmp/m2qa-ui` (temporary test `qa_break` is in the 3 state.rs files of the copy, not yet in the repo). I haven't opened the native version yet, haven't checked the keyboard/VoiceOver/IME.

| Task | Verdict | Reason |
|---|---|---|
| T12 Sidebar (Dev-8) | **PASS headless**, PARTIAL overall | S2-1…S2-6 have test pass. S2-5 is smooth native, VoiceOver has not been tested. There are 3 finding Minor |
| T14 Chat (Dev-7) | **PARTIAL** | S3-7/S3-8 NOT RUN (needs T16), S3-2 exceeds 16 ms in debug, S3-10/11 partially. There is 1 finding **Major** (T14-F01) |
| T15 Inspector + banner (Dev-8) | **PARTIAL** | Redaction stood firm through the break. S5-4 lacks queue, S5-6/8, S6-1…3 partially. There are 4 finding Minor |

### Command ran (real repo, `CARGO_TARGET_DIR=/tmp/m2qa-target-real`)

| Command | Exit | Results |
|---|---:|---|
| `cargo test -p emza-desktop --offline --locked` | 0 | 64 passed (match evidence T12/T15; chat 9, slice 22+) |
| `cargo clippy -p emza-desktop --all-targets --offline --locked -- -D warnings` | 0 | clean |
| `cargo fmt -p emza-desktop -- --check` | 0 | clean |
| `cargo test -p emza-desktop --offline --locked qa_break -- --nocapture --test-threads=1` (copy) | 0 | 10 cases of successful abortion, results are in the table below |

### Ca broke

| Ca | Results |
|---|---|
| Inspector: secret in `error.code`, `error.message`, tool name, `tool_call_id`, `input_summary` (`sk-live-…`, `Bearer abc123`, `password=hunter2`) | PASS: not in Raw JSON; Strange error code to `unknown_error` |
| Inspector: timestamp `2026-02-31`, `2026-04-31`, `2026-02-29` (year 2026) | Accept, output different number of µs → T15-F01 |
| Inspector: 400 consecutive deltas | Keep 256 events, lose `run.started` from Timeline/Raw (time is still correct because saved separately) → T15-F03 |
| Inspector: `Usage` Provider (5/6) then `Usage` Estimate (1/None) then `run.completed` | The observed value is overwritten to Estimate/None → Unknown → T15-F02 |
| Inspector: `run.started` twice | `start` is reset, total time 1 s instead of 10 s → T15-F02 |
| Inspector: delta 40,000 × emoji ZWJ then delta "tail" | Correct truncation at 65,536 bytes, valid UTF-8, "tail" omitted without warning → T15-F04 |
| Inspector: `seq` jump 1→900, `seq=u64::MAX` then seq 2 | Jump is received without warning (T09 lo gap). After `u64::MAX` all events are rejected (Info) |
| Chat: 64 × 1 MiB delta | Keep the full 64 MiB in `Run.text` → T14-F02 |
| Chat: delta at `Interrupting`, after `Interrupted` | While Interrupting is still connected (correct S3-4: only locked when runtime confirms); After Interrupted no connection: PASS |
| Chat: `run.failed` with message `Bearer abc123 /Users/demo/.ssh` | State keeps the string intact; view printed to screen → T14-F01 |
| Chat: `Usage` input = `u64::MAX`, output = 1 | `checked_add` → Unknown, no panic: PASS |
| Sidebar: thread names have `\n`, `\0`, U+202E (reverse), U+200B | All accepted → T12-F01 |
| Sidebar: 60 × ZWJ family emoji (300 code points) | Rejected even with only 60 visible characters → T12-F02 |
| Sidebar: search by string NFD with header NFC; "İ" | NFD: 0 results → T12-F03. Uppercase/usually marked: PASS |
| Sidebar: 10,000 threads then create more | Deny, `capacity_error=true`, unchanged list: PASS. 300 times creating a group, stopping at 256: PASS |
| Sidebar: archive twice, select deleted thread, rename non-existent id | Don't panic. Rename non-existent id return `true` and close dialog → T12-F04 |

### Finding

| Code | Level | Owner | Description, file:line |
|---|---|---|---|
| T14-F01 | **Major** (light security) | Dev-7 | `chat/view.rs:181` and `:194` print `error.code` and `error.message` natively to the screen and accessibility label. T15 considers this same field as untrusted and covers it all (`inspector/state.rs:129-131`, `:264`). Break: message containing `Bearer abc123` and path is still in state, rendered. **Recommend**: use code/message from the safe list like `safe_error`, or mask the message. It's just a fixture so it's not really revealed yet. There is no channel out to the machine, so I do not recommend blocking M2, but it must be fixed before T16c because then the message is from the real provider. **PO decides whether to block or not.** |
| T14-F02 | Minor | Dev-7 | `chat/state.rs:97` `Run.text` has no limit (inspector limit is 64 KiB). Provider errors can fill memory. Add cap and "cropped" mark. |
| T14-F03 | Minor | Dev-7 | `chat/state.rs:76` `Run::apply` unchecked `run_id`; only inspector checks (`inspector/state.rs:88`). When T16c has events from multiple runs, the events from other runs will be appended to the last bubble. Doesn't happen because `Dedupe` locks by (run_id, seq) and fixture 1 run. |
| T14-F04 | Minor | Dev-7 | `chat/state.rs:112-123` "Running tool" status stuck until it stops shaking if `tool.finished` (gap) is lost. Need an exit rule when there is a delta or when there is a gap. |
| T12-F01 | Minor | Dev-8 | `sidebar/state.rs:181,209` refers to `trim()`. Names with line breaks, NUL, U+202E (pseudo-file extension), and strings containing only U+200B are all accepted. Control/formatting characters should be suppressed and names containing only invisible characters should be considered null. |
| T12-F02 | Minor | Dev-8 | `sidebar/state.rs:182,210` limit 200 counts code points (`chars().count()`), not grapheme. Emoji ZWJ 60 visible characters have been rejected. |
| T12-F03 | Minor | Dev-8 | `sidebar/state.rs:241-244` searches for NFC denormalization. The NFD string pasted from the macOS filename does not match the NFC header. T13 standardizes NFC when sending; The same rules should be used for searches. |
| T12-F04 | Minor | Dev-8 | `sidebar/state.rs:208-219` `rename` returns `true` and closes the dialog when the id is gone (the thread is deleted when the dialog opens). Should return false. |
| T15-F01 | Minor | Dev-8 | `inspector/state.rs:308-310` only checks months 1–12, days 1–31. `2026-02-31`, `2026-04-31`, `2026-02-29` are received and converted to another time. Need to check date by month/leap year (or edit at `emza_protocol::is_rfc3339_utc`, Dev-2). |
| T15-F02 | Minor | Dev-8 | The second `inspector/state.rs:102-106` `run.started` resets `start` (total 1 s instead of 10 s). `:114-122` `Usage` eventually overwrites even if the field is `None` or lower source, so the observed number becomes Unknown. Should only receive the first `run.started` and combine usage by field. Chat footer has the same override (`chat/state.rs:78-89`). |
| T15-F03 | Minor | Dev-8 | `inspector/state.rs:138-140` keeps the last 256 events, discards the first event like `run.started` without reporting on Timeline/Raw. Need the line "old N events removed". |
| T15-F04 | Minor | Dev-8 | `inspector/state.rs:110-112` cuts text at 64 KiB and removes deltas afterwards, no sign on UI. |
| T15-F05 | Info | Dev-8 | Image `inspector-dark.png`: "Stream time 0.000 ms (observed)" when running has only 1 delta. Should show "—" instead of 0 labeled observed. The "Connected/Disconnected" label in the top bar is in English, the rest is in Vietnamese. |

### Compare acceptance

- **S2-1…S2-6:** has a test pass that matches evidence. There are no automated tests for: native, VoiceOver 1,000 line trackpad drag.
- **S3-1, 3, 4, 5, 6, 9, 12:** test pass. **S3-2:** PARTIAL is correct as evidence (p95 49 ms in debug, not measured native/release). **S3-7, S3-8:** NOT RUN, wait for T16. **S3-10, S3-11:** PARTIAL.
- **S5-1…S5-3, S5-5, S5-7, S5-9, §8:** test pass, crack does not reveal secret. **S5-4:** missing queued landmark (recorded Unknown). **S5-6, S5-8:** PARTIAL. **S6-1…S6-3:** simulation only.

### Evidence is lacking

- **T12:** There is no separate command log (README points to `T15/ci-local.txt`, no exit code of `--snap` command), only 1 image per theme in default state. Missing images/trees for search, rename, group dialog, empty state, `load_error`, 1,000 line list, rail/drawer. There is no accessibility tree for S2-3 even though the README says it is checked.
- **T15:** There is no separate test log for the inspector/banner section (only `ci-local.txt` 3,382 lines), no Raw Events/Timeline/Tools image, Reconnecting/Restored banner image, light image for overlay, no Rune tree file. Only the Overview is seen in the Unknown/Disconnected state, so S5-3 (observed), S5-5 (redaction), S6-2 (restored) only have evidence in testing, no photos.
- **T14:** more complete evidence (6 images, 6 JSON trees, log headless exit 0). The number "44/44" in README T14 is different from the current number (64); it's the timing that's different, not the error.

### Not verified

Native version (keys, trackpad, VoiceOver, IME), `scripts/ci-local.sh` (not running again), release build, S3-7/S3-8/S6 with real daemon (T16c), duplicate group name on the new sidebar (the shift runs when there are 256 groups so the result is invalid), T13 composer (not yet available).

## Finding status T14-F01 and new finding T16c-F01 (TL replaced Dev-7, 2026-12-01; appended, did not edit the above section)

| Finding | Level | Status | Change | Regression testing |
|---|---|---|---|---|
| T14-F01 | Major | **FIXED** (waiting for Dev-5 to confirm) | `apps/desktop/src/chat/view.rs` `safe_error`: show known code of `emza_protocol::error_code` plus desktop `disconnected`/`protocol`, with fixed message; strange code to `unknown_error · Run gặp lỗi.`. `error.message` was never rendered or included in the a11y label | `chat::tests_composer::t14_f01_error_text_from_the_wire_is_never_shown`: 3 shifts (`run.failed` has `Bearer FAKE_tok_123` + `.ssh`, strange code `sk-FAKE-in-code`, start refused). 2 mutations (show original message; show original code) both exit 101. Native image with real daemon: `evidence/T16c/native-error-masked.png` |
| T16c-F01 | Minor | **FIXED** (waiting for Dev-5 to confirm) | Found on native image: string without break (hash, URL, base64) goes out the window because `.wrap()` only breaks at whitespace. Add `.wrap_anywhere()` (Rune rev `71add23e`) in run body (`chat/view.rs`) and rich view paragraph (`chat/format.rs`) | `chat::tests_composer::t16c_long_unbroken_token_wraps_inside_the_transcript`: 600 glyph, stream/done/rich phase must be in transcript and higher than 150 px. If you remove each fix, the test fails (22 px, 91 px). Before/after photos: `evidence/T16c/native-streaming-overflow-before-fix.png`, `native-streaming.png` |

**Still open, outside my region (Dev-8):**

- `inspector/state.rs` `safe_error` only maps 3 error codes. Should use the same function with chat so that both places display the same error.
- `crates/design-system` `StreamText` still uses `.wrap()`. Chat has wrapped `.wrap_anywhere()` on the outside; should be moved into component.
- The table cell in `chat/format.rs` (144 px wide) has not been edited and has not been tested.

Command: `cargo test -p emza-desktop --offline --locked` (81 passes, 1 ignored). `scripts/ci-local.sh` exit 0, 253 passes (`evidence/T16c/ci-local-20261201-f01.txt`). `scripts/dev-desktop.sh --check` exit 0, 3/3 (`evidence/T16c/dev-desktop-check-20261201-f01.txt`).

## T16c rework according to 4 PO points (TL replaced Dev-7, 2026-12-01 ~22:00; appended)

| Finding | Level | Status | Cause/change | Regression testing |
|---|---|---|---|---|
| T14-F01 (ca PO) | Major | **FIXED** (waiting for Dev-5 to confirm) | Do not change the code: `safe_error` was covered from the previous round. Add message `"Bearer abc123 /Users/demo/.ssh"` according to PO | `t14_f01_error_text_from_the_wire_is_never_shown`: The original string and fragments (`Bearer`, `abc123`, `.ssh`, `/Users/`) are not in the text or labels. Mutation exit 101 |
| T16c-F02: key does not enter input box on real window | Major | **FIXED** | After opening the app, no element has focus, so the key the person typed before clicking (and CGEvent) is ignored. Headless doesn't see an error because the test sends the key directly to the focused element. Fix: `chat/live.rs` `focus_when_shown(composer::INPUT)` when bootstrap switches to Ready | `t16c_composer_has_focus_after_bootstrap_without_a_click`; mutation exit 101. Native: `evidence/T16c/native-typed-no-click.png`, `native-streaming.png`, `native-done-slow.png` (type without clicking) |
| T16c-F03: macOS button overrides titlebar text | Minor | **FIXED** | Use Rune's `App::titlebar(Titlebar::new(40))` and padding `Cx::chrome_insets()` on both sides | `titlebar_keeps_clear_of_the_window_controls`; 2 mutation exit 101. Before/after photos: `window-idle.png` / `native-idle-breadcrumb-statusbar.png` |
| T16c-F04: live sidebar shows sample group "research" | Minor | **FIXED** | `chat/live.rs` replace the sample group with the daemon thread's group when there are no threads (using the sidebar's public API) | `t16c_live_sidebar_has_no_sample_groups`; mutation exit 101 |

- **Point 4 (Breadcrumb, StatusBar, Avatar):** Chat header uses `Breadcrumb` (has `Avatar`), window footer uses `StatusBar`. Test `t16c_fixture_chat_has_breadcrumb_header_and_unknown_status_bar` and live music in `t16c_bootstrap_lists…`; 4 mutations exit 101.
- **Review notes:** Connection status now appears in 2 places (badge titlebar and `StatusBar`). It's possible that VoiceOver reads it twice, haven't tried it yet. Design/Dev-8 choose a spot.
- **Command:**
  - `scripts/ci-local.sh` exit 0, 257 pass (`evidence/T16c/ci-local-20261201-rework.txt`).
  - `scripts/dev-desktop.sh --check` exit 0, 3/3 (`evidence/T16c/dev-desktop-check-20261201-rework.txt`).
- **Not tested:** real human typing, A-IME-1…4, VoiceOver.

## T17 follow-up: finding still open of T12/T15 + point "still open outside the zone" (Dev-8, 2026-12-02)

| Finding | Level | Status | Change | Regression testing |
|---|---|---|---|---|
| Placeholder "Find thread..." is off | Minor | **FIXED** | `sidebar/view.rs` `field()` add `.align_y(Align::Center)` (Rune `text_align_y`: default top) | photo `evidence/T17-fixes/native-inspector-search-{dark,light}.png` |
| T12-F01: receiving thread name `\n`, `\0`, U+202E, invisible string | Minor | **FIXED** | `sidebar/state.rs` `valid_title`: block dangerous control + `Cf` (keep ZWNJ/ZWJ for emoji/Indic), block U+2028/2029, names containing only invisible characters are considered empty | `sidebar::state::tests::title_rejects_controls_formats_and_invisible_only_text` |
| T12-F02: limit of 200 code points, ZWJ emoji rejected | Minor | **FIXED** | Count grapheme clusters (`unicode-segmentation`) instead of `chars().count()` | `title_limit_counts_graphemes_not_code_points` (60 ZWJ family clusters = 200 graphemes, >200 code points still accepted) |
| T12-F03: NFC denormalized search | Minor | **FIXED** | `refresh()` standardizes NFC both query and title before `to_lowercase` (`unicode-normalization`) | `search_matches_across_nfc_and_nfd` (both ways NFD/NFC) |
| T12-F04: rename deleted id to `true`, close dialog | Minor | **FIXED** | `rename()` returns `false` and keeps the dialog when the id is gone | `rename_of_a_missing_thread_keeps_the_dialog` |
| Connection status appears in 2 places (English badge + Vietnamese StatusBar) | Minor | **FIXED** | Remove `connection_badge` from titlebar; Only `StatusBar` left with Vietnamese label (`Health::word`) | `connection_status_lives_only_in_the_status_bar`, `unknown_connection_says_unknown_never_connected` |
| `inspector/state.rs` `safe_error` only maps 3 codes (still open point T16c) | Minor | **FIXED** | Bring the full `safe_error` of chat to `apps/desktop/src/safe_error.rs`, shared by chat and inspector; inspector now has 10 map codes `error_code` + `disconnected`/`protocol` | `inspector::state::tests::failed_run_never_shows_the_wire_message_or_an_unknown_code` (message `Bearer abc123 /Users/demo/.ssh` → `unknown_error`, did not enter Raw JSON) |
| T15-F01: `2026-02-31` received | Minor | **FIXED** | `timestamp_us` checks date by month + leap year (`days_in_month`) | `timestamp_rejects_impossible_calendar_dates` |
| T15-F02: `run.started` second reset clock; `Usage` Estimate overrides Provider | Minor | **FIXED** | `Run::apply` inspector: only get the first `start`; Provider source usage is authoritative, Estimate/Unknown is not subsequently overwritten. `chat/state.rs` `Run::apply` add `usage_source` same rule to footer | `duplicate_run_started_does_not_reset_the_clock`, `late_usage_cannot_downgrade_provider_numbers`, `chat::tests::late_usage_cannot_downgrade_observed_tokens` |
| `StreamText` is still `.wrap()` (point still open T16c) | Minor | **FIXED** | `crates/design-system` `StreamText::view` use `.wrap_anywhere()`; Remove `.wrap_anywhere()` from `chat/view.rs` | test `s3_9b` + `t16c_long_unbroken_token_wraps…` exists |
| Table cell `chat/format.rs` (144 px) does not wrap long words | Minor | **FIXED** | Cell text changes `.wrap()` → `.wrap_anywhere()` | `s3_9b_table_cells_break_long_words_inside_the_fixed_width` (200 characters without wrapping, height > 40 px) |

**New dependency:** `unicode-normalization =0.1.26`, `unicode-segmentation =1.13.3` (exact pin, only used by `emza-desktop`; added `allow` in updated `docs/architecture/dependency-graph.md`, `Cargo.lock`). `unicode-segmentation` is already a transitive dep of Rune, so there is no additional binary besides `unicode-normalization`.

**Still open (out of scope this time):** T14-F02 (cap `Run.text`), T14-F03 (run_id in chat), T14-F04 (ToolRunning stuck), T15-F03 (line "N events removed"), T15-F04 (64 KiB cutoff mark), T15-F05 "0.000 ms observed" part (English badge part is gone because remove badge). T15-F02 "Incorporate usage by field" section only blocks source downgrade, does not merge each field.

**Command:**

- `cargo test -p emza-desktop`: exit 0, 95 passes, 1 ignored (`chat::tests_live_daemon`, run via `--check`).
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T17-fixes/ci-local.txt`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T17-fixes/dev-desktop-check.txt`)).
- Photo: `evidence/T17-fixes/native-inspector-search-{dark,light}.png` (`--snap` headless; `screencapture` is not available because the terminal lacks Screen Recording).

## M2-T18 — Design system (Design self-review, 2026-12-02)

**Verdict:** PASS for crate/docs section (deterministic gate). Independent review: **not yet available**. The app has not been applied yet, so "interface meets requirements" **has not** been confirmed.
- Test: `cargo test -p emza-design-system` exit 0 (49 passes, including HC AAA, focus ring ≥3:1, icon with name + touch area ≥28 pt, reduced motion, density, gallery 16 appearance). `scripts/ci-local.sh` exit 0.
- Dependency graph: unchanged (no new crate); rune-kit only via design-system.
- Finding corrected while working: HC-light accent `#005A3C` 6.66:1 → `#004D33`.
- Still open: see `docs/ui/design-system-audit.md` section 5.

## M2-T19 — Design system in app (TL replaced Dev-7/Dev-8, self-review, 2026-12-02; appended)

**Verdict:** deterministic gate PASS (ci-local exit 0; `dev-desktop.sh --check` exit 0; 10 new `t19_*` test). Independent review: **not yet available** (waiting for Dev-6). The photo is `--snap`, not the real window.

| PO Section | Status | Major changes | Test headless |
|---|---|---|---|
| 1. Titlebar | **Done** | `shell/view.rs` `titlebar()` = `kit::titlebar` + `IconButton` ⌘K "Command panel", "Inspector" (⌘⇧I, pressed when opened), "Settings" (⌘,); remove the "appearance" button | `t19_titlebar_actions_are_named_icon_buttons`, `t19_inspector_toggle_button_and_shortcut_agree` |
| 2. Sidebar | **Done** (except project switcher) | `sidebar/view.rs`: Inbox/My Work/Calendar is `SidebarRow` disabled (opacity, not Tab stop), header project (heading), `SidebarHeader` group with icon button Create new group/Thread; "Settings" footer is `SidebarRow` | `t19_sidebar_uses_kit_rows_and_icon_actions` |
| 3. Header thread | **Done** | `shell/header.rs` (new): `Breadcrumb` + `SegmentedControl::as_tabs` 5 tabs, only Chat enabled; tab `fit` when pane ≥ 440 + pad, narrower then shrink the pane (keep S1-2 at 400 px) | `t19_thread_header_has_breadcrumb_and_chat_tab_only` |
| 4. Composer | **Done** (except `@` button) | `chat/composer.rs`: Attach `IconButton` disabled for reason, Send `ARROW_UP` Primary, Stop `SQUARE`; focus ring according to token; Law T13 remains the same | `t19_composer_toolbar_is_icon_buttons_with_names_and_focus_ring` + old T13 test |
| 5. Theme | **Done** headless | `state.rs` `theme()` from `Appearance` (prefs `high_contrast`, `compact`) + `cx.is_reduced_motion()`; Settings: By system/Dark/Bright (session), Compact/Comfortable and High contrast (save prefs) | `t19_settings_switch_contrast_and_density_and_save_them`, `t19_reduced_motion_follows_the_system`, `prefs` round-trip |
| 6. Inspector | **Intentional bias** | Keep separate px handles (360, 320–480, default close, float below 1100); **don't** use `kit::split_pane` (to scale, first frame not measured) | `t19_inspector_toggle_button_and_shortcut_agree` (360 wide) + old S1/S5 test |
| 7. Shortcuts, palette | **Done** (except ⌘P) | Palette ⌘K: New Thread, Settings, move to ≤6 threads; ⌘N; ⌘⇧I; order Tab sidebar → tab header → message list → composer → inspector | `t19_palette_switches_thread_and_cmd_n_creates`, `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` |
| 8. Hover bot | **Done** | `chat/view.rs` `bot_actions`: Copy (clipboard), Retry (failed/interrupted only, always visible), Inspect; show when hover/focus in bubble (`hover_group` + `group_opacity`) | `t19_bot_hover_actions_copy_inspect_and_retry_only_when_failed` |

**Minimum edit `crates/design-system`** (recorded in audit item 4): `kit.rs:12` re-export `KitState`; `components/icon.rs:138` `IconButton` disabled now reports to kit (dimmed 0.5, exits Tab order). Previously, the disabled button looked like an enabled button: this was **T18's bug**, fixed.

**`slice_tests.rs`** only changed assert: 4 where reading the thread title via helper `header_title()` because the title is now in `Breadcrumb` (reason is in the doc comment). `shell/tests.rs` s1_4 changed to Dark/Light in Settings because the appearance button on the titlebar was removed.

**Self-review (review-checklist):**
- Boundary: app only uses rune-kit via `emza_design_system::kit`; no additional dependencies; `check-architecture` and `check-graph` exit 0.
- Security: immutable data flow; The Copy button copies `run.text` displayed (no raw wire errors are copied; `safe_error` remains the same). No credential in fixture/log.
- Debug-only: `EMZA_DEV_PALETTE` is in `slice_playback.rs` (`cfg(debug_assertions)`), not in release.
- Remaining Risk (Minor):
  - The palette does not have a search/filter box.
  - Dark/Light selections are not saved every time the app is opened.
  - The Send Primary button is not emerald color (audit item 5).

**Unverified:** VoiceOver, real IME (A-IME), keyboard on real windows, reduced motion enabled from macOS, compact image in app.

**Command:**
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 296 passes / 0 failures / 1 ignored (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/ci-local.log`)). As for `emza-desktop`: 106 passes, 1 ignored.
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/dev-desktop-check.log`)).
- Image: 13 PNG + a11y tree, dark/light/HC × shell idle, chat answered, inspector open, ⌘K open (README (`docs/delivery/runs/M2/evidence/T19-app-design-system/README.md`)).

## M2-T20 — UI smoothing according to opencode demo (TL, self-review, 2026-12-02; appended)

**Verdict:** deterministic gate PASS (ci-local exit 0; `dev-desktop.sh --check` exit 0; 12 new `t20_*` test). Independent review: **not yet available** (recommended Dev-6). The photo is `--snap` offscreen, not the real window. 8-point table and file: Evidence T20 (`docs/delivery/runs/M2/evidence/T20-ui-polish/README.md`).

| Point PO | Status | Test headless |
|---|---|---|
| 1. Remove box layout, inset panel, light on sidebar, sidebar collapse button | **Done** | `t20_content_is_an_inset_rounded_panel_without_titlebar_band`, `t20_actions_breadcrumb_and_tabs_share_the_panel_header`, `t20_sidebar_collapses_to_the_rail_and_expands_back`, `window_controls_stay_clear_of_sidebar_top_and_panel_header` |
| 2. Chat column ≤760 middle, bubble user ≤560 | **Done** | `t20_messages_and_composer_share_a_centred_reading_column` |
| 3. Composer 2 lines, short placeholder, key hint in tooltip, Send emerald | **Done** | `t20_composer_is_taller_with_short_placeholder_and_accent_send` + test T13 |
| 4. Sidebar has little meta | **Done** | `t20_sidebar_has_no_section_labels_or_soon_tags`, `t20_thread_meta_rests_hidden_unless_selected_or_hovered` |
| 5. Flat tab in the same row | **Done** | `t20_flat_tabs_keep_tablist_semantics_and_wrap_on_narrow_panels` |
| 6. Bot: remove "Done", "Used N tools ›" | **Done** | `t20_finished_reply_has_quiet_status_and_collapsible_tools` |
| 7. Status in the footer panel | **Done** | `t20_status_bar_is_inside_the_content_panel` |
| 8. Text/grid token, no hardcode | **Done** | `t20_type_scale_reading_ui_caption`; The new token records audit item 4 |

**Finding automatically detected from image (edited):** T20-F01 (Major, closed) `apps/desktop/src/shell/view.rs` `content()`: `main` background draws over the left/right content panel border (clear in HC). Edit: panel `.padding(border_width)`, overlay inspector calculates based on panel body width. The new assert is red when an edit is removed, green when available.

**Old UI Assert changed:** `chat/tests.rs` (Completed no longer has text, label keeps "Completed"), `chat/tests_composer.rs` s4_2 (viewport / `MIN_LINES`), `slice_tests.rs` s5_9 (right edge follows `panel-body`), `shell/tests.rs` s1_1 + traffic light test, `shell/tests_t19.rs` (header/sidebar/background color). The reason is listed in the comments in the test and README evidence.

**Self-review (review-checklist):**
- Boundary: rune-kit only via `emza_design_system::kit`; no additional dependencies; `check-architecture`, `check-graph`, `cargo-deny` exit 0.
- Do not hardcode hex in the changed view; The new measurement is a token (`size::USER_BUBBLE`, `TAB_INDICATOR`, `CAPTION_ICON`, `PANEL_INSET`) or a constant with a name and reason (`MAC_LIGHT_H` 14 = macOS lamp diameter).
- Behavior remains the same: T13 composer/IME (green T13 test), live_source (`--check` 3/3), Tab order (`t20_tab_order_and_shortcuts_survive_the_new_header`, `t19_tab_order_…`), ⌘K/⌘N/⌘⇧I, hover actions, safe_error.
- A11y: Completed status is still element role status + live region, just does not draw text; disabled tab out of Tab order, with reason tooltip; The tool line is a button with `expanded`.
- The new pref `sidebar_collapsed` is saved with the device prefs file, the strange value falls back to default (round-trip test).

**Remaining Risk (Minor):**
- Rail mode (< 800): traffic light overlaps the upper left corner of the panel border.
- The focus ring of the search box is on the inner input, not on the border box.

**Unverified:** light position on real macOS window, VoiceOver reading hidden status, real IME, keyboard on real window.

**Command:**
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 310 passes / 0 failures / 1 ignored (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local.log`)). As for `emza-desktop`: 119 passes, 1 ignored.
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check.log`)).
- Photos: 9 PNG + a11y tree 1440x900 (dark/light/HC dark × chat, ⌘K, inspector), command at `snap-commands.log` (9/9 exit 0); collage with `demo/opencode/session-top.png` and `session-light.png`.

## M2-T20-fix — Traffic lights covered (TL, self-review, 2026-12-02; appended, did not edit the above item)

**Verdict:** deterministic gate PASS. `ci-local` exit 0 (315 passes / 0 fails / 1 ignored). `dev-desktop.sh --check` exit 0 (3/3). Added 5 new tests (4 in `shell/tests_lights.rs`, 1 in `layout.rs`). Each edited part has been back-tested: when removed, there is a red test. Independent review: **not yet available** (recommended Dev-6). Tested with numbers and `--snap` offscreen, **not** tested on real window. Details: Evidence T20 › T20-fix (`docs/delivery/runs/M2/evidence/T20-ui-polish/README.md`).

**Root cause:** The rail is fixed at 48 pt so the panel starts at x = 56, which is within the macOS light range (x 16–76). The edges and corners of the panel run below the zoom button. This risk is recorded in section T20 above ("rail: light over panel corner") but ranked Minor; Test T20 only checks header content, while Rune's `--chrome` only counts letters/icons/buttons.

| Request PO | Status | Test / evidence |
|---|---|---|
| 1. The light is on the window background when the sidebar is open / collapsed / narrow (including 420) / fullscreen | **Done (number)** | `lights_sit_on_the_window_background_in_every_layout` (12 width × 2), `collapsed_rail_clears_the_traffic_lights`, `full_screen_keeps_the_rail_narrow_and_moves_below_the_reveal`; 6 snap `fix-lights-*` (`--chrome`: 0 overlapping) |
| 2. The light area and the upper bar can drag the window, double-click zoom | **Done (number)** | `titlebar_height_drags_and_double_clicks_in_every_layout` (Drag then DoubleClick in 6 points × 4 layout; button on row still receives clicks) |
| 3. Headless test each state | **Done** | 4 test `tests_lights` + `layout::rail_widens_to_clear_the_window_controls` |
| 4. Keep old behavior and tests | **Done** | 120 old tests of `emza-desktop` are still green. Do not edit any asserts; just corrected the wrong comment in `shell/tests.rs` |

**Decision (reversible, small diff):**
- Rail width `max(48, chrome_insets.leading)`, use Rune number instead of constant 78. Choose to loosen the rail instead of pushing the panel down at the rail: still keep the panel at full height of the window and the light on the rail base. For windows ≥ 1100, the dock inspector rule still calculates by 48 because the extra 28 pt doesn't change the result; `layout.rs` has a test for this.
- Drawer (< 560): Rune's demo kit puts a light in the card header when the sidebar is closed, but the PO requires a light on the window background in all states. So the header row comes out of the panel, lying on the window background; The panel starts right below, the chat area height remains unchanged.
- `titlebar-drag` is transparent, at lowest z. Rune's hit-test ignores elements that don't have a handler, so this area receives clicks in an empty space while the button above holds the click.

**Finding:**
- T20-FIX-F01 (Minor, open). `apps/desktop/src/shell/layout.rs:91`: dock inspector rules still use `RAIL` (48), not actual rail width. The results are currently unchanged (tested), but if `BP_INSPECTOR_DOCK` is reduced in the future, `leading` must be transferred to `compute_with`.
- T20-FIX-F02 (Minor, open, needs UX). Deviation `slice-1-screens.md` §2: on macOS rails are 76 wide, not 48; In the drawer, the header is outside the panel. Need Design to confirm or update spec.

**Self-review (review-checklist):**
- No new hex/px hardcode in view: use `size::PANEL_INSET`, `TITLEBAR_H`, `insets.*`.
- Do not add dependencies.
- `rune`/`rune-kit` are available only via public APIs (`Chrome`, `ChromeInsets`, `TitlebarAction`, `Runtime::set_chrome_insets`, `take_titlebar_action`).
- The dev variable `EMZA_DEV_DRAWER` is only available in `slice_playback.rs`, but that module is only built in the debug version.

**Not verified:**
- Lights on real macOS windows (project owner rerun `scripts/dev-desktop.sh`).
- Real fullscreen (menu bar appears).
- Double-click zoom and drag the actual window.
- Windows/Linux (no computer).

**Command:**
- `cargo test -p emza-desktop --bin emza-desktop -- tests_lights`: 4/4 passes. Backtest 4 times (remove a part and fix each time), each time there is a red test.
- `cargo clippy -p emza-desktop --all-targets -- -D warnings` clean; `cargo fmt --check` clean.
- `scripts/ci-local.sh`: exit 0 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local-fix.log`)).
- `scripts/dev-desktop.sh --check`: exit 0 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check-fix.log`)).
- 6 snap dark `--chrome`, 6/6 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T20-ui-polish/snap-commands.log`)).

## M2-T21 — Control polish 3rd time (TL, self-review, 2026-12-02; appended, did not edit above item)

**Verdict:** deterministic gate PASS. `ci-local` exit 0 (328 passes / 0 fails / 1 ignored). `dev-desktop.sh --check` exit 0 (3/3). There are 13 new headless tests (7 in `apps/desktop/src/shell/tests_t21.rs`, 6 `t21_*` in `crates/design-system/src/components/tests.rs`) and 1 old UI assert changed for a reason. 10/10 points a–j **done (headless + `--snap` offscreen)**, **not yet** tested on real window. Independent review: **not yet available** (recommended Dev-6). Details: Evidence T21 (`docs/delivery/runs/M2/evidence/T21-control-polish/README.md`).

| Request PO | Status | Test / evidence |
|---|---|---|
| a. Flat Composer: light fill, 1 px border, radius 16, no shadow | **Done** | `t21_composer_frame_is_a_flat_field_with_a_hairline`; collage composer |
| b. Chip caption "Context: Unknown" | **Done** | `t21_context_chip_is_one_caption_line_with_unknown` |
| c. Send disabled muted, emerald when enabled | **Done** | `t21_send_is_muted_when_disabled_and_accent_only_when_enabled`; `chat/tests_t20.rs` (assert change) |
| d. Paperclip 16, secondary, aligned | **Done** | `t21_attach_glyph_is_16`, `t21_disabled_attach_is_secondary_ink_and_inert` |
| e. Footer has folder + caption 11/16 secondary | **Done** | `t21_status_bar_has_folder_glyph_and_panel_padding` |
| f. Popover Floating setting, anchored below the button | **Done** | `t21_settings_is_a_raised_popover_under_the_settings_button`; collage Settings |
| g. Segmented height 28, letter 13 | **Done** | `t21_segmented_is_28_tall_with_13pt_text_and_a_clear_selection` |
| h. "High Contrast" row + flat switch | **Done** | `t21_high_contrast_is_a_setting_row_with_a_flat_switch` |
| i. Title caption; Reduce read-only movement; remove redundant sentences | **Done** | `t21_settings_spacing_and_section_captions`, `t21_motion_is_a_read_only_row_and_no_filler` |
| j. 4 px grid (16 / 16 / 8) | **Done** | `t21_settings_spacing_and_section_captions` |
| Added: ⌘Do not use with popover surface, caption group title | **Done** | `t21_palette_uses_the_popover_surface_and_a_caption_title` |
| Added: inspector dock only 1 border | **Done** | `t21_docked_inspector_has_a_single_edge` |

**Decision (reversible, small diff):**
- **Popover, segmented, switch are kit presets**, not hand drawn: `kit::popover::anchored` + `popover::raised`, `SegmentedControl::fit`, `Switch::flat`. Measurements are placed in presets `kit::segmented` / `kit::switch` and tokens `size::POPOVER`, not in views.
- **Label "By system" → "Automatic"** in segmented: 3 equal columns in 320 cuts text. "Auto" matches the demo's "Auto".
- **Knob switch is white in both themes:** palette kit to knob = text color, so the light knob comes out black.
- **(d):**
  - Glyph Ghost uses `text_secondary`, synchronized with `Icon`, chip, footer. This changes both the icon header and hover actions, a bit darker than `icon_muted`.
  - Ghost disabled does not dim. Choose this instead of just editing the Attach button alone, so that all Ghost glyphs are the same color.

**Finding:**
- **T21-F01 (Minor, open; existing before, not created by T21).** `apps/desktop/src/shell/view.rs:602` and `:613`: `overlay_box` also px numbers `420`, `32`, `200`, `64` (pallet maximum width, margin, minimum width, top). Suggestion: add token `size::PALETTE` and use `space::*`.
- **T21-F02 (Minor, open, needs UX).** `crates/design-system/src/components/icon.rs`, Ghost disabled: looks like Ghost is on. The disabled state is only shown by no hover, no focus, reason tooltip and a11y `disabled`. Currently only applies to the Attach button. Need to confirm by Design, or choose a separate ink level for disabled.
- **T21-F03 (Info).** Popover dark: `surface_raised` near window background color; background separation based on thin border + shadow. Need to see it on the real compositor.
- Fixed while working: the hover test of (d) initially measures `fill`, which is the original fill, not the overlay, so the pass is empty. Backchecking with the Ghost button turned on shows that the test is not red. Changing to measure `ElementInfo::hover`, the red check is correct (1.0 ≠ 0.0). This test also catches the real error: Ghost disabled when built in rest state still has hover overlay. Fixed with `.hover(TRANSPARENT).press(TRANSPARENT)`.

**Self-review (review-checklist):**
- Do not add new hex/px in view. The new token and preset are located in `crates/design-system`, listed in audit §4 "Addition T21". Test `no_hex_color_literals_in_apps_desktop` is still green.
- Do not add dependencies. `rune`/`rune-kit` are available only via public APIs (`popover`, `SegmentedMetrics`, `SwitchLook`, `El::hover/press/layer_opacity`, `ElementInfo::hover`).
- The behavior remains the same, the old test is still green:
  - T13 IME, Enter/Shift+Enter, live_source, Tab order (Attach still `focusable(false)`).
  - ⌘K, ⌘N, ⌘⇧I, hover actions, safe_error, traffic lights (T20-fix).
- The dev variable `EMZA_DEV_SETTINGS` is only available in `slice_playback.rs`, the module only builds in debug version.

**Not verified:**
- Real macOS window: project owner runs `scripts/dev-desktop.sh` again and compares the 2 submitted images.
- Shadow and contrast popover dark on real compositor.
- VoiceOver reads the "High Contrast" row as a switch.
- There are no independent reviews yet.

**Command:**
- `cargo test -p emza-design-system t21`: 6/6 pass. `cargo test -p emza-desktop --bin emza-desktop -- t21`: 7/7 pass.
- `scripts/ci-local.sh`: exit 0, all gates 0 (fmt, check, clippy, test, doctest, architecture, graph, cargo-deny) (log (`docs/delivery/runs/M2/evidence/T21-control-polish/ci-local.log`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T21-control-polish/dev-desktop-check.log`)).
- 12 snap @2x 1440x900 (dark/light/HC dark × chat, Settings, ⌘K, inspector): 12/12 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T21-control-polish/snap-commands.log`)). 3 collages in `evidence/T21-control-polish/composites/`.

## M2-T22 — Installed as a separate stage based on Rune model (TL, self-review, 2026-12-02; appended, did not edit the above section)

**Verdict:** deterministic gate PASS. `ci-local` exit 0 (336 passes / 0 fails / 1 ignored). `dev-desktop.sh --check` exit 0 (3/3). There are 13 new headless tests (11 in `apps/desktop/src/shell/tests_t22.rs`, 2 test themes in `shell/prefs.rs`) and 3 old test files changed for a reason. Request 1–5 **done (headless + `--snap` offscreen)**, **not yet** tested on real window. Independent review: **not yet available** (recommended Dev-6). Details: Evidence T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`).

| Request PO | Status | Test / evidence |
|---|---|---|
| 1. Separate screen in content panel, no popover/dialog; open with ⌘, / header button / sidebar row / ⌘K; Esc or back to old thread, keep draft; "Settings" sidebar row is selected | **Done** | `t22_settings_is_a_screen_in_the_content_panel_not_a_dialog`, `t22_every_entry_point_opens_the_same_screen`, `t22_escape_and_back_return_to_the_thread_with_the_draft_and_focus`, `t22_thread_new_thread_and_inspector_leave_settings`, `t22_sidebar_marks_settings_as_the_current_place` |
| 2. Real settings only; no secrets or links; If you don't know, then "Unknown" | **Done** | `t22_only_real_settings_and_unknown_is_shown` |
| 3. Theme is saved after reopening the app, round-trip test | **Done** | `theme_round_trips_and_falls_back_to_system`, `theme_survives_a_save_and_load_through_the_file`, `t22_theme_is_saved_and_read_back_after_a_restart` |
| 4. Tab order, focus ring, name a11y, Esc close | **Done (headless)** | `t22_tab_order_focus_ring_names_and_escape` (print order in t22-tests.log (`docs/delivery/runs/M2/evidence/T22-settings-screen/t22-tests.log`)) |
| 5. Keep old behavior; no hex/px in view; audit recording token §4; Every change has testing | **Done** | All old green tests in `ci-local`; `t22_layout_follows_the_rune_settings_demo`, `t22_controls_segmented_switch_and_motion`, `t22_minimum_width_fits_without_cut_text`; audit §4 "Additional T22" |

**Decision (reversible, small diff):**
- **Route using `settings_open` flag in `State`**, no router added. Content panel replace main + inspector with `settings::screen`; header changed to back + middle title. The Pref inspector does not change, so when you exit, the inspector will return to its original state. Draft is in state chat so it is not lost.
- **Focus:** When opening, remember the element in focus (ignore the `cmd-*` item of the palette) then `focus_when_shown(back)`; When closing, it says `return_focus`.
- **Theme is new pref `theme=`** (`system|dark|light`), default `system`. The strange value returns `system`, no error.
- **The entire panel uses a grouped background** when in Settings: header, page and status bar have the same gray background as the demo. Previously the header light was a white strip on a gray page.
- **Theme order Auto / Light / Dark ** according to demo (Auto / Light / Dark).
- **Card, column, row are tokens and presets in design-system:** `kit::settings_card`, `Theme::grouped`, `Theme::setting_row_height`, `size::SETTINGS_COLUMN`/`SETTING_ROW`/`SETTING_ROW_COMPACT`, icon `CHEVRON_LEFT`. View has no new hex/px.

**Finding:**
- **T22-F01 (Minor, open).** `apps/desktop/src/shell/actions.rs` (`open_settings_tx`): open Settings from ⌘K, there is no focus return destination (at that time the focus is in the palette so it is filtered). When Esc exits, the app does not set focus on purpose; The next Tab point on the real window is not yet measured. Suggestion: remember to focus before opening the palette, or fall back to the composer of the open thread.
- **T22-F02 (Info).** `crates/design-system/src/lib.rs:205` `size::POPOVER` is no longer available after removing the Settings popover. Keep T22 from touching design-system's public API; Delete when there is another popover or when the token is cleared.
- **T22-F03 (Info, limited testing).** Headless key input via `Runtime.on_key` (fallback); The real app uses `App::on_key_capture(actions::on_key)`. Same function as `actions::on_key`, but the capture line on real windows has not been tested (Rune's capture hook is `pub(crate)`).
- **T21-F01 still open:** `overlay_box` still has px number (palette ⌘K). T22 does not touch.
- Edited while working:
  - Test the initial brand including the text of the segment → filter by direct children of the card.
  - Test Tab is broken because the key `segment0` overlaps between two segmented → identifies the breakpoint according to the path.
  - Off-sample light image (white header) → fill panel = grouped background; there is assert in `t22_layout_follows_the_rune_settings_demo`.

**Self-review (review-checklist):**
- Do not add dependencies. `rune`/`rune-kit` is only available via public API: `Tx::focus_when_shown`, `return_focus`, `focused`, `SegmentedControl::help`, `Switch::flat`, `El::checked`/`press_on_return`.
- No new hex/px in view. New token listed in `docs/ui/design-system-audit.md` §4 "Addition T22"; `no_hex_color_literals_in_apps_desktop` green.
- No path or secret shown: Runtime row only has 3 fixed values ("Local", "Simulated data", "Unknown"), test has a list of banned words (`/`, `.sock`, token...).
- Behavior remains the same, old tests are still green: T13 IME, live_source, Tab chat, ⌘K/⌘N/⌘⇧I, hover actions, safe_error (T14-F01), traffic lights (T20-fix).
- Assert changed (reason stated in comment): `shell/tests.rs` s1_4 (segment order), `shell/tests_t19.rs` (Esc replaced `close_overlays` removed), `shell/tests_t21.rs` (5 popover tests removed; test f–j moved to T22).

**Not verified:**
- Real macOS window: project owner runs `scripts/dev-desktop.sh`, press ⌘, then compare to collage.
- The physical keyboard (line `on_key_capture`) and VoiceOver read the "High Contrast" row as a switch.
- Change system theme while running when selecting "Automatic": only tested through `--theme` of Rune and headless runtime.
- There are no independent reviews yet.

**Command:**
- `cargo test -p emza-desktop --bin emza-desktop -- t22 prefs --nocapture`: 19/19 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/t22-tests.log`)).
- `scripts/ci-local.sh`: exit 0, all gates 0 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/ci-local.log`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/dev-desktop-check.log`)).
- 5 snap @2x (1440x900 dark/light/HC dark, 420x800 dark/light): 5/5 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T22-settings-screen/snap-commands.log`)). 2 collages [T21 | T22 | demo] in `evidence/T22-settings-screen/composites/`.
- **Blocker:** no.

## M2-T23 — Dialog sidebar according to Rune preset kit (TL, self-review, 2026-12-02; appended, did not edit the above section)

**Verdict:** deterministic gate PASS.
- `ci-local` exit 0 (350 pass / 0 fail / 1 ignored); `dev-desktop.sh --check` exit 0 (3/3).
- 14 new headless tests: 13 in `apps/desktop/src/shell/tests_t23.rs`, 1 unit test `clamp_title` in `sidebar/state.rs`.
- 1 old assert changed, with reason (`slice_tests.rs` s2_3).
- Request 1–5 **done (headless + `--snap` offscreen)**, **not yet** tested on real window.
- Close T22-F01 and T21-F01.
- Independent review: **not yet available** (recommended Dev-6).
- Details: Evidence T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`).

| Request PO | Status | Test / evidence |
|---|---|---|
| 1. Every dialog automatically draws to `rune_kit::Dialog`: scrim, center, `.fit()`, ✕ has `close_label` in Vietnamese | **Done** | `assert_kit_dialog` used in 5 tests (role, name, scrim 1440x900, offset <1 pt, width ≤ `size::DIALOG`, ✕ "Close"); "Thread manipulation" to kit `Menu` (ADR-T23-1) |
| 2. Title + secondary description; input kit with thin border; Right row of buttons: Cancel ghost, primary emerald, turn off when name is empty; archive destruction; caption danger error under input | **Done**, 2 points off spec letters (F02, F03) | `t23_group_dialog_is_the_kit_dialog_with_a_disabled_primary`, `t23_archive_dialog_uses_the_destructive_preset`, `t23_title_field_limits_graphemes_and_shows_the_error_as_a_caption` |
| 3. Enter submit; Esc / outer click / ✕ close; focus on input when opened and return when closed; After creating the group, scroll + focus the new group; hold IME, lights, Settings, shortcuts | **Done (headless)** | `t23_group_dialog_submits_with_enter_and_focuses_the_new_group`, `t23_every_way_out_closes_the_group_dialog_and_returns_focus`, `t23_rename_dialog_saves_with_enter_and_returns_to_the_row`, `t23_every_way_out_closes_the_rename_dialog_and_returns_to_the_row`, `t23_title_field_keeps_ime_composition`; tested T13, T20-fix, old T22 still green |
| 4. Audit another overlay, switch to the preset kit, note what has been edited | **Done** | "Audit overlay" table in evidence; `t23_right_click_opens_the_kit_context_menu`, `t23_menu_pin_and_rename`, `t23_palette_geometry_is_tokens` |
| 5. No hex/px in view; new token records audit §4; headless test for each dialog | **Done** | `no_hex_color_literals_in_apps_desktop` green; audit §4 "Supplement T23"; `t23_high_contrast_overlays_keep_an_edge` |
| T22-F01 (if small) | **Fixed** | `t23_leaving_settings_opened_from_the_palette_returns_to_the_composer` |

**Decision (reversible, small diff):**
- **ADR-T23-1: "Thread manipulation" is the context kit `Menu` at the cursor, not the Dialog.**
  - Matches `docs/ui/slice-1-screens.md` §S2 ("right click: Pin/Unpin, Rename, Archive (confirm)") and how macOS does it.
  - The Archive item is colored danger and still goes through the confirmation dialog.
  - Reverse: change `actions_menu` to `kit::dialog`, about 30 lines.
- **ADR-T23-2: ⌘Do not keep non-scrim launcher format** (like Spotlight, not confirmation dialog). Only exchange px to `size::PALETTE`, `space::LG`, `TITLEBAR_H + space::MD` tokens.
- **ADR-T23-3: `kit::root` always wraps `shell-root`,** even when the layer is empty, so that the element path does not change when the dialog opens or closes.
- **Preset dialog is in design-system,** app does not auto-assemble: `kit::overlay`, `dialog`, `dialog_body`, `dialog_actions`, `primary`, `primary_button`, `dialog_button`. Thanks to that, the dialog can be reused later.
  - `kit::primary` is the common source for the Send button (`IconButton` Primary) and the primary button of the dialog. The Send button looks the same, test T20/T21 is still green.
- **Return focus using Rune's `El::focus_return(key)`** on the body dialog, instead of automatically remembering the origin in the state.
  - Group dialog returns `new-group`; rename and archive return row threads.
  - After creating the group, `scroll_into_view_in(LIST)` then `focus_when_shown(group)`.
- **`clamp_title` cuts according to grapheme** and ignores while IME is composing. The error appears under the input box with the role `alert`, the caption color danger, and set as `description` of the input.

**Finding:**
- **T23-F01 (Minor, open).** Context menu only opens with right mouse click, no keys yet. The same goes for old behavior.
  - Rename has F2, but Pins and Archives can't be done with the keyboard yet.
  - Suggestion: ⇧F10 or Menu key on row, in the following task.
- **T23-F02 (Info, spec font deviation).** The dialog description uses the kit's description style (UI 13/20), not the 11 pt caption, because the kit does not have a parameter to change the description font.
  - Color mapped to `text_secondary`.
  - Moving the description to the body gives the caption but it takes `description` a11y, so don't do it.
- **T23-F03 (Info, wrong spec letters).** Title keeps kit default: 15/20 medium when description is present, `ui_medium` when not. Can be exchanged with `DialogMetrics.title` if PO wants.
- **T23-F04 (Info, content).** "Archive" in slice 1 removes the thread from the list and cannot be restored. The dialog description tells the truth; The name change is decided by the PO.
- **T23-F05 (Info).** Snap has no caret or focus because the dev hook opens the dialog before the first frame. Focus has been tested headless. The score (120, 444) of `EMZA_DEV_DIALOG=menu` is in the debug hook, not the view.
- **Close:**
  - T22-F01: `open_settings_tx` falls to `COMPOSER_INPUT` when opening from `cmd-*` and there is chat.
  - T21-F01: `overlay_box` no longer has px numbers.
- **Edited while working:**
  - Test mistakenly gets `k.c.text_danger` (does not exist) → `k.c.danger.fg`.
  - Assert "menu without scrim" is wrong: the kit has a transparent click capture layer → check fill `TRANSPARENT` and check external clicks do not fall into the row.
  - The new group name is not a text node → check `label` of the row group.
  - `ci-local` first error `fmt` → `cargo fmt --all`, run PASS again.

**Self-review (review-checklist):**
- Do not add dependencies. App only uses `rune-kit` through `emza_design_system::kit` (add re-export `root`).
- The Rune APIs used are all public APIs: `Dialog::{fit,width,description,close_label,on_close}`, `Menu::{at,open,on_close_tx,label}`, `MenuItem::{danger,shortcut}`, `TextInput::{invalid,description,on_submit}`, `El::{focus_return,press_on_return,disabled}`, `Tx::{focus_when_shown,return_focus,scroll_into_view_in}`.
- No new hex/px in view. New tokens and presets are recorded in audit §4 "Additional T23"; `no_hex_color_literals_in_apps_desktop` green.
- Boundary: old dialog code (`dialog`, `dialog_panel`) has been completely deleted, not letting the code die. `field()` is still used for the thread search box.
- Behavior remains the same, old green test: T12 (S2), T13 IME, T19 palette, T20-fix lamp, T21, T22.
- Assert change (reason in comment): `slice_tests.rs` s2_3. Kit `TextInput` puts focus on the child editor `input` inside `rename-title`, so test to check the key `input` and the path has segment `rename-title`.

**Not verified:**
- Real macOS window: script, shadow, animation, external click with trackpad, right mouse click with ctrl-click or two fingers.
- VoiceOver reads dialog (name, description) and error `alert`.
- Real IME (Telex) with character selection window. Headless only emulates `Preedit` / `Commit`.
- Enter on the button via the real `on_key_capture` line (limited to T22-F03).
- There are no independent reviews yet.

**Command:**
- `cargo test -p emza-desktop --bin emza-desktop -- t23 s2_ clamp_title --nocapture`: 23/23 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/t23-tests.log`)).
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/ci-local.log`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/dev-desktop-check.log`)).
- 15 snap @2x 1440x900 (light, dark, HC dark × group, group-text, rename, archive, menu): 15/15 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/snap-commands.log`)).
- 2 collages [owner | after | demo kit] in `evidence/T23-dialog-polish/composites/`.
- **Blocker:** no.

## M2-T24 — Rune kit as UI base (TL, self-review, 2026-12-02; appended, did not edit the above section)

**Verdict:** deterministic gate PASS. PO requirements 1–6 are complete. Haven't migrated any screens yet, correct scope.
- `ci-local` exit 0 (357 passes / 0 failed / 1 ignored), there are 2 new gates. `dev-desktop.sh --check` exit 0 (3/3).
- Independent review: **not yet available**. Propose DevOps review gate/guard, Security review feature section.
- Details: Evidence T24 (`docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/README.md`).

| Request PO | Status | Evidence |
|---|---|---|
| 1. Get enough kit, propose features, deny each feature, keep rev | **Done** | ADR-0017 section 5; `features/deny-*.log` exit 0 ×5; rev `71add23` remains unchanged |
| 2. ADR-0017, boundary, standard correction + review-checklist | **Done** | ADR-0017 (A: thin layer + `pub use rune_kit::*`); 4 files `docs/engineering/*` |
| 3. Catalog | **Done** | `docs/ui/rune-kit-catalog.md`; Randomly check 10 `file:line` references with source rev pin, match all 10 |
| 4. Gap audit | **Done** | `docs/ui/rune-kit-gap-audit.md` (38 lines, IME risk/lights/`live_source`/`safe_error`/keys per line) |
| 5. T25+ plan | **Done** | `plan.md`, `break-task.md` M2-T24…T31; collage `composites/` |
| 6. Guard + test | **Done** | `xtask/src/ui_kit.rs`, 7 test, self-test exit 1 |

**Decision (reversible):**
- Boundary A instead of B (app calls kit directly). Reason: keep the map theme, HC and a11y Vietnamese label in one place. Rule `check-architecture` remains unchanged. Reverse: remove glob re-export.
- Guard in ratchet style instead of absolute blocking: 26 available lines are in the baseline to clear the green immediately, each slice must lower your baseline. If absolutely blocked, T24 must fix all screens and wrong ranges.
- `hand-role` only captures interactive roles (13 roles). Structural roles (`heading`, `group`, `region`, `list`…) are not captured because the kit cannot be replaced.

**Finding:**
- **T24-F01 (Minor, open).** Guard grep by line, so it does not force the component to only draw text or frames (MessageBubble, Breadcrumb, StatusBar) and does not understand macros or multi-line separation builders. In return: the gap audit lists everything, the review-checklist has a kit section. If you want to be tighter, you need to guard according to AST (`syn`), haven't done it yet.
- **T24-F02 (Minor, open).** `pub use rune_kit::*` exposes the API kit to the entire app, so upgrading to rev may break in many places. Accepted in ADR-0017: rev pin and rev up must have ADR.
- **T24-F03 (Info).** Kit has a fixed English a11y label (`"Notifications"`, `"Sidebar"`, `"Inspector"`), written as `GAP-07`. Need to recommend upstream, not patch vendored source.
- **T24-F04 (Info).** The key model of kit `Sidebar` (a Tab stop) is different from S2-3. Design and BA-1 need to latch before T25.
- **Edited while working:**
  - First doc `kit.rs` incorrectly described `Dialog`/`Toast`, rewritten according to source.
  - The guard's hint mentions Sheet/Drawer which the kit doesn't have, fixed.
  - Explicit import `SegmentedMetrics`/`SwitchLook` was covered by glob, removed.

## M2-A2 — Finding backend of run 1 (TL replaced Dev-2, Dev-4, Dev-3, self-review, 2026-12-02; appended, did not edit the above section)

**Verdict:** deterministic gate PASS (same `ci-local` and `dev-desktop --check` runs as T25, see below; A2 does not have its own run). There are no independent reviews yet. The 12 mutations, each of which introduced exactly one bug, all resulted in a red regression test (`evidence/A2-backend-findings/mutation.log`, rerun with `scripts/mutate.py`). TL to do instead: Dev-2 (`crates/protocol`), Dev-4 (`crates/client/**` includes `examples/`, `crates/storage`, `scripts/e2e-slice.sh`), Dev-3 (only comment doc in `crates/application/src/ports.rs`).

| Finding | Status | Change | Regression testing (red when patch removed) |
|---|---|---|---|
| T02-F01 (Major) | **FIXED** (waiting for Dev-5 to confirm) | `Event`, `Command`, `ThreadCommand`, `Reply` read `type` via `strict_tag!`: after serde reads by index, wrap one more read of `type` to `String`. The JSON is valid and the strange string tag (`Unknown`) is unchanged. Reported parent as FYI (rule 3) | `emza-protocol` `tests/fixtures.rs::a_non_string_type_tag_is_rejected_by_every_tagged_wire_type` (14 tag values × 5 types), mutation `T02-F01` |
| T02-F02 | **PARTIAL** | `is_rfc3339_utc` checks real calendar (month, day of month, leap year, hour, minute, second ≤ 60); `EventEnvelope::validate()` (empty id, `seq` 0, wrong time) | `rfc3339_checks_the_calendar`, `validate_refuses_empty_ids_seq_zero_and_impossible_times`; client `invalid_envelopes_are_dropped_and_counted`. **Only called at client**: server constructs event from first-party code, does not call `validate()` at transport; QA may disagree |
| T03-F02 | **FIXED** | `append_run_event` in an IMMEDIATE transaction: `seq` must be `max+1` (first is 1), run from the terminal is rejected. New code `E_SEQ_GAP`, keep `E_DUPLICATE_SEQ`, `E_INVALID_STATE`. The runtime writes terminal events first and then writes state, so that order is still valid | `emza-storage` `a_runs_log_is_gapless_and_starts_at_one`, `a_finished_run_takes_no_more_events` |
| T09-F01 | **FIXED** | `Client` only holds the cursor to run `subscribe` or receives `ack` from its own `start_run` (read `ack` right before the event and poll). The other run's event is dropped | `events_of_an_unsubscribed_run_are_ignored_and_make_no_cursor` (2 000 strange tremors), `the_ack_of_run_start_starts_tracking_its_run` |
| T09-F02 | **FIXED** | `RunLost` is the final state (`lost`): cancel the event until the UI `subscribe` returns; reconnect not subscribe run is lost | `a_lost_run_stays_lost_until_the_ui_subscribes_again` (1 `RunLost`, ≤ 4 subscriptions, instead of 7 and 25) |
| T09-F03 | **DECIDED, do not edit connections** | Add server line reporting run loss: error `replay_unavailable` or `invalid_request` reply to `run.subscribe` then `RunLost`. Connection **never output `lost`**: `slice-1-screens.md` §7 says "infinite times", so this is the correct spec, not an error. QA may disagree | `a_subscribe_the_server_refuses_ends_the_run_as_lost` (including 200 reconnections, still `Reconnecting`) |
| T09-F04 | **FIXED** | `subscribe(run, Some(s))` does not lower cursor; `observe` uses `checked_add` (after `u64::MAX` everything is the same) | `subscribing_with_an_older_cursor_does_not_apply_events_twice`, `nothing_follows_u64_max` |
| T05-F01 | **BLOCKED-PARENT** | Need `process_group(0)` (std) plus `killpg` (`nix` feature `signal`, already in workspace); Wait for parent to approve additional dependencies for `crates/plugin-host` | not yet |
| T16b | **Done** | `e2e-slice.sh` adds 4 parts to run on real daemon: interrupt between run (`slow`) output `run.interrupted`; provider not supported (`no_interrupt`) denied `interrupt_unsupported` then finished running; kill -9 daemon and then restart the same socket and DB that the client recovered (Disconnected → Reconnecting → Resumed, event is immediate, not duplicated, replay from DB is an expansion of what the client saw); SIGTERM then rebooted and run finished playing back the same bytes. Two new modes in the example (`interrupt`, `watch-reconnect`, `replay`) | `scripts/e2e-slice.sh --real`: exit 0, 36 PASS, `leftover=0` (log (`docs/delivery/runs/M2/evidence/A2-backend-findings/e2e-real.log`)); `--self-check` exit 0, 4 parts are written SKIPPED, not fake PASS |

**Old test setup changed (assert remains the same):** 7 tests in `crates/client/tests/client.rs` (`normal_run_applies_in_order`, `duplicates_are_dropped`, `unknown_event_is_applied_and_keeps_cursor`, `gap_resubscribes_once…`, `persistent_gap_ends_as_run_lost`, `disconnect_backoff_then_resume…`, `poll_is_bounded_per_call`) call `subscribe(run)` before loading events, because run's unregistered events are now dropped (T09-F01). `Client::interrupt` returns `Result<String, _>` (request id) instead of `Result<(), _>`, to know which `error` belongs to; The call location in the desktop uses `.is_ok()` so it doesn't change.

**Limitations:** Not tested with real provider, Linux, parallel download. `--check` (desktop live ↔ real daemon) exit 0, 3/3: stricter version of `Client` still receives events via `ack` of `start_run`.

## M2-T25 — Shell, sidebar, header to Rune kit (TL replaced Dev-7/Dev-8, self-reviewed by `review-checklist.md`, 2026-12-02; appended)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `scripts/ci-local.sh` exit 0 (389 passes, 0 fails, 1 ignored; desktop 174 + 1 ignored), `scripts/dev-desktop.sh --check` exit 0 (3/3), `check-ui-kit` OK (baseline 26 → 13 lines). There is no independent review yet (recommended Dev-6 UI, DevOps guard). **Only tested headless and offscreen**: did not look at the real macOS window, trackpad, real fullscreen, VoiceOver. Details: Evidence T25 (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/README.md`), POC: POC.md (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/POC.md`).

**Decision (reversible):**
- **Frame is `SplitView`** (POC 10 test): docked = `SplitView` + sidebar pane + inspector pane; rail = rail automatically draws edges `SplitView` without sidebar (`GAP-12`); drawer < 560 = toolbar strip on window background + self-drawing drawer (`GAP-09`); float inspector < 1100 = self-draw (`GAP-09`). Rail is not abandoned (parent decision 2026-12-02); ADR-0017 logs exception in status **waiting for TL approval**.
- **`PaneState` is the source of truth** for sidebar and inspector widths and open/closed states. Kit doesn't have a "release" callback, so `State::sync_prefs` (called in `poll`) copies it to `prefs` and saves it when there are no grips left. Drag the sidebar edge below half the minimum level (100 pt) to close the pane (new kit behavior, AppKit style): map to rail; While dragging, the view keeps the old layout so the grip doesn't get removed midway (the kit will cancel the drag).
- **S2-3 according to kit** (parent 2026-12-02): the list is a Tab stop, entering the currently selected row; ↑/↓ move and **select** (`focus_follows`), Home/End to both ends, F2 rename. Do not add →/←. Two things the kit doesn't have that the "Enter/Space open/close group" decision requires: (1) `SidebarHeader` of kit `focusable(false)`, mouse only; so the group is `SidebarRow` (`listitem` can be clicked), ↑/↓ passes without toggling (`tx.by_keys()`), Enter/Space toggles in `on_key`; (2) kit only lets the "current" (selected) row keep focus, but the group is never selected, so `sidebar.cursor_group` marks the group with the cursor as the current row (`focus_selected`). ↑/↓ selects thread but **doesn't** close drawer/Settings/palette (old `select()` closes ↓ first); Enter, Space or click to open it completely.
- **T23-F01 (context menu by key): FIXED.** Rune core calls `on_secondary_press` of the currently focused element when pressing the Menu key or Shift+F10, at the bottom-left corner of the element; Esc closes and returns focus to the row. Do not set separate keys. `t25_menu_key_and_shift_f10_open_the_thread_menu_below_the_row` (both keys, check menu coordinates and focus after Esc; red mutation). Action a11y `ShowContextMenu`: all thread rows have (`t25_every_thread_row_offers_the_show_context_menu_action`); **running that action is not tested** (Rune only allows calling in Rune's own test), VoiceOver BLOCKED-USER. **MacBook keyboards do not have a Menu key; Shift+F10 must be pressed with fn** (fn+Shift+F10).
- The collapsed button is the kit button (`sidebar-toggle`, `in_header`), Vietnamese label, does not show the key (⇧⌘B is not connected, will be the new shortcut). The rail button command at `GAP-12` reopens the sidebar.
- Search is `TextInput` with magnifying glass and delete button; Esc deletes text before closing anything else (`actions::on_key` gives Esc to the field when there is text), limited to 200 graphemes such as name boxes. IME: `t25_search_takes_ime_input_and_filters_the_list` (preedit then commit Telex simulation, Japan). Still an emulated IME; A-IME-1…4 BLOCKED-USER.
- Thread meta (pin, number of replies, done mark, time) stays visible on hover/selection like T20 (set to `SidebarRow::trailing`); The mark should always be seen using the kit's status slot (spinner, warning dot, unread dot).
- The "Chat/Tasks/..." tab is `SegmentedControl::as_tabs` (key kept `segment{i}`); remove DS `TabBar`.

**Old assertion changed (listed as `rg T25` in test, reason written on the spot):**
| File | Test | Change what, why? |
|---|---|---|
| `shell/tests.rs` | `s1_3_sidebar_resize…` | handle `sidebar-resize` (button) → kit `sidebar-grip` (separator, Tab stop); read `PaneState` instead of `prefs`, check `sync_prefs` save after pull |
| `shell/tests_t19.rs` | `t19_sidebar_uses_kit_rows…` | New Thread role/Create group `button` → `listitem` (kit role, no arms attached) |
| `shell/tests_t20.rs` | `t20_content_is_an_inset…` | sidebar background: compare kit's `shell` to `shell-root` (sidebar no longer has its own background) |
| `shell/tests_t20.rs` | `t20_flat_tabs…` | Locked tab: blur kit is equal to text color, not equal to element opacity, you should check tooltip for reason |
| `shell/tests_t20.rs` | `t20_sidebar_has_no_section_labels…` | role `listitem`; The search box is `thread-search` (kit `TextInput`) |
| `shell/tests_t20.rs` | `t20_sidebar_collapses_to_the_rail…` | button `sidebar-collapse` → `sidebar-toggle` of kit, row `sidebar-top` → `sidebar-titlebar` |
| `shell/tests_t20.rs` | `t20_tab_order_and_shortcuts…` | **T25-F01**: the kit's collapsed button is the last overlay so Tab to it last; assert also "is Tab stop" |
| `shell/tests_t21.rs` | `t21_docked_inspector_has_a_single_edge` | inspector is the kit pane next to the card: grip `inspector-grip` draws nothing, content has no separate border, the only border is that of the card |
| `shell/tests_t22.rs` | `t22_settings_is_a_screen…`, `…minimum_width…` | the title is `title` of the kit toolbar (no role heading), the strip is named after it |
| `shell/tests_t22.rs` | `t22_layout_follows_the_rune_settings_demo` | the tag is the kit's window color; The grouped gray background only covers the screen body, toolbar and status bar located on the card |
| `shell/tests_t22.rs` | helper `thread_row` | role `listitem` |
| `shell/tests_t23.rs` | 6 test dialog/menu | `tx.focus(row)` to click (kit only lets the current row keep focus); Right-click on the unselected row and then Esc to focus on the currently selected row; "Create group" then focus on the button, not on the new group; search is `input` in `thread-search` |
| `slice_tests.rs` | `s2_3_…` | rewrite according to the kit key pattern (enter in currently selected row, ↑/↓ select, Home/End, Enter/Space opens group, no →/←) |
| `slice_tests.rs` | `s2_5_…` | roll lock `thread-list` → `sidebar-scroll` |
| 10 file | `tests*.rs`, `chat/tests.rs` | rename mechanical key: `content-panel` → `main-pane`, `content-header` → `toolbar`, `thread-rows` → `sidebar-list`; Read `r.state.inspector_open()` / `sidebar_collapsed()` instead of `prefs.*` |
| `shell/tests_lights.rs` | | **Change key only** (`content-panel`, `content-header`). Rail, drawer, light coordinates, drag and double-click conditions remain the same (they use constants `TITLEBAR_H`/`TRAFFIC_LIGHTS`). The "right panel" point of the pull test still passes thanks to element `titlebar-drag` (GAP-13) |

**New finding (T25):**
- **T25-F01 (Minor).** Tab to `sidebar-toggle` last, after composer (the build kit is the last overlay). S1-5 wants sidebar first. Waiting for TL/Design; upstream recommendation: `tab_index` for `SidebarToggle`.
- **T25-F02 (Minor).** Consequence of roving list: right-click on an unselected thread and then Esc, or rename/save from the menu, returns focus to the currently selected thread, not to the manipulated row (keyboard is correct). After "Creating group", the new group does not focus. Waiting for TL.
- **T25-F03 (Minor, waiting for reply).** The toolbar range of the kit is fixed at 48 pt, `workspace.md` writes header 44. `workspace.md` and `size::HEADER` **unedited**; T25 is built according to option A. If the parent chooses B, the frame must be redone.
- **T25-F04 (Info).** The main card border in HC is 1 pt (hard drawing kit), Emza is 2 pt; HC color remains (7:1). Preset `kit::frame` only maps color and radius.
- **T25-F05 (Info).** The search box shows the ✕ button even when empty (kit `clear_button`). Haven't tried to hide yet.
- **T25-F06 (Info).** `Cx::titlebar_inset` headless does not follow `set_chrome_insets` (real windows sets both to `leading`); The shell reads `chrome_insets().leading` so the test lights still go to the kit route. POC row 1.
- **GAP-12, GAP-13** (waiting for TL): rail; drag area at 8 pt margin around tag.
- TL to do instead: Dev-7 (`shell/**`), Dev-8 (`sidebar/state.rs`, `inspector/view.rs`, `slice_playback.rs`, `crates/design-system`: preset `kit::frame`, delete `TabBar`).

**Untested:** real macOS window (drag, double-click zoom, real fullscreen, 8 pt margin), trackpad, VoiceOver reading `separator` with `ShowContextMenu` value and action, real IME in search box, frame cost of `SplitView` compared to old version (only statistics of `--snap` in `snap-commands.log`, 23 out of 24 snaps have no frame which exceeds the budget by 16.67 ms, 1 snap exceeds 2/120 frames; dev machine, offscreen, debug build), `sync_prefs` runs in `poll` on real windows (headless has tested; not tested that Rune calls `poll` immediately after releasing the mouse). `--chrome` (real render): 6 snaps, "0 overlapping elements" with light areas at 1440, 700, 420, sidebar open and collapsed.

## M2-T26 — Chat and composer to Rune kit (TL replaced Dev-7, self-review, 2026-12-02; added)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (395 passes / 0 fails / 1 ignored; desktop 180 + 1 ignored), `--check` exit 0 (3/3; first 2/3, see below), `cargo deny check` exit 0 after enabling `markdown`. Only check headless/offscreen. **A-IME-1…4 BLOCKED-USER**: The new IME in `TextArea::plain` has simulation testing. There are no independent reviews yet. Evidence T26 (`docs/delivery/runs/M2/evidence/T26-chat-composer/README.md`).

**Decision (reversible):**
- **Enable `markdown`** (drag `syntax`) according to ADR-0017: `Cargo.lock` add `pulldown-cmark`, `rune-highlights`, `unicase`, `wasmparser`; build debug `-p emza-desktop` after clean three crates 6.0 s → 23.5 s. Release has not been measured; PO decides if it feels too slow.
- **Link in reply is text** (not `on_link`): Rune kit only turns link into Tab stop and opens when there is a handler. Do not open anything by yourself; When there is an open policy, add handler and Security review. `t26_links_in_a_reply_are_text_not_tab_stops`.
- Keep DS `ComposerFrame` as a frame around `TextArea::plain` (gap audit #15 says "remove plain, use TextArea's frame"; not done yet because frame shows correct T21 and guard doesn't block it); T31 decided.
- IME: correct wrap kit `rune::text_input`; Existing A-IME tests (Telex, Japanese, preedit when bot streams, Enter while typing) run on `TextArea` and pass; add `t26_textarea_commits_vni_and_telex_and_enter_waits_for_the_commit`. Still simulated.

**Old Assert has been changed (reason noted in place, `rg T26`):**
| Test | Change what, why? |
|---|---|
| `chat/tests.rs` `visible_text` | the answer is Markdown so the text is in the subblock; Elements that do not have their own letters are read with their children's letters in order |
| `s3_1_…` | "Hello, ▍" → "Hello, ▍": Markdown trims trailing whitespace; The cursor is separated from the letter by the layout space |
| `s3_9_code_copies_and_wide_table_…` | key `copy-code-0-1` → `copy-code-0-0` (fence numbering kit), table `table-0-2` → `b2`; Longer table header so the table truly overflows and scrolls (kit divides columns according to content, 5 columns as short as 500 px) |
| `s3_9b_table_cells_…` | from 200 characters in box: before breaking in 144 px box; now remains in the horizontal scroll block (S3-9). The T16c-F01 protection (don't run outside the window) is checked: the cell doesn't go beyond the window by 800 px and the block is scrollable |
| `s3_11_…` | label a11y of `run-text-0` (one letter) → letters of blocks and cursors ▍ hidden from the reader |
| `tests_composer.rs` (8 seats), `tests_t22.rs`, `tests_t23.rs` | `presented_focus_key() == "composer-input"` → focus is on editor `input` in `composer-input` (helper `composer_focused`); viewport `…/composer/composer/scroll` → `…/composer-input/scroll`; Labels and focus rings are read in the editor |
| `t20_finished_reply_…` | tool line: root `run-tools-0` is `group`, node in it bears name and `expanded` |
| `t20_type_scale_…` | answer 14/22 → 14/22.4 (Markdown of the kit uses line-height 1.6); tool line 11/16 → 13/19.5 (trigger letter of `Collapsible`, kit set) |
| design-system `t21_context_chip_…` | chip is a text "Context: Unknown" of `Badge`, caption size, secondary color, no ⓘ (before: two paragraphs) |
| `tests_live_daemon.rs` | Find "Context: Unknown" instead of "Unknown". **Only caught by `--check`** (tested by `#[ignore]`) |

**New finding (T26):**
- **T26-F01 (Info).** The tool line and chip title are larger than the T20 caption (13/19.5 vs 11/16) because the kit sets the font size of `Collapsible` and `Badge`. Wait for Design to see.
- **T26-F02 (Info).** The context chip lost the ⓘ icon (only the reason tooltip remains).
- **T26-F03 (Info).** Short tables are no longer fixed at 144 px per column; Horizontal scrolling only if the content is really wide. Long words without breaks in table cells scroll horizontally instead of at line breaks.
- **Closed:** T14-F02, T14-F03, T14-F04 (regression tests `t14_f02_…`, `t14_f03_…`, `t14_f04_…`, red mutation).

**Not tested:** Real IME in `TextArea` (Telex, VNI, Hiragana; candidate box), VoiceOver reading Markdown blocks, long stream performance with `Markdown` (kit `parse_cached` only; not tested), linking when open to external policy.


## M2-T27 — Inspector to Rune kit (TL replaced Dev-7/Dev-8, self-review, 2026-12-02; added)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (399 passes / 0 failed / 1 ignored), `--check` exit 0 (3/3), `kit-guard` `OK … 8 baseline hits in 7 entries`. Only check headless/offscreen; There are no independent reviews yet. Evidence T27 (`docs/delivery/runs/M2/evidence/T27-inspector/README.md`).

**Decision (reversible):**
- The tab bar is `SegmentedControl::as_tabs` (a Tab stop, ←/→ select, Home/End). Tab key changed from `inspector-overview|timeline|tools|raw` to `inspector-tabs/segment0…3`, same order.
- Timeline and Raw keep kit `Button` for each line: kit `List` is a select list with a search box, which does not fit a read-only log (gap audit #26: "GAP: no"). Tool details are `Collapsible::ghost`.
- Overview uses two `Card` + `Divider` but **doesn't** use `Card::title`: when there is no icon, the kit draws a faint "—" sign, and the default accent bar is `icon_base` (a dark black bar in the light, revealed in the first image of T27). The title is lowercase above `Card`; The accent line is color `border`. No need for GAP: this is a kit behavior, which is enough.
- 4th tab label "Raw Events" → "Raw", tooltip "Raw Events": at inspector 360 pt, `SegmentedControl` divides four segments equally and cuts into "Raw Ev…". The full text is still in the tooltip. **Misaligned wireframe `slice-1-screens.md` S5; Wait for parent to confirm.**
- T15-F03/F04/F05 edited in the same slice (see below), all in `inspector/state.rs`, no wire changes.

**Old Assert has been changed (reason noted in place, `rg T27`):**
| Test | Change what, why? |
|---|---|
| `slice_tests.rs` `s5_5_…`, `s5_6_…`, `s5_7_…`, `s5_8_…` | tab via `inspector-tabs/segment{i}` instead of `inspector-overview\|timeline\|tools\|kit's raw`: the tab bar is `SegmentedControl`, segment key set by kit; Tab order remains unchanged. Assert on content (redact, bounded, Overview/Raw) remains the same |
| design-system `disabled_tab_is_not_focusable` | remove with DS `InspectorTab`; The disabled tab in the kit bar is checked in the app (`t20_flat_tabs_keep_tablist_semantics_and_wrap_on_narrow_panels`, unchanged) |

**New test / mutation:** `t27_inspector_tabs_are_one_tab_stop_with_arrow_keys` (Tab exactly once, ←/→/Home/End changes tab), `t27_inspector_says_dropped_events_and_does_not_invent_a_stream_time` (Timeline and Raw both say the event has been removed), `t15_f03_…`, `t15_f04_…`, `t15_f05_…` (state). All 4 mutations are red: uncount dropped events, remove clipping flag, allow 0 stream time, unselected tab (mutation.log (`docs/delivery/runs/M2/evidence/T27-inspector/mutation.log`)). Test `t27_…` checks abandoned event notes; "a delta has no stream time" rule held by `t15_f05_…`.

**Finding closed:** T15-F03 (old event quietly abandoned), T15-F04 (reply in unlimited inspector), "0.000 ms (observed)" part of T15-F05.

**New finding (T27):**
- **T27-F01 (Info, needs confirmation).** "Raw" tab label replaces "Raw Events" (reason above). If you want to keep the text full, then minimize the inspector or let the tab scroll; haven't done it yet.
- **T27-F02 (Info).** Overview data is in `Card` with neutral line, no more drawing frames; title and `Card` are separated by a padding kit space (10 pt), slightly wider than T24. Wait for Design to see.
- **T27-F03 (Info).** Open Inspector in debug with `EMZA_DEV_INSPECTOR` now target `Target::Chat(latest_attempt)`; The "current" T24 image shows "Run no more data" so the composite image only compares the structure.

**Untested:** real macOS window, VoiceOver reading `tablist` and `Collapsible`, "Raw Events" tooltip with real mouse.


## Decision of the parent session to replace the TL (2026-12-02; appended, not edited above)

Source: `side-session-notes/…/quyet-dinh-session-cha.md` (Lot 1–4). The decision maker is **session father instead of TL**; (temporary) items need Design or TL, see pictures. The last column is the status at this checkout when stopping at the green point.

| Section | Decision and conditions | Status |
|---|---|---|
| T25-1 Header 48 pt | Option A (temporary, Design approves image): edit `size::HEADER`, `docs/ui/workspace.md`; `size::HEADER` shares `shell/settings.rs`, should capture Settings dark/light/HC, `tests_t22` pass, write the effect to T29; assert fixed 44/52/23 only changed with reason; capture `--chrome`; write "session does not decide to change the TL, Design approves the image" | **NOT DONE.** `size::HEADER` still 44; T25 frame used strip 48 of the kit. T25 transfer **DOING** |
| T25-2a ↑/↓ select thread | Key selection (`tx.by_keys()`) does not open/close anything; Setup line out of focus group or just open with Enter/click; Do not generate a series of requests to the daemon (connect T16c section 5) | Part `by_keys` **done** (`t25_arrows_in_the_drawer_select_without_closing_it_and_enter_closes_it`). **Unchecked** number of requests to daemon when holding ↓; The Settings line has not been checked |
| T25-2b Header group | Building with `SidebarRow` + `on_key` is a way to bypass: declare **GAP-14** (SidebarHeader does not receive keyboard focus), line "waiting for TL approval" in ADR-0017, upstream proposal; don't add `.role("button")` yourself; VoiceOver can read open/close, if not, report parent; no →/← | **NOT** declared GAP-14 and ADR lines; VoiceOver has not tested |
| T25-3 Pull below threshold | Sidebar to rail, close inspector, save prefs, reopen to old width, still adjustable with keyboard, tested | Followed A in T25 (`sync_prefs`, `is_resizing`); **not yet reviewed** condition "reopen to old width" |
| T25-4 HC border 1 pt | Temporarily accepted; color 7:1; T20-F01 pass; recording suggested upstream 2 pt | T20-F01 pass (ci-local green). Recorded at T25-F04; upstream proposal **not yet a separate section** |
| T25-5 ⇧⌘B | No splicing; tooltip does not show keys; Vietnamese label | Exactly as it was done |
| T25-6a/6b Dependency `nix` | Browse: `process_group(0)` + `killpg` for `plugin-host` (T05-F01, test progress for drop and timeout); feature `socket` at workspace level for T08a (Linux `SO_PEERCRED` says NOT RUN); add edges `plugin-host → nix`, `transport → nix` to allowlist `dependency-graph.md` with diff; evidence `check-architecture` and `cargo deny` exit 0; keep `unsafe_code = forbid` | **NOT DONE** (backend lane change) |
| T25-6c T02-F01 | Tag `type` must be a string for every enum `serde(tag)` (`Event`, `Command`, frames `control.rs`); test numeric tag for each enum; fixture does not fix | **Done** (see section A2: `strict_tag!`, 14 tag values × 5 types) |
| T25 lot 2 `titlebar-drag` (GAP-13) | Hold | Hold |
| T25 lot 2 · collapse button in Tab | Try `hide_sidebar_toggle()` + `IconButton` kit in stream (titlebar sidebar, rail); `tests_lights.rs` pass; If not, then S1-5 assert new position, T25-F01 open, write suggestion `tab_index` | **NOT DONE** (T25-F01 is still open) |
| T25 lot 2 · pay focus | Right-click on the unselected row and then Esc: accept; "Create group" must focus the new header group (do not select) and keep test T23, if kit does not allow it, change assert with reason | Mouse line accepts (T25-F02). **NOT** new focus header group (shows focus on button) |
| T25 lot 2 · inspector dock, Settings gray background | Temporarily accept (T20-F01 pass; ⌘⇧I, return focus, prefs remain the same); T29 review with `Page` | Recorded (T25-F04, Settings section) |
| T27-F01 | Select (a), temporarily, Design browse the image: label "Raw", tooltip "Raw Events"; no width scaling, no horizontal scrolling; If the kit gives a unique username, the name is "Raw Events" | Did. Kit does not have a separate username for the segment: the name is "Raw", the description (tooltip) is "Raw Events" |
| T28 | Select (a), temporary, Design review image: centered kit `Dialog`, fixed height with token `size::PALETTE_H` in `crates/design-system`, filter box `TextInput` only filters client-side by command label and thread title, ignore key when IME preedit (with test), change key `cmd-*` → `palette-option-*` is allowed with reason for each assert, focus returns to place open; work in branch `m2/ui` after baseline | **NOT DONE, no lines of code** (read API kit, design notes at `side-session-notes/…/t28-wip/`). `break-task.md` holds the TODO |
| T16c | Option A (wire `thread.history` + migration v2) has 3 points to fix: 64 KiB frame budget with paging; exclusive DB lock before scan `lost`; do not insert fake events; should use table `message` (+ `message.run_id`) instead of column `run.user_text`; debounce changes thread by key; closing contract 7 | **NOT DONE** (backend lane change) |


## UI lane — T25 completed after batch 2 of parent (TL replaced Dev-7/Dev-8, branch `m2/ui`, 2026-12-02; appended)

**Verdict:** deterministic gate PASS, T25 **SUBMITTED**. `ci-local` exit 0 (401 pass / 0 fail / 1 ignored; desktop 187 + 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (8 lines baseline, 14 gaps). 27 snap exit 0, `--chrome` 6/6 "0 overlapping elements", light at y = 25 (= `PANEL_INSET` + (48 − 14)/2). Only check headless/offscreen; No image viewing design, real macOS window, VoiceOver. Evidence T25 (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/README.md`).

**Following the parent session's decision to replace the TL (compare the table "Parent session's decision"):**
| Section | Results |
|---|---|
| Header 48 pt (lot 1 item 1, batch 2 item 7; temporary, Design approves image) | `size::HEADER` 44 → 48 and `docs/ui/workspace.md`. User token: `Metrics.header_height` (Comfortable; Compact holds 36), `breadcrumb.rs`, preset titlebar `kit.rs`, gallery. **No fixed assertions 44/52/23 must be changed**: `tests_t22`, `tests_lights` and the test shell pass intact. The T25 frame originally used the kit's 48 range, so Settings (kit `Toolbar`) did not change the height; The impact on T29 is only token. Snap Settings dark/light/HC added to `scripts/snap.sh`. Note: *session does not decide to replace TL; `workspace.md` belongs to Design, waiting for Design to approve the image* |
| Collapse button to Tab stream (lot 2 item 2) | **Tried, didn't work; return A.** `sidebar-titlebar` is constructed by `SplitView` (`split.rs:435`) and does not accept children; kit button is final overlay, without `tab_index` (`split.rs:375-445`); core has `El::tab_index` but the El tree cannot be repaired after `build`. Placing `IconButton` in the project row of the sidebar changes its position from the titlebar row, and loses focus when collapsing (the button disappears; you have to manually switch focus to the rail). Test `t20_tab_order_and_shortcuts_survive_the_new_header` now correctly confirms: the button is the **last** Tab stop, after `composer-slot` (previously just "was Tab stop"). **T25-F01 is still open for Design.** Recommended upstream: `SidebarToggle::tab_index(i32)` (or build the button in the DOM order of the titlebar row) |
| "Create group" focus new group header (lot 2 section 3) | **Do.** The new group becomes the list pointer (`cursor_group`), focus returns to that header, the currently selected thread remains unchanged. Restore acceptance T23; `t23_group_dialog_submits_with_enter_and_focuses_the_new_group` reaffirms focus, `cursor_group` and `selected` (when T25 has lowered the "focus to button") |
| GAP-14 (lot 1 item 2b) | Declared in `kit-gaps` (14 gaps), table ADR-0017 (**waiting for TL approval**, with upstream proposal), marker `// kit-gap: GAP-14` in group row. Do not set `.role("button")` manually; open/close read through `.expanded(..)`. VoiceOver on real device: BLOCKED-USER. GAP-13 keeps the margins around the tag |
| The ↑/↓ key does not generate requests (lot 1, section 2a) | Measured only, upon request. `t25_holding_down_in_the_sidebar_sends_nothing_to_the_daemon`: Desktop running live on transport count; after bootstrap there is **1 frame** (`thread.list`), **30 times ↓ send 0 more frames**. The reason is correct today: `chat/live.rs` only sends when bootstrap, `run.start`, interrupt, retry connection; Changing thread selection is local (`Live::shows`). Debounce belongs to T16c (backend lane); When T16c adds history/replay when selecting a thread, this test is red and must be debounced. The "Settings" line is outside the focus group of the list (Separate tab stop `sidebar-settings`); arrow does not open Settings (`t25_arrows_in_the_drawer_…`) |

**Still open after T25:** T25-F01 (Tab order of collapse button, Design), T25-F02 mouse part (accept), T25-F04 (1 pt HC border; suggested upstream 2 pt: `SplitView` get border thickness), T25-F05 (✕ in empty search box). T25-F03 **close**: parent selects 48.

**Independent review (opus, read only, before commit):** FIRST FIX with two blocking points and some minor points; it's all been processed.
- Block 1: coordination terms ("parent", "session parent") in code and design documents (`tests_t25_requests.rs`, ADR-0017, `workspace.md`): changed to "temporary decision 2026-12-02, waiting for TL approval"; The section "Decision of parent session to replace TL" in this file retains the original text according to recording requirements.
- Block 2: guard `thread-*` of the test measures the request matching both `thread-search`, `thread-tabs`... so it's empty; now count `Entry::Thread` in state.
- **Actual error found:** If the list is long (virtualized), the new header group at the end has not been built yet, `return_focus` falls on the "Create group" button. Add `focus_when_shown`; New test `t23_a_new_group_in_a_long_list_still_takes_focus` (80 threads) red first, green later.
- The sub did: `size::HEADER = kit::shell::TOOLBAR_HEIGHT` (no number deviation), removed the dead `clock` variable, clearly stated in the test request that T16c replaced the number 0 with its debounce contract, fixed the old word ("not Emza's 44", `design-system-audit.md`), GAP-14 added to the gap audit's upstream suggestion list.
- Undone side (noted): typing search right after creating the group, `cursor_group` still points to an empty filtered group, Tab to the list falls to the top results (Info, T25-F07); Tab order test is only correct when starting without focus and the cycle is ≤ 40 Tab times.

**Assert changed this time (reason in test):** `tests_t20` (Tab order of collapse button: tighter), `tests_t23` (focus after "Create group": restore new focus group, add `cursor_group` and `selected`). No asserts were defeated.


## UI lane — M2-T28 Palette ⌘K to Rune kit (TL replaced Dev-8, self-review, 2026-12-02; added)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (417 passes / 0 fails / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (baseline 8 → 4 lines, 14 gaps). 8 red mutations. Only check headless/offscreen; There is no Design to see pictures, real IME, VoiceOver. Evidence T28 (`docs/delivery/runs/M2/evidence/T28-palette/README.md`).

**Decision (according to "Decision of parent session to replace TL", Lot 4 item 2, temporary, waiting for Design to approve):**
- Kit `Dialog` centered by kit default; surface and elevation of the kit; body height is token `size::PALETTE_H` (no px in view); The `TextInput` filter box only filters the client side by command label and thread title; focus returns to the open location when Esc/✕/clicked outside.
- No group header in `PopupList`: "Thread transfer" section removed; Threads are distinguished by icons and the note "Open". Deviation from palette T21 (finding T28-F02).
- `PopupList` does not receive focus; The keyboard reads from the filter box like `Combobox` of the kit (loop ↑/↓, Home/End only if empty and not Shift, Enter ignores key-repeat). **Difference from kit's `NavPolicy::search_list`** (not public): no PageUp/PageDown, Ctrl+N/P; prevent adding Alt/Logo; Morning rows are kept by id (like `Combobox::active_index`), not by index. The kit's `NavPolicy` is not public so I wrote it myself; **ignore all keys while IME is preedit**.
- Kit opens the dialog on the ✕ button (first tab stop), so `open_palette_tx` focuses the filter box clearly, like the sidebar dialog does with the name box. The open path does not have `Tx` (dev hook, test `apply`) to focus on ✕.
- Each command closes the palette in the same handler as its focus shift; a focus that the handler has asked for will cause the dialog to return the focus to the open place (kit only returns when no one asked for it). `open_settings_tx` reads `palette_open` first so it is called while the palette is open. (The order of `palette_open = false` and `tx.focus*` in the same handler does not matter: both apply at commit time.)

**Old Assert has been changed (reason noted in place, `rg T28`):**
| Test | Change what, why? |
|---|---|
| `tests.rs` `palette_and_settings_open_and_escape_closes` | `cmd-switch-thread` → `palette-list-option-switch-thread`: row is the key of `PopupList` (`{list}-option-{id}`), self-generated kit |
| `tests_t19` `t19_palette_switches_thread_and_cmd_n_creates` | Let's change the key for 4 rows and press `cmd-thread-2` |
| `tests_t21` `t21_palette_uses_the_popover_surface_and_a_caption_title` → rename `t21_palette_uses_the_kit_dialog_surface` | keep the "surface from kit" intent: now the kit's dialog surface (`layer_01`, same radius as the sidebar's dialog), `role dialog`; remove the group title "Thread transfer" (the kit does not have it), replace it with a thread row with the note "Open" in color `text_weak` |
| `tests_t22` `t22_every_entry_point_opens_the_same_screen` | `cmd-settings` → `palette-list-option-settings` |
| `tests_t23` `t23_palette_geometry_is_tokens` | keep "token-derived geometry": `size::PALETTE` wide (or 16 pt each side when narrow), horizontally centered; vertical position is **center of kit** (before: `TITLEBAR_H + MD`), body height `size::PALETTE_H`; The measurement key is `palette-dialog` |
| `tests_t23` `t23_leaving_settings_opened_from_the_palette_returns_to_the_composer` | `cmd-settings` → `palette-list-option-settings`; assert focus on composer remains the same |

**New test (`tests_t28.rs`, 15, and 1 unit test `threads_in_order_…` in `sidebar/state.rs`):** opens filter box with focus, command then thread, reset when opened (filter **and** light row); filter via NFC/NFD, all words, empty list; ↑/↓ round, Home/End, Enter run every morning; Enter and click on the thread; Home/End belongs to the filter box when there is text; **key when IME preedit does not touch list**; Goods that do not work are ignored and cannot be selected; panel does not change size when filtered; "Find thread..." puts focus in the search box (and opens the drawer in the narrow window); Esc/✕/click outside to close and return focus; **keys shown match `actions::map_key`** (⌘N, ⌘,) and the key table correctly covers commands with keyboard shortcuts; filter **finds the thread that the sidebar is hiding** (collapse group, sidebar search box); **the morning row remains the same when the list below changes** (new thread inserted); "Find thread..." **reopen sidebar collapsed to rail** in wide window; 9 rows (3 commands + 6 threads) fit the body without scrolling, and the low window does not overflow.

**New finding (T28):**
- **T28-F01 (Info, waiting for Design).** The palette is centered along the kit, no longer close to the top.
- **T28-F02 (Info, waiting for Design).** Removed group title "Thread Transfer" (kit `PopupList` absent); Commands and threads share the same list.
- **T28-F03 (Info).** Does not highlight matching characters (`PopupItem::label_with` does); The full text has not been searched (non-goal).
- **T28-F04 (Info).** Test Enter-in-IME and ↑/↓-in-IME are simulated (`Ime::Preedit`); Real typing (Telex, VNI, Hiragana, candidate box) has not been tested.

**Not tested:** Real IME in filter box, VoiceOver reading `option` and `Keybind`, performance when sidebar has a lot of threads (list cut off at 20 when filtered, 6 when empty), real macOS window.

**Independent review (opus, read only, before commit):** FIX FIRST; Corrected real errors:
- **B1** (function): filter reads `sidebar.entries`, so threads of the group are not collapsing or being eliminated by the sidebar search box. Add `Sidebar::threads_in_order()`; test `t28_filter_finds_threads_the_sidebar_hides`, mutation `hidden-threads` red.
- **B2**: morning row is saved by index, change list (new thread), Enter opens the wrong row. Save by id; test `t28_the_highlight_stays_on_its_row_…`.
- **B3**: two asserts cannot be red (reset morning line; `SHORTCUTS.len() == 2`). Rewrite: reset bright row with empty filter; Keyboard correctly covers commands with shortcuts (compared to `items()` and a full `match` above `Shortcut`).
- **N1** (previous): "Find thread..." does nothing when the sidebar has collapsed into a rail in a large window. Now reopen the sidebar like a rail button; test `t28_tìm_thread_opens_a_sidebar_folded_to_the_rail`, mutation `expand-folded-sidebar` red.
- **N5**: `PopupList::max_height` default 240 cuts the 9th row; add token `size::PALETTE_LIST`, `PALETTE_H` 336 pt, body `.shrink().min_h(0.0)` (low window no overflow); test `t28_a_full_list_fits_the_body_…`.
- **N3**: test the narrow window and now check the focus on the drawer's search box. Change the filter box label to "Filter commands and threads" (different dialog name). Row `Keybind` reads an additional group ("⌘ N") for screen readers: hold, acknowledge.
- **N4**: fix the reason in comment `run()` and above (the order within the same handler does not matter).

**Additional Findings (T28):**
- **T28-F05 (Info, available before).** Select thread or "New Thread" from the open palette on the Settings screen: the focus return dialog is in Settings, but the command closes Settings, so the focus goes nowhere. The same goes for the old palette.
- **T28-F06 (Info, recommended upstream).** The filter cell is not connected to the light row with `active_descendant` so VoiceOver may not read the row when pressing ↑/↓; The kit's `Combobox` is also absent. Recommended: `PopupList`/`TextInput` supports `active_descendant`. Need to check on real machine.
- **T28-F07 (Info).** Row `Keybind` is read by the screen reader as an additional group.


## UI lane — M2-T29 Settings to Rune kit (TL replaced Dev-8, self-review, 2026-12-02; added)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (419 passes / 0 fails / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (baseline 4 → 3 lines, 14 gaps). 5 red mutations. Only check headless/offscreen; No design yet, see image, VoiceOver. Evidence T29 (`docs/delivery/runs/M2/evidence/T29-settings/README.md`).

**Decision (reversible):**
- The "High Contrast" line is the `Switch` kit that makes the whole line; preset `kit::switch_row` changes the kit label (small, blurred) to 13 pt UI, main ink, like other line labels. Role `switch`, status, username and Space due kit; Return added with `press_on_return` (behavior T22). Do not use `description` (the kit draws it right next to the switch, not below the label).
- `Page`/`grouped`/`settings_card` are already kit: unchanged. Header is kit `Toolbar` (T25); `tests_lights.rs` pass intact (remaining light according to `titlebar_inset`).

**Old Assert has been changed (reason noted in place, `rg T29`):**
| Test | Change what, why? |
|---|---|
| `tests_t22` `t22_controls_segmented_switch_and_motion` | `settings-contrast-switch` key (self-building switch) is no longer available: `settings-contrast` is the original `Switch` of the kit, drawing switch is `control` inside, knob is `thumb`. Hold intent: a Tab stop (track not focusable), white knob, track off with border, click track on, click label off, Space on |

**New test:** `t29_the_high_contrast_row_is_a_kit_switch_that_reads_like_the_other_rows` (Return on/off; exactly one tag line high; label same size, color, left edge as other lines; track ends exactly at the right edge of other line controls). 5 red mutations (mutation.log (`docs/delivery/runs/M2/evidence/T29-settings/mutation.log`)): remove `press_on_return`, remove `justify_between`, remove label text color, reverse on/off logic, remove HC knob.

**Cross impact (recorded at T25):** `size::HEADER` 48 pt does not change height Settings (Toolbar of capital kit 48).

**New finding (T29):**
- **T29-F01 (Info).** The label of `Switch` is overwritten by `k.ty.small` and `k.c.text_faint` in the preset (kit has no label style parameter); If the rev kit changes the way the labels are drawn later, the preset needs to be reviewed. Recommended upstream: `Switch::label_style(..)`.

**Untested:** VoiceOver reads line (name, switch role, status), real macOS window.

**Independent review (opus, read only, before commit):** FIRST FIX with one test error and a few minor points; processed:
- Assert "a Tab stop" becomes meaningless after `control` is a kit element `el()` (which is never focusable): now check that **every** element in `settings-contrast` is not focusable.
- **Gap exists from T21, fixed now:** In dark HC, the white knob on the bright accent track is only about 1.8:1 (less than 3:1 for non-text components, contrary to HC's promise of 7:1), the track border is weak (20% ink). `kit::switch` in HC now uses `accent_fg` knob (accent level, ≥ 7:1 on accent, test confirmed) and the short border is `theme.border` with HC thickness. Test `t29_high_contrast_switch_knob_and_off_outline_read_against_the_track` (design-system); mutation `hc-knob` red. Photo taken by HC.
- Gap audit rows 31–32: old File column and ".description(..)" edited; Record the results of the `Page` scan.

**Additional Findings (T29):**
- **T29-F02 (closed).** Switch knob at HC (see above); both the Settings line and everywhere that uses `kit::switch`.
- **T29-F03 (Info).** When there is keyboard focus, draw two circles (`focus_ring` line circle and track kit circle): same as the old line, same theme focus color; just different aesthetics.
- **T29-F04 (Info).** `Switch`'s label has a high line of 16 pt (press kit) compared to 20 pt of the other line; Centered label boxes should read the same. Label no `truncate` (fixed short string).


## UI lane — M2-T30 Banner, status bar, toast to Rune kit (TL replaced Dev-7, self-review, 2026-12-02; added)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (434 passes / 0 fails / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (baseline 3 → 2 lines, 14 gaps). 8 red mutations. Only check headless/offscreen; There is no design for viewing images, VoiceOver (live region banner/toast), reduced motion on real devices. Evidence T30 (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/README.md`).

**Decision (reversible; informed TL in advance about mounting `ToastRegion` to `layer`):**
- Connection banner = kit `Card::accent(status color)` + Lucide icon + text + kit `Button` on one line; still `role=status`, live region courtesy (`GAP-04`: kit does not have a banner attached to the top of the panel). Changed look: no more status background/border fill; ~48 pt high instead of 32 pt; Large sized kit button (keeps the old button's 28 pt touch area; Small only 20 pt).
- Status bar: the connection word is kit `Badge` (Subtle) after the colored dot; group hidden from reader, bar label reads entire sentence; If you don't know, then "Unknown", not fake "Connected" (`GAP-11` holds: kit has no status bar).
- Toast "Copied": kit `Toast` + `ToastRegion` in `layer`; renamed area "Notifications" (`GAP-07`). **Pin the top right corner under the toolbar** (kit's default place, bottom right, over the composer's Submit button). Success indicator **after clipboard response** (`Tx::copy_then`); If rejected, "Cannot copy". Auto-off after 2.5 s (no ✕, no button); Second copy replace toast and count again.

**Old assertion changed:** No asserts were defeated. Add assert (stricter) to `chat/tests.rs` (`s3_9_…`, `t19_bot_hover_…`) and `slice_tests.rs` (`s5_5_…`): after clicking copy there is a toast (after one frame, because waiting for the clipboard to respond). `components/tests.rs` (design-system): add `a_long_unbroken_provider_name_stays_inside_the_banner`; `banner_is_status_role_with_text_and_action` and the keys `banner` and `banner-action` remain the same.

**New test (`tests_t30.rs`, 11; plus 1 chat test and 3 design-system tests):** banner is a Card with the correct color status line (danger, warning, success) and a kit button on its line (including "Details" next to "Retry"); Line break banner at 420 pt without leaving the panel; The status bar has text in Badge and "Unknown" is never "Connected"; toast calls itself ("Notification"), turns itself off, no button; count again; do not repeat what you just wrote; on/off with reduced motion on and off; no focus stealing, no key traps; Report exactly what the clipboard says (including rejection); right place (upper right corner, outside composer). 8 red mutations (mutation.log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/mutation.log`)); `wrap_anywhere` vs `wrap` are equivalent mutations (if there is `min_w(0)`, the long name will still break automatically).

**Independent review (opus, read only, before commit):** FIX FIRST; processed:
- Report "copied" before knowing if the clipboard received: nay `copy_then` (`t30_a_copy_reports_what_the_clipboard_said`, mutation `copy-lies` red).
- Toast over the Send button: pin the top right corner (`t30_the_toast_sits_top_right_clear_of_the_composer`).
- "Details" are lost in the "Runtime not running" banner when the connection is lost: transmitted through both branches; touch area 20 → 28 pt (Large); banner letters `a11y_hidden` (original label read sentence) and `wrap_anywhere`; test "don't steal focus" now checks front/back focus; Restored variant, "Unknown" without "Connected", carriage return at 420 pt; clippy `obfuscated_if_else` edit; docs gap audit (overview of recount after T25–T30, row 35).
- Noted, not done: toast overwrites the modal's script for up to 2.5 seconds.

**Conditions of TL for T30 (Lot 6, coming after commit `2df25f8`; applies in the next edited commit):**
- Banner: the text has no more attempts ("Trying again..."), so multiple consecutive attempts indicate a live zone message (`consecutive_retries_do_not_change_the_text`; red mutation `attempt-in-text`). **Old Assert changed:** `slice_tests` s6 (`"lần 1"` → `"Đang thử lại"`, with check no more "1st time") and test design-system `reconnecting_shows_attempt_and_retry_now` → `reconnecting_says_it_is_retrying_and_offers_retry_now` (text no longer has number of attempts, because live region reads every time the text changes and connection tries infinitely, spec §7). Accent markings reach 3:1 (standard) and 7:1 (HC) on window and card backgrounds in all four color palettes (`t30_banner_state_colours_read_on_the_panel`). The show/hide banner does not get composer focus and the chat at the bottom remains at the bottom (`chat/tests.rs` `t30_a_banner_coming_and_going_…`: Disconnected, Reconnecting, Disconnected, Connected).
- Toast: **remove the ✕** button (no `closable`, no `on_close`; test `nothing inside the toast can be pressed or focused`; mutation `toast-close` red), so finding T30-F04 (✕ English) is no longer valid. The content is just "Copied", not repeating what was just copied (`t30_the_toast_never_shows_what_was_copied`). Only appears when the clipboard receives it (did in the first commit). The toast area is only as wide as the toast, clicking around it will still reach the button below and without the toast there is no area (`t30_the_region_does_not_block_what_is_around_the_toast`). Keep: "Notifications" region label, no `.role` hands, app clock timer, reduced motion (on/off), one line in `layer`.

**New finding (T30):**
- **T30-F01 (Info, waiting for Design).** Banner is taller, no colored background, only accent line + icon + text; In HC, the line is still visible but the color border of the old version is lost.
- **T30-F02 (Info).** Status bar has a pill (Badge) around the connection word.
- **T30-F03 (Info, waiting for Design).** Toast in the upper right corner (off the kit's default position to avoid covering the Send button).
- ~~T30-F04~~ (expired: toast no longer exists ✕).

**Not tested:** VoiceOver reads live region banner/toast (once, does not steal focus), reduced motion on real device (headless only checks on/off; slide cannot be viewed), real macOS window.


## UI lane — M2-T31 Clean up design-system, `kit-baseline` is empty (TL replaced Dev-7, self-review, 2026-12-02; appended)

**Verdict:** deterministic gate PASS, status **SUBMITTED**; **Wait for the Design/owner to see the collage T25–T30 and accept** (`break-task.md`'s criteria). `ci-local` exit 0 (432 passes / 0 fails / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK: **0 baseline lines** (26 → 13 → 10 → 8 → 4 → 3 → 2 → 0), 14 gaps. Only check headless/offscreen. Evidence T31 (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/README.md`).

**Decision (according to "T31 delete DS `ThreadRow`" of parent session instead of TL; reversible):**
- Delete DS `ThreadRow` and `StreamText`. Sidebar row data (`ThreadRow`, `RunStatus`, `aria_label`) moved to `apps/desktop/src/sidebar/row.rs` (only place to use; design-system should not hold app data); `RunStatus::glyph()` removed because only old views are used.
- `AttachmentChip` keeps (`GAP-06`, no app uses it yet) but the ✕ button is `IconButton` of design-system, remove `role("button")` and build it yourself. Can be deleted if the owner does not need it.
- Keep components with `GAP-NN` or Emza frames (`MessageBubble`, `ConnectionBanner`, `UnknownValue`, `Breadcrumb`, `StatusBar`, `Avatar`, `ComposerFrame`, `RunFooter`).
- Guard: empty `kit-baseline` block is now valid (before: empty was read as missing block), completely missing block still error.
- Gallery: remove ThreadRow/StreamText, add "Presets (switch row, toast)" section.

**Old Assert changed (reason noted in place):** Four component design-system tests were removed: two were removed from the same component (`thread_row_has_a11y_label_…`, `stream_text_shows_cursor_…`; this overlay is at `sidebar/row.rs::aria_label_names_title_status_unread`, `slice_tests::s2_4_…`, `t26_streaming_markdown_…`), two kept intent on other objects (`dark_and_light_paint_differently_…` measured on the banner line; `compact_density_makes_rows_shorter` measured `metrics()`, authentic product checked by `tests_t19`).

**New test:** `xtask` `an_empty_baseline_block_is_valid_and_a_missing_one_is_not`. No private mutations (no new behavior).

**Independent review (opus, read only, before commit):** FIRST FIX with a blocking bug; processed:
- **Release error (blocking):** The newly merged import `ThreadRow`/`RunStatus` is below `#[cfg(debug_assertions)]` so `cargo build --release -p emza-desktop` does not compile (`ThreadRow` is used unconditionally). `ci-local` only builds the debug version so it cannot catch it. Removed cfg; `cargo check -p emza-desktop --release` exit 0 (log (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/release-check.log`)). **Suggestion for TL/background lane:** add `cargo check --release` to `scripts/ci-local.sh` (not in UI lane so not fixed yet).
- Old text: `MessageBubble`'s doc reminds `StreamText`, line 15 gap audit says "waiting for T31": fixed. Record the deleted test `stream_text::cursor_only_while_streaming` and state that the live portion of the response has never been asserted; only test the sidebar row name in the app (`slice_tests`); Test button ✕ of this chip to check the role button and label; test guard has added a check for a true hit still `NEW` with an empty baseline; records that the empty `kit-gaps` block was also received (fail closed).

**New finding (T31):**
- **T31-F01 (Info).** `AttachmentChip` is unused; keep the slice attached.
- **T31-F02 (Info).** Gallery does not have "current" photos (T24 does not have gallery photos); only the following photo.

**Not yet checked:** Design/owner views the collage and accepts; GAP approval-12/13/14.


## UI lane — acceptance T13/T14/T15 can run headless and finding T20/T21 (TL replaced Dev-7/Dev-8, self-review, 2026-12-02; appended)

**Verdict:** deterministic gate PASS. **There is no work to upgrade T13/T14/T15 to DONE**: table for each shift (done, PASS headless, not done, BLOCKED) in evidence (`docs/delivery/runs/M2/evidence/T13-acceptance/README.md`). `ci-local` exit 0 (446 passes / 0 failed / 1 ignored), `--check` exit 0 (3/3), `cargo check --release` exit 0, 11 red mutations. Headless/offscreen only.

**Refresh (not just test):**
- **"Stop then send"** (S4 "Running", T13): Enter while running and have a prompt with kit `Dialog` (Cancel is the first focus; Esc/✕/click outside to cancel). Confirm then stop first (`run.interrupt`), send the correct confirmation text after the run ends normally; In any unsafe case, do not send, the draft stays and the composer tells the reason (see README). Runs on fixture, on mock daemon (`run.interrupt` goes first, `run.start` just after `run.interrupted`) and modal keyway. No queue, no steer (slice 1, Q1).
- **NFC on sending** (A-IME-4): sending string is NFC; When `fail` restores the draft, it restores the NFC version (different from the typed text at the encryption layer, not different when seen).
- **T20-FIX-F01 FIXED:** dock inspector rule uses real rail width (`rail_width(leading)`), `compute_with` receives `leading`.

**Independent review (opus, read only, before commit):** FIRST FIX, three blocking errors fixed:
- Confirming when the shaking has stopped quietly does nothing and the dialog box still says "running": now the question automatically closes when it no longer makes sense, and confirming when the shaking has stopped is sent immediately. The first photo was taken too late (the tremor had stopped); captured.
- Esc and keyboard shortcuts (⌘K, ⌘N, ⌘,, ⌘⇧I) go down to the shell when the dialog is open (e.g. Esc closes the inspector, the dialog stays open): this is the actual modal in `actions::on_key`; The dialog only draws while the chat is visible and is destroyed when the thread is switched.
- Send after confirmation is silently dropped while typing IME or lost connection: now waits while typing, rejected with reason when lost connection.
- Plus: confirmed text is remembered (drafts that are edited are not sent), promises are attached to run (if there is a new run, they are removed), error/lost run is not sent automatically; test simulate stop timeout, ✕ and click outside, draft/IME/lost connection when sending; The test description is correct ("scenario `Interrupted` ends in 600 ms whether requested to stop or not"; S3-7 loses connection in the middle of streaming; S4-4 only proves that the draft is not deleted when changing selection).

**Proposal (not fixed yet, needs UX; according to "propose only"):**
- **T20-FIX-F02 (rail 76 or 48, header in drawer).** Current status: on macOS rail `max(48, traffic-light area)` = 76 pt wide, in drawer header is the kit's toolbar strip located on the window background above the tab; `slice-1-screens.md` §2 records rail 48 and header in panel. Option: (a) **update spec**: "rail 48 pt, wide to the end of the light area (76 pt) where the light overlaps; in the drawer header is the toolbar strip on the card" [recommendation: match code, `tests_lights.rs` and owner's T20-fix request]; (b) pull rail to 48 and move light: against owner's wishes. Need Design confirmation (a).
- **T21-F02 (Ghost disabled looks like it's on).** Only applies to the Attach button. Solution: (a) **dim** the Ghost disabled button to the 50% opacity level that the disabled sidebar row is using (`DISABLED_OPACITY`, also `disabled_dim` of the kit), slight change in `IconButton` [recommended]; (b) separate disabled ink token in the theme (contrast exemption must be noted); (c) keep, just reason tooltip. Need Design confirmation.

**Not tested:** Real IME in compose box when dialog opens/closes, VoiceOver reads dialog, real daemon (mocks only).

## Backend lane (M2 run 1, 2026-12-02) — self-review, no independent review by users

The decision of the parent session (`quyet-dinh-session-cha.md`, Lot 1 item 6 and item T16c) has been applied. No entries DONE: just SUBMITTED with evidence; QA (Dev-5/Dev-6) runs later.

| Finding / request | Status | Solution | Evidence |
|---|---|---|---|
| T05-F01 host did not kill the child process | **SUBMITTED** | `Command::process_group(0)`; `Process::drop` sends `SIGKILL` to the whole group (`nix::killpg`) before `wait`. Both drop and timeout lines (timeout goes through `fail` → skip `process` → drop). Limit: if you type `setsid`, you will exit the group; No OS sandbox yet (P08), not declared | `descendants.rs` (2 tests, red when removing `killpg`: `mutation-plugin-host.log`) |
| T08a checks peer uid | **SUBMITTED** (Linux NOT RUN) | `LOCAL_PEERCRED` (macOS/BSD) or `SO_PEERCRED` (Linux) via `nix::sys::socket::getsockopt`; fail-closed; closed without reply; allowed uid = owner of newly created socket file (= daemon's euid; no need for `geteuid`/feature `user`) or `Server::with_peer_uid` for testing | `uds.rs::a_peer_of_another_uid_…` + mutation |
| T02-F02 `validate()` in transport | **SUBMITTED** | `pump` checks `EventEnvelope::validate()` before sending; If wrong, error `internal` (failed frame not repeated), cancel subscription, connection remains intact | `an_event_that_fails_validation_is_never_sent` + mutation |
| T03-F01 DB 0644 | **SUBMITTED** | `SqliteStore::open` create file `0600` (wal/shm according), new directory `0700`, tighten file loose, deny symlink/directory; Existing folders are not touched | `private_files::*` + mutation |
| T09-F03 server reports no shaking | **SUBMITTED** | Pump returns `error replay_unavailable` for run ending without end event; The client keeps the request id of the subscription after the ack, so the late error still becomes `RunLost`; reconnect without subscribe run is finished | `a_lost_run_replays_…`, client `a_refusal_that_arrives_after_…`, e2e `[restart]` |
| T16c section 1 budget frame | **SUBMITTED** | Transport builds the actual frame, skipping the last run until ≤ 64 KiB; test 30 run × 40 KiB output ≥ 15 pages, every frame ≤ 64 KiB, complete page connection and correct order | `history_pages_follow_the_frame_budget_…` + mutation |
| T16c item 2 locks before scanning | **SUBMITTED** | `<db>.lock` equals `File::try_lock` (std), keeps forever `Wiring` (end field); The second daemon exits 75 and does not bind the socket; scan after holding the lock | `only_one_holder…`, wiring `a_second_daemon…`, `apps/server/tests/db_lock.rs` (2 real processes), mutation |
| T16c section 3 does not fake events | **SUBMITTED** | Scan only sets `run.state` (inferred from last event); `lost` is only at `state` of summary and error reply; test confirms the log remains unchanged and no final events are added; e2e `kill -9` check `grep` no `run.completed/failed/interrupted` | `the_start_up_scan_…`, e2e |
| T16c section 4 `message.run_id` | **SUBMITTED** | Migration v2 (see Contract 7 section 8). Reason for not FK: SQLite prohibits `DROP COLUMN` on a column located in FK, but download must be able to run | `history.rs` (fresh install, upgrade v1, rollback, atomic, EXPLAIN, backup, scan), `migrations::tests` |
| T16c section 5 debounce | **SUBMITTED** (mechanism; live has one thread left) | `Live::history_step` waits for stationary selection 250 ms, `tx.wake_at` on time; 40 changes in 0.64 s → 0 requests, 1 stop | `holding_an_arrow_key_…`, `counts.log` |
| T16c section 6 contract/fixture/test | **SUBMITTED** | Contract closed 7 at break-task; 5 fixtures + 5 tests (round trip, old client/old server, strange status); log does not reveal text | protocol `thread_history::*`, `history_text_never_reaches_the_daemon_log` |

### Discovered while working (off the list)
- **Socket received to macOS inherits `O_NONBLOCK`** of listener; with buffer 8 KiB, `write_all` a large frame (history page, event 64 KiB) `WouldBlock` error midway and connection dropped. Edit: `set_nonblocking(false)` in `Conn::run` (test red 40 KiB page before fixing). Affects all major frames, not just history.
- **Review subagent opus** (12 points, see `evidence/T16c/design.md` section 9): 3 points cause shaking or wrong state (error comes after ack is dropped; replay hits `Run::apply`'s freezing mechanism; reconnecting after restart does not resolve the shaking) changed design before writing code.

### Not done yet/remaining risks
- **Old runs that have not been replayed** (other than the 3 latest runs on the first page) show the question + final status but **no "content not loaded" line yet**: the answer bubble is empty, easy to read as "bot said nothing". Need to change display in `chat/view.rs`, in addition to exception Batch 5. Content loads when user scrolls to top. Wait for UI/Design lane.
- Tested on a real macOS window (closed/opened app, VoiceOver) and A-IME was still BLOCKED-USER.
- Old daemon (without `thread.history`) with new UI: running, no history (test `an_error_or_silence_…`).
- Run of the old session because the retry has `user_text` so the history shows the question twice (during live it shows once).

### Used file boundary exception (Lot 5, parent session approved; "TL do instead of Dev-7")
- `apps/desktop/src/chat/view.rs`: exactly two places on container `chat-rows`: `.virtual_rows_version(chat.rows_epoch)` (keep `virtual_rows_append_only`) and `.on_visible_rows(..)` (when the top row appears and `Chat::wants_older()` put `request_older`). No manual scroll anchors, no "load more" buttons. Rune automatically keeps the row in view when inserting the top: test `runs_inserted_in_front_keep_the_rows_on_screen_where_they_are` confirms the top row does not translate (<2 px) and there is no append-only warning. Additional testing: one request per load, no more pages then no request, short history loads until the screen is full then stops, if it's at the bottom then keep it at the bottom.
- Other places besides the backend lane list, minimally edited (UI lane should know when merging): `chat/tests_composer.rs` (an arm `ThreadCommand::History` in `thread_request`, required for compilation), `chat/mod.rs` (`mod tests_t16c;`), `safe_error.rs` (3 codes `run_lost`, `failed`, `unknown_state`), `chat/state.rs`: fixed existing functions are `Run::new`, `Run::apply` (`MessageDelta` body moved to `push_text`, added replay branch), `Run::apply_envelope`, `Run::can_retry`, `Chat::live`, `Chat::poll` (watchdog), `Chat::next_id` (takes `max+1`), `Chat::retry` (use `next_id`).

### Risks when deploying/merge
- **Old dev daemon on default DB**: old version does not keep `<db>.lock`. Run the new daemon on the same file while the old version is still alive, the new daemon will get the lock, mark the running run of the old version as `lost` and upgrade the DB to v2 (the old version will refuse to reopen: `E_SCHEMA_NEWER`). The server owner must **turn off the old daemon first**. Rollback: `migrate_down_to(1)` lost run↔message link.
- **T16b changed expectations**: `e2e-slice.sh` entry `[restart]` previously accepted "run stuck, client Resumed"; Now we must report that `lost` (`--expect lost`) and `thread.history` match. Report Dev-4/QA. The title line of the item still says "no loss" for the event section (correct: no event lost).
- `Cargo.lock`: indicates edge `nix` of `emza-plugin-host`, `emza-transport` and `memoffset` of `nix`; `Cargo.toml` refers to the line `nix`. When merging with `m2/ui`: keep both changes, regenerate offline lock, run `cargo deny check` and `cargo xtask check-architecture` again.
- Provider runs in its own process group: if the daemon fails `SIGKILL` (not through `Drop`), the child group only dies when stdin closes (EOF); `SIGTERM` then `scripts/daemon-sigterm-check.sh` confirms the provider is cleaned up (exit 0, log in `evidence/T16c-backend/`).

## 2nd integration and line "Reply content not loaded" (Lot 7) — TL replaces TL, 2026-12-02; Self-review with advisor, no independent human review

**Conclusion:** SUBMITTED. Green gate and red 9/9 mutation. Haven't seen it with my own eyes. Evidence: integration-2 (`docs/delivery/runs/M2/evidence/integration-2/README.md`).

### Detected during review (corrected before commit)
- **INT2-F01, High** (advisor detected): event arriving after watchdog replay abandonment is ignored.
  - Reason: `Run::apply` quits the run event that was in the final state when `replay` was no longer there.
  - The client's cursor still advances according to those events, and `subscribe` never moves the cursor back (T09-F04).
  - Consequence: clicking "Load content" the next time only asks for the part after the cursor, so the text never appears and the button keeps appearing again and again. Real situation: daemon or connection is slower than 10 s.
  - **Fix:** watchdog marked replays as "suspended" (`Replay::stalled`) instead of deleting. The late event still enters the content, the last event deletes the "not loaded" line, click again to continue from the cursor.
  - **Test:** `lo7_events_that_arrive_after_the_watchdog_still_fill_the_reply`, `lo7_pressing_again_after_a_stall_resumes_from_what_already_arrived`, `lo7_a_late_log_without_text_still_ends_the_note`. Mutation "completely skip replays when suspended" (old behavior) gives red.
- **INT2-F02, Medium:** `target/` is shared via symlink between two worktrees causing cargo to use the wrong artifact (false "missing field `parent_id`" error). Split `target/`; gate runs completely again.
- **INT2-F03, Low:** `REPLAY_WATCHDOG`'s comment says "no progress", but the code is from the time of subscription. Edited comments; retain T16c behavior.

### Still open
- **The run hang has part of the text:** there is no button to download the rest. That part only returns when the daemon sends late or when resuming. Suggestion after M2: measure watchdog from the last event instead of from the time of subscription (need to be decided by TL).
- **Not yet visually viewed:** no image yet `--snap`, haven't checked VoiceOver for new lines and buttons.
- **Out of scope, continue:** thread 2 level 2.

## UI lane — Lot 12 group feed (T32, TL, self-review + independent review, branch `m2/feed`, 2026-12-02; appended)

**Verdict:** gate determined PASS, status **SUBMITTED**, not pushed, not merged. `ci-local` exit 0 (687 passes, 0 fails, 3 ignored, cargo-deny SKIPPED according to `EMZA_CI_DENY=0`), `dev-desktop.sh --check` exit 0 (3/3, contract daemon 10, including child threads), `e2e-slice.sh --real` exit 0, `cargo check --release` exit 0, `check-ui-kit` 0 baseline lines, 52/52 red mutations, 14 offscreen snaps. Only check headless/offscreen and mock-provider daemon; No real macOS windows, VoiceOver, A-IME yet. Evidence (`docs/delivery/runs/M2/evidence/group-feed-ui/README.md`), design (`docs/delivery/runs/M2/evidence/group-feed-ui/design.md`).

**Decision (according to the Lot 12 contract of the parent session):**
- Sidebar is a group list; The group's feed is the main screen; thread replaces screen when opened; no `Tree`, no folding, GAP-15/16 removed. `Workspace` (`workspace/state.rs`) replaces `Sidebar`.
- Chat interleaves child thread tags according to creation time (`chat/rows.rs`); Older tag runs oldest until there are no older history pages (`runs_may_come_before`).
- Each generated submission has `ticket`; late answer just adds what it creates (design.md 5b).
- Esc → go back to running in the full window keystroke, when the IME is composing, overlay, Settings, inspector, the search box has text.
- Debounce selects T16c's thread and removes it: opening a thread is a clear action; ↑/↓ on the sidebar only moves the cursor.

**Finding from review after cutover (advisor, before reporting) and how to handle:**
| # | Level | Problem | Processing |
|---|---|---|---|
| 1 | Block | Esc → return to the full window keystroke before the control that is in focus; The headless test doesn't show up because `on_key` is just a fallback | Yield when `composing()`; test calls `actions::on_key` directly like app (`window_key`), `esc_during_an_ime_composition_does_not_leave_the_thread`, mutation `L12/esc-ime` |
| 2 | Block | Child tags never appear in threads that have not loaded history (created from composer, history rejected, timeout) | `Chat::mark_history_loaded()` in three places; `tests_feed::a_thread_made_by_the_composer_…`, `child_cards_show_when_the_history_is_refused_…`; mutations `L12/composed-thread-history`, `refused-history-cards` |
| 3 | Block | Sequence port uses `older_available` (including run already listed but no content loaded) so keep the card for no reason | Private flag `more_pages` (`next_before` only); `tests_t16c::lo12_unloaded_replies_do_not_hide_…`, `…waits_for_an_older_page_and_then_takes_its_place`; mutation `interleave-unloaded` |
| 4 | Block | Subtags in chat cannot be reached using the keyboard | `card::view_in_thread` (Tab, Enter/Space), row key `row-card-*` separates from tag key; test `child_cards_among_the_messages_are_reachable…`; mutations `child-card-tab-stop` |
| 5 | Block | Step breadcrumb to stack parent thread (Feed branch cut only) | `go_to` Thread branch cuts to parent frame; `a_breadcrumb_step_trims_…`; mutation `crumb-trims` |
| 6 | Block | Roll recovery has not had acceptance testing | Test scroll feed (button, Esc, ⌘) and transcript (root → child → return), measure tag position (±30 points) |
| 7 | Block | Late ack, timeout, duplicate sending of phase 2 has not been tested | Ticket `ticket` (wrongly closed new dialog, deleted new draft, changed screen, `creating` stuck, trembled for error message); 17 tests `chat::tests_feed` + 24 `tests_state`; 8 mutations `late-*`, `timeout-frees-dialog`, `no-duplicate-submit` |
| 8 | Should | Old test s2_4/5/6 cover required to be alive; O(n²) per frame in the sidebar | Switch to group; row id and row "current" count once per frame (`Rc`) |
| 9 | Should | Placeholder "Reply…", `safe_error` `unsupported`, item "Taken", test list removed | Done, in README |
| 10 | Should | The old test daemon had to use the actual wire's response | `invalid_request` "unknown command type" and `thread.list` are missing `list_kind`; client infers `unsupported`; mutation `L12/group-from-old-daemon` |
| 11 | Should | `mutate.py` still has the old sidebar entry | Transfer/drop; 28 entries `L12/*` |

**Error found when running with real daemon:** `slow` script by `--check`: Enter when run was run now opens "Stop then send" question (daemon reported stop support because run started from feed's composer, then opened tag); test cancel the question with Esc before clicking Stop. Not an app error.

**New finding (Lot 12):**
- **L12-F01 (Info).** Unread marks are not saved across sessions (`seen_at` = `last_activity_at` of the first `group.list`).
- **L12-F02 (Info).** Bare 20 pages of subtags were cut off silently; No notification on screen.
- **L12-F03 (Info).** Late Composer still starts running for "unanswered" messages (thread has actually been created). The user who posted back will meanwhile have two threads with the same title. Choose that because the message was actually sent; change if the owner wants to "cancel" instead of "complete".
- **L12-F04 (Info).** The post-return roll position is off by a few points because the virtual row is remeasured when rebuilding.
- **L12-F06 (Info).** `group.list`/`thread.list` does not have its own timeout: the daemon is silent but the link remains "Loading" until the link drops.
- **L12-F05 (Info, kit).** The feed's tag is a point Tab (list) + `active_descendant`; need to check with real VoiceOver to see if the lighted tag is read when pressing ↑/↓ (with notes T28-F06).

**Independent review (opus, read only, on `8586f27..HEAD`):** 9 real errors, 8 fixed, 1 noted. Details and testing/mutation of each item are in [README evidence (`docs/delivery/runs/M2/evidence/group-feed-ui/README.md`). The most serious: (1) the ack is decrypted before the link drops and is dropped by `notices` along with pending requests (lost `thread.create`/`run.start`/composer message); (2) reload the latest subpage and insert it at the top, breaking the row order; (3) run is sent in a session without time, so the child tag created later comes before it. Remaining: shared `request` slot, old page missing `threads`, error list not asked again and reload denied hiding old card, ⌘N replaces open dialog, breadcrumb step loses scroll position. **Unedited (L12-F06):** list request does not have its own timeout.

**Untested:** real macOS window (scrolling, traffic light with back bar), VoiceOver, real IME in feed composer and search box, real daemon with > 50 threads or > 100 groups (only covered with `Mock`), `thread.list` old page on real daemon from desktop.

## UI lane — Lot 13 interface adjustments (T33, TL, self-review, branch `m2/polish`, 2026-12-03; appended)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (703 passes, cargo-deny SKIPPED), `--check` 3/3, e2e `--real`, release check, `check-ui-kit` 0 lines, 17/17 red mutation, opus independent review (6 real bugs fixed, README section "Independent review"). Only view offscreen images at 1x and 2x; Haven't seen it on real 1x screen yet. Evidence (`docs/delivery/runs/M2/evidence/ui-polish/README.md`).

**Decision:**
- **T21/T23 island ("muted, not a dimmed accent"):** main mute button is dimmed accent (alpha 0.38), "Cancel" is `ButtonVariant::Neutral`. Reason: next to "Cancel" the black text is bold, the gray box looks weaker than the secondary button. Recorded at `docs/ui/design-system-audit.md`. `Theme::muted_control` has been deleted.
- The project name displays "Emza" (my recommendation, wait for the owner to approve the same string table); The footer no longer says anything on the left.
- `Hủy` holds label; Do not change the error sentence containing the word "runtime".

**New finding (Lot 13):**
- **L13-F01 (Info).** Rune does not indicate whether circle `focus_ring_for` is drawn or not: test checks the preceding condition (`focus_visible` of the list) and the image `feed-keyboard-*`. Mutation `L13/ring-after-click` forces logic to return focus; Changing `focus_ring_for` to `outline` does not result in any red tests.
- **L13-F02 (Info).** The feed editor in light theme still has a bluish `layer_01` background (only the dialog background is fixed).
- **L13-F04 (fixed).** Overlay border color was recolored by `Kit::ring` to 10 % black (including T23's HC ring): `kit::overlay` set `ring = None`; confirm using the captured element tree.
- **L13-F03 (Info).** Test `--check` with real daemon and check the old project name label; changed to "Emza". (The test's fault, not the app's.)


## UI lane — Lot of 15 "native" interfaces (T34, TL, self-review + independent review, branch `m2/shell-native`, 2026-12-03; appended)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (718 passes, real cargo deny), `--check` 3/3, e2e `--real`, release check, `check-ui-kit` 0 lines, 21/21 red mutation, opus independent review (1 real bug, 4 risks, fixed, table below). Only view offscreen images at 1x and 2x and side-by-side demo images; Haven't seen it on a real macOS window. Evidence (`docs/delivery/runs/M2/evidence/shell-native/README.md`).

**Decision:**
- **"Search" opens the palette ⌘K, there is no more filter box in the sidebar.** The palette already lists and filters all groups; Keeping two places to search is redundant. Delete `Workspace::search`, `visible_indices/visible_groups`, `focus_search`, palette command "Find group..." and Esc-clear-find-box. The old search box's 200-character limit has been transferred to the palette's filter box (`title::clamp`). In a narrow window, the "Find" row in the drawer closes the drawer and then opens the palette.
- **Badge color according to id, the five colors are actually different, the letter is the theme's font color.** The original version used `success` as the fifth color, but in this theme `success` is `accent_text` (reviewer L15-F01), and the text is the same color as the background box only reaching 4.1–4.4:1. Now five colors = four colors + neutral (no `danger`: red badge looks like an error), background box at 30 %, `theme.text` text ≥ 4.5:1 on all boxes, all backgrounds, light/dark/HC.
- **First project breadcrumb that is not yet a node** (a project up to Batch 14.2). All steps can be contracted and cut with "…".
- **Date label is based on creation date, time on the right is based on last activity** (if not, then creation date). "Yesterday" follows the reader's calendar, not 24 hours: thread created at 23:50 yesterday shows "20 minutes ago" under the label "Yesterday" at 00:10 (consistent, recorded). The relative hour resets when the clock minute changes, only when a screen with the hour is currently displayed.
- **The date label is a separate virtual row** (not in the thread row) so that the thread row maintains its height when the old page is inserted to the top (L15-F03).
- **"(observed)" → "(measured)" everywhere (including Inspector); chip "Context: Unknown" → "Context: unknown".** Unknown rule holds: letters, no numbers, no "—". **Not consistent, waiting for owner:** footer runs and Inspector also writes "Unknown" (from `UnknownValue::UNKNOWN_TEXT`); only composer's context line is "unknown".
- Remove the Chat/Tasks/Changes/Artifacts/Members tab (4/5 are fake items); `header::TABS`, `tabs()`, `TABS_INLINE_MIN` are deleted.

**Finding (opus independent review, read only, on `b228848..HEAD`):** no bugs that break the behavior; 1 real bug, 4 risks, some weak tests. Processed:

| # | Level | Problem | Processing / testing / mutations |
|---|---|---|---|
| 1 | Error | The five badge colors are just four (`success` = `accent_text`); test rename badge via vacuously | Neutral fifth color; test to compare real colors, five different colors in 4 themes · `a_keyed_tint_follows_the_key_not_the_name`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` (compare cell background color) · `L15/avatar-ink-repeats`, `L15/avatar-tint-from-name`, `L15/badge-keyed-by-title` |
| 2 | Risk | Contrast test only compares with `window`/`sidebar`; text is on the 16 % box of the same color (4.1–4.4:1 in `accent_text`/`info`) | The text is `theme.text` in the 30 % box; test sRGB color mixing on 4 backgrounds × light/dark/HC · `every_tint_reads_on_the_layers_and_the_letter_reads_on_its_tile` · `L15/avatar-letter-in-ink` |
| 3 | Risk | The date label is in the thread row: insert the old page as the reading row jumps 12–24 pts | Date labels are separate items, fixed padding · `an_older_page_in_front_leaves_the_row_in_view_where_it_is` (same date and different dates; first red 12 pt, just as the reviewer predicted) · `L15/heading-on-every-row` |
| 4 | Risk | Breadcrumb does not shrink: 420 pt window with long name pushes last step to x = 1135 | Every step `shrink` + cut "..." (`label_with` for button) · `t20_a_long_breadcrumb_is_cut_before_it_reaches_the_header_actions` (first red, correct reproduction) |
| 5 | Access | "replying" takes `role("status")` | Return · `a_feed_row_is_one_line_…` check `role == "status"` |
| 6 | Small | The time displayed on the right is not in the label-in-name. | `name()` has "active {hours}" · same test |
| 7–8 | Weak testing | `dim()` compares total RGB, checks brightness; check the breadcrumb badge with `||` | Exactly equal to `text_secondary` in both themes; check badge background and text on box · `lo15_bot_reply_…`, `t19_thread_header_is_one_breadcrumb_…` · `L15/tools-line-bright` |
| 9 | Small | `tick_times` reconstructs every level every minute, skewed to the actual minute | According to the clock minute, only when the screen has the time displayed, wake at the beginning of the minute · `the_times_on_screen_move_on_each_minute_without_any_other_change` · `L15/times-never-tick` |
| 10 | Small | `time.rs`: future timestamp (clock skew) reads "just finished" but date label is tomorrow; `TimeZone::system()` calls multiple times per row | **Recorded, not corrected** (only if clock is off; jiff caches system time zone) |
| 11 | Clean up | The search box's 200-character limit has been removed; `FOOTER_OUTDENT` copy the kit number; old text "view tabs", "Context: Unknown" in doc | Limit switch to palette filter box (`t28_the_filter_is_limited_to_the_title_limit`); read padding from `ButtonMetrics::kit`; edit doc. "⌘K" fixed in "Search" row as header button (recorded) |

Reviewer confirmed that it's ok: remove search status (no longer used), Esc/IME, Tab past Search → New Group → list, sidebar reduced to rail without "Search" row (⌘K button still available), date logic of jiff 1.0.3 (`until`'s mark, "yesterday" according to the calendar under 24 hours, reader's time zone), feed order (`created_ms DESC` should group labels by date create consistency), `ml(-10)` negative margin is not clipped, "Context: unknown" has no number.

**Untested:** real macOS window (1x text, scrolling, traffic light with back bar), VoiceOver (name of group row, thread row, child thread link line, "replying"), A-IME in palette filter, Esc closes palette after opening from drawer (reviewer not sure ❓).

## UI lane — Lot 14.2 project adapter (T35, TL, self review + independent review, branch `m2/shell-native`, 2026-12-03; appended)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (798 passes, real cargo deny), `--check` 3/3 (project phase on real daemon), e2e `--real`, release check, `check-ui-kit` 0 lines, 20/20 red mutations, opus independent review (4 real errors, 2 risks, table below). Haven't seen it on a real macOS window. Evidence (`docs/delivery/runs/M2/evidence/project-ui/README.md`).

**Decision:**
- **The switch only appears when the daemon has listed projects** (ADR-0024 section 11: `create_group_in` on the old daemon actually creates groups without projects). All calls to `*_in` go through `Live::listed_project`, only return project when `has_projects()`. Reject `project.list` like `unsupported` (including daemons downgraded midway) forget all projects and list groups as before; Another rejection after a successful enumeration holds the switch.
- **The group of the recently left project is kept** (`group_cache`) and displayed immediately upon return while the daemon lists again; all answers are tied to the project it was asked about (`Pending::Groups { project }`, `Pending::CreateGroup { project }`), answers to the left project are discarded or go to that project's memory, not to the current sidebar.
- **Change projects to the same place** (`Workspace::switch_to`): even if the new list no longer has open projects or the daemon no longer has projects.
- **Global menu shortcut: not added.** Kit does not have a shortcut template for `Menu`'s trigger; menu opens with Enter/Space on the button.
- **Select the project in the drawer keeping the drawer open** (the next thing is to select the group); Sidebar retracts to rail without adapter.
- **fixture does not overwrite saved projects** (`current_prefs` only takes open projects when a daemon is present).

**Finding (opus independent review, read only, on `d05ef8b..5ab9502`):** 4 real bugs, 2 risks, a few nits and weak testing. Processed in `ac7316f` (L142-F02, I found it myself before the report appeared) and `bfa0db3`:

| # | Level | Problem | Processing / testing / mutations |
|---|---|---|---|
| L142-F01 | Error | `group.list` of the project just left, read the same poll with the select (the answer is read before `bootstrap` sees the flag), `set_groups` goes to the new project sidebar and opens the old project's feed under the new project's breadcrumb | `groups_page` and the branch refuse to compare `project` with the currently listed project, leave it for another time · `groups_still_being_listed_for_a_project_left_…` (ack was waiting before the poll; old test ack a request that has already been answered so it cannot be caught) · `L142/late-groups-into-the-next-project` |
| L142-F02 | Error | `group.create` late reply (dialog closed, project moved) to another project sidebar, wrong addition `group_count` | `Pending::CreateGroup { project }` + `add_group_to` (to that project's memory) · `a_late_group_answer_goes_to_its_own_project` · `L142/late-group-into-the-screen` |
| L142-F03 | Error | `project.create` never expires (expiration only covers `CreateGroup`/`CreateThread`): the daemon is silent and the "Creating..." dialog appears forever. | Add expired branch · `a_project_that_is_never_answered_times_out_like_a_group` · `L142/project-create-never-times-out` |
| L142-F04 | Error | Esc, ⌘ goes into the window before the menu (`on_key_capture` goes before the element key): close inspector/Settings or back thread instead of closing the menu; ⌘, and ⌘K do not close the menu | Menu is a `overlay` of `actions::on_key`; `open_settings`, `open_palette`, `new_thread` and drawer button close menu · `escape_belongs_to_the_open_menu_…`, `the_palette_settings_and_a_new_thread_close_the_project_menu` · `L142/menu-is-not-an-overlay` |
| L142-F05 | Risk | The old daemon rule (ADR section 11) is still breakable: after `project.list` is rejected, `ws.project` remains intact, so `*_in` is still called (downgraded daemon: create group without project); Transient rejection hidden adapter | `listed_project` only returns project when `has_projects()`; `forget_projects` when `unsupported`; other refuse hold adapter · `a_daemon_downgraded_under_the_user_…`, `a_transient_refusal_of_project_list_keeps_the_switcher` · `L142/in-calls-without-a-listed-project` |
| L142-F06 | Risk | `set_projects` changed project without clearing screen (groups, route, back): feed of old project stays under new project name | `switch_to` is shared with `select_project` · `a_relist_without_the_project_on_screen_clears_the_screen_like_a_switch` · `L142/relist-keeps-the-old-screen` |
| nit | | `cursor_retried` is shared and does not reset when the listing is abandoned midway | Reset when link drops and when switching projects |
| nit | | running fixture (debug, no daemon) writes `last_project=p-mau` overwriting the user's real project | `current_prefs` only retrieves open projects when there is a daemon · `a_run_without_a_daemon_does_not_overwrite_the_saved_project` · `L142/fixture-overwrites-the-saved-project` |
| nit | | old comment "until projects exist (M3)"; `group_count` is out of sync after enumeration | Edit caption; `set_groups` updates count (`the_group_count_of_the_menu_is_what_was_listed`) |
| nit | | `menuitemcheckbox` instead of radio | **Note, kit gap** (kit does not include radio) |
| nit | | open menu flag remaining after resizing window to rail (pop-up menu when opening drawer) | The drawer button closes the menu; **noted** resizing while menu is open (rare) |
| weak test | | test "late reply" acks an already answered request; test Esc without inspector/Settings/thread; The old test pointer does not check "once" and the result | Rewrite: ack waiting before poll; Esc on all three screens; "once" checks with a second rejection |

Reviewer confirms: `bootstrap` runs every poll and flag `project_switched` is taken before early returns; lost reset link `projects_asked` and `groups_asked`, resume and "Try again" list projects first then group; `sync_prefs` compare before writing (no loop); id of prefs checks correct; `last_project` check with list; late `project.create` answer just added project; id fixture never reaches daemon; Build button once per frame, docked and drawer are mutually exclusive; exposure button `expanded`/`has-popup`/`controls`, row has selection status and description "N group"; chat is parked and target inspector resets when `route = None`; Feed drafts are kept by group id; `seen_at` is followed by `group_cache`.

**Not tested:** real macOS window; VoiceOver (button, menu, selection state via `menuitemcheckbox`); multiple project/group pages on real daemon (`Mock` only); Rename the project (`project.rename` only has styles, no UI yet).

## UI lane — Lot 14.3 changed project name (T36, TL, self-review, branch `m2/shell-native`, 2026-12-03; appended)

**Verdict:** deterministic gate PASS, state **SUBMITTED**. `ci-local` exit 0 (804 pass, true cargo deny), `--check` 3/3, e2e `--real`, release check, `check-ui-kit` 0 lines, 7/7 red mutations. Do not run a separate independent review for this batch (small addition, reuse of dialog and `Pending`/`ticket` lines that have already gone through two reviews in Lot 14.2); I personally checked the points that the 14.2 review caught: late answer (rename applied even though the dialog was closed: what the daemon did was real), expired (added), dropped link (added), refused to have its own sentence. [Evidence (`docs/delivery/runs/M2/evidence/rename-ui/README.md`).

**Decision:** daemon does not yet serve `project.rename` (returns `unsupported`), so the UI shows the sentence "The runtime does not support project renaming. Please update the runtime." in dialog instead of silence; Successful routes are only tried with `Mock` until the backend lane has a command. "This project is no longer available" (`invalid project`) relists the project. The name remains intact and closes the dialog without sending.

**Not tested:** successful path on real daemon; VoiceOver reads the new menu item.

## UI lane — Lot 16.1 "New Thread" button and composer (T37, TL, self-review, branch `m2/composer-polish`, 2026-12-03; appended)

**Verdict:** green deterministic gate, status **SUBMITTED**. ci-local PASS (819 tests, 0 fails, `cargo deny` real), `--check` PASS 3/3 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lot 16 catches 8/8. Only view offscreen images at 1x and 2x, side-by-side demo images; Haven't seen it on real 1x screen yet. Do not run separate independent reviews (small visual batch, no asynchronous logic; risk lies in style and structure, there is already point and mutation testing). Evidence (`docs/delivery/runs/M2/evidence/composer-polish/README.md`).

**Decision:**
- **Partially reversing the decision of Lot 13:** When disabled, the Send icon button is a translucent neutral box with a blurred arrow (like `session-bottom.png`), no longer a light accent (Lot 13 puts a light accent because the gray box looks weaker than "Cancel" in the dialog; in composer there is no "Cancel" next to it, the owner wants it like the demo). The dialog's main text button keeps the accent light.
- **"Child Thread" changes to the same style** as "New Thread" (owner only states "New Thread"): same action bar, so that the two "add" buttons are no different.
- **Composer feed keys changed:** `feed-composer-toolbar` and `feed-composer-send` to `composer-toolbar` and `composer-send` (same builder, same key); No test uses the old key.
- "Context: unknown" is still in the thread's composer, even if the thread does not have run (only feed does not have it): where there is run, as required.
- Padding toolbar measured according to the demo (22 pt from top edge to placeholder center, 17 pt from button center to bottom edge) is matched, unchanged.

**Unverified:** Owner's actual 1x display; VoiceOver ("New Thread" button, Attach disabled); hover and ring by eye (headless test only: `hover > 0`, `focusable`).

## UI lane — Lot of 19 OpenCode themes as background (T38, spike, TL, self-review, `m2/composer-polish` branch, 2026-12-03; appended)

**Verdict:** green deterministic gate, status **SUBMITTED** (spike waits for parent session to approve images). ci-local PASS (827 tests, 0 fails, `cargo deny` real), `--check` PASS 3/3 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lot 19 catches 9/9. Do not run a separate independent review: the change is to change the token source (a dependency on the same repo and rev as `rune-kit`), the new logic is just color mapping and fallback selection, there are tests for each point and mutation. Evidence (`docs/delivery/runs/M2/evidence/opencode-theme/README.md`), [ADR-0026](../../../adr/ADR-0026-opencode-theme-as-ui-base.md).

**Test pin changes color, and reason** (full table in README of evidence): test badge tint (standard tint is theme token, 6 colors; HC holds derived table, 5 colors); `layers_are_distinct` (light theme has `bg_deep` = `layer_01` = `#fafafa`); The test palette changes `DARK`/`LIGHT` to `palette()`. Do not delete any tests; All tests on size, lock, and structure of Lots 13 to 16.1 remain green and unchanged.

**Decision:**
- **Blue Accent** replaces emerald (key theme), `success` with a separate token so the "Connected" dot is still green.
- **AA is not removed due to styling:** theme font color below 4.5:1 on a layer (warning and success on light background) is replaced with the old Emza color for that token; There are tests.
- **Theme badge text** is below 4.5:1 in 4 of 12 pairs (lowest 3.04:1); The badge is decorative so test pin 3.0:1. Need parent and owner sessions to know.
- **High contrast constant** (theme does not have this variation).

**Not tested:** Real 1x screen; VoiceOver; frame time (standard kit no longer caches per thread); binary size; Haven't tested the linker to remove the crate theme's app/provider icon.

## UI lane — Lot of 20 Slack-style thread screens (T39, TL, self-review, branch `m2/composer-polish`, 2026-12-03; appended)

**Verdict:** green deterministic gate, status **SUBMITTED**. ci-local PASS (829 tests, 0 fails, `cargo deny` real), `--check` PASS 3/3 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lot 20 catches 6/6. Do not run separate independent reviews: changes are the layout of a component and a chat line, with testing of each point and mutation. Evidence (`docs/delivery/runs/M2/evidence/slack-thread/README.md`).

**Decision:**
- **Reverse decision Lot 15 "remove bot avatar":** owner directly requested Slack/MausBot thread, so both user and bot messages have avatars, names and times; No more right-aligned bubbles.
- **"You"** is the user's fixed name (the app doesn't have a real username yet); avatars are colored by name.
- **"displayed thread"** is understood as the thread screen (chat content), not the feed. Feed remains the same.
- **Inspector** uses the same `MessageBubble` so the "Simulation Bot" information in the inspector changes accordingly (items have avatars); Haven't seen private inspector photos yet.

**Tests changed, and why:** see README of evidence (three tests; no tests deleted). `size::USER_BUBBLE` removed because it is no longer used.

**Not tested:** real screen; VoiceOver reads the news feed; rich content (markdown, code blocks, multiple passes) because script `demo` has not been merged into a branch; photo inspector.

## UI lane — Lot 17.1 badge, header, feed (T40, T41, T42, TL, self-review, branch `m2/composer-polish`, 2026-12-03; appended)

**Verdict:** green deterministic gate, status **SUBMITTED**. ci-local PASS (885 tests, 0 fails, `cargo deny` real), `--check` PASS 3/3 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lot 17.1 caught 13/14 (remaining surviving mutation is `headings-not-reread`: header hash keeps anchor scrolling, runtime headless does not prove necessary; see README of evidence). Do not run separate independent reviews: change visuals and layout, test each point and mutation. Evidence (`docs/delivery/runs/M2/evidence/demo-parity/README.md`).

**Contrast measurements (white text on badge tiles, WCAG):** dark 7.52 to 12.50:1 (green 7.52, cyan 7.81, pink 7.89, orange 8.73, blue 8.87, red 10.26, purple 12.50). Light: red 4.77, blue 6.27, purple 6.48 using the theme's `avatar-bg` token; The theme's cyan (3.47), green (2.84), orange (2.95) and pink (3.77) do not meet the requirements, so use level 900 on the same scale: cyan 6.03, green 5.52, orange 4.91, pink 6.03. All 14 colors ≥ 4.5:1, so **no need for the 3:1 exception** that the parent session allows.

**Badge background color: demo uses `v2-avatar-bg-*`, not `avatar-text-*`** (parent session suggested `avatar-text-*` in the message after commit `5bc7c22`; I re-measured the demo image before changing). Sample `session-light.png`: pink `#e4429e`, red `#d92e3c`, cyan `#0096b8`; `session-top.png` and `home.png` (dark): pink `#8c2d61`, red `#7a1f23`, cyan `#005a6e`, blue `#263fa9`, orange `#723d22`. These values ​​match **pixel by pixel** to the theme's `v2-avatar-bg-*` (light and dark), while `avatar-text-*` is `#cd1d8d` (pink), `#0894b3` (cyan), `#ed5f00` (orange), `#8445bc` (purple) in light: does not appear in the image; and `avatar-text-*` do not have red and blue, while the demo has red H and blue A. White text on each option (WCAG):

| Hue | Demo (`v2-avatar-bg`) lit | `avatar-text-*` am | Currently using (bg, or level 900) am | Dark demo | `avatar-text-*` dark |
|---|---|---|---|---|---|
| pink | 3,77 | 5,05 | 6,03 | 7,89 | 3,59 |
| red | 4,77 | (none) | 4,77 | 10,26 | (none) |
| cyan | 3,47 | 3,56 | 6,03 | 7,81 | 2,80 |
| blue | 6,27 | (none) | 6,27 | 8,87 | (none) |
| cam | 2,95 | 3,37 | 4,91 | 8,73 | 2,51 |
| purple | 6,48 | 5,90 | 6,48 | 12,50 | 4,32 |
| green (mint) | 2,84 | 5,01 | 5,52 | 7,52 | 1,30 |

`avatar-text-*` as a background with white text on a dark background does not reach 3:1 in 3 hues (cyan 2.80, orange 2.51, mint 1.30) and is different from the dark demo image. So the code keeps `v2-avatar-bg-*` (correct demo color) and only replaces it with level 900 in four bright hues that do not reach 4.5:1; If you need to match the demo to each pixel on a bright background, use `v2-avatar-bg-*` directly (cyan 3.47, pink 3.77, orange 2.95, green 2.84: the last two colors are below 3:1 with bold 12 pt text).

**Decision:**
- **Edit directive "taken from `avatar-*` token":** theme has the `v2-avatar-*` set used by the demo (solid background, border, white text); The values ​​in the demo image match the dark token pixel by pixel. ADR-0026 section 6 corrected.
- **Collapsed rail has search button** (`rail-find`) so that ⌘K doesn't lose its entrance when the header removes the button; beyond request.
- **"New thread" is in the fixed bar** (has been accepted by the parent session), not in the top row of labels.
- **Feed row 40 pt apart:** demo photo measures ~41 pt, should keep 32 + 4 + 4 instead of 32 pt row spacing.
- **Hours are counted from time** ("1 day" is 24 hours, so thread created at 23:50 yesterday, viewed at 00:10, under "Yesterday" it says "20 minutes"); Group labels by local date.
- **Number of tokens in header:** indicates the total of loaded runs and is `Observed`; no "$".

**Test pin changed, and reason:** Tests that pressed the ⌘K and Settings buttons on the header moved to the sidebar row or shortcut keys (T19, T20, T22, T28, T30, lights); test Tab order of Settings (Inspector before controls, two sidebar rows are still Tab stops); Test the thread rows to switch from day-by-day labels to group-by-group labels; test "before" time changed to short style. Do not delete any tests.

**Not tested:** real screen; VoiceOver; focus ring of row 32 pt (ring outside the body of row 4 pt: 2 pt thick and 2 pt apart; two rows are 8 pt apart so the ring touches the edge of the next row without overlapping; `feed-keyboard` photo has not been taken for Lot 17); new rail button.

## UI lane — Lot 18.1 attachments as horizontal two-line tags (T48, TL, self-review, branch `m2/ui-attachment-cards`, 2026-12-03; append)

**Verdict:** green deterministic gate on commit merge `23120a6` (merged `m2/integration` `c93febb`, Lot 22), status **SUBMITTED**. ci-local PASS (1032 tests, 0 fails, `cargo deny` real), `--check` PASS 4/4 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hits (63 files), mutation LAC 33/33 and L18 36/36 red. Do not run a separate independent review: only change the drawing method (receive, download, send unchanged); Each part of the card has a point test and LAC mutation. Evidence (`docs/delivery/runs/M2/evidence/attachment-cards/README.md`).

**Main investigation and decision** (full in [ADR-0025](../../../adr/ADR-0025-attachments.md) sections 32 to 35):
- **Warning for provider leaving card:** `AttachmentState::Warning` abandoned; `Attach::provider_may_not_read` decides the line once per composer (has saved file, provider hasn't said yet).
- **Error I made myself, captured by photo (advisor points out, measured in pixels):** the card drawn with `theme.surface` (first layer of the kit, `#fafafa` in light) should be gray on white composer, while the sample drawn white on white, separated by border; Old test asserts `fill == surface` should just mirror the code. Edit: `Theme::field`; Tested to confirm the panel's whiteness was bright and not `surface`.
- **Error I made myself and tested to catch:** The first time the card is only in the column when there is a warning line. When the line appears, the row of cards changes parent, Rune lets the old copy exit and the new one enters: `elements()` lists two `chip-remove` each card (test counts 10 instead of 5) and the card flashes. Fix: tags are always in the same column (`attach-chips-block`), the warning line is just an extra child.
- **Position measured in `target`, not `rect`:** composer slips when adding a line, children follow a few frames; `rect` in the middle makes two fake red position tests. Tested using `target`.
- **Borders in dark mode (different models, intentionally):** models only have light interface. `border_weak` in the dark is `#282828` on the composer `#242424` background, snap sees the tag loses its boundary; `Theme::card_edge` uses `border` in dark and high contrast, bright keeps `border_weak` in correct pattern. Still one color for every status. If the owner wants the correct letter `border_weak` in the dark, change a line in `theme.rs` (test and change accordingly).
- **`surface-inset-base`:** kit has no field for it, read by name from OpenCode theme (`opencode::inset`); high contrast without theme so use `elevated`.
- **Button ✕ 24:** `IconButton::compact` (`ControlSize::Regular`: 24 pt, glyph 16; glyph pattern 14). The other buttons hold 28.
- **Reason for capitalization error** ("File not found") is now line 2 of the tag; The file's "Too large (more than 20 MB)" grew after `metadata` to "Too large (more than 20 MB)" (actual size no longer known).
- **Machine pitfall:** two shared worktrees `CARGO_TARGET_DIR` give the same artifact name to the crate workspace; cargo considers the other worktree's version to be new if the source mtime is older, so a binary "after" the first has the old UI in design-system and new code in the desktop (the tag still "Error:" one line). Take a photo and run the gate just after `touch` every `.rs` of worktree.
- **Test pin changed, and reason:** `a_stored_chip_says_the_provider_…` (two tests) moved to the line below the tag; strings "Too large (300 B > 100 B)" and "Error: too large" of test chat and attach; `chip_status_words_are_readable_text_in_every_state` rewritten for card (keeps Lot 18's name: now measures 4.5:1 on card base and panel base); test `--check` reads warning line instead of tag label; mutant `L18/sent-chip-frame-has-a-remove` changes anchor (`frame` to `card`). Do not delete any tests.

**Not tested:** Mouse hover tooltip (built by AppKit on macOS, only tested string `help`), VoiceOver reads tags and warning lines, real screen; shape in high contrast mode by eye (digital test only); merge `m2/integration` did (merge `23120a6`: conflict only in `break-task.md` and `mutate.py`, keep both sides) and gate run on commit merge

## UI lane — Lot 21.1 copy button of the code block in the upper right corner (T46, TL, self-review, branch `m2/ui-copy-corner`, 2026-12-03)

**Verdict:** green deterministic gate, status **SUBMITTED**. ci-local PASS (968 tests, `cargo deny` real), `--check` PASS 3/3 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation LCC 7/7 (eighth mutant is equivalent, remove from list and write reason).

**Investigation and decision:**
- The block's frame is set by the kit's own key (`b<n>`), so the key set for the frame itself is overwritten; test to find the frame that is the grandfather of the button. The node key (`copy-code-<run>-<index>`) remains unchanged.
- The drag group is the block's frame itself, not the message's bubble (the bubble is already a drag group for the message's button row): test confirms that dragging over another text in the message does not make the button appear.
- The background layer wraps the button (rather than painting the background directly onto the button) so that the kit's ghost button keeps its hover background and click background.
- **Mutant equivalent:** `hover_group_pointer` replacing `hover_group` does not change anything observable, because the background layer with `group_opacity` is always visible when there is focus inside it (kit), there is no need for the parent group to be highlighted because of the focus. Test focus still confirms the behavior.
- The remaining space under the block (about 23) is the space between the blocks of the kit; The frame is exactly the same height as the card (testable).

**Not tested:** real screen; VoiceOver; Visual contrast (3:1 test for icons).

## UI lane — Lot 22 removes child threads from the interface, Leader row at the top of all threads (T47, TL, self-review, branch `m2/ui-no-child-threads`, 2026-12-03)

**Verdict:** green deterministic gate, status **SUBMITTED**. ci-local PASS (966 tests, `cargo deny` real), `--check` PASS 3/3 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation L22 17/17 and L21 (rerun on new code) 19/19.

**Investigation and decision:**
- **Real daemon captures an old test:** test `--check` creates a child thread using the "Child Thread" button (red in all three scenarios for the first time). Edit to create with another client on the same socket, correct semantics ADR-0027 (interface not created, any client can create via wire); The reopening UI must list and draw its link.
- **`Request::Thread` no longer has `parent`:** the interface never sets it, so keep that field only to run an unreachable branch (with `OLD_DAEMON_CHILD`); The client still receives `Some(parent)`.
- **Two fixtures of the owner screen:** `owner_screen()` according to new model (group by date, empty thread, no child threads); `owner_screen_with_children()` holds Lot 21 screen for child thread link and image hook tests. Lot 21 mutants let the child thread link run again intact on the new code (19/19).
- **One space for bot name:** `chat/bot.rs` + `MessageBubble::avatar`; A test that scans the UI source code to find the string "Leader" other than `bot.rs` (only consider strings within quotes, not identifiers like `Row::Leader`).
- **Test rewritten, not deleted:** `t14_s3_10_…` (from "no Leader" to "exactly one Leader row"); three dialog box tests `t23_*` (date moved from thread to group); test thread created from feed's composer (changed to "child threads created by other clients are still visible"); test only makes sense when the UI that creates the child thread (the "old daemon as the parent thread instead of the child" line) is dropped along with its code.

**Difference in specification, intentional:** the ink of the back part of the Leader row is `std_text` like the event line (not `text-base` of the sample, below 4.5:1); The Leader row is only available when no old run can be reached (same conditions as the event stream).

**Not tested:** real screen; VoiceOver reads Leader row and Tab order after button release; real keyboard in the "New Group" dialog box.

## UI lane — Lot of 21 thread screens according to the owner's approved form (T44, TL, self-review, branch `m2/composer-polish`, 2026-12-03; appended)

**Verdict:** green deterministic gate, status **SUBMITTED**. ci-local PASS (963 tests, 0 fails, `cargo deny` real), `--check` PASS 3/3 on real daemon, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lot 21 caught 21/21. Do not run separate independent reviews: change the layout with testing of each point and mutation. Evidence (`docs/delivery/runs/M2/evidence/thread-form/README.md`).

**Intentional deviations from the sample** (as requested, write here):
- **Feed and thread width is different:** thread 640 (according to sample), feed is still 760 because the sample doesn't draw feed; Wait for the owner to see the feed and then decide.
- **Overhead bar 48, model 44:** kit constant `TOOLBAR_HEIGHT`; No patch kit. **Corner panel 12, model 10:** self-ordering kit.
- **`text-weak` of the sample (`#8f8f8f`) is not used:** on white only 3.3:1, below 4.5:1 the text test requires; sub lines, preamble lines and sub chips use `std_text` `#6f6f6f` (4.9:1), "GROUP" uses `text_secondary` `#5c5c5c`.
- **Measurement line:** "token: Unknown" when not measurable: keep "Unknown" verbatim according to S3 §8 (parent session prompts "Unknown"; "Unknown" is still the text of the context chip). Old string ("tokens: …", "12.4s") used by Inspector, `slice_tests`, design-system test and test chat: synchronous change; Inspector also shows a new spelling because it uses the same `RunFooter`.
- **Esc:** does not need a separate guard: the kit's input box receives Esc when it has focus, so it does not leave the thread and the draft remains intact; Tried adding guard then removed it because mutant showed no effect. Leaving the thread with Esc when focusing elsewhere still keeps the draft (live park chat of the old thread). There are tests.
- **Child threads are flat Slack-style links, one per line** (owner chooses to remove border and align vertically): no border, no background, 26 high, link color = theme token `text-interactive-base` (add `Theme::link`/`Palette::link`, tested ≥ 4.5:1 on four layers: 6.3:1 light, 9.1:1 dark); the "no news" or "N replies · last HH:MM" subsection uses `std_text` (sample uses `text-weak` 3,3:1). **Other differences from Slack:** there is no avatar of the person who replied (the child thread tag does not have a list of who replied, not making it up); "View thread ›" holds the break (opacity 0), so the hover background is as wide as the entire line. The feed item (`N reply`) does not use this component so it remains unchanged.
- **Opening line only if history is enough:** `Row::Opening` comes first when there are no more old runs that can come, so as not to confirm that the thread starts at the oldest run to load.
- **Default sidebar 256** (panel starts at 256 as sample); add row "GROUP" as row `SidebarHeader` to the top of the virtual list.
- **Event stream and time:** according to the machine's system time zone.

**Test pin changed, and why:** chat, shell and workspace tests used to be associated with back button (`nav-back`), `crumb-here`, column 760, old measurement string, `surface` base chip, "2 replies", separate "Child Thread" bar; test order `Row` (add `Opening` and collect `Cards`); Empty list tests are higher than 200. Do not delete any tests.

**Not tested:** real screen; VoiceOver; hover/focus by eye; attached (Lot 18).

## UI lane — Lot 18 attached in thread and feed composer (T45, TL, self-review, branch `m2/composer-polish`, 2026-12-03; appended)

**Verdict:** green deterministic gate, status **SUBMITTED**. ci-local PASS (1010 tests, 0 fails, `cargo deny` real), `--check` PASS 4/4 on real daemon (with attached script), e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lot 18 36/36 (previous runs had 4 survivors, three thanks to stronger tests and one is dead code removed; enough runs on the last code left one, `progress-not-redrawn`, has its own test). Do not run separate independent reviews: the mutation and script `--check` on the real daemon are deterministic evidence.

**Main investigation and decision** (full in [ADR-0025](../../../adr/ADR-0025-attachments.md) sections 22 to 31):
- **The old daemon trap has two layers of protection:** `Attach::send_ready` demands the said daemon `Limits` and `Live::dispatch` denies `run.start` carries the id without saying it; Test forces a `Outgoing::Start` with id to enter the chat when the daemon reports `Unsupported` and check that there is no `run.start`, the message and file go to the compose box.
- **One upload has one owner:** list of composers; `Live` drives all composers (current, departed, feed) and gives all replies to `accept` before `reply`. Mutants who skip that step, or remove the left chat/feed from the wheel, all make a red test.
- **Error I made myself and `--check` caught:** clipping the paper to a Tab point causes the focus of the Stop button (disappears when the run is finished) to fall on the paperclip, Enter opens a dialog box instead of sending; `slow` script red on first run. Fix: `Dừng` returns the focus to the input box at the moment of clicking, and for each poll when Stop is holding focus the run can no longer be stopped (the second path pointed out by the advisor: run automatically ends when Stop has focus with Tab, can be reproduced by testing and then fixed); Each line has its own test and mutant.
- **Load speed:** `Live` poll every 33 ms, but the client sends a chunk window per poll so 20 MiB would take twice as much as measured at 60 Hz; change to poll every frame (`wake_after(ZERO)`) when there is a file being read or loaded and say "changed" to get the percentage running. Haven't measured on a real window: both harnesses (headless test and `--check`) call poll themselves so we don't see the real beat.
- **Lock is red not due to this lot:** `cargo deny check advisories` reported `pin-project-lite 0.2.18` was pulled on lock that has not been changed (`HEAD` before lot); upgraded to 0.2.19 in separate commit `fbd0991`, one package, no other packages changed. Session parent should know because every other branch will encounter.
- **`rfd 0.17.2` dependency:** needed for multi-file select dialog (`Tx::open_files` returns error in version without `native-file-dialog` feature). Only enabled in `apps/desktop`, lock only adds one package, `cargo deny` is green, not a direct dependency so the allowlist remains unchanged.

**Other places note the contract, intentionally:**
- **The "Attach" button is disabled with a reason instead of hidden** when the daemon is old (according to the parent session).
- **"Retry" a message with a file that sends text and files to the compose box, not sent immediately** (single path, Send waiting for all chips). Point to empty box; If there is an input box or chip, report it.
- **Chip in sent message has no provider warning**; warning in composer, where the user can still decide.
- **Progress is the word "Loading N%"**, no bar.
- **Maximum 32 chips per composer**; If you release more, you will refuse the entire release (no hidden cutting).
- **Chat abandoned while still uploading:** Orphaned upload on daemon cleans itself up after ten minutes (ADR-0025 section 14); There is no place where the app has passed chat.
- **Test pin changed, and reason:** two test thread command strings (add `attachment.limits` at the top), one test says "Not in this version" on a paperclip (now the reason for the answer), `Harness::thread_request` ignores attached traffic.

**Untested:** Real macOS file selection dialog (tested using Rune's fake answer), real drag and drop from Finder, real photo pasting from OS clipboard, VoiceOver, Linux.
