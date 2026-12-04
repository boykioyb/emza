# ADR-0013: Cloud cost and provider account terms

- **Status:** proposed · needs-POC (`P04.real`, `P05.real`; the mock `P04`/`P05` runs in M1 are only PROVISIONAL) · **needs a user decision** (spending policy, use of real accounts, cloud budget) · needs legal review (account terms/pooling)
- **Owner:** Legal (Legal & Compliance) for the terms · TL for the technical part
- **Sources:** decisions.md (open ADR #13), R06, R08, `providers-context.md`, `cluster.md`, `security-observability.md`; audit CG-10, CG-13, Q2, Q4 (`runs/M0/audit-requirements.md`)
- **Date:** 2026-12-01 (M0-T02)
- **Gate:**
  - The strict policy applies from the first run of P02–P05 (M1, including mocks).
  - This ADR closes before **M3** with `P04.real`/`P05.real`, a hard USER edge (`dependency-graph.md` §2.1).
  - Cloud spend: before M12.

## Context
The spec proposes "subscription-only strict": check extra usage/credits/auto reload; fail closed if paid execution cannot be checked. There is an optional account pool/routing "with eligible account and terms". The cloud infrastructure plugin (M12) needs pre-approved spend, reconciles orphan billing, and never incurs cost on its own.

Upstream (see ADR-0002, checked 2026-12-01):
- Claude Code: in `-p` mode, `ANTHROPIC_API_KEY` in the env is always used if present → API billing may replace the subscription. `total_cost_usd` is a client-side estimate.
- Codex app-server (https://developers.openai.com/codex/app-server, checked 2026-12-01; local schema 0.167.0, details in ADR-0002) has 3 groups of quota-related operations. They must be separated because their risks differ:
  1. **Read quota**, no side effects: `account/rateLimits/read` (including the `rateLimitResetCredits` list), `account/usage/read`.
  2. **Consume an earned reset**: `account/rateLimitResetCredit/consume` uses a granted rate limit reset, which expires and is non-refundable.
  3. **Email the workspace owner**: `account/sendAddCreditsNudgeEmail` asks ChatGPT to email the owner when credits run out or a usage limit is hit, i.e. external contact on the user's behalf.
  - Upstream does **not** say groups 2 or 3 incur charges, but does not prove they do not either. Billing for these two groups: **UNKNOWN**.
- Anthropic/OpenAI terms of service on automating CLIs with a subscription, using multiple accounts and pooling: **not read/not legally reviewed → UNKNOWN**.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Strict subscription-only, fail closed: block every path that might be billed and cannot be verified | No surprise cost | May block valid workflows when a provider does not report quota clearly |
| B | Allow going over quota with a warning; the user bears it | Flexible | Cost risk; contradicts the "no unauthorized cost" principle |
| C | A capped spending budget granted by the user in advance | Balanced | Needs real cost measurement, while providers only give estimates |

## Proposed decision (awaiting the user)
1. **Default A** (agreed with audit Q4): fail closed.
   - **Env allowlist** for provider processes: remove `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, unless the account is configured as API-billed and the user has approved a budget.
   - **Method allowlist** for the Codex adapter, per pinned version. Group 1 (read quota) is allowed. Group 2 (consume an earned reset) and group 3 (email the workspace owner) are **denied by default**, because they have irreversible side effects: consuming a limited resource, or sending mail to someone else. The reason for denial is **not** that they are known to be billed.
   - New or unknown methods in an unchecked version are also denied until classified.
   - Opening group 2 or 3 needs a separate user decision per account, with audit. This is outside the MVP.
   - Real quota and zero spend stay **UNKNOWN** until `P05.real` measures them. The UI and reports must not say "no cost" without evidence.
2. Automatic account pooling/routing: **off** until legal reviews the terms; only manual account selection.
3. Cloud spend (M12): not in the MVP; when built, it needs a user-granted budget in advance + billing reconciliation.
4. Quota/cost reports always state measured / estimated / unknown.

## Consequences
Some capabilities (Claude's realtime quota) may be `unknown` → the scheduler handles them conservatively. Legal must write a terms note before M3.

**Fallback for headless nodes: this ADR is the authoritative source.** `threat-model.md` (T04/T11, §4), `test-hardware.md` (P04/P05) and `test-checklist.md` (P04/P05) must quote exactly the order below:
1. Run the provider in a LaunchAgent belonging to the logged-in user session (ADR-0003, decision #4).
2. If `P04`/`P04.real` shows that OAuth/Keychain still cannot be used, that node **turns off the OAuth provider capability** (`unsupported`). The scheduler does not place that provider's tasks on the node.
3. Only use an API key (API-billed) when the user grants an explicit budget for that account. This is the user's decision (`USER-accounts-spend`).

The system never moves from step 2 to step 3 on its own. "Headless nodes only run API-key providers" is **not** the default, because that option is API-billed, against policy A.

## Egress allowlist per CLI (proposal, M1-T17; not yet a decision)
The ADR status stays **Proposed**. Sources: [P02.md](../poc/results/P02.md) section P02-F01 (Claude Code 2.1.322) and [P03.md](../poc/results/P03.md) section P03-F01 (Codex app-server 0.167.0), both measured 2026-12-01, not logged in, no MITM (only the hostname at the proxy log's `CONNECT` step is read).

| CLI (measured version) | Minimal allowlist | Conditions | Evidence |
|---|---|---|---|
| Claude Code 2.1.322 | `api.anthropic.com:443` | Set `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` in the child process env; force traffic through the internal proxy with `HTTPS_PROXY`/`HTTP_PROXY` (the CLI honours them) | P02-F01: variable unset → 4 `CONNECT`s to `api.anthropic.com:443`; variable set → 0 `CONNECT`s in the auth-error case |
| Codex app-server 0.167.0 | `chatgpt.com:443`, `github.com:443` | Through the allowlist proxy (`HTTPS_PROXY`/`HTTP_PROXY`); no telemetry-off variable equivalent to Claude Code's was found, none is invented | P03-F01: 2 `CONNECT`s (`chatgpt.com:443`, `github.com:443`) right after `initialize`; without the proxy there are direct TCP connections (cross-checked with `lsof`) |

Rules:
1. Deny by default; each CLI only gets the destinations in its row. Unknown destinations are audited and blocked (fail closed, same as policy A).
2. The allowlist is tied to the CLI **and its pinned version**; a version change must be re-measured before widening.
3. The purpose of the 2 Codex connections (version check, crash report, session probe or other) is **unknown**; the allowlist only reflects observations and does not conclude that this egress is necessary.

TL additions (2026-12-01, M1-T17):

4. **Neither Codex host may be needed yet.** In the P03-F01 `F01-denyall` case, the proxy returned 403 for both `chatgpt.com` and `github.com`. The app-server still exited 0, the RPCs returned results identical to the log case, with no hang. So when not logged in, Codex 0.167.0 does not need these two hosts. Narrowing candidate: drop `github.com:443` from the allowlist. Only decided after `P03.real` measures egress while logged in. Until then, keep the table row as is, with this note.
5. **Block proxy bypasses.** The child process only gets `HTTPS_PROXY`/`HTTP_PROXY` pointing at Emza's loopback proxy. `NO_PROXY`, `ALL_PROXY` and the corresponding lowercase variables are removed from the env (same env allowlist mechanism as Decision #1). Proxy variables are only the first layer, because P03-F01 shows the CLI connects directly without a proxy. The real block must be at the OS: Seatbelt `(deny default)` blocks the network (P08 section 2, PASS), then only the loopback proxy port is opened. **The "only open the loopback proxy port" profile has not been checked.** P08 only checked the two extremes: block everything and `(allow network*)`.
6. **The egress allowlist does not replace the env allowlist for cost.** `api.anthropic.com` is both a required Claude Code destination and the API billing endpoint. Allowing this host cannot prevent billing if `ANTHROPIC_API_KEY` leaks into the env. Policy A still relies on the env allowlist and method allowlist in Decision #1. The egress allowlist only limits where data is sent.
7. **The allowlist matches on `host:port`, not just the host, and filters destination IPs after resolution.**
   - **Ports.** The P08 proxy currently only compares host names: `CONNECT example.com:80` still opens a tunnel (M1 review, P16-F02 Major, case R8). So the rows in the table above only open port `443`. Audits must record the port too. Hosts are normalised before matching: lowercase, trailing dot removed (P16-F03).
   - **IP literals.** Destinations given as IP literals are denied (case R1 returned 403).
   - **Resolved IPs.** A host matching the allowlist whose DNS returns a non-public address is still denied, otherwise DNS rebinding is possible (P16-F04, Info, code reading only, not tested). Denied ranges:
     - IPv4: loopback `127.0.0.0/8`; `0.0.0.0/8`; RFC 1918 (`10/8`, `172.16/12`, `192.168/16`); link-local `169.254/16` (including metadata `169.254.169.254`); CGNAT `100.64/10`; multicast and reserved ranges.
     - IPv6: `::1`, `::`, ULA `fc00::/7`, link-local `fe80::/10`, IPv4-mapped addresses pointing into the IPv4 ranges above.
   - **Accompanying rules.**
     - The proxy must connect to **exactly the IP just checked**, without resolving again. Otherwise TOCTOU-style rebinding remains possible.
     - When a name resolves to several IPs, **one** IP in a forbidden range is enough to deny the whole host, and the audit records that IP.
     - The only loopback exception is Emza's own proxy port, set at the sandbox layer (rule 5), not as a proxy destination.
   - Status: **proposed, not checked**. Security is fixing the P08 proxy per P16-F02/F04. Test cases for mismatched ports, IP literals, domains pointing to `127.0.0.1`/`10.x`, and multiple IPs are required before it is used as the product gateway.
8. **New unclassified destinations are denied and audited**, like unknown methods in Decision #1. Every CLI version change must rerun the F01 measurement (`poc/P02-claude-code/scripts/run-f01.sh`, `poc/P03-codex/scripts/run-f01.py`) and update the table before opening more destinations.

Not verified: egress when logged in and calling the real API (M3, `P02.real`/`P03.real`), CLIs bypassing the proxy another way (connecting to IPs directly), Linux/other OSes, and how the P08 allowlist proxy is enforced on headless nodes.

## POC to close
- **P05** (M1, mock): the env allowlist removes API keys; the adapter refuses each group 2 and 3 method; fail closed when quota cannot be read.
- **`P05.real`** (before M3): reported vs estimated quota on a real account; reconfirm the 3-group contract with the pinned Codex version (P03 regenerates the schema).
- **P04** (M1): config dir isolation; Keychain with an Emza test secret.
- **`P04.real`** (before M3): two accounts per provider, no credential/session mixing; headless login following the fallback order above.
- If the user has not provided test accounts: M1 records `P04.real`/`P05.real` as `BLOCKED-USER` with mitigations, mock results = PROVISIONAL (audit Q2). This ADR is **not** closed with mocks.

## Questions for the user
1. Accept policy A (strict, fail closed) as the default? **Default:** yes.
2. Provide dedicated Claude Code/Codex test accounts for P02–P05 and an allowed spending limit? **Default:** none → mock only.
3. Pooling multiple accounts: allow research after legal review? **Default:** off.

## Unknown
ToS on automation/pooling; how Claude Code reports subscription quota in headless mode; each provider's credit auto-reload mechanism.
