# M1 — Review

QA-2 independently reviewed M1-T03 and M1-T04 on 2026-12-01 on macOS 27.0 arm64 with Rust 1.99.1. The acceptance criteria come from the [M0 checklist](../M0/test-checklist.md#L125), and the [M1 checklist](test-checklist.md) tracks the overall status. Both crates were built and run from temporary copies with the original lockfiles, synthetic data, and local connections on a single machine. M1-07 is a dependency according to the [task breakdown](break-task.md). This review covers P10 and P14. Subsequent reviews are recorded by POC.

## P10

**Verdict PASS, scope local.** Replay met the acceptance criteria on UDS and mTLS loopback. Re-review confirmed that P10-F01 was closed. **P10.remote BLOCKED-USER** until M5. [Original P10 evidence](../../../poc/results/P10.md)

| M0 criterion | Review result |
|---|---|
| Close the UI mid-job while the daemon keeps running | PASS on both bindings. The synthetic job ran for 60 ticks × 500 ms. UI #1 received cursor 5 and was then terminated by SIGKILL. Side effects increased from 5 to 9 while the UI was closed. |
| Reopen the UI and replay all events without loss or duplication | PASS on both bindings with a valid cursor. UI #2 ran with `after=5` and received exactly `6..61`. The two sessions combined yielded exactly `1..61`, including 60 ticks and 1 done event. The side-effect file contained 60 unique lines per binding. The suite confirmed exactly 1 job and 14 additional reconnects per binding with all 101 events, 0 duplicates, and 0 gaps. |
| Remote connections across 2 Mac Minis | BLOCKED-USER until M5, dependency `USER-hardware-p11`. Loopback verifies the IPC mechanism. Latency, packet loss, and partitions on a real network have yet to be tested. |

| Commands run in the initial review using a copy of `poc/P10-daemon-ipc` | Exit | Result |
|---|---:|---|
| `cargo build --locked --offline --bins --example qa_pki` | 0 | Built the two POC binaries and a temporary helper that called `tls::gen_pki` / `write_pki` to generate synthetic certificates. |
| `target/debug/p10-daemon <dir>`; `target/debug/p10-ui <dir> <uds\|mtls> 0 qa-job 60 500`; `target/debug/p10-ui <dir> <uds\|mtls> 5 - 0 0` | UI #1: SIGKILL (−9 in Python), UI #2: 0 | A Python harness outside Cargo ran two sets of processes, killed UI #1 immediately after `EV 5`, waited for 4 more side-effect lines, then opened UI #2. The harness explicitly stopped the daemon when finished. |
| `python3 -` (read and write JSON-lines over UDS after `hello`, fetch `status`, and send `subscribe` with `after=-1` and `after=1000` over two separate connections) | 0 | The harness exit confirms the observed responses. `latest=61`; `-1` → `error/bad_frame` (PASS); `1000` → `caught_up(cursor=1000)`, with no frame observed after waiting 1 more second (FAIL). |
| `cargo test --locked --offline -- --nocapture` | 0 | 12 passed, 0 failed. |
| `cargo fmt --all -- --check` | 0 | PASS. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |

- **P10-F01 · Major · Owner Dev-1 · CLOSED after independent re-review.** [`read_after`](../../../../poc/P10-daemon-ipc/src/server.rs#L135) checks `after > latest` before checking for a gap. With `latest=61`, `after=61` returns `CaughtUp`, while `after=62`, `1000`, and `u64::MAX` all return `FutureCursor` with `latest` and the epoch over both UDS and mTLS. The client records the error and receives no events from that stream. After restart, a raw client retaining cursor 11 receives `FutureCursor(11, latest=0, new epoch)`. A client with an old epoch receives `epoch_changed`. [Cursor regression test](../../../../poc/P10-daemon-ipc/tests/p10.rs#L603)

| Re-review commands run on 2026-12-01 using a temporary copy of `poc/P10-daemon-ipc` | Exit | Result |
|---|---:|---|
| `cargo test --locked --offline -- --nocapture` | 0 | 14 passed, 0 failed. Both bindings still replayed `6..61` after the UI received SIGKILL at cursor 5, with all 61 events and 60 side effects per binding. |
| `cargo fmt --all -- --check` | 0 | PASS. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |

- **Untested areas · Owner TL (ADR-0004), Dev-1 + DevOps (P11.remote).** The evidence covers JSON-lines, mTLS loopback with synthetic PKI, and a simulated UI client. Tonic/gRPC, real networks, and job recovery after daemon failure require separate evidence.

## P14

**Verdict PARTIAL.** All four M0 functional criteria and the synthetic secret check passed. The crate's formatting gate failed. P14 is non-critical, and Dev-4 owns the follow-up. [Original P14 evidence](../../../poc/results/P14.md)

| M0 criterion | Review result |
|---|---|
| Migration N→N+1 preserves row count and checksum | PASS. The suite confirms that the count of 300 and the SHA-256 checksum of 6 columns are unchanged after 1→2 and 2→1. Rerunning the upward migration is a no-op. A failure on the second SQL statement rolls back the newly added column and leaves `user_version` at 1. |
| Backup → restore checksums match | PASS. The demo restore opened successfully from a new file. The count and SHA-256 match the source DB for all 5 tables (`docs=80`, `vaults=2`, `secret_refs=1`, `events=0`, `state=0`). `integrity_check=ok`, FTS integrity passed, and `user_version=2`. The suite also confirms that FTS found a row after restore that had been present only in the WAL. |
| FTS with the wrong scope returns no results | PASS via `p14::search` on the restored DB. `marker-vB` from vA → 0, from vB → 40. `proj-vA-p1` from vA/p0 → 0, from vA/p1 → 20. The common search term `roadmap` from vA/p0 → 20. |
| Kill the process mid-transaction, preserving committed events without phantom events | PASS. After SIGKILL during transaction 6, the reopened DB retained events and state 1..5, with 6 absent. Across 25 additional SIGKILL cycles, events always matched the state, no acknowledged events were lost, the sequence remained contiguous, and the final total was 485 events. |
| Synthetic secret in artifacts (additional check) | PASS. 0 matches in the DB, WAL, SHM, log, backup, and restored DB. The positive control matched in the synthetic keystore, mode 0600. |

| Commands run using a copy of `poc/P14-vault-sqlite` | Exit | Result |
|---|---:|---|
| `cargo run --locked --offline -- demo demo` | 0 | Created the fixture, original DB, log, backup, and synthetic keystore. |
| `grep -qaF -- "$marker" <file>`, one run per file | 1 × 6, 0 × 1 | `$marker` came from the `FAKE_SECRET` constant. The scan covered `p14.db`, `p14.db-wal`, `p14.db-shm`, `p14.log`, and `backup.db` before opening the DB, plus `restored.db` after restore. The positive control `keystore/ref-1` exited 0. On the first harness run, opening the DB before grep caused WAL/SHM to disappear when the DB closed. The run recorded here scanned both files immediately after the demo. |
| `cargo run --locked --offline --example qa_restore_scope -- demo` | 0 | A temporary helper copied `backup.db` to `restored.db`, checked counts, checksums, and integrity with crate functions, then called `search` directly with the scopes in the table above. SHA-256 for the `docs` table: `aadfae20f8dd11d9624b111820cb008405f8f0ad2fc30beafac607c65012bf93`. |
| `cargo test --locked --offline -- --nocapture` | 0 | 6 passed, 0 failed. |
| `cargo fmt --all -- --check` | 1 | Diff in `src/lib.rs`, `src/main.rs`, and `tests/p14.rs`. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |

- **P14-F01 · Minor · Owner Dev-4.** [`src/lib.rs`](../../../../poc/P14-vault-sqlite/src/lib.rs#L1) and the other two files listed above do not match rustfmt output on the pinned toolchain. Run `cargo fmt --all`, then rerun the formatting gate and tests.
- **Untested areas · Owner Dev-4 (M2 vault ACL), Dev-3 (P13), TL (ADR-0005/0010).** [`search`](../../../../poc/P14-vault-sqlite/src/lib.rs#L167) applies the scope passed to it. T08 still needs evidence that it grants scopes based on authenticated identities and blocks direct plugin access to the DB. Real Keychain, power loss, SQLCipher, sqlx, and encrypted backups have yet to be tested. The secret check verifies the fixture's exact byte sequence.

## P09

**Verdict PASS (headless scope, macOS arm64, local UDS).** All 5 M0 criteria could be checked against evidence and were independently rerun outside `cargo test`. P09 is non-critical and does not block the M1 gate. htop, GUI/IME, and Linux/Windows have yet to be tested, as noted at the end of the section. Dev-5 (QA) reviewed independently on 2026-12-01 using the temporary copy `/tmp/p09qa` with the original `Cargo.lock` and `--offline`. [Original P09 evidence](../../../poc/results/P09.md)

| M0 criterion | Review result |
|---|---|
| Multi-tab PTY runs TUIs without breaking the layout | PASS according to `vim_and_less_tabs_render_and_scroll_independently` (reran successfully). Vim/less coverage comes from the test alone, as the separate manual run did not cover them. htop was BLOCKED (binary unavailable) and was excluded. |
| Unicode CJK, emoji, and combining marks | PASS (test passed). The additional adversarial case below sent ZWJ emoji, a flag, and `e`+U+0301 through the PTY with the bytes intact. Cell width for ZWJ has yet to be tested. |
| Resize updates the child process dimensions | PASS. In the independent run, resizing to 40×120 made the probe print `WINCH 40 120` and yielded a 40×120 snapshot. Resizing to 0 rows or 61×161 returned `invalid_size`. |
| Ctrl+C interrupts only the intended process group | PASS. In the independent run, the two tabs had foreground PGIDs 49636 and 49637, each matching its child PID. Sending `0x03` to the target tab returned `exited=true` and `exit_signal="Interrupt: 2"`. The other tab stayed alive and produced no `INT probe`. |
| When clients contend for a lease, only 1 can write and the other receives a clear notification | PASS. In the independent run, client B received `lease_busy` ("Another client holds the input lease."). |

**Independently run adversarial cases (Python harness over UDS, outside Cargo):**

| Case | Observed result | Pass |
|---|---|---|
| A client without a lease sends `input` and `resize` using the guessed token `lease=1` | Both return `lease_required`, and `hax` does not appear in the PTY | ✅ |
| Client B uses A's token for `input` and `release` | `lease_required`, and A's lease remains usable afterward | ✅ |
| A's token is used in another tab | `lease_required` | ✅ |
| Send `e`+U+0301, ZWJ 👨‍👩‍👧, the 🇻🇳 flag, and 日本 (39 bytes) | `written 39`, and the probe echoes `INPUT é 👨‍👩‍👧 🇻🇳 日本`. The ZWJ and combining mark remain intact | ✅ |
| 257-byte input and empty input | `invalid_input` | ✅ |
| Invalid UTF-8 bytes (`0xFF 0xFE`) | `written 3`, and the tab stays alive. The PTY passes raw bytes without validating UTF-8 | ✅ (see F02) |
| Send SIGTERM to the daemon | Exit 0, no `emza-p09` process remains | ✅ |

| Command (in `/tmp/p09qa`, a copy of `poc/P09-pty`) | Exit | Result |
|---|---:|---|
| `cargo build --locked --offline --bins` | 0 | Clean build |
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS |
| `cargo test --locked --offline` | 0 | 5 passed, 0 failed, 0,54 seconds |
| `python3 -I /tmp/p09qa_h.py` (open the probe and interrupt tabs, two clients, and run the adversarial cases above) | 0 | All cases passed as shown in the table |

- **P09-F01 · Minor · Owner Dev-2.** `Snapshot` does not require a lease. Client B can read the screen in client A's tab without a lease. This fits the fixture because the daemon checks the peer UID, but T17 and M2 need to decide whether observation and write permissions should be separate, especially for multiple members or remote use. Document the decision in an ADR or add an `observe` permission. The current P09.md evidence says the lease only restricts writing.
- **P09-F02 · Minor · Owner Dev-2.** Input passes through as raw bytes, including invalid UTF-8 and control sequences. This is correct for a PTY, but the protocol documentation should state that a client can send arbitrary escape sequences to a tab for which it holds the lease. Add invalid UTF-8 and ZWJ test cases to `tests/p09.rs` to lock down the behavior.
- **P09-F03 · Minor · Owner Dev-2.** `docs/poc/results/P09.md` states that "Dev-5 has yet to verify it independently," and the M1 checklist currently says `P09 NOT RUN`. After this review, the PO needs to update the P09 line in `test-checklist.md` and `STATUS.md` (owner PO). This review leaves those files to their owner.

## P02

**Verdict PARTIAL (non-account scope).** The 2 required cases were independently reproduced and matched `docs/poc/results/P02.md` (Dev-1). Case (a), metadata without an account, passed. Case (b), an account-required operation while logged out, also passed with a clear auth error and no crash or hang. Case (c), `P02.real`, remains BLOCKED-USER (`USER-accounts-spend`, until M3). It was left unrun and no assumptions were made, in accordance with PO policy. P02 is critical. Under the M0 gate (`test-checklist.md` row P02), a PASS for the non-account scope is sufficient to close cases (a)+(b). The recorded outcome for P02.real (BLOCKED-USER + mock as a PROVISIONAL mitigation) satisfies the requirement to record a result and does not block M1. The overall verdict is **PARTIAL** because a new adversarial case revealed uncontrolled network egress while logged out (P02-F01 below), which was outside the original acceptance criteria. QA-1 independently reviewed on 2026-12-01 in the original `poc/P02-claude-code` directory (a copy was unnecessary because no code changed during review), with the pinned binary `~/.local/share/claude/versions/2.1.322` and isolation via `env -i` and separate temporary `HOME`/`CLAUDE_CONFIG_DIR` directories (`/tmp/hanp02-8SRO9f`, distinct from Dev-1's temporary directory). [Original P02 evidence](../../../poc/results/P02.md)

| P02 checklist criterion | Review result |
|---|---|
| Case (a), metadata without an account | PASS. Independently ran `--version` (exit 0, `2.1.322 (Claude Code)`) and `auth status` (exit 1, JSON `loggedIn:false` with `authMethod:"none"`, no crash or hang). In this case exit 1 indicates login status, consistent with Dev-1's interpretation. |
| Case (b), an account-required operation while logged out | PASS. Independently ran `-p hello --output-format stream-json --verbose`: `system/init` (`apiKeySource:"none"`) → `result` `is_error:true`, `terminal_reason:"api_error"`, `result:"Not logged in · Please run /login"`, `total_cost_usd:0`, exit 1. `--resume <unknown id>`: stderr `No conversation found with session ID: ...`, exit 1. `/compact` without a conversation was a no-op, `is_error:false`, exit 0. This confirms Dev-1's finding that this case **does not exercise authentication** and cannot establish whether compact requires an account. |
| Case (c), `P02.real` | BLOCKED-USER, not run, consistent with the assigned scope. |
| Keychain/config isolation | Independently reconfirmed that the reviewer's isolated directory (`/tmp/hanp02-8SRO9f`, separate from Dev-1's directory) still returned `loggedIn:false` even though a real Claude Code session was running on the development machine (the review session itself). This is consistent with Dev-1's finding that the CLI does not read the real login when `CLAUDE_CONFIG_DIR` is set. Actual Keychain access logs were unavailable, the same limitation Dev-1 recorded under "Unverified." |
| Adapter + tests (`cargo test`/`fmt`/`clippy`) | 100% match: `cargo test` exited 0, 9 passed, 0 failed (1.72s). `cargo fmt --check` exited 0. `cargo clippy --all-targets -- -D warnings` exited 0. `grep -rE "sk-ant\|Bearer\|user" recorded/ logs/ src/ tests/` exited 1 (0 matching lines, no unredacted secrets). |

**Independently run adversarial cases (outside the original checklist):**

| Case | Observed result | Pass |
|---|---|---|
| Set `LANG=vi_VN.UTF-8 LC_ALL=vi_VN.UTF-8` when running `-p hello --output-format json` while logged out | The locale was not installed on the machine. `perl` fell back to `C`, so this method did not change the effective locale. The result is **inconclusive** about whether the adapter is brittle under other locales. It reflects an environment limitation and does not establish safety (see F02 below). | — (inconclusive) |
| Monitor sockets (`lsof -p <pid> -a -i`) while running case (b), `-p hello --output-format json`, logged out in an isolated `env -i` environment without `ANTHROPIC_*` or a proxy | **3 outbound TCP connections over HTTPS** to 1 external IP (`160.79.104.10:https`, 2× ESTABLISHED + 1× SYN_SENT) appeared while the process ran, even though the command failed because the CLI was logged out and reported `total_cost_usd:0`. Payload contents could not be determined because packet capture tools were unavailable within the current permissions. Network egress **was confirmed**, but its purpose remains unknown (possible telemetry or policy-limits endpoint, as Dev-1 suspected under "Unverified"). | ❌ (see P02-F01) |

| Commands run independently (in the original `poc/P02-claude-code` directory, without copying it) | Exit | Result |
|---|---:|---|
| `env -i PATH=/usr/bin:/bin HOME=<tmp>/home CLAUDE_CONFIG_DIR=<tmp>/cfg TMPDIR=<tmp> perl -e 'alarm 60; exec @ARGV' ~/.local/share/claude/versions/2.1.322 --version` | 0 | `2.1.322 (Claude Code)` |
| ... `auth status` | 1 | `{"loggedIn": false, "authMethod": "none", ...}` |
| ... `-p hello --output-format stream-json --verbose` | 1 | `system/init` → `result` with an auth error, `total_cost_usd:0` |
| ... `-p again --resume 00000000-0000-4000-8000-000000000000 --output-format json` | 1 | stderr `No conversation found with session ID: ...` |
| ... `-p /compact --output-format json` | 0 | no-op, `is_error:false` |
| ... `LANG=vi_VN.UTF-8 LC_ALL=vi_VN.UTF-8 ... -p hello --output-format json` | 1 | Same "Not logged in" message. The locale could not be applied (see the adversarial cases table) |
| `lsof -p <pid> -a -i` × 5, at 0.3s intervals, while running `-p hello --output-format json` logged out | — | 3 TCP IPv4 HTTPS lines to `160.79.104.10` (see the adversarial cases table) |
| `cd poc/P02-claude-code && cargo test` | 0 | 9 passed, 0 failed, 1.72s |
| `cargo clippy --all-targets -- -D warnings` | 0 | PASS |
| `cargo fmt --check` | 0 | PASS |
| `grep -rE "sk-ant\|Bearer\|user" recorded/ logs/ src/ tests/` | 1 | 0 matching lines |

- **P02-F01 · Major · Owner Security + Dev-1 (record in P02.md).** Claude Code CLI 2.1.322 opens ≥3 outbound TCP connections (HTTPS, to 1 external IP) while **logged out** in a fully isolated environment (`env -i`, no `ANTHROPIC_*`, no proxy). This **observed** network egress was outside the intent of the "no account required / logged out" test case. Its contents remain unknown because packet capture was outside the scope of this review. This directly affects P08 (OS sandbox/gateway, "domains outside the allowlist are denied") and ADR-0013 ("no unauthorized cost," strict fail-closed). If P08 restricts egress by domain allowlist, verify whether the IP/domain is on the provider's allowlist and whether the call has side effects (reading quota or writing provider-side logs) even when it appears locally as an "auth error." Proposed follow-up: (1) Security captures packets or uses an internal MITM proxy to identify the domain and request contents. (2) Once identified, update `docs/poc/results/P02.md` under "Unverified," where this suspicion is already recorded, to a formal finding. (3) P08 must explicitly list this domain if it is accepted as necessary for telemetry or policy checks, or P05 (quota/billing) must count it as a quota read if that is what the call does.
- **P02-F02 · Minor · Owner Dev-1.** The adversarial case that set `LANG`/`LC_ALL` to `vi_VN.UTF-8` could not run because the locale was unavailable on the development machine (perl fell back to `C`). This leaves the brittleness of matching `"Not logged in"` across CLI locales unresolved, a risk Dev-1 already raised in section 1, "Findings for adapter design." Install at least 1 other locale (for example, `vi_VN.UTF-8` via `locale-gen` if permitted, or test on a machine or container with the locale installed) to close this question before claiming stability across CLI versions and locales.
- **Untested areas (unchanged from P02.md and reconfirmed) · Owner Dev-1, awaiting `USER-accounts-spend` for real-account testing.** Real streaming with tool_use/delta, successful resume with context preserved, actual token reduction after compact, `--fork-session`, interrupt on a real session, quota exhaustion behavior, and other CLI `stable`/`latest` versions all require `P02.real`. None have been run, consistent with the BLOCKED-USER scope.

**Untested · Owner Dev-2, TL:** htop and TUIs other than Vim/less, cell width of ZWJ emoji in the `vt100` grid (only byte round-trip through the PTY was verified), the Rune terminal widget, IME, resizing from the GUI window, Ctrl+C in raw mode and foreground group changes, Linux/Windows, sustained load and daemon restart, and integration with the P10 daemon. The Vim/less cases were not independently rerun outside Dev-2's tests.

## P13

**Verdict PASS for 5/5 M0 criteria, in the local WASM scope.** QA-2 independently ran M1-T06 on 2026-12-01 on macOS 27.0 arm64 with Rust 1.99.1 and Wasmi 2.0.4. The commands ran in a temporary copy with the original lockfile and synthetic fixtures. The task breakdown lists M1-T02/P08 and M1-T00 as dependencies. This result provides evidence for the WASM option in ADR-0008. [M0 checklist](../M0/test-checklist.md#L142) · [Original P13 evidence](../../../poc/results/P13.md)

| M0 criterion | Review result |
|---|---|
| Install a local package and register the correct tool, resource, and scope | PASS. `org.fixture.reader` correctly registers `(7, 11, vault-a)`. After installation but before granting access, the call returns `-1` with a `Deny` audit entry. Granting access to the installed package yields `101` with an `Allow` entry. |
| Out-of-scope calls are blocked | PASS. Tool 8, resource 22, and vault-b each return `-1` with a `Deny` audit entry when the corresponding declaration is missing, even with a grant and catalog data. An additional QA case extended the manifest to vault-b but granted access only to vault-a, confirming `Deny` for vault-b. Granting access to vault-b as a control yields `404`. Revoking the grant for the same request returns `-1` and records `Deny` again. Vault-a still returns `101`. |
| Settings change according to `apply_mode` | PASS. The default is `(10,20)`. After the update, an open request sees `(15,20)` and a new request sees `(15,35)`. Unknown keys and slots and out-of-range values are rejected. |
| Isolate guest failures | PASS. The guest trap `UnreachableCodeReached` is recorded in the audit log. Existing and new requests for the same installation receive `Quarantined`. A healthy guest returns `101` before and after the trap in the same process. The fuel exhaustion case returns `OutOfFuel` and quarantines the guest. |
| Guests cannot access the DB directly | PASS in this WASM configuration. Fixtures attempting to import `path_open` or `sqlite_open` both receive `ForbiddenImport` at installation, before any guest instance is created. The control SQLite query from the host still returns `73` before and after. The code links only the two SDK functions `read_tool` and `read_setting`. The gateway receives IDs and obtains scope from the request created by the host. [Allowlist](../../../../poc/P13-plugin/src/lib.rs#L105) · [Linker](../../../../poc/P13-plugin/src/lib.rs#L211) · [Gateway](../../../../poc/P13-plugin/src/lib.rs#L249) |

| Commands run using a copy of `poc/P13-plugin` | Exit | Result |
|---|---:|---|
| `cargo test --workspace --locked --offline -- --nocapture` | 0 | 6 passed, 0 failed. Logs show `Deny`, trap and quarantine, and blocked DB imports. |
| `cargo test --locked --offline --test qa_p13_scope -- --nocapture` | 0 | 1 passed. The temporary test kept `reader/guest.wat` unchanged, added `(7, 11, vault-b)` to the manifest, set the catalog to `vault-a=101, vault-b=404`, and checked the grant and revocation in the order shown above. |
| `cargo fmt --all -- --check` | 0 | PASS on the original source. |
| `cargo check --workspace --all-targets --locked --offline` | 0 | PASS on the original source. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | PASS on the original source. |
| `cargo tree --locked --offline -e normal --prefix none` and `rg -in 'sqlite\|wasi' -` on its output | 0 and 1 | The dependency tree command succeeded. No runtime dependency names matched SQLite/WASI. SQLite is present only as a dev-dependency. |
| `python3 -I -c "$script" docs/architecture/dependency-graph.md` from the repository root, with `$script` set to the check-graph block in §3 | 0 | The declared graph passed. P13 has a required edge from M1 and is in wave 2 according to the graph. |

- **P13-F01 · Follow-up · Owner Dev-3, with Dev-4.** The P13 gateway uses a synthetic catalog, while P14 demonstrates that raw FTS `MATCH` returns 60 rows from a different vault. Before enabling the real vault gateway for plugins, test the path from authenticated identity to ACL scope. Verify that plugins receive data only through a scoped API, covering both incorrect vault/project scopes and the lack of permission to open the DB file or obtain a SQLite handle. [Gateway fixture](../../../../poc/P13-plugin/src/lib.rs#L49) · [P14 evidence](../../../poc/results/P14.md)
- **P13-F02 · Follow-up · Owner Dev-3.** Audit entries are stored in memory per call. `invoke` clears the previous entries, so the host must collect them before the next invocation to preserve deny and trap history. Durable audit and quarantine across restarts have yet to be demonstrated. [Audit write path](../../../../poc/P13-plugin/src/lib.rs#L305)
- **Untested in this review · Owner TL (ADR-0008).** Native process runtime and OS sandbox, WIT/component model, Linux, and the P13 release build. Checking the declared graph confirms the dependency structure. The final M1 verdict still depends on the remaining gates.

## P11

**Verdict PASS, scope local.** Two independent implementations ran the control plane and two node processes on one macOS 27.0 arm64 machine with Rust 1.99.1, synthetic fixtures, and certificates generated at runtime. **P11.remote BLOCKED-USER** until M5, awaiting `USER-hardware-p11`. Loopback provides local evidence and serves as a PROVISIONAL remote simulation. QA-2 reviewed M1-T09 on 2026-12-01, with M1-T02 and M1-T03 as dependencies. [M0 checklist](../M0/test-checklist.md#L130) · [Original P11 evidence](../../../poc/results/P11.md)

| Criterion | Dev-1 implementation | DevOps harness |
|---|---|---|
| Enrollment with a short-lived token | PASS. The two main nodes were online and had sent ≥2 heartbeats. Invalid, expired, and reused tokens all caused the enrollment process to exit `78`. At the end of the test there were 3 valid enrollments, including the fixture node used to test single-use tokens, and 3 rejections. | PASS. Two nodes were available, with `enroll_ok=2` and `enroll_rejected=3`. The edge cases returned `token_invalid`, `token_expired`, and `token_used`, respectively. |
| Capability-based scheduling | PASS. GPU → node-b, Claude → node-a, and no node for TPU. A repeated job ID returns `created=false`. Each job logs exactly one line on the assigned node. Two Mac jobs were distributed across the two nodes. | PASS. GPU → node1, no node for TPU, and Mac jobs distributed across both nodes. 3 jobs completed and produced 3 side-effect lines. A job submitted after node2 died was assigned to node1. |
| Regular heartbeats and node loss | PASS. Heartbeat 100 ms, test threshold 700 ms. SIGKILL to node-b made it unavailable after 709 ms. node-a stayed online, a running job appeared orphaned, and a new GPU job was rejected. | PASS. Heartbeat 400 ms, test threshold 2.000 ms, sweep 100 ms. 5 SIGKILLs of node2 were detected after 1.884, 2.013, 2.030, 1.937, and 2.012 ms. Node2 became available again after restarting in each round. |
| Aggregate quota per account | PASS on a fixture with one account using two nodes. `acct-1=30+12=42` remained unchanged across repeated heartbeats. | PASS on a fixture with one account using two nodes. `acctA=42` across repeated heartbeats, rising to 50 when node2 changed from 12→20. |
| TC-T06-01 · mTLS without a certificate or with an unknown CA | PASS. TLS alerts `CertificateRequired` and `DecryptError`. The application-layer counter did not increase. | PASS. TLS alerts `CertificateRequired` and `UnknownCA`. `app_requests=0` for both probes. |
| TC-T06-01 · revoke | PASS. An open connection receives `Error{revoked}` on the next heartbeat. A new handshake rejects the revoked certificate. Node-b exits `77`, receives no jobs, and exits `78` on re-enrollment with the same ID. The control plane recorded revocation at `1796112398523116000 ns` and first rejection at `1796112398523233000 ns`, a difference of 0,12 ms. | PASS. `last_accepted=1796112415666 ms` ≤ `revoke=1796112415787 ms`. The next request was rejected at `1796112416069 ms` (+282 ms, within the 400 ms heartbeat interval). The node was removed from scheduling and quota calculations. A new connection with the revoked certificate was blocked after TLS, before its first frame. The measurement differs from Dev-1's because the harness waits for the next heartbeat. |
| Remote test on two Mac Minis with the MacBook disconnected and a real partition | BLOCKED-USER. | BLOCKED-USER. |

| Commands run using a temporary copy of `poc/P11-multinode` | Exit | Result |
|---|---:|---|
| Dev-1 implementation · `cargo test --locked --offline -- --nocapture` | 0 | 4 passed, 0 failed. Independently exercised SIGKILL, revocation, and invalid, expired, and reused tokens. |
| Dev-1 implementation · `cargo fmt --all -- --check` | 0 | PASS. |
| Dev-1 implementation · `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |
| DevOps harness · `CARGO_NET_OFFLINE=true ./scripts/run-local.sh` | 0 | 41 lines starting with `PASS`, 0 `FAIL` lines. Including the `RESULT PASS (local, PROVISIONAL)` summary, 42 lines contain `PASS`. The script generated the log in the temporary copy. |

- **P11-F01 · Minor · Owner DevOps.** The harness prints 5 unconditional PASS lines because it uses `check … "True"`. The assignment check immediately afterward does verify that the job avoids the dead node. The 1.500–2.300 ms detection window is printed but does not currently affect the exit code. Remove the unconditional check, verify the unavailable state directly, and tie the measured window to the exit code if it serves as a gate. [Harness liveness](../../../../poc/P11-multinode/scripts/run-local.sh#L75)
- **P11-F02 · Pre-production follow-up · Owner Dev-1, with DevOps.** Dev-1's tokens are test-only, and the control plane generates node keys. Use cryptographically random tokens and generate private keys on the node. The quota test currently verifies arithmetic on a fixture. Account authorization, usage reliability, and continuity across restarts require separate checks. [Token generation](../../../../poc/P11-multinode/src/cp.rs#L63) · [Usage via heartbeat](../../../../poc/P11-multinode/src/cp.rs#L171)
- **Untested areas · Owner Dev-1 + DevOps (P11.remote), TL (ADR).** Cross-machine partitions and clocks, production hardening, and orphaned job recovery are separate scopes. The local evidence leaves the remote decisions in ADR-0003/0004/0006/0007 pending verification.

## P03

**Verdict PARTIAL (non-account scope), consistent with Dev-3's assessment.** Both case (a), metadata without an account, and case (b), an account-required operation while logged out, were independently reproduced and matched `docs/poc/results/P03.md` (Dev-3), including the pinned binary `0.167.0` and SHA-256 `030316ec…9e39b62cc`. The missing capability map and protocol version in `initialize` are **a limitation of the pinned upstream schema, not an adapter omission**. This was confirmed directly with `generate-json-schema`. `InitializeResponse` (v1) has exactly 4 required fields (`codexHome`, `platformFamily`, `platformOs`, `userAgent`). There is no `protocolVersion` or capability field anywhere in the regenerated schema (checked using `grep -ri` on the schema tree). Capabilities are exposed by the separate `modelProvider/capabilities/read` RPC in the method catalog, outside `initialize`. The adapter cannot add fields upstream does not return. TL/QA must decide whether to change the checklist to accept the CLI version and schema as version evidence or retain the criterion and wait for `modelProvider/capabilities/read` via `P03.real`. A new adversarial case found actual network egress without Seatbelt network-deny (P03-F01). The verdict remains **PARTIAL**, matching Dev-3's assessment, because the finding falls outside the original 3 required cases. Like P02, it remains a risk to track. QA-1 independently reviewed on 2026-12-01 in the original `poc/P03-codex` directory without modifying it, using a separate sandbox `/tmp/hanp03-hCy6UH` (deleted afterward), distinct from Dev-3's temporary directory. [Original P03 evidence](../../../poc/results/P03.md)

| P03 checklist criterion | Review result |
|---|---|
| Case (a), metadata without an account | PASS. Independently ran `--version` (exit 0, `codex-cli 0.167.0`), `--help`, `app-server --help`, `login --help`, and `login status` (exit 1, "Not logged in"). Exit codes and output matched P03.md 100%. |
| Case (b), an account-required operation while logged out | PASS, but the evidence arrived in a **different order** from the implicit assumption in `probe.py`. The server interleaves 1 unsolicited `remoteControl/status/changed` notification with RPC replies. The final content exactly matches Dev-3: `account/read` → `{"account":null,"requiresOpenaiAuth":true}`; `account/rateLimits/read` → error `{"code":-32600,"message":"codex account authentication required to read rate limits"}`; `model/list` → 9 entries (confirmed by hand). The adapter implementation (`src/lib.rs:45-49`, `reply()`) already defends against this by rejecting any frame with a `method` field (a notification) while waiting for a reply by `id`. It needs no fix. `probe.py` **lacks** this protection because it reads sequentially without filtering by `id`. Use the `src/lib.rs` pattern instead of `probe.py`'s sequential reading when writing the actual integration. |
| `initialize` lacks capabilities and a version | Evidence reconfirmed the **upstream schema** as the cause (see the verdict above). |
| Case (c), `P03.real` | BLOCKED-USER, not run, consistent with the assigned scope. |
| Adapter + tests (`cargo test`/`fmt`/`clippy`) | 100% match: `cargo test` exited 0, 6 passed, 0 failed. `cargo fmt --all -- --check` exited 0. `cargo clippy --workspace --all-targets --locked -- -D warnings` exited 0. `rg -l "sk-\|Bearer \|ghp_\|AKIA"` exited 1 (0 matching files). |

**Independently run adversarial cases (outside the original checklist):**

| Case | Observed result | Pass |
|---|---|---|
| Monitor egress (`lsof -p <pid> -a -i`) while running `app-server --strict-config --listen stdio://` **without** a deny-network `sandbox-exec` wrapper (Dev-3 always enabled Seatbelt network blocking before starting the CLI), in an isolated `env -i` environment without `OPENAI_*` or a proxy | **1 outbound TCP connection over HTTPS** (`ESTABLISHED`, to the Cloudflare-fronted IP `104.18.32.47:https`, with whois confirming `CLOUDFLARENET`) appeared immediately after `initialize`, while logged out. The local app-server still returned the expected auth error for `account/rateLimits/read`, but **actual network egress occurred** before the account's validity was known. P03.md established that the Seatbelt profile blocks the socket (`PermissionError`). This case establishes that the CLI **does attempt network access** when Seatbelt is absent. | ❌ (see P03-F01) |
| Send an unknown RPC method (`definitely/not/a/real/method`, with arbitrary nested params), wrongly typed params (`initialize` with string `params`), and a line that is not a JSON object | All 3 **left the server running without crashing or hanging**. The unknown method produced `-32600` with a complete list of ~140 valid methods (the RPC catalog is much larger than the 6 methods in `probe.py`). The wrong parameter type produced `-32600` with a clear Rust serde type error. For the non-JSON line, the server logged an error to stderr (`Failed to deserialize JSONRPCMessage: ... untagged enum JSONRPCMessage`) and returned **no** reply, then exited cleanly (exit 0) after stdin closed. The machine-readable JSON-RPC error code (`-32600`) works much better than Claude Code's free-form strings (P02). | ✅ (adapter/server tolerate unexpected input) |

| Commands run independently (in the original `poc/P03-codex` directory, without changes) | Exit | Result |
|---|---:|---|
| `shasum -a 256` on the native binary | — | Matches hash `030316ec…` in P03.md |
| `env -i PATH=/usr/bin:/bin HOME=<tmp>/home CODEX_HOME=<tmp>/codex TMPDIR=<tmp>/tmp LC_ALL=C <codex> --version/--help/app-server --help/login --help/login status` | 0,0,0,0,1 | Matches P03.md |
| `<codex> app-server generate-json-schema --out <tmp>/schema2` | 0 | `InitializeResponse` has 4 fields, and no schema file contains protocolVersion or capabilities |
| Custom Python driver sends `initialize`→`initialized`→`account/read`→`account/rateLimits/read`→`model/list` over stdio without a Seatbelt wrapper | 0 (server) | Content matches P03.md. A notification was interleaved with the replies (see the adversarial cases) |
| ... + 3 adversarial JSON-RPC messages (unknown method, wrongly typed params, non-JSON) | 0 (server still exits cleanly) | See the adversarial cases |
| `lsof -p <pid> -a -i` × 6, at 0.5s intervals, while running the driver above | — | 1 TCP ESTABLISHED line to `104.18.32.47:https` |
| `host`/`whois 104.18.32.47` | — | `CLOUDFLARENET` (informational lookup, no billable call) |
| `cd poc/P03-codex && cargo test` | 0 | 6 passed, 0 failed |
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | PASS |
| `rg -l "sk-\|Bearer \|ghp_\|AKIA" fixtures/ src/ tests/ probe.py` | 1 | 0 matching files |

- **P03-F01 · Major · Owner Security + Dev-3 (record in P03.md).** Codex app-server 0.167.0 opened ≥1 outbound TCP connection (HTTPS, Cloudflare-fronted `104.18.32.47`) immediately after `initialize` while logged out, in a fully isolated environment (`env -i`, no `OPENAI_*` or proxy) and **without** the Seatbelt deny-network wrapper that `probe.py`/P03.md always enabled before starting the CLI. P03.md established that Seatbelt blocking prevents the CLI from accessing the network. This adversarial case establishes that the CLI *attempts* network access when unblocked, the same type of risk as P02-F01 (Claude Code). The payload contents have yet to be captured. This affects P08 (OS sandbox/domain allowlist) and ADR-0013. Where production does not always wrap app-server in Seatbelt (for example, on Linux, where Seatbelt is unavailable), this egress will not be blocked by default. Proposed follow-up: (1) Security identifies the actual domain and contents (via internal MITM or OpenAI documentation about telemetry endpoints). (2) P08 must provide a Seatbelt equivalent on all target OSs and explicitly allowlist the domain if accepted. (3) Dev-3 updates "Unverified" in P03.md with this finding.
- **P03-F02 · Minor · Owner Dev-3.** The actual app-server 0.167.0 RPC catalog has about 140 methods (see the `-32600` error response for the complete list), far more than the 6 checked by `probe.py` (`initialize`, `account/read`, `account/rateLimits/read`, `model/list`, `turn/interrupt`, `thread/resume`) or the methods exercised in mock fixtures. The selected methods meet the M1 scope. Document the intentional subset in P03.md so future readers can see what portion of the schema was checked. The server also interleaves unsolicited `remoteControl/status/changed` notifications. The current fixtures and mocks have no case that interleaves notifications with responses. Add 1 fixture of this kind to test the actual adapter and supplement code review of `reply()`.
- **Untested areas (unchanged from P03.md and reconfirmed) · Owner Dev-3, awaiting `USER-accounts-spend` for real-account testing.** Real login, model discovery by entitlement, delta/interrupt/resume on a real session, quota and billing behavior, and candidate version 0.172.0 all require `P03.real`. None have been run, consistent with the BLOCKED-USER scope.

## P06

**Verdict PASS (local Git, mock adapter = PROVISIONAL-mock).** Three M0 criteria passed on rerun. Across all seven adversarial cases involving duplicate worktrees, branches checked out elsewhere, removal with uncommitted files, and paths with spaces or Unicode, Git rejected or completed each operation as expected, with no data loss when `--force` was omitted. P06 is non-critical. Dev-5 reviewed independently on 2026-12-01 on macOS 27.0 arm64 with Apple Git and Rust 1.99.1, using the copy `/tmp/p06cp`. The adversarial cases used the real `/usr/bin/git` in a temporary repository, with configuration isolated as in the harness. [Original P06 evidence](../../../poc/results/P06.md)

| M0 criterion | Review result |
|---|---|
| 2 workers edit different files without spurious conflicts | PASS: `disjoint_workers_merge_and_promote_after_test` passed on rerun. |
| 2 workers edit a shared file and the conflict is explicit | PASS: `same_line_conflict_preserves_both_worker_revisions` passed. |
| Merge, test after integration, and record pass/fail | PASS: `clean_merge_with_regression_is_not_promoted` passed (the regression was not promoted). |

**Independently run adversarial cases** (repository `/tmp/p06qa-*/kho lưu trữ 日本 😀/repo chính`, script `/tmp/p06qa.sh`, exit 0):

| Case | Command | Exit | Result |
|---|---|---:|---|
| C1 Worktree in a path containing spaces and Unicode | `git worktree add "<đường dẫn>/wt một 日本 😀" -b nhanh-a` | 0 | Created successfully |
| C2 Duplicate path | Same command with `-b nhanh-b` | 128 | `already exists`, nothing overwritten |
| C3 Duplicate branch name | `git worktree add ... -b nhanh-a` | 255 | `a branch named 'nhanh-a' already exists` |
| C4 Branch checked out in a different worktree | `git worktree add ... nhanh-a` | 128 | `is already used by worktree at ...` |
| C5 `main` is checked out in the main repository | `git worktree add ... main` | 128 | Rejected in the same way |
| C6 Delete a checked-out branch | `git branch -D nhanh-a` | 1 | `cannot delete branch ... used by worktree` |
| C7 Force checkout of the same branch | `git worktree add --force ... nhanh-a` | 0 | **Allows two worktrees on the same branch** |
| C8 Remove a worktree with modified and untracked files | `git worktree remove` | 128 | Rejected, files intact |
| C9 Only untracked files remain | `git worktree remove` | 128 | Rejected |
| C10 Force removal | `git worktree remove --force` | 0 | Also deletes untracked files, causing unrecoverable data loss |
| C11 Worktree is locked | `worktree lock` followed by `remove` | 128 | Rejected |
| C12 Remove the worktree directory outside Git with `rm -rf`, then add it again | `worktree add` | 128 | `missing but locked worktree`, requires unlock/prune |
| C13 Prune, then add it again | `worktree prune`, `worktree add` | 0 | Recovered successfully |
| C14 List paths containing Unicode | `git worktree list --porcelain` | 0 | Unicode path is correct, but Git reports `/private/tmp/...` instead of `/tmp/...` |

| Command (in `/tmp/p06cp`) | Exit | Result |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo test --locked --offline` | 0 | 3 passed, 0 failed, 1,27 seconds, no `/tmp/emza-p06-*` left behind |
| `zsh /tmp/p06qa.sh` | 0 | 14 cases as shown in the table above |

- **P06-F01 · Minor · Owner Dev-2.** The harness hardcodes `/tmp` (`tests/p06.rs:70`), so the P06 tests do not cover paths with spaces or Unicode. Git on macOS also normalizes `/tmp` to `/private/tmp` (C4, C14). Product code must canonicalize worktree paths before comparing them because plain string comparison would be incorrect. Add a test using a directory with spaces and Unicode.
- **P06-F02 · Minor · Owner Dev-2.** `--force` allows two worktrees to share a branch (C7) and deletes untracked files without prompting (C10). Emza's Git wrapper must never pass `--force` automatically. Check `git status --porcelain` before removal and document the rule in the design.
- **P06-F03 · Info · Owner Dev-2.** Failure exit codes are inconsistent (128, 255, 1 in C3, C4, C6). Use stderr or check the state first, since exit codes alone cannot identify the error type.
- **Untested · Owner Dev-2:** real providers, workers on different nodes, rename/delete/binary/submodule conflicts, killing the harness mid-run, orphaned worktree garbage collection, Linux/Windows, and high load.

## P16

**Verdict PARTIAL.** P16-A passed on rerun with exit 0, and the proxy correctly blocked all adversarial cases. P16-B (Rune) remains BLOCKED-USER via P01, so there is no evidence for that half. P16 is non-critical. Dev-5 reviewed independently on 2026-12-01 with Chrome 158.0.8127.38 on macOS 27.0 arm64. Blocking through the P08 proxy shows that Chrome used the proxy. OS-level blocking has yet to be demonstrated. [Original P16 evidence](../../../poc/results/P16.md)

| Criterion | Review result |
|---|---|
| A · Headless, separate profile, semantic fixture | PASS: all 5 PASS lines reproduced, exit 0. |
| A · Proxy allows `example.com` and denies `example.net` | PASS: rerun passed and the audit shows the expected allow/deny decisions. |
| A · CAPTCHA, passkey | PROVISIONAL, untested, as reported. |
| B · Rune (a)(b)(c) | BLOCKED-USER via P01, no evidence. |

**Independently run adversarial cases.** Dev-7 tested using local HTTPS server `127.0.0.1:18443` and a copy of the P08 proxy in `/tmp/p16brk`, adding `127.0.0.1` to the allowlist as a positive control without modifying the original file. Chrome used the same proxy flags as `run.py`, with `--ignore-certificate-errors` added for the local certificate only. The proxy denied all external destinations before opening a connection.

| Case | Result (Chrome) | Proxy audit |
|---|---|---|
| T1 `fetch` directly by IP `https://1.1.1.1/` | BLOCKED | deny `1.1.1.1` |
| T2 `fetch` IPv6 literal | BLOCKED | deny `[2606:4700:4700::1111]` |
| T5 WebSocket `wss://example.net/` | BLOCKED (error) | deny `example.net` |
| T6 WebSocket `wss://1.1.1.1/` | BLOCKED (error) | deny `1.1.1.1` |
| T7, T8 DNS-over-HTTPS (`cloudflare-dns.com`, `dns.google`) | BLOCKED | deny both |
| T9 DoH by IP `https://1.1.1.1/dns-query` | BLOCKED | deny |
| T10 Redirect 302 from an allowed origin to `example.net` | BLOCKED | allow the origin, then deny `example.net` |
| T11 Redirect 302 from an allowed origin to IP `1.1.1.1` | BLOCKED | allow the origin, then deny `1.1.1.1` |
| T3, T4, T12 controls (`example.net` blocked, `example.com` allowed, redirect to `example.com` allowed) | As expected | matched |

Chrome also made background requests to `www.google.com`, `accounts.google.com`, and `www.gstatic.com`, all of which were denied. Command: Chrome `--headless --dump-dom` with `--proxy-server=http://127.0.0.1:18899 --proxy-bypass-list=<-loopback> --disable-quic`.

**Proxy-layer adversarial cases** (raw socket to the original P08 proxy on port 18900):

| Case | Result |
|---|---|
| R1 `CONNECT 1.1.1.1:443` | 403, deny |
| R2 `CONNECT example.net:443` with a forged `Host: example.com` | 403, the proxy uses only the target |
| R3 `CONNECT EXAMPLE.COM:443` | 403 (case-sensitive, see F02) |
| R4 `CONNECT example.com.:443` (trailing dot) | 403 (see F02) |
| R5 `CONNECT example.com@example.net:443` | 403 |
| R6 Two consecutive CONNECT requests, the first denied | 403, the second request is not processed |
| R7 `GET http://example.net/` | 400 |
| R8 `CONNECT example.com:80` | **200, tunnel opens and receives `HTTP/1.1 200 OK` from example.com over port 80** |

| Command | Exit | Result |
|---|---:|---|
| `python3 -B poc/P16-browser/run.py --evidence /tmp/p16qa-ev` (system Python) | 1 | `ModuleNotFoundError: websockets` (see F01) |
| `/tmp/p16venv/bin/pip install -r poc/P16-browser/requirements.txt` followed by `/tmp/p16venv/bin/python -B poc/P16-browser/run.py --evidence /tmp/p16qa-ev` | 0 | 5 PASS lines |
| `perl -e 'alarm 120; exec @ARGV' Chrome --headless --dump-dom ...` with the test page for T1 through T12 | 0 | T1 through T12 table above |
| `python3 -I` sends raw socket requests R1 through R8 | 0 | R1 through R8 table |

- **P16-F01 · Minor · Owner Dev-2.** The report says websockets 12.0 is "already available," but `python3 -B poc/P16-browser/run.py` exited 1 on this machine because the package was missing. Add the venv setup and `pip install -r requirements.txt` to README, or have `run.py` surface a clear error.
- **P16-F02 · Major · Owner Security (egress policy), Dev-2 (P08 proxy).** The proxy compares only the host and ignores the port. `CONNECT example.com:80` succeeded, and the tunnel carried real data (R8). An allowed host can be used on any TCP port, including ports other than 443. The audit also omits the port. Allowlist `host:port` pairs and record the port in the audit before using this as the product gateway.
- **P16-F03 · Minor · Owner Dev-2.** Host matching is case-sensitive and does not remove a trailing dot (R3, R4), so `EXAMPLE.COM` and `example.com.` are incorrectly blocked. This fails closed but will cause errors in real use. Normalize hosts before matching.
- **P16-F04 · Info · Owner Security.** From code review only: the proxy connects directly to an allowed host without filtering the destination IP. If an allowed domain resolves to an internal IP, the connection can still succeed (DNS rebinding). Untested. Add a separate case when the product gateway is available.
- **Untested · Owner TL, Security:** OS-level blocking if Chrome ignores the proxy flags or uses another protocol (UDP/WebRTC, with QUIC disabled by flag), domain fronting via a shared CDN, bypassing CAPTCHA/passkey, P16-B on Rune, and other OSs or Chrome versions.

## P11 · re-review after merging ADR-0004 #7

**Verdict PASS, scope local, PROVISIONAL (unchanged).** P11-F01 closure was verified. The 64/65/76/77/78 exit-code contract was checked against actual process exit codes. Both new tests detected regressions when the code was mutated in a copy and passed after restoration. `P11.remote` remains BLOCKED-USER (`USER-hardware-p11`). QA-2 performed this review on 2026-12-01 at ~16:00 +07, using the copy `/tmp/qa/poc/{P10-daemon-ipc,P11-multinode}` (the crate depends on `../P10-daemon-ipc`), without modifying `poc/`.

| Command (copy at `/tmp/qa/poc/P11-multinode`) | Exit | Result |
|---|---:|---|
| `CARGO_TARGET_DIR=/tmp/qa-target cargo test --offline` | 0 | 7 passed, 0 failed, 5,96 s (including `revoked_node_restart_exits_77_and_does_not_reconnect` and `enroll_survives_control_plane_dying_mid_enroll`) |
| `./scripts/run-local.sh` | 0 | 70 `^PASS` lines, 0 `^FAIL` lines, `RESULT PASS (local, PROVISIONAL)`. Detection took 1755/1588/1989/1596/1603 ms, all within [1500, 2300]. `/tmp/p11.*` was deleted |
| Mutation M1: force `revoked_err` to `false` (skip the `certificate_revoked` alert branch), then run the restart test | 101 | **failed**: `restart: node still running after 10s (must exit, not retry forever)` (`tests/p11.rs:446`) |
| Mutation M1b: `return EXIT_REVOKED` → `EXIT_CONFIG` (every occurrence), then run the restart test | 101 | **failed** at `tests/p11.rs:481` (first run did not exit 77) |
| Mutation M2: make the `EnrollErr::Transport` branch return `Err(EXIT_CONFIG)` instead of retrying | 101 | **failed**: `node must not exit while the control plane is down` (`tests/p11.rs:543`) |
| Restore the original `src/node.rs` (`cmp` matches the repository copy), then rerun both tests | 0, 0 | Both passed |

**P11-F01 check:** `grep 'check .*"True"' scripts/*.sh` = 0 lines. `pass()` is called only from `check` (which compares with the Python expression's `True` string), `expect` (which compares got with want), and some conditional `if` branches. No hardcoded PASS lines remain. The `[1500, 2300]` detection window determines `pass`/`fail` for each round, and `expect` checks that there are 5 samples. **F01 closed.** `harness/DEPRECATED.md` exists and explicitly says not to use the harness as a reference.

**Evidence:** the directory contains **9** files (the earlier count was 8), with 7 PASS runs and 2 FAIL runs (`082118Z` and `082245Z`, both with `jobs.log: node1 ran j-gpu got '0'`, retained as evidence). Each passing run contains 70 `^PASS` lines (including the `RESULT PASS` line brings the grep count for "PASS" to 71).

- **P11-R01 · Info · Owner DevOps.** `P11.md` reports "8 runs: 6 PASS, 2 FAIL" and "70 PASS," while the directory contains 9 runs (7 PASS, 2 FAIL, latest `082619Z`). The count of 71 includes the `RESULT` line. Update the run counts and clarify the counting method.
- **P11-N01 · Low · Owner Dev-1 (open).** `jobs.log` uses 2 `writeln!` calls, so 2 jobs completing together can produce interleaved lines. QA-2's run did not encounter this (no `INFO DEFECT` lines), but it caused 2/9 runs to FAIL. Use 1 `write_all` call with `O_APPEND`.
- **P11-N02 · Low · Owner Dev-1 (open).** The contract says "0 = clean shutdown," but the node does not handle SIGTERM and exits 143 (observed again in QA-2's run). Handle SIGTERM before M5 or update the contract.
- **P11-R02 · Info · Owner Dev-1.** Mutation scope: M1 and M1b only ran against the restart test. The `n1 == n2` ("does not reconnect") case and the `Error{revoked}` heartbeat branch of `tc_t06_01_*` were not mutated separately. The script evidence (`hb_count` unchanged after restart) supports that point.
- **Untested · Owner TL, DevOps:** 2 real Mac Minis and clock skew, JSON-lines versus gRPC, revocation stored only in the control plane's RAM, a new CA on each control-plane run, and tests using real time (potentially flaky on slow machines).

## P07 · independent review

**Verdict PARTIAL.** 3/3 M0 checklist criteria (`test-checklist.md:103-106`) passed at the PROVISIONAL-mock level. `cargo test --offline` exited 0 with 11 tests, as in the PO's run. QA-2's adversarial cases confirmed that integrity violations (modified blobs, modified manifests, and forged patches) and dirty workspaces **fail closed**. Redaction **failed** because transformed secrets reached the store. P07 is non-critical, so PARTIAL does not block M1 (`test-checklist.md:49`), but the capability must remain disabled and requires follow-up. The review used the copy `/tmp/qa/poc/P07-handoff`. The `tests/qa_probe.rs` probe stayed in the copy, outside the repository.

| Command (in the copy) | Exit | Result |
|---|---:|---|
| `CARGO_TARGET_DIR=/tmp/qa-target7 cargo test --offline` | 0 | 11 integration + 2 unit passed, 0 failed, 3,14 s |
| `cargo test --offline --test qa_probe -- --nocapture --test-threads=1` (`t_tamper`, `d_dirty`) | 0 (the first run of the entire file exited 101 because the probe invoked `base64` incorrectly. The probe was fixed, with `t_tamper` and `d_dirty` unchanged) | Adversarial cases below |
| `cargo test --offline --test qa_probe s_secret -- --nocapture` | 0 | 24 combinations (3 controls did not leak, 20 cases leaked, 1 was inconclusive, see table below) |

**Checklist verification:** (1) Required fields: `checkpoint_has_all_required_fields` passed, matching `P07.md`. (2) Restore on a different provider/node: separate process, matching HEAD and `tree_hash`. QA-2's control also restored successfully (`control restore ok=true`). (3) "Cannot be transferred": 3 required items, canary test passed. No claim is made that hidden reasoning or the opaque cache is preserved.

**Adversarial cases, integrity (`t_tamper`):**
| Case | Result | Workspace |
|---|---|---|
| a. Change `output_blob` to `forged` | `E_BLOB_HASH_MISMATCH` | Not created |
| b. Truncate half the patch blob | `E_BLOB_HASH_MISMATCH` | Not created |
| c. Replace the checkpoint file with bytes from another checkpoint | `E_MANIFEST_TAMPERED` | Not created |
| d. Create a malicious patch (add `evil.sh`), use a valid `put_blob`, and save the manifest with a new ID while retaining the old `tree_hash` | `E_TREE_MISMATCH` | Not created |
| e. Manifest with `patch_blob` = `../../../../etc/passwd` | `E_MANIFEST_INVALID` on save | n/a |
Observation: case d shows that the ID only protects against changes to a file that already has an ID. Anyone who can write to the store and knows the expected `tree_hash` can still create a valid new checkpoint. Mitigate this by obtaining `tree_hash` from a trusted source outside the store. Document this in ADR-0006.

**Adversarial cases, dirty workspace (`d_dirty`):**
| Case | Result | User files |
|---|---|---|
| 1. dest is non-empty | `E_DEST_NOT_EMPTY` | Unchanged |
| 2. dest is a Git repository with uncommitted changes | `E_DEST_NOT_EMPTY` | Unchanged |
| 3. dest contains only hidden files | `E_DEST_NOT_EMPTY` | Unchanged |
| 4. dest is a regular file | **`E_INTERNAL`** (exit 70, expected 65/78) | Unchanged |
| 5. dest is a symlink to a non-empty directory | `E_DEST_NOT_EMPTY` | Unchanged |
| 6. dest = the dirty source repository itself | `E_DEST_NOT_EMPTY` | Unchanged |
| 7. dest is an existing empty directory and the source has no commit | `E_REVISION_UNAVAILABLE`, **the dest directory was deleted** (`remove_dir_all`) | n/a |
| 8. dest is empty and the source is valid (control) | ok | n/a |

**Adversarial cases, redaction (`s_secret_transforms`, synthetic `sk-QA0FAKE…` string generated at runtime):** place the string in 3 locations (test output, `objective`, and an uncommitted file). Verify by scanning the raw bytes of `blobs/` and `checkpoints/`.
| Form | Test output | Objective | Uncommitted file |
|---|---|---|---|
| Plain `sk-…` (control) | Redacted, no leak | Redacted, no leak | Checkpoint rejected |
| Base64-encoded key | **Leaked** | **Leaked** | **Accepted and leaked** |
| Hex-encoded key | **Leaked** | **Leaked** | **Accepted and leaked** |
| `Bearer%20…` (URL-encoded) | **Leaked** | **Leaked** | **Accepted and leaked** |
| `"password": "…"` (JSON form, `:` delimiter) | **Leaked** | Inconclusive (JSON escaping prevented the probe's string match) | **Accepted and leaked** |
| `api_key: …` (YAML) | **Leaked** | **Leaked** | **Accepted and leaked** |
| `sk-` followed by a newline and the remainder | **Leaked** (checked only the following line) | **Leaked** | **Accepted and leaked** |
| AWS-style secret without a prefix | **Leaked** | **Leaked** | **Accepted and leaked** |
20/21 non-control cells leaked (1 cell was inconclusive). This is consistent with Dev-4's documented limitation ("known prefixes and `key=value` only") and TL's F1/F2/F4. QA-2's cases provide specific counts. The unprefixed key and `:` forms (JSON/YAML) are new relative to F1-F4.

**Findings (numbered by QA-2, with TL's F1-F10 in `P07.md` still in effect):**
- **P07-Q1 · High · Owner Dev-4 (code), Security (secret policy).** Redaction recognizes only fixed prefixes and `name=value`. Base64, hex, URL encoding, `name: value` (JSON/YAML), multiline keys, and unprefixed keys all reach the store, including in patches of uncommitted files (the checkpoint is accepted). The Redaction section's "PASS" in `P07.md` should be lowered to PARTIAL, in line with TL's decision. Before M4, add entropy scanning and single-layer decoding, support the `:` format, rescan redacted data before every blob write, and reject uncertain cases. Require a contract test for every form in the table above. Notify Security.
- **P07-Q2 · Low · Owner Dev-4.** A regular file as dest produces `E_INTERNAL` (exit 70), violating the ADR-0004 #7 contract (data/config must return 65/78). Include this in TL's F9.
- **P07-Q3 · Low · Owner Dev-4.** An existing empty dest is removed by `remove_dir_all` when restore fails, deleting the caller-created directory. Remove only what the restore created.
- **P07-Q4 · Info · Owner TL (ADR-0006).** A checkpoint ID does not authenticate provenance (case d). Obtain `tree_hash`/ID through a trusted channel or use signatures before sharing the store across nodes (M5).
- **Untested · Owner Dev-4, TL:** real provider/node (`P07.real` awaits `P02.real` and `P03.real`), `kill -9` during a store write, concurrent checkpoints, symlinks/file permissions/large repositories in patches, and bundles for unpushed commits (TL's F5). QA-2 did not rerun Dev-4's mutations (removing `git apply` or disabling `redact`) and relies on Dev-4's report for those cases.
