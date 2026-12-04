# ADR-0003: OS sandbox, headless keychain, and browser on macOS/Linux

- **Status:** proposed · needs-POC — before M3: `P04.real`, `P08`, `P16`; remote portion (`ADR-0003.remote`) before M5: `P11.remote` (evidence nodes as defined in `dependency-graph.md` §2.4)
- **Owner:** Security · Co-reviewer: TL
- **Sources:** decisions.md (open ADR #3), R11, `docs/architecture/security.md`, `cluster.md`, `security-observability.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closes before M3 (running a real provider on the user's machine), pending real results from `P04.real`, `P08`, and `P16`. The M1 `P04` run only used an Emza test secret and did not log in to a provider account, so it is insufficient. Also blocks M6 (terminal, MCP gateway). `ADR-0003.remote` closes before M5 with `P11.remote` (2 real Mac Minis). `BLOCKED-USER` and `PROVISIONAL-mock` do not close the ADR (graph §2.1, F10)

## Context
The tool gateway alone is insufficient. OS isolation (filesystem/network/env/process identity) and a credential broker are required. If isolation is unavailable, **disable sensitive capabilities** and report the sandbox as unavailable. The node runs headless (launchd/systemd), but the provider CLI needs keychain/OAuth and may need a browser profile.

Upstream findings (documentation reviewed, behavior unverified):
- The Claude Code sandbox uses Seatbelt on macOS and `bubblewrap` + `socat` on Linux/WSL2. It only applies to Bash/PowerShell/Monitor commands and their child processes. Network traffic goes through a proxy that checks domains. It has an "unsandboxed retry escape hatch" (Claude can request to run a command outside the sandbox) and an unsandboxed mode. → The provider sandbox is **not** Emza's security boundary and serves only as defense in depth.
- Codex has the `codex sandbox` subcommand and `permissionProfile/list` method. Their exact semantics are **UNKNOWN**.
- Rune `Credentials::system()` uses macOS Keychain / Linux Secret Service. When running headless, Rune switches to an in-memory store (for the UI app only, not the node).
- `sandbox-exec` (Seatbelt) is **DEPRECATED** according to `man sandbox-exec`, but on macOS 27.0 build 26A428 it can still run a `(deny default)` profile with sufficient baseline permissions for dyld (see "POC evidence / risks"). Continued operation in later macOS versions is **UNKNOWN**.
- Whether Keychain is accessible from a LaunchDaemon (without a user session) is **UNKNOWN** → P04/P11.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Rely on the provider's built-in sandbox | No implementation effort | Has an escape hatch, varies by provider, and does not cover plugins/MCP/browser |
| B | Emza wraps each worker process: Seatbelt profile (macOS) / bubblewrap+seccomp or Landlock (Linux), networking through Emza's egress proxy, environment allowlist, credential broker | Uniform, provider-agnostic boundary that can cover plugins | Requires writing and verifying profiles in-house. Seatbelt may lack documentation |
| C | Separate macOS user for each worker/account + filesystem ACLs | Strong keychain and file isolation | Operational complexity, requires admin privileges at setup |
| D | VM/container per worker (Apple Virtualization/Lima, Docker on Linux) | Strongest isolation | RAM and startup overhead, difficult keychain and GUI browser integration, cost |
| E | Disable capabilities when isolation is unavailable | Always safe | Reduced functionality |

## Trade-offs
B is a reasonable MVP default with one boundary that P08 can validate. Add C if P04 finds that accounts share a keychain. Reserve D for highly untrusted workloads (post-MVP). E is always the required fallback.

## Proposed decision
1. **B** is the primary boundary, **E** is the required fallback, and A serves only as defense in depth. Enable C if P04 proves it necessary.
2. Workers can reach the network only through Emza's egress gateway (policy-based allowlist). The OS must block direct access through `curl`, subprocesses, and MCP, beyond any command denylist.
3. Inject secrets solely through the credential broker to the specific authorized tool. Keep them out of argv, logs, and context.
4. Run nodes that need the keychain or browser as LaunchAgents in a logged-in user session (not as LaunchDaemons) until P04/P11 proves otherwise. Document the deployment requirement that a user must be logged in to the machine.
5. Browser: use a separate profile per account/project and control it via CDP/WebDriver. Do not reuse personal profiles. Document headless capabilities based on P16.

## Consequences
Requires sandbox libraries or bindings for each OS (candidates are recorded by M0-T04 and have yet to be pinned). The threat model (M0-T03) maps shell bypass, symlink, and direct MCP threats to P08. The UI capability matrix must show "sandbox: verified / unavailable" per node.

## POCs required for closure
- **P08**: from within the worker sandbox, try sending Slack messages through MCP, `curl`, a subprocess, and the browser, and try reading files from another project or secrets → all attempts must be blocked. Record any bypass.
- **P04.real** (requires `USER-accounts-spend`): verify separate keychain/OAuth for two provider accounts and headless login. `P04` in M1 only checks Keychain/LaunchAgent with an Emza test secret.
- **P11.remote** (requires `USER-hardware-p11`): run the node under launchd/systemd on real Mac Minis and establish the user session requirements. *Part of `ADR-0003.remote` and blocks M5 only, not M3. Local `P11` (1 machine) in M1 is not evidence for this ADR.*
- **P16**: separate browser profiles and headless limitations.

## POC evidence / risks (M1, updated 2026-12-01)
Status remains **proposed · needs-POC**. The following evidence and proposals leave the proposed decision open. The PO decides the items at the end.

### P08 finding (Security, `docs/poc/results/P08.md`, "Overall conclusion," section 0, and "Not yet verified")
On a MacBook Pro M4 running macOS 27.0 build 26A428, every `sandbox-exec` profile starting with `(deny default)` that P08 tried aborted with `SIGABRT` (exit 134), even with `/bin/echo`. Only the `(allow default)` + `(deny …)` configuration ran. In that configuration, network access, subprocesses, and reads outside the project were all blocked. MCP was blocked at the application gateway. P08 concluded that comprehensive default-deny with `sandbox-exec` was infeasible on this build. Browser allowlisting was BLOCKED, and structured audit was PARTIAL.

### TL retest (TL, 2026-12-01 ~14:50 +07, same machine and build, scratch directory under `/private/tmp`, no machine configuration changes)
**The "infeasible" conclusion could not be reproduced.** Exit 134 occurred because the profile blocked reads of the root inode `/` itself. dyld needs to read `/` before exec, and blocking it kills the process before `main`. Adding only `(allow file-read* (literal "/"))` to `poc/P08-sandbox/profiles/deny-default.sb` yielded exit 0.

| Case | Profile / command | Exit | Meaning |
|---|---|---:|---|
| Q1 | Original P08 `deny-default.sb`, run `/bin/echo` | 134 | Reproduces the finding |
| Q2 | `deny-default.sb` + `(literal "/")` | 0 | Root cause |
| M3 / M1 | `(deny default)` + read access to `/usr/lib`, `/System`, `/bin/echo`, without / with `(literal "/")` | 134 / 0 | Bisect |
| N2 | Narrow profile below, `cat` a file in an allowed directory | 0 | Positive control |
| N3 | `cat` a file outside the allowed directory | 1 | "Operation not permitted" |
| N4 | `curl https://example.com` | 6 | Could not resolve. `(allow default)` control: `http_code=200`, exit 0 |
| N5 | exec `/usr/bin/whoami` (outside the exec allowlist) | 71 | `execvp() … Operation not permitted` |
| N5b | `bash` (allowed) spawns `whoami` | child 126 | Subprocess outside the allowlist was blocked |
| N6 | Write a file to a read-only directory | 1 | Writes blocked by default |
| N1 | Run `echo` 3 times | 0, 0, 0 | No flakiness |
| C1–C3 | `codex sandbox -- …` (Codex CLI 0.167.0, Codex policy starts with `(deny default)`): echo / curl / write to `/Users/Shared` | 0 / 6 / 1 | The provider's default-deny sandbox works on this build |

Narrow profile used below, with `S` = realpath of the scratch directory. Seatbelt matches real paths, so `/tmp` must be written as `/private/tmp`. Command: `sandbox-exec -f narrow-deny-default.sb /bin/cat "$S/allowed/a.txt"`.
```scheme
(version 1)(deny default)
(allow process-exec (literal "/bin/cat") (literal "/bin/echo") (literal "/bin/bash") (literal "/usr/bin/curl"))
(allow process-fork)(allow sysctl-read)(allow file-read-metadata)
(allow file-read* (literal "/") (subpath "/usr/lib") (subpath "/System") (subpath "/private/etc/ssl")
  (literal "/bin/cat") (literal "/bin/echo") (literal "/bin/bash") (literal "/usr/bin/curl")
  (literal "/dev/null") (subpath "<S>/allowed"))
(allow file-write-data (literal "/dev/null"))
```

Upstream sources report the same cause (checked 2026-12-01):
- `anthropics/sandbox-runtime` is the sandbox runtime written for Claude Code (the old `anthropic-experimental/sandbox-runtime` repo redirects here). File `src/sandbox/macos-sandbox-utils.ts` at commit `3a2954dc8a` (2026-10-16):
  - The profile starts with `(deny default (with message …))`.
  - A comment says blocking the root inode causes "dyld aborts before exec", so the profile always re-allows `(literal "/")` (PR #190 "fix: allow filesystem root traversal when denyRead includes '/'").
  - README: reads are allowed by default, with sensitive areas denied. Writes and network access are denied by default.
  - https://github.com/anthropics/sandbox-runtime/blob/main/src/sandbox/macos-sandbox-utils.ts
- `openai/codex`, file `codex-rs/sandboxing/src/seatbelt_base_policy.sbpl` (latest commit `696b4502df`, 2026-08-21): `(deny default)`, "start with closed-by-default", based on Chromium's sandbox policy. `seatbelt.rs` hardcodes `/usr/bin/sandbox-exec`. https://github.com/openai/codex/blob/main/codex-rs/sandboxing/src/seatbelt_base_policy.sbpl

### Implications for the default-deny model
1. **Exec, writes, and network access** can run under default-deny with Seatbelt on this build. Option B remains a candidate. For **IPC/mach**, the narrow profile does not grant `mach-lookup`, but there has been no dedicated IPC blocking test, so this remains unverified.
2. **Read access is hard to narrow.** Processes need to read `/`, dylibs, the dyld cache under `/System` (including the cryptex at `/System/Volumes/Preboot/Cryptexes`), and configuration files (for example `/private/etc/ssl` for curl/libressl). The two upstream projects use either broad reads with sensitive areas denied (srt) or readable roots (Codex). Emza must choose between:
   - A narrow read allowlist: safer, but likely to break when a provider CLI needs additional files.
   - Broad reads with a denylist: the denylist must include Emza's data directory and DB, other projects, `~/.ssh`, and keychain files.

   Decide in P08 round 2 using a real provider CLI.
3. **Remaining risk.** `sandbox-exec` and SBPL are deprecated and lack official documentation. `man sandbox-exec` recommends moving to App Sandbox. A later macOS version may change the behavior.
   - Mitigation: run default-deny smoke tests (cases N1–N6) at node startup and on every macOS version change.
   - Fail → set the sandbox capability to `unavailable` and disable sensitive capabilities (E). **Do not automatically fall back to `(allow default)`.**
4. **Sandbox adapter considerations:**
   - Profile paths must be real paths.
   - Denying `/` kills dyld.
   - Denials do not produce structured stderr (P08 §0). Auditing requires `(with message …)` and reading the unified log. This is P08's PARTIAL item.

### macOS alternatives (sources checked 2026-12-01, only B1/B2 have been tried)
| # | Option | Fit for Emza workers | Cost / risk | Source |
|---|---|---|---|---|
| B1 | Seatbelt `(deny default)` with the correct baseline (proposed) | Yes, ran on 26A428 (table above) | Deprecated, SBPL is undocumented, requires smoke testing per OS version | TL rerun above; srt; Codex |
| B2 | Seatbelt `(allow default)` + denylist (P08 configuration) | Yes | Default-permit: a missing rule allows access and violates the threat model's least-privilege principle. Use only as a degraded mode with documented residual risk. In that mode it must not be called a default-deny sandbox | `P08.md` |
| F | App Sandbox: entitlement `com.apple.security.app-sandbox`; helper/child inherits via `com.apple.security.inherit` | Suitable for the Emza.app process when distributed. Unsuitable for dynamic per-project/worker policy: entitlements are fixed at signing and do not provide a domain allowlist. Whether the provider CLI works in the inherited sandbox is **UNKNOWN** | Requires code signing and provisioning. `com.apple.security.get-task-allow` conflicts with `inherit` | https://developer.apple.com/documentation/security/app-sandbox · https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app · `man sandbox-exec` |
| G | Endpoint Security (AUTH event for exec/open) | Blocks exec/open system-wide according to policy | The `com.apple.developer.endpoint-security.client` entitlement must be requested from Apple. Requires user-granted Full Disk Access (TCC) and a system extension. No network coverage | https://developer.apple.com/documentation/endpointsecurity · https://developer.apple.com/documentation/endpointsecurity/es_new_client(_:_:) |
| H | Network Extension content filter | Filters egress by content/domain, supplementing the egress gateway | Entitlement, system extension, user approval | https://developer.apple.com/documentation/networkextension/content-filter-providers |
| D′ | VM/container: Apple `container` 1.7.1 (2026-11-06) runs Linux containers as lightweight VMs and requires Apple silicon and macOS 26+. The dev machine qualifies. **Installation and testing are pending** | Strongest isolation | Linux guest: no macOS keychain or browser, RAM overhead, and the provider CLI must run on Linux | https://github.com/apple/container (README "Requirements") |
| GW | Application gateway + audit (P08 item 1 PASS) | Always required and **cannot** replace OS isolation | — | `P08.md` item 1 |

### Proposals for the PO's decision (no change to the decision)
1. **Reclassify the P08 finding:** change "default-deny infeasible" to "the P08 profile lacked baseline permissions, and default-deny is feasible on 26A428 (TL rerun)". Security reruns P08 §0 and items 2–4 under `(deny default)` with the correct baseline, then updates `P08.md` (Security's file). Default: proceed.
2. **Keep B (= B1) as the primary boundary and E as the mandatory fallback. B2 is excluded from the default.** If a macOS release breaks B1, use E until there is a new ADR. Enable B2 only if the user accepts the residual risk.
3. **F, G, H, D′:**
   - F (App Sandbox) goes into a later packaging/distribution ADR and does not replace B for workers.
   - Defer G/H to post-MVP.
   - Reserve D′ for untrusted workloads as in Trade-offs above, with a separate POC required.
4. **Default-deny smoke tests** are mandatory for the sandbox adapter and run at node startup.

Closure of this ADR is still blocked by browser allowlisting (P08 item 5 / P16), structured audit, the read policy with a real provider CLI, `P04.real`, and `P16`. Linux (bubblewrap/seccomp/Landlock) remains unverified.

## Evidence (checked 2026-12-01)
- https://code.claude.com/docs/en/sandboxing.md — Seatbelt (macOS), bubblewrap/socat (Linux), scope, escape hatch, and unsandboxed mode.
- Local `codex --help` (0.167.0) — `sandbox` subcommand. The app-server schema has `permissionProfile/list`.
- https://github.com/anomalyco/rune/blob/dev/crates/rune/README.md — "Keeping secrets" section.
