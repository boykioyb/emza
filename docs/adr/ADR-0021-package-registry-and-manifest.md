# ADR-0021: Package registry and `emza.toml` manifest v1

- **Status:** proposed (pending Security approval through `review.md`. Q6, Q12, and Q15 use the plan defaults, with owner approval for run 2 on 2026-12-03)
- **Owner:** TL · implementer: Dev-2 · approver: Security
- **Date:** 2026-12-03
- **Sources:**
  - `docs/delivery/runs/M2/run2/plan.md` sections 5.4, 5.5, and 12 (Q6, Q12, Q15) and `break-task.md` entries R2-40 through R2-45.
  - [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md) (process or WASM), [ADR-0015](ADR-0015-m0-convention-resolutions.md) #4, #7, #9, #13, [ADR-0016](ADR-0016-delivery-priority-exception-ui-slice.md) #4.
  - `docs/engineering/plugin-conventions.md`, `docs/architecture/threat-model.md` (T02, T16), `docs/poc/results/P13.md`.
- **Unchanged:** ADR-0008 remains open, with the isolation model (process or WASM) undecided. This ADR defines only the package and its lifecycle and leaves sandboxing open.
- **Intentionally out of scope:** signature verification, marketplace, archive imports, package rollback, assigning packages to bots/projects (M4), and the remote model (M5).

## Context
- M2 needs to install, enable, disable, update, and uninstall provider packages, and have the daemon select a provider by package to replace the hard-coded `"mock"` comparison (`apps/server/src/wiring.rs`).
- P13 demonstrated the manifest model, grants separate from installation, deny by default, and quarantine on package failure. P13 used a WASM guest. M2 uses a **process** package (the provider runs over the stdio SDK), reusing selected parts of the manifest model while using a different runtime.
- A process package runs with the user's privileges. P08 (sandboxing) remains Unknown. Installing a package therefore **authorizes** its code to run with the user's privileges. This ADR makes that explicit.
- Plugins must avoid direct DB access (ADR-0015, `plugin-conventions.md`). OS-level enforcement for process packages is **still unavailable** (the same uid can read the SQLite file). See "Unknowns" for this limitation.

## Alternatives

### Registry placement
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Manifest, staging, and lifecycle in `plugin-host`. Persist state through the `PackageRegistry` port (adapter in `storage`). | Follows ADR-0015 #4, #13 and the rule that "plugin-host must not depend on storage". P13 tested the model. | Makes `plugin-host` larger |
| B | Separate `registry` crate | Clear separation | The crate would be nearly empty and would add a node and edge to the graph |
| C | List of paths in configuration | Lowest implementation cost | Lacks hashes, grants, and lifecycle management |

**Choose A.**

