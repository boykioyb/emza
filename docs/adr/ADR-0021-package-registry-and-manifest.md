# ADR-0021: Package registry and the `emza.toml` v1 manifest

- **Status:** proposed (awaiting Security approval through `review.md`; Q6, Q12, Q15 take the plan's defaults, the owner approved run 2 on 2026-12-03)
- **Owner:** TL · implementer: Dev-2 · reviewer: Security
- **Date:** 2026-12-03
- **Sources:**
  - `docs/delivery/runs/M2/run2/plan.md` sections 5.4, 5.5 and 12 (Q6, Q12, Q15); `break-task.md` rows R2-40 to R2-45.
  - [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md) (process or WASM), [ADR-0015](ADR-0015-m0-convention-resolutions.md) #4, #7, #9, #13, [ADR-0016](ADR-0016-delivery-priority-exception-ui-slice.md) #4.
  - `docs/engineering/plugin-conventions.md`, `docs/architecture/threat-model.md` (T02, T16), `docs/poc/results/P13.md`.
- **Unchanged:** ADR-0008 stays open: the isolation model (process or WASM) is not settled. This ADR only defines packages and their lifecycle, it does not set up a sandbox.
- **Not in this ADR (on purpose):** signature checks, a marketplace, archive import, package rollback, binding packages to bots/projects (M4), the remote model (M5).

## Context
- M2 needs to install, enable, disable, update and remove a provider package, and let the daemon choose the provider by package instead of the hardcoded `"mock"` string comparison (`apps/server/src/wiring.rs`).
- P13 proved the manifest model, grants separate from installation, default deny and quarantine for faulty packages. P13 is a WASM guest; M2 packages are **processes** (providers running over the stdio SDK). The manifest model is copied selectively, the runtime part is not.
- Process packages run with the user's permissions. P08 (sandbox) is still Unknown. So installing a package **is** permission to run its code with the user's permissions; this ADR does not pretend otherwise.
- Plugins have no direct DB access (ADR-0015, `plugin-conventions.md`). For process packages this **cannot yet be enforced** at the OS level (the same uid can read the SQLite file): Unknown, stated in "Unknown".

## Options

### Where the registry lives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Manifest, staging and lifecycle in `plugin-host`; state stored through a `PackageRegistry` port (adapter in `storage`) | Matches ADR-0015 #4, #13 and the "plugin-host does not depend on storage" rule; P13 already tried the model | `plugin-host` grows |
| B | A separate `registry` crate | Clear separation | An almost empty crate; one more graph node and edge |
| C | A list of paths in configuration | Cheapest | No hashes, grants or lifecycle |

**Choose A.**

### Format and identity
| Topic | Chosen | Dropped | Reason |
|---|---|---|---|
| Manifest format | TOML (`emza.toml`, as in P13 and `plugin-conventions.md`) | JSON | Hand-writable; comments; the library was checked offline |
| `id` | `<publisher>/<name>`, each label kebab-case, 1 to 32 bytes | reverse-domain (P13's `org.fixture.reader`) | Settles `plugin-conventions.md`'s "choose the canonical form in M0"; short, usable as a settings namespace |
| SDK range | a SemVer range (`semver::VersionReq`) compared with the host's SDK number | a single integer (P13: `sdk = 1`) | Allows controlled host/package skew |
| Permission-raising updates | **fail-closed**: the package moves to `pending_approval` and does not run | keep the old version running until approval | An old version running while the new one awaits approval needs two live directories and two grant sets; a bug there is a privilege escalation bug |

## Decision

### 1. The `emza.toml` manifest, `manifest_version = 1`
The parser lives in `crates/plugin-host/src/package/manifest.rs`. Manifest text is **unsigned, untrusted** data: parsing only answers "is this a valid v1 manifest the host understands".

| Field | Required | Rules |
|---|---|---|
| `manifest_version` | yes | an integer, exactly `1`; other numbers → `manifest_version_unsupported` |
| `id` | yes | `<publisher>/<name>`; each label `[a-z][a-z0-9-]*`, no `--`, not ending in `-`, ≤ 32 bytes. The `emza` publisher is reserved for first-party packages loaded from the built-in directory (section 5) |
| `version` | yes | full SemVer, ≤ 64 bytes |
| `sdk` | yes | the SemVer range must **contain** the host's SDK number (`SDK_PROTOCOL_VERSION`, read as `N.0.0`), otherwise → `sdk_incompatible`; unbounded ranges (`*`) are refused |
| `type` | yes | a kebab-case label; only `provider` can run in M2, other valid kinds → `type_unsupported` (no pretend support) |
| `provider_name` | yes when `type = "provider"` | a kebab-case label: the name the process announces in `hello.provider`. The daemon only accepts the session when the two strings are equal; this is the package id ↔ `hello.provider` mapping R2-44 needs, replacing configuration string comparison |
| `channels` | yes | a non-empty array of `dev`, `test`, `stable`, no duplicates. A **second** condition (AND) after the build/profile gate (ADR-0015 #7); it never replaces that gate |
| `entrypoint` | yes | a relative path inside the package; must be listed in `files` |
| `description` | no | ≤ 500 bytes, no control characters |
| `capabilities` | no | an array of lowercase dot-separated names (e.g. `provider.run`), ≤ 64 entries, ≤ 64 bytes each, no duplicates. What a capability means is defined by the host from M3 onwards; M2 only compares sets to detect permission increases |
| `settings` | no | an array of tables, ≤ 64 entries, unique `key`. Each entry: `key`, `kind` (`integer` with `min`/`max`/`default`, `boolean` with `default`, `text` with `max_len` ≤ 4096 and `default`), `apply_mode` (`instant`, `next_request`, `next_run`, `restart`), an optional `description`. `plugin-host` only parses them into its own struct; converting them into `crates/settings` declarations is done by the composition root (capability crates do not depend on each other, ADR-0015 #9). The host prefixes keys with `<id>/` |
| `files` | yes | an array of `{ path, sha256 }`, 1 to 256 entries, unique `path`, `sha256` as 64 lowercase hex digits. Does not include `emza.toml` itself |
| `signature` | no | `{ algorithm, key_id, value }`: **parsed and size-limited only, not verified** (M10-01). A signature does not make a package more trusted in M2 |

- **Relative paths** (`entrypoint`, `files[].path`): `/` separators, every component non-empty, no `.`/`..`, not starting with `/`, no `\`, `:`, NUL or control characters, ≤ 255 bytes. Symlinks are a file system question, checked by staging (R2-43), and cannot be decided from the text.
- **Unknown keys** in any known table do not fail parsing but are **returned as warnings** (`UnknownKey(path)`, at most 32 entries then `WarningsTruncated`), so nothing is silent. This is the evolution path: new fields added to v1 do not break old hosts.
- **Limits:** manifests ≤ 64 KiB (PROVISIONAL, not measured). Nesting depth is limited by the TOML parser. Every error has a stable code (`manifest_too_large`, `manifest_not_utf8`, `manifest_syntax`, `manifest_missing_field`, `manifest_invalid_field`, `manifest_version_unsupported`, `type_unsupported`, `sdk_incompatible`) and messages never copy manifest content.

### 2. Integrity and hashing
- `files[].sha256` is each file's SHA-256. The **package digest** = SHA-256 of the UTF-8 string:
  - the line `emza-package-v1`;
  - the line `manifest <sha256 of the emza.toml bytes>`;
  - for each file sorted by `path` (byte order): the line `<path> <sha256>`.
- Each line ends with `\n`. The install directory is `packages/<digest>`; the directory name is the content.
- Staging (R2-43) copies into a 0700 area, computes hashes **after** copying, renames atomically into the hashed directory, and runs from the hashed directory (against TOCTOU). Hashes are only **integrity**, not trust (`security.md`: "signatures integrity not trust").

### 3. Lifecycle state machine
A package's states: `installed`, `enabled`, `disabled`, `pending_approval`, `quarantined`; `uninstalled` is terminal (row and directory deleted, nothing left).

| State | Event → new state |
|---|---|
| (none) | valid `install` → `installed` |
| `installed` | `enable` with a user grant → `enabled`; `uninstall` → `uninstalled` |
| `enabled` | `disable` → `disabled`; `update` adding no capability → `enabled` (the new version replaces the old); `update` adding capabilities → `pending_approval`; `quarantine` (N consecutive failures) → `quarantined`; `uninstall` → `uninstalled` |
| `disabled` | `enable` (grant still valid) → `enabled`; `update` adding capabilities → `pending_approval`, adding none → `disabled`; `uninstall` → `uninstalled` |
| `pending_approval` | user `approve` → the pre-update state (`enabled` or `disabled`) with the new grant; `reject` → the old version, previous state; `uninstall` → `uninstalled` |
| `quarantined` | user `release` → `disabled` (then an explicit `enable`); `uninstall` → `uninstalled`. **Never re-enabled automatically** |

- Every (state, event) pair outside the table is refused with a clear error and changes nothing. The state machine is an enum in domain/application (no combined boolean flags); R2-42 implements it and tests it exhaustively in the test phase.
- **Installed ≠ authorized.** `enable` needs a grant given by **the user**; packages never grant, approve or change their own state: providers have no `HostCommand`/`ProviderEvent` touching the registry (checked in R2-45).
- **Permission increases (`pending_approval`):** "increase" means the new `capabilities` set is **not a subset** of the approved set (the parser's `added_capabilities` function). A permission-raising update **does not run** until the user approves (fail-closed, see Options). The old version is kept in its directory for `reject`. On approval, the grant records exactly the capability set shown to the user.
- **Quarantine:** N consecutive provider failures (PROVISIONAL threshold, set in R2-43; the counter persists across daemon restarts in R2-42) → `quarantined`.
- **Removal:** deletes the package's directory and row; settings in the package namespace are **kept** and marked orphaned, never silently deleted (`plugin-conventions.md`).

### 4. The M2 trust model
- **Process packages = code trusted at the user's level** until a sandbox exists (ADR-0008 #1; P08 Unknown). No isolation is claimed.
- **Channels (Q6, default):** packages are only installed and run on the `dev`/`test` channels. The `stable` channel **refuses** `package.install` until M10-01 (signatures and permission review). Consequence: on `stable` the daemon **keeps the existing env path** (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) because every M2 package is unsigned (Q15); R2-44 does this.
- **The build/profile gate** "mock only on dev/test" (ADR-0015 #7) is **not relaxed**: the manifest's `channels` is only a second AND condition, since the manifest is unsigned data.
- **The `emza` publisher** is reserved: only loaded from the built-in directory determined by the binary (seeded at build/dev startup, since the binary hash changes every build); it **cannot** be installed over the wire.
- **Install authority over the wire:** the caller is a **same-uid peer** on the UDS (`package.list | install{path} | enable | disable | uninstall`). Client-chosen paths are only valid in the local single-user model. **The remote model (mTLS, multiple users, other nodes) must be revisited in M5**: a path on the client machine means nothing on a remote daemon, and authority is no longer a uid. Recorded here, not designed yet.
- **Approvers** (enable, approve, release) are the user authenticated through the connection, never the package.
- **Signatures:** parsed, not verified. M10-01 decides "who is trusted".

### 4a. Choosing the provider through the registry and the `package.*` wire (R2-44, implementation decisions)
- **Channels.** `dev`/`test`: `EMZA_PROVIDER` is a **package id** (default: the built-in package marked `dev_default`, currently `emza/mock-provider`); the daemon seeds built-in packages, calls `PackageService::launch_spec` **once** at startup (it rehashes up to 256 MiB) and runs the entrypoint from the hashed directory `<db>.packages/packages/<digest>/`. `stable`: keeps the env path (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`), does not read the registry. `EMZA_PROVIDER_PROGRAM`/`EMZA_PROVIDER_ARGS` are refused on dev/test (one way of saying "what to run" is enough). Any channel other than `dev`/`test` counts as `stable`.
- **The "dev/test only" gate is not relaxed.** The gate is the **daemon's channel** (the `EMZA_CHANNEL` value at startup, as before R2-44); the manifest's `channels` is only a second AND condition. On `stable`, an `EMZA_PROVIDER` equal to the id or `provider_name` of a built-in package marked `dev_test_only` is refused (`provider_disabled`, exit 78); the list comes from the built-in table, not hardcoded string comparisons. The mock binary still refuses on its own when `EMZA_CHANNEL` is not dev/test (a second layer). **There is no build-time gate yet** (cargo feature/profile): the channel is a runtime value, as before; recorded as Unknown if a stronger gate is needed.
- **Package id ↔ `hello.provider` mapping (settled).** The package id (`<publisher>/<name>`) is the identity in the registry; the manifest's `provider_name` is the string the process announces in `hello.provider`. The daemon takes `provider_name` from `launch_spec` (read from the **hashed directory**, not from configuration) and accepts the session only when `hello.provider` equals exactly that string, otherwise exits 78 `provider identity differs from configuration`. Two packages are not forbidden from sharing a `provider_name`; identity everywhere else is the package id. On `stable`, `EMZA_PROVIDER` is still the string compared with `hello.provider`, as before.
- **The mock is the first-party package `emza/mock-provider`.** The template `packages/providers/mock/emza.toml` (hashes of 64 zeros) is compiled into the daemon (`include_str!`); at dev/test startup the daemon reads the mock binary, fills in the real hash (from the exact bytes to be written), builds a temporary 0700 source directory `<db>.packages/seed-*` (manifest + a copy of the binary), and calls `PackageService::install(.., Origin::BuiltIn, ..)`; the temporary directory is deleted afterwards (and swept on open after a crash). The `BUILT_INS` list is the only place listing built-in packages: M3 adds `emza/claude-code`, `emza/codex` with one line each. The `emza` publisher only enters this way; `package.install` over the wire refuses with `package_reserved_publisher`.
- **Seeding is idempotent by digest and respects state the user left.** Absent: install then enable with grant = the manifest's `capabilities`; audit `actor = builtin:daemon`, `correlation_id = builtin-dev-test` (this is where "built-in grant, dev/test" is recorded; `PackageAudit` only has two fields). Present in `installed` (crash between install and enable): remove and redo. Present in `enabled`/`disabled`: `update` to the new binary (`E_ALREADY_EXISTS` for the same digest counts as already seeded), the old version's directory is deleted if unpinned; **a `disabled` package is re-enabled** (grant = the manifest's capabilities, same built-in audit): a `package.disable` on a built-in package only lasts until the next startup, because once the daemon exits 78 nobody is left to re-enable it and the default dev DB (`~/.emza/emza.sqlite`) holds both threads and runs. User packages installed over the wire are untouched by seeding: `disabled` stays `disabled` and, if chosen as the provider, the daemon exits 78 "not enabled". Present in `quarantined` or `pending_approval`: untouched, the daemon exits 78 with the reason. Consequence: when the manifest template changes capabilities, the new build lands in `pending_approval` and needs user approval; the wire has no `package.approve` yet, so the only way out is deleting the dev DB. Security must decide this point (whether auto-approving capabilities of a same-build built-in package is acceptable).
- **Wire (contract 15).** `package.list|install|enable|disable|uninstall`; the actor is `uid:<peer uid>` read from the socket (not on the wire). `list` returns at most 50 packages (default 20) and is truncated to fit a 64 KiB frame (the cursor is the last kept package id). `install` only accepts an absolute `path` ≤ 1024 bytes on dev/test (stable: `package_install_disabled`, checked before looking at the path). Errors: one fixed sentence per `package_error::*` code, never copying the `Display` of `InstallError`/`PortError` (they may contain package-relative paths or OS text). `enable` has a `grant` (empty = keep the current grant). No `update`, `approve`, `reject`, `release` on the wire yet.
- **Package settings.** Keys are always `<publisher>.<name>.<manifest key>`, built by the host, so a package **cannot** declare keys outside its namespace; `SettingDecl::validate` also checks `OwnerMismatch`. Mapping: `integer` to `Int{min,max}`, `boolean` to `Bool`, `text` to `Text{min_chars:0, max_chars:max_len}` (the manifest's `max_len` counts bytes, `max_chars` counts characters: longer defaults are refused by the manifest first); scope `[User]`, `DeviceOnly`, `Normal`, `Override`, not locked; `restart` to `SessionRestart` (stored, returns `not_applied`). Registration is **all or nothing** (one broken declaration means the package declares nothing, with a warning log, and the package still runs). Registered on `enable` and, at startup, for every `enabled` package (reading the manifest from the hashed directory with `read_manifest`, without rehashing). **Removing or disabling a package drops its declarations from the registry but keeps stored values (orphaned): `settings.get_effective` then returns `setting_unknown`; enabling or reinstalling the package brings the old values back.** `approve`/updates are not on the wire yet, so re-registration after updates is not needed yet.
- **Authority over the wire** is a same-uid peer (as in section 4); the remote model is still left to M5.
- **`EMZA_MOCK_SCENARIO`** leaves the production allowlist (`ALLOWED_ENV`); it only passes through `allowlisted_for(true, ..)` when the channel is dev/test (`DEV_TEST_ENV`). The mock reads it as the default scenario (the `--scenario` flag wins; otherwise `usage`), so the daemon no longer has any `usage` or `mock` string in the selection path (the G10 scan test).
- **Not done / Unknown.** `launch_spec` to `exec` still has a TOCTOU window against same-uid processes (no sandbox, ADR-0008). The daemon does not call `report_provider_failure/success` yet, so quarantine is not triggered from the runtime. `SpawnSpec` has no working directory yet (`LaunchSpec::dir` unused). The `retired` directory of user packages has no GC yet.

### 5. Work left for later steps
| Step | Work |
|---|---|
| R2-42 | tables `package`, `package_version`, `package_grant`, `package_pin`; the `PackageRegistry` port; CAS by `version`; audit; migration v9 |
| R2-43 | staging, install, enable/disable, update, remove, quarantine, cleanup of half-finished staging |
| R2-44 | the daemon chooses the provider by package on dev/test; the `package.*` wire; seeding the `emza/mock-provider` package; registering package settings; removing `EMZA_MOCK_SCENARIO` from the production allowlist (**done**, see section 4a) |
| R2-45 | security tests SEC-P-01 to P-12 |

## Consequences
- `plugin-host` gains two dependencies: `toml` 0.9.8 (with `display`/`preserve_order` off) and `semver` 1.0.28, recorded in the `deps external` block of `dependency-graph.md`. `sha2` for `plugin-host` is not added yet: only staging (R2-43) needs it.
- Manifest v1 has two more fields than the original plan: `provider_name` (the `hello.provider` mapping) and `manifest_version` (the evolution path).
- `docs/engineering/plugin-conventions.md` is satisfied: canonical `<publisher>/<name>` ids, settings namespaced by id, no silent deletion of user data.

## Unknown (no claims)
- **Preventing plugins from reading the DB directly:** cannot be blocked for same-uid processes without a sandbox. Unknown.
- **Quarantine threshold, file count and file size ceilings:** PROVISIONAL, no measurements.
- **TOML parser behaviour on deeply nested or very large input within the 64 KiB limit:** not checked with a dirty-case table; done in the test phase (R2-41).
- **Signing key management, revocation, typosquatting (T16):** M10-01.
