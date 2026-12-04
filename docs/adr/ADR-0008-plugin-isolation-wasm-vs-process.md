# ADR-0008: Plugin isolation — WASM or a separate process

- **Status:** proposed · needs-POC (P13; the sandbox part of P08)
- **Owner:** TL · proposed POC executor: Dev-2 (Backend) · Security review: Security
- **Sources:** decisions.md (open ADR #8), R10, `plugins-settings.md`, `plugin-conventions.md`, `security.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** closed before M2-08 (package registry, SDK contract) and M3 (provider plugins running for real)

## Context
Plugin-first; first-party plugins use the same SDK. Forbidden: direct DB access, exporting secrets, loading arbitrary native dynamic libraries, unrestricted shells. Candidates: an isolated process or WASM/WIT; avoid the Rust dynamic ABI. Provider plugins (Claude Code, Codex) must spawn external CLIs and keep long-lived processes (ADR-0002).

A concrete WASM runtime (e.g. wasmtime) and its level of component model support: **upstream not checked this time → UNKNOWN**.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Separate process speaking a versioned SDK protocol over stdio/UDS, running in an OS sandbox (ADR-0003) | Can spawn CLIs; natural crash isolation; any language | Process overhead; needs an OS sandbox per plugin |
| B | WASM component (WIT) running in-process | Good memory isolation, fast startup, capability-based | Cannot spawn processes/PTYs unless the host provides a shim; tooling not checked |
| C | Native dylib | Fast | Forbidden by the standards (unstable ABI, no isolation) |
| D | Declarative resources only | Safest | Not enough for providers/integrations |

## Trade-offs
Providers and integrations need processes/network → A fits. B is good for pure-compute plugins/small viewers but is not needed in the MVP. D is always used for skills/bots/teams/themes/templates.

## Proposed decision
1. Three tiers: **declarative** (skill, bot, team, workflow, theme, template, knowledge, policy, layout) — no code; **process plugin** (provider, integration, infrastructure, MCP bridge) — separate process + OS sandbox + granted capabilities; **WASM** — reserved for post-MVP (M9+) for viewers/mini apps, with its own ADR.
2. Plugin IPC: framed messages with an SDK version, size limits, deadlines, health checks, quarantine on crash/timeout.
3. Plugins never receive a DB handle; all data access goes through the host API with ACLs.

## Consequences
The MVP SDK = the process protocol + the `emza.toml` manifest. The mock provider (M2) goes through the same contract to test plugin-host. Cost: each provider session is one process (counted by the resource governor).

## POC to close
- **P13**: install a local plugin, dynamic settings, scoped tools, crash isolation, timeout/quarantine.
- **P08**: a sandboxed plugin process is blocked from network/files outside its grant.

## POC evidence / risks (M1, updated 2026-12-01)
Status stays **proposed · needs-POC**: P13 has no result yet.
- **P08** (Security, `docs/poc/results/P08.md`) and the TL's recheck (see the POC evidence and risks section of ADR-0003):
  - P08 recorded `(deny default)` aborting with exit 134 on macOS 27.0 (26A428). The TL found the cause: the profile lacked `(allow file-read* (literal "/"))`.
  - With the right baseline, a process inside Seatbelt `(deny default)` runs; network, exec outside the allowlist, reading files outside the grant and writing files are all blocked.
  - A profile without the baseline causes the plugin to terminate at startup (fail-closed), without bypassing the sandbox.
  - Proposed decision #1 (process plugin + OS sandbox) is unchanged.
- **Broad read risk** (ADR-0003, consequence 2): a plugin's read grant must be generated from approved capabilities (project root, the plugin's own data dir) and never include Emza's DB/vault directories. Together with #3 (no DB handle), these are the two enforcement layers of the "plugins do not access the DB" rule. The sandbox layer blocking DB file reads is **not checked yet**, moved to P13 / P08 round 2.
- **P14** (Dev-4, `docs/poc/results/P14.md`): a raw `MATCH` on the FTS table returned 60 rows from another vault; isolation only holds through the `search()` gateway. So a plugin able to read the DB file would break vault scope, reinforcing #3.
- **Fallback:** on macOS versions where Seatbelt is unusable, disable process plugins with network/file capabilities (E in ADR-0003). Declarative plugins still run.