### Format and identity
| Topic | Selected | Rejected | Rationale |
|---|---|---|---|
| Manifest format | TOML (`emza.toml`, as in P13 and `plugin-conventions.md`) | JSON | Can be written by hand, supports comments, and the library has been verified offline |
| `id` | `<publisher>/<name>`, with each kebab-case label 1 to 32 bytes | Reverse domain (P13's `org.fixture.reader`) | Resolves "choose the canonical form in M0" from `plugin-conventions.md`. Short enough to use as a settings namespace. |
| SDK range | SemVer range (`semver::VersionReq`) checked against the host SDK version | A single integer (P13: `sdk = 1`) | Lets the host and package versions differ within controlled bounds |
| Update that adds privileges | **Fail closed.** The package moves to `pending_approval` and cannot run. | Keep the old version running until approval | Running the old version while the new one awaits approval requires two live directories and two sets of grants. A mistake here would be a privilege escalation. |

## Decision

### 1. Manifest `emza.toml`, `manifest_version = 1`
The parser is in `crates/plugin-host/src/package/manifest.rs`. Manifest text is **unsigned, untrusted** data. Parsing answers only "Is this a valid v1 manifest that the host understands?"

| Field | Required | Rules |
|---|---|---|
| `manifest_version` | Yes | Integer, exactly `1`. Any other number → `manifest_version_unsupported` |
| `id` | Yes | `<publisher>/<name>`. Each label matches `[a-z][a-z0-9-]*`, must exclude `--`, must not end in `-`, and must be ≤ 32 bytes. Publisher `emza` is reserved for first-party packages loaded from the built-in directory (section 5). |
| `version` | Yes | Full SemVer, ≤ 64 bytes |
| `sdk` | Yes | The SemVer range must **include** the host SDK version (`SDK_PROTOCOL_VERSION`, interpreted as `N.0.0`). Otherwise → `sdk_incompatible`. Reject an unbounded range (`*`). |
| `type` | Yes | Kebab-case label. Only `provider` can run in M2. Other valid types → `type_unsupported` (no claim of support). |
| `provider_name` | When `type = "provider"` | Kebab-case label that the process announces in `hello.provider`. The daemon accepts a session only if the two strings match. This is the package ID ↔ `hello.provider` mapping R2-44 needs to replace configuration string matching. |
| `channels` | Yes | Nonempty array with unique values from `dev`, `test`, and `stable`. This is the **second** (AND) condition after the build/profile gate (ADR-0015 #7), which continues to apply. |
| `entrypoint` | Yes | Relative path within the package. It must appear in `files`. |
| `description` | No | ≤ 500 bytes, with no control characters |
| `capabilities` | No | Array of lowercase dot-separated names (e.g. `provider.run`), with ≤ 64 entries, ≤ 64 bytes per entry, and no duplicates. The host defines what capabilities mean from M3 onward. M2 only compares sets to detect added privileges. |
| `settings` | No | Array of tables with ≤ 64 entries and unique `key` values. Each entry has `key`, `kind` (`integer` with `min`/`max`/`default`, `boolean` with `default`, `text` with `max_len` ≤ 4096 and `default`), `apply_mode` (`instant`, `next_request`, `next_run`, `restart`), and an optional `description`. `plugin-host` parses entries into its own struct. The composition root converts them to `crates/settings` declarations (capability crates do not depend on one another, ADR-0015 #9). The host prefixes keys with `<id>/`. |
| `files` | Yes | Array of `{ path, sha256 }` with 1 to 256 entries, unique `path` values, and `sha256` values of 64 lowercase hexadecimal digits. Exclude `emza.toml` itself. |
| `signature` | No | `{ algorithm, key_id, value }`. **Parse and enforce size limits only.** Signature verification is deferred to M10-01. In M2, a signature adds no trust. |

- **Relative paths** (`entrypoint`, `files[].path`) use `/`, have no empty components or `.`/`..` components, do not start with `/`, contain no `\`, `:`, NUL, or other control characters, and are ≤ 255 bytes. Staging checks the filesystem for symlinks (R2-43) because the text alone cannot establish their presence.
- **Unknown keys** in any known table do not prevent parsing. The parser **returns warnings** (`UnknownKey(path)`, up to 32 entries, then `WarningsTruncated`) so the keys are surfaced. This lets v1 evolve by adding fields without breaking older hosts.
- **Limits:** manifest ≤ 64 KiB (PROVISIONAL, unmeasured). The TOML parser limits nesting depth. Every error has a stable code (`manifest_too_large`, `manifest_not_utf8`, `manifest_syntax`, `manifest_missing_field`, `manifest_invalid_field`, `manifest_version_unsupported`, `type_unsupported`, `sdk_incompatible`) and a message that omits manifest contents.

### 2. Integrity and hashing
- `files[].sha256` is the SHA-256 of each file. The **package digest** is the SHA-256 of this UTF-8 sequence.
  - The line `emza-package-v1`.
  - The line `manifest <sha256 of emza.toml bytes>`.
  - For each file in bytewise `path` order, the line `<path> <sha256>`.
- Each line ends with `\n`. The installation directory is `packages/<digest>`, named by content.
- Staging (R2-43) copies into a 0700 area, hashes **after** copying, atomically renames the staging directory to the digest directory, and runs from that directory (TOCTOU protection). Hashing establishes only **integrity** (`security.md`: "signatures integrity not trust").

### 3. Lifecycle state machine
A package can be `installed`, `enabled`, `disabled`, `pending_approval`, or `quarantined`. `uninstalled` is terminal, with the directory and database row deleted.

| State | Event → new state |
|---|---|
| (Absent) | Valid `install` → `installed` |
| `installed` | `enable` with a user grant → `enabled`; `uninstall` → `uninstalled` |
| `enabled` | `disable` → `disabled`; `update` without added capabilities → `enabled` (new version replaces old); `update` with added capabilities → `pending_approval`; `quarantine` (N consecutive failures) → `quarantined`; `uninstall` → `uninstalled` |
| `disabled` | `enable` (grant still valid) → `enabled`; `update` with added capabilities → `pending_approval`, otherwise → `disabled`; `uninstall` → `uninstalled` |
| `pending_approval` | User `approve` → state before the update (`enabled` or `disabled`) with a new grant; `reject` → old version and prior state; `uninstall` → `uninstalled` |
| `quarantined` | User `release` → `disabled` (followed by explicit `enable`); `uninstall` → `uninstalled`. **Re-enabling requires an explicit action.** |

- Any (state, event) pair outside the table returns a clear error and leaves state unchanged. The domain/application state machine is an enum, without combinations of boolean flags. R2-42 implements it and the test phase checks it exhaustively.
- **Installed ≠ authorized.** `enable` requires a grant from the **user**. Packages cannot grant themselves privileges, approve themselves, or change their own state. Providers have no registry operations in `HostCommand`/`ProviderEvent` (verified in R2-45).
- **Added privileges (`pending_approval`):** An increase means the new `capabilities` set **is not a subset** of the approved set (the parser's `added_capabilities` function). An update that adds privileges **cannot run** until user approval (fail closed, see Alternatives). The old version stays in its directory for `reject`. On approval, the grant records the exact capability set shown to the user.
- **Quarantine:** N consecutive provider failures (PROVISIONAL threshold, set in R2-43, with the counter persisted across daemon restarts in R2-42) → `quarantined`.
- **Uninstall:** Delete the package directory and row. Settings in the package namespace are **retained** and marked orphaned (`plugin-conventions.md` prohibits silent deletion).

### 4. M2 trust model
- **Process packages are trusted to run with the user's privileges** until sandboxing is available (ADR-0008 #1, P08 Unknown). No claim of isolation.
- **Channels (Q6, default):** Install and run packages only on `dev`/`test`. The `stable` channel **rejects** `package.install` until M10-01 (signature verification and permission review). On `stable`, the daemon therefore **retains the existing env-based path** (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) because all M2 packages are unsigned (Q15). R2-44 implements this.
- **Build/profile gate.** The "mock only on dev/test" restriction (ADR-0015 #7) **stays in force**. The manifest's `channels` field is only a second AND condition because the manifest is unsigned data.
- **Publisher `emza`** is reserved for packages loaded from the built-in directory the binary specifies (seeded at build or dev startup because the binary hash changes every build). Wire installation **is disallowed**.
- **Authority to install over the wire:** The caller is a **same-uid peer** on the UDS (`package.list | install{path} | enable | disable | uninstall`). A path chosen by the client is valid only in the local, single-user model. **Revisit the remote model (mTLS, multiple users, another node) in M5.** A path on the client machine has no meaning on the remote daemon, and uid no longer identifies the authority. The design is deferred.
- **The approver** (enable, approve, release) is the user authenticated through the connection. The package has no approval authority.
- **Signatures:** Parsing only. M10-01 will decide "who to trust".

### 4a. Provider selection via the registry and wire `package.*` (R2-44, implementation decision)
- **Channels.** On `dev`/`test`, `EMZA_PROVIDER` is the **package ID** (by default, the built-in package marked `dev_default`, currently `emza/mock-provider`). The daemon seeds built-in packages, calls `PackageService::launch_spec` **once** at startup (it rehashes up to 256 MiB), and runs the entrypoint from the hashed directory `<db>.packages/packages/<digest>/`. On `stable`, keep the env-based path (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) and skip registry reads. Reject `EMZA_PROVIDER_PROGRAM`/`EMZA_PROVIDER_ARGS` on dev/test, where a single way to specify "what to run" suffices. Treat every channel other than `dev`/`test` as `stable`.
- **The "dev/test only" restriction stays in force.** The **daemon's channel** is the gate (the value of `EMZA_CHANNEL` at startup, as before R2-44). The manifest's `channels` field is only a second AND condition. On `stable`, reject `EMZA_PROVIDER` if it matches the ID or `provider_name` of a built-in package marked `dev_test_only` (`provider_disabled`, exit 78). Matches come from the built-in table, with no hard-coded string comparisons. The mock binary still refuses to run if `EMZA_CHANNEL` is outside dev/test (a second layer). **Build-time gating is still absent** (cargo feature/profile). The channel is a runtime value, as before. Record Unknown if stronger gating is required.
- **Package ID ↔ `hello.provider` mapping (final).** The package ID (`<publisher>/<name>`) identifies it in the registry. The manifest's `provider_name` is the string the process announces in `hello.provider`. The daemon gets `provider_name` from `launch_spec`, reading the **hashed directory** and ignoring the configuration for this value. It accepts the session only if `hello.provider` matches that string exactly, otherwise it exits 78 with `provider identity differs from configuration`. Packages may share a `provider_name`. Everywhere else the package ID is the identity. On `stable`, `EMZA_PROVIDER` remains the string compared against `hello.provider`.
- **The mock is the first-party package `emza/mock-provider`.** The daemon embeds the template `packages/providers/mock/emza.toml` (whose hash consists of 64 copies of the digit 0) using `include_str!`. At dev/test startup it reads the mock binary, substitutes the actual hash (from the same bytes it will write), creates a temporary 0700 source directory `<db>.packages/seed-*` with the manifest and a copy of the binary, then calls `PackageService::install(.., Origin::BuiltIn, ..)`. It deletes the temporary directory afterward and cleans up after a crash on open. `BUILT_INS` is the only list of built-in packages. M3 adds `emza/claude-code` and `emza/codex` with one line. Publisher `emza` can enter only through this path. Wire `package.install` rejects it with `package_reserved_publisher`.
- **Seeding is idempotent by digest and accounts for the state the user left.** If absent, install and then enable with grant = the manifest's `capabilities`. Audit with `actor = builtin:daemon` and `correlation_id = builtin-dev-test` (these two fields are all `PackageAudit` has to record "grant built-in, dev/test"). If `installed` (crash between install and enable), uninstall and start again. If `enabled`/`disabled`, `update` to the new binary (with the same digest, treat `E_ALREADY_EXISTS` as already seeded). Delete the old version's directory unless pinned. **Re-enable `disabled` packages** (grant = manifest capabilities, with the same built-in audit). A `package.disable` on a built-in package lasts only until the next startup because a daemon that exits 78 cannot re-enable it, and the default dev DB (`~/.emza/emza.sqlite`) also contains threads and runs. Seeding leaves user packages installed over the wire alone. A `disabled` package stays `disabled`, and if selected as the provider, the daemon exits 78 with "not enabled". If `quarantined` or `pending_approval`, leave it alone and exit 78 with the reason. If manifest template capabilities change, the new build therefore enters `pending_approval` and requires user approval. The wire lacks `package.approve`, so deleting the dev DB is the only way out. Security needs to decide whether automatic capability approval for built-in packages from the same build is acceptable.
- **Wire (contract 15).** `package.list|install|enable|disable|uninstall`. The socket supplies the actor as `uid:<peer uid>` (absent from the wire). `list` returns up to 50 packages (default 20) and trims the result to fit the 64 KiB frame (the cursor is the last retained package ID). `install` accepts only an absolute `path` ≤ 1024 bytes on dev/test (on stable it returns `package_install_disabled` before examining the path). Each `package_error::*` code has a fixed sentence. Never copy `Display` from `InstallError`/`PortError`, which may contain relative package paths or OS text. `enable` takes a `grant` (empty = keep the existing grant). The wire has yet to expose `update`, `approve`, `reject`, and `release`.
- **Package settings.** The host always constructs keys as `<publisher>.<name>.<manifest key>`, so packages **cannot** declare keys outside their namespace. `SettingDecl::validate` also checks for `OwnerMismatch`. Map `integer` to `Int{min,max}`, `boolean` to `Bool`, and `text` to `Text{min_chars:0, max_chars:max_len}` (manifest `max_len` counts bytes and `max_chars` counts characters, so the manifest rejects oversized defaults first). Use scope `[User]`, `DeviceOnly`, `Normal`, `Override`, and no lock. Map `restart` to `SessionRestart` (save and return `not_applied`). Registration is **all or nothing**. One invalid declaration prevents registration of all the package's declarations and logs a warning, with the package still able to run. Register on `enable` and at startup for all `enabled` packages (read from the hashed directory with `read_manifest` without rehashing). **Uninstalling or disabling a package removes its declarations from the registry but preserves orphaned saved values. `settings.get_effective` then returns `setting_unknown`. Enabling or reinstalling the package restores the old values.** The wire lacks `approve`/update, so there is no need yet to register settings again after an update.
- **Wire authority** belongs to the same-uid peer (as in section 4). The remote model remains deferred to M5.
- **`EMZA_MOCK_SCENARIO`** is removed from the production allowlist (`ALLOWED_ENV`). It passes through `allowlisted_for(true, ..)` only on dev/test (`DEV_TEST_ENV`). The mock reads it as the default scenario (the `--scenario` flag takes precedence, and `usage` is the fallback), so the daemon's selection path has no remaining `usage` or `mock` string (G10 scan test).
- **Pending / Unknown.** A TOCTOU window remains between `launch_spec` and `exec` for same-uid processes (no sandbox, ADR-0008). The daemon has yet to call `report_provider_failure/success`, so the runtime does not trigger quarantine yet. `SpawnSpec` has no working directory yet (`LaunchSpec::dir` is unused). The `retired` directory for user packages does not yet have GC.

### 5. Work for later steps
| Step | Work |
|---|---|
| R2-42 | `package`, `package_version`, `package_grant`, and `package_pin` tables, `PackageRegistry` port, CAS on `version`, audit, migration v9 |
| R2-43 | Staging, install, enable/disable, update, uninstall, quarantine, and incomplete staging cleanup |
| R2-44 | Select the daemon's provider by package on dev/test, wire `package.*`, seed `emza/mock-provider`, register package settings, and remove `EMZA_MOCK_SCENARIO` from the production allowlist (**done**, see section 4a) |
| R2-45 | Security tests SEC-P-01 through P-12 |

## Consequences
- `plugin-host` adds two dependencies, `toml` 0.9.8 (with `display`/`preserve_order` disabled) and `semver` 1.0.28, recorded in the `deps external` block of `dependency-graph.md`. `sha2` is still pending for `plugin-host` because only staging (R2-43) needs it.
- The v1 manifest adds two fields to the original plan, `provider_name` (the `hello.provider` mapping) and `manifest_version` (for evolution).
- This satisfies `docs/engineering/plugin-conventions.md` with the canonical ID `<publisher>/<name>`, settings namespaced by ID, and no silent deletion of user data.

## Unknowns (no claims)
- **Preventing direct plugin access to the DB:** A same-uid process cannot be blocked without a sandbox. Unknown.
- **Quarantine threshold, maximum file count, and maximum file size:** PROVISIONAL, unmeasured.
- **TOML parser behavior with deeply nested or very large input within the 64 KiB limit:** The malformed input cases have yet to be tested. Do so in the test phase (R2-41).
- **Signature key management, revocation, and typosquatting (T16):** M10-01.
