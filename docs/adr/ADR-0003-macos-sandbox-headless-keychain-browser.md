# ADR-0003: OS sandbox, headless keychain and browser on macOS/Linux

- **Status:** proposed · needs-POC — before M3: `P04.real`, `P08`, `P16`; the remote part (`ADR-0003.remote`) before M5: `P11.remote` (node evidence per `dependency-graph.md` §2.4)
- **Owner:** Security · Co-review: TL
- **Sources:** decisions.md (open ADR #3), R11, `docs/architecture/security.md`, `cluster.md`, `security-observability.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closed before M3 (running real providers on the user's machine), needs real `P04.real`, `P08`, `P16` results. The M1 `P04` run only uses an Emza test secret without logging into a provider account, so it is not enough. Also blocks M6 (terminal, MCP gateway). `ADR-0003.remote` closes before M5 with `P11.remote` (2 real Mac Minis). `BLOCKED-USER` and `PROVISIONAL-mock` do not close the ADR (graph §2.1, F10)

## Context
A tool gateway alone is not enough: OS isolation (filesystem/network/env/process identity) and a credential broker are required. If isolation is unavailable, **sensitive capabilities are turned off**, never claiming a sandbox. Nodes run headless (launchd/systemd) but provider CLIs need the keychain/OAuth and may need a browser profile.

Upstream facts (from docs, not checked in practice):
- Claude Code's sandbox uses Seatbelt on macOS, `bubblewrap` + `socat` on Linux/WSL2; it only applies to Bash/PowerShell/Monitor commands and child processes; network goes through a domain-checking proxy. There is an "unsandboxed retry escape hatch" (Claude can ask to run a command outside the sandbox) and an unsandboxed mode. → The provider's sandbox is **not** Emza's security boundary, only an additional defensive layer.
- Codex has a `codex sandbox` subcommand and a `permissionProfile/list` method; their exact semantics are **UNKNOWN**.
- Rune `Credentials::system()` uses the macOS Keychain / Linux Secret Service; when headless Rune switches to an in-memory store (applies only to the UI app, not to nodes).
- `sandbox-exec` (Seatbelt) is **DEPRECATED** per `man sandbox-exec`, but on macOS 27.0 build 26A428 it still runs a `(deny default)` profile when the profile grants enough baseline permissions for dyld (see "POC evidence / risks"). Whether it keeps working in later macOS versions: **UNKNOWN**.
- Whether the Keychain is reachable from a LaunchDaemon (no user session): **UNKNOWN** → P04/P11.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Rely on the provider's built-in sandbox | No effort | Has escape hatches; differs between providers; does not cover plugins/MCP/browsers |
| B | Emza wraps each worker process: a Seatbelt profile (macOS) / bubblewrap+seccomp or Landlock (Linux), network through Emza's egress proxy, env allowlist, credential broker | A uniform, provider-agnostic boundary that also applies to plugins | Profiles must be written/checked by us; Seatbelt may lack documentation |
| C | Separate macOS users per worker/account + filesystem ACLs | Strong keychain and file isolation | Complex operations; needs admin rights at setup |
| D | A VM/container per worker (Apple Virtualization/Lima, Docker on Linux) | Strongest isolation | Heavy on RAM/startup; keychain/GUI browsers are hard; cost |
| E | Turn capabilities off when isolation is unavailable | Always safe | Fewer features |

## Trade-offs
B is the sensible MVP default: a single boundary, measurable in P08. C is added when P04 shows the keychain is shared between accounts. D is reserved for highly untrusted workloads (post-MVP). E is always the mandatory fallback.

## Proposed decision
1. **B** is the main boundary, **E** the mandatory fallback; A is only defense in depth. C is enabled when P04 proves it is needed.
2. Worker network only leaves through Emza's egress gateway (policy allowlist); `curl`, subprocesses and direct MCP must be blocked by the OS, not just by a command blacklist.
3. Secrets are only injected through the credential broker for the specific authorised tool; never via argv/logs/context.
4. Nodes needing the keychain/browser run as a LaunchAgent in a logged-in user session (not a LaunchDaemon) until P04/P11 prove otherwise; the "the machine must have a logged-in user" requirement is stated in the deployment docs.
5. Browsers: a separate profile per account/project, driven through CDP/WebDriver; personal profiles are never reused; headless capability recorded per P16.

## Consequences
A sandbox library/binding per OS is needed (candidates recorded by M0-T04, not pinned). The threat model (M0-T03) maps the shell bypass, symlink and direct MCP threats to P08. The UI capability matrix must show "sandbox: verified / unavailable" per node.

## POC to close
- **P08**: from inside the worker sandbox, try sending to Slack via MCP, `curl`, subprocesses, a browser; reading another project's files/secrets → all must be blocked; record any bypass.
- **P04.real** (needs `USER-accounts-spend`): keychain/OAuth of two provider accounts do not mix; headless login. The M1 `P04` only checks Keychain/LaunchAgent with an Emza test secret.
- **P11.remote** (needs `USER-hardware-p11`): nodes running launchd/systemd on real Mac Minis, establishing the user session requirement. *Part of `ADR-0003.remote`: only blocks M5, not M3. The local `P11` (1 machine) in M1 is not evidence for this ADR.*
- **P16**: separate browser profiles, headless limits.

## POC evidence / risks (M1, updated 2026-12-01)
Status stays **proposed · needs-POC**. What follows is evidence and proposals, the proposed decision is unchanged; the PO settles the items at the end.

### P08 finding (Security, `docs/poc/results/P08.md` "Overall conclusion", section 0, "Not verified")
On a MacBook Pro M4, macOS 27.0 build 26A428, every `sandbox-exec` profile starting with `(deny default)` that P08 tried aborted with `SIGABRT` (exit 134), even `/bin/echo`. Only the `(allow default)` + `(deny …)` form ran. In that form, network, subprocesses and reading files outside the project were all blocked; MCP was blocked at the application gateway. P08 concluded that comprehensive default-deny with `sandbox-exec` is not feasible on this build. The browser whitelist item is BLOCKED, structured audit PARTIAL.

### TL recheck (TL, 2026-12-01 ~14:50 +07, same machine and build, scratch directory in `/private/tmp`, no machine configuration changed)
**The "not feasible" conclusion could not be reproduced.** Exit 134 happens because the profile blocks reading the root inode `/` itself: dyld needs to read `/` before exec, is blocked, so the process dies before `main`. Adding `(allow file-read* (literal "/"))` to `poc/P08-sandbox/profiles/deny-default.sb` is enough to get exit 0.

| Case | Profile / command | Exit | Meaning |
|---|---|---:|---|
| Q1 | P08's `deny-default.sb`, unchanged, running `/bin/echo` | 134 | Reproduces the finding exactly |
| Q2 | `deny-default.sb` + `(literal "/")` | 0 | Root cause |
| M3 / M1 | `(deny default)` + read `/usr/lib`, `/System`, `/bin/echo`; without / with `(literal "/")` | 134 / 0 | Bisect |
| N2 | The narrow profile below, `cat` a file in the allowed directory | 0 | Positive control |
| N3 | `cat` a file outside the allowed directory | 1 | "Operation not permitted" |
| N4 | `curl https://example.com` | 6 | Cannot resolve. Control with `(allow default)`: `http_code=200`, exit 0 |
| N5 | exec `/usr/bin/whoami` (outside the exec allowlist) | 71 | `execvp() … Operation not permitted` |
| N5b | `bash` (allowed) spawning `whoami` | child 126 | Subprocesses outside the allowlist are blocked |
| N6 | Writing a file into a read-only directory | 1 | Writes blocked by default |
| N1 | `echo` repeated 3 times | 0, 0, 0 | Not flaky |
| C1–C3 | `codex sandbox -- …` (Codex CLI 0.167.0; Codex's policy starts with `(deny default)`): echo / curl / write `/Users/Shared` | 0 / 6 / 1 | The provider's default-deny sandbox runs on this build |

The narrow profile used; `S` = the scratch directory's realpath. Seatbelt matches real paths, so `/tmp` must be written as `/private/tmp`. Command: `sandbox-exec -f narrow-deny-default.sb /bin/cat "$S/allowed/a.txt"`.
```scheme
(version 1)(deny default)
(allow process-exec (literal "/bin/cat") (literal "/bin/echo") (literal "/bin/bash") (literal "/usr/bin/curl"))
(allow process-fork)(allow sysctl-read)(allow file-read-metadata)
(allow file-read* (literal "/") (subpath "/usr/lib") (subpath "/System") (subpath "/private/etc/ssl")
  (literal "/bin/cat") (literal "/bin/echo") (literal "/bin/bash") (literal "/usr/bin/curl")
  (literal "/dev/null") (subpath "<S>/allowed"))
(allow file-write-data (literal "/dev/null"))
```

Upstream records the same cause (checked 2026-12-01):
- `anthropics/sandbox-runtime` is the sandbox runtime written for Claude Code (the old `anthropic-experimental/sandbox-runtime` repo redirects here). File `src/sandbox/macos-sandbox-utils.ts` at commit `3a2954dc8a` (2026-10-16):
  - the profile starts with `(deny default (with message …))`;
  - a comment says: blocking the root inode means "dyld aborts before exec", so `(literal "/")` is always re-allowed (PR #190 "fix: allow filesystem root traversal when denyRead includes '/'").
  - README: reads allowed by default then sensitive areas denied; writes and network denied by default.
  - https://github.com/anthropics/sandbox-runtime/blob/main/src/sandbox/macos-sandbox-utils.ts
- `openai/codex`, file `codex-rs/sandboxing/src/seatbelt_base_policy.sbpl` (latest commit `696b4502df`, 2026-08-21): `(deny default)` "start with closed-by-default", based on Chromium's sandbox policy. `seatbelt.rs` hardcodes the path `/usr/bin/sandbox-exec`. https://github.com/openai/codex/blob/main/codex-rs/sandboxing/src/seatbelt_base_policy.sbpl

### Consequences for the default-deny model
1. **Exec, write, network** can run default-deny with Seatbelt on this build. Option B remains a candidate. As for **IPC/mach**: the narrow profile does not grant `mach-lookup`, but there is no dedicated IPC-blocking test case yet, so it is unchecked.
2. **Reads are hard to narrow.** Processes need to read `/`, dylibs, the dyld cache in `/System` (including the `/System/Volumes/Preboot/Cryptexes` cryptex) and configuration files (e.g. `/private/etc/ssl` for curl/libressl). Both upstreams chose "broad reads + deny secret areas" (srt) or readable roots (Codex). Emza must choose between:
   - a narrow read allowlist: safer, but fragile when a provider CLI needs more files;
   - broad reads minus a deny-list: the deny-list must include Emza's data directory and DB, other projects, `~/.ssh`, keychain files.

   Settled in P08 round 2 with real provider CLIs.
3. **Residual risk.** `sandbox-exec` and SBPL are deprecated and officially undocumented; `man sandbox-exec` recommends moving to App Sandbox. A later macOS release may change the behaviour.
   - Mitigation: a default-deny smoke test (cases N1–N6) runs at node startup and on every macOS version change.
   - Failure → sandbox capability = `unavailable`, sensitive capabilities turned off (E). **Never silently fall back to `(allow default)`.**
4. **Gotchas for the sandbox adapter:**
   - paths in the profile must be realpaths;
   - denying `/` kills dyld;
   - denials are not printed to stderr in a structured way (P08 §0). Auditing needs `(with message …)` plus reading the unified log; this is P08's PARTIAL point.

### Alternatives on macOS (sources checked 2026-12-01; except B1/B2, none has been tried)
| # | Option | Fit for Emza workers | Cost / risk | Sources |
|---|---|---|---|---|
| B1 | Seatbelt `(deny default)` with the correct baseline (proposed) | Yes, ran on 26A428 (table above) | Deprecated, SBPL undocumented; needs a smoke test per OS version | TL re-run above; srt; Codex |
| B2 | Seatbelt `(allow default)` + deny-list (the form P08 used) | Yes | Default-permit: one missing rule is a leak; contradicts the threat model's least privilege. Only as a degraded mode with recorded residual risk; it must not then be called a default-deny sandbox | `P08.md` |
| F | App Sandbox: the `com.apple.security.app-sandbox` entitlement; helpers/children inherit through `com.apple.security.inherit` | Suits the Emza.app process when distributed. Does not suit dynamic per-project/worker policy: entitlements are fixed at signing, no domain allowlist. Whether provider CLIs run inside an inherited sandbox: **UNKNOWN** | Needs code signing and provisioning; `com.apple.security.get-task-allow` conflicts with `inherit` | https://developer.apple.com/documentation/security/app-sandbox · https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app · `man sandbox-exec` |
| G | Endpoint Security (AUTH events for exec/open) | Blocks exec/open by policy, system-wide | The `com.apple.developer.endpoint-security.client` entitlement must be requested from Apple; the user grants Full Disk Access (TCC); needs a system extension; does not cover network | https://developer.apple.com/documentation/endpointsecurity · https://developer.apple.com/documentation/endpointsecurity/es_new_client(_:_:) |
| H | Network Extension content filter | Filters egress by content/domain, complementing the egress gateway | Entitlement, system extension, user approval | https://developer.apple.com/documentation/networkextension/content-filter-providers |
| D′ | VM/container: Apple `container` 1.7.1 (2026-11-06) runs Linux containers as lightweight VMs; needs Apple silicon and macOS 26+. The dev machine qualifies, **not installed, not tried** | Strongest isolation | Linux guest: no macOS keychain or browser; RAM cost; provider CLIs must run in Linux | https://github.com/apple/container (README "Requirements") |
| GW | Application gateway + audit (P08 section 1 PASS) | Always mandatory; does **not** replace OS isolation | — | `P08.md` section 1 |

### Proposals for the PO to settle (the decision is not changed unilaterally)
1. **Reclassify the P08 finding:** change "default-deny is not feasible" to "the P08 profile lacked baseline permissions; default-deny is feasible on 26A428 (TL re-run)". Security reruns P08 §0 and sections 2–4 under `(deny default)` with the correct baseline, then updates `P08.md` (Security's file). Default: do it.
2. **Keep B (= B1) as the main boundary, E as the mandatory fallback, B2 not as the default.** If a macOS release breaks B1, use E until a new ADR exists. B2 is only enabled when the user approves the residual risk.
3. **F, G, H, D′:**
   - F (App Sandbox) goes into a later packaging/distribution ADR and does not replace B for workers.
   - G/H are post-MVP.
   - D′ is reserved for untrusted workloads, as in Trade-offs above, and needs its own POC.
4. **The default-deny smoke test** is a mandatory sandbox adapter test, and runs at node startup.

Still blocking closure of this ADR: the browser whitelist (P08 section 5 / P16), structured audit, the read policy with real provider CLIs, `P04.real`, `P16`. Linux (bubblewrap/seccomp/Landlock) is unchecked.

## Evidence (checked 2026-12-01)
- https://code.claude.com/docs/en/sandboxing.md — Seatbelt (macOS), bubblewrap/socat (Linux), scope, escape hatch, unsandboxed mode.
- Local `codex --help` (0.167.0) — the `sandbox` subcommand; the app-server schema has `permissionProfile/list`.
- https://github.com/anomalyco/rune/blob/dev/crates/rune/README.md — the "Keeping secrets" section.
