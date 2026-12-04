# ADR-0009: Optional web runtime for HTML/React/Mermaid artifacts

- **Status:** proposed (MVP part: no web runtime) · deferred (M9-04 part) · needs-POC (P01 for the MVP; a new POC for M9)
- **Owner:** TL · **User approval required** if a web runtime is introduced (adds a web stack)
- **Sources:** decisions.md (open ADR #9), R01 ("an optional web runtime still needs a decision"), `composer-workbench.md`, `architecture-rules.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** close the MVP portion before M6 (basic viewer) and the full decision before M9

## Context
The MVP only needs a basic Markdown/code/image/diff viewer. HTML/React/Mermaid compatibility is an optional isolated Web Runtime; the native core does not change. `architecture-rules.md`: Node/Electron/a web runtime are not required; a JS artifact runtime needs its own ADR.

Upstream: the Rune workspace has a `rune-mermaid` crate (seen in the `crates/` listing at rev `dev` on 2026-12-01), but the crate README does not exist (HTTP 404) → actual capability is **UNKNOWN**.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | No web runtime in the MVP; native Mermaid if P01 confirms it, otherwise show the source | Matches R01; no added attack surface | Cannot render HTML/React artifacts |
| B | System WebView (WKWebView) in a separate, sandboxed process with no host privileges | High HTML compatibility | Adds a web stack; complex IPC/security |
| C | Embed a dedicated JS/HTML engine | High control | Very heavy |

## Trade-offs
A keeps the MVP small and safe. B is a reasonable candidate for M9 and requires user approval because it would significantly change the stack.

## Proposed decision
1. **MVP: A.** No web runtime. Native MVP viewer (Markdown, code, image, diff). Native Mermaid is a nice-to-have if P01 finds `rune-mermaid` usable.
2. **M9:** evaluate B in an isolated process (no DB/secret access, only through a scoped artifact SDK), write a follow-up ADR and ask the user for approval.

## Consequences
The basic artifact contract in the core does not depend on the web. HTML/React artifacts in the MVP are shown as source + export.

## POC to close
- MVP part: **P01** (try `rune-mermaid` and the native viewer).
- M9 part: a proposed new POC **P17 — web runtime isolation** (not yet added to `docs/poc/plan.md`; needs PO/QA approval when planning M9).
