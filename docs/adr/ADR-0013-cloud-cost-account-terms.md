# ADR-0013: Cloud costs and provider account terms

- **Status:** proposed · needs-POC (`P04.real`, `P05.real`. The `P04`/`P05` mock runs in M1 are only PROVISIONAL) · **requires a user decision** (spending policy, use of real accounts, cloud budget) · requires Legal review (account terms/pooling)
- **Owner:** Legal (Legal & Compliance) for terms · TL for engineering
- **Sources:** decisions.md (open ADR #13), R06, R08, `providers-context.md`, `cluster.md`, `security-observability.md`. Audit CG-10, CG-13, Q2, Q4 (`runs/M0/audit-requirements.md`)
- **Date:** 2026-12-01 (M0-T02)
- **Gate:**
  - The strict policy applies from the first run of P02–P05 (M1, including mock runs).
  - Close this ADR before **M3** with `P04.real`/`P05.real`. This is a hard USER dependency (`dependency-graph.md` §2.1).
  - Cloud spending before M12.

## Context
The spec proposes "subscription-only strict". Check extra usage, credits, and auto-reload settings. Fail closed if the system cannot verify whether execution incurs charges. The spec offers account pooling/routing "with eligible account and terms". The cloud infrastructure plugin (M12) requires preauthorized spending and reconciliation of orphaned billing charges. It must avoid incurring costs on its own.

Upstream findings (see ADR-0002, checked 2026-12-01)
- Claude Code always uses `ANTHROPIC_API_KEY` when present in the environment in `-p` mode, which may result in API billing instead of subscription usage. `total_cost_usd` is a client-side estimate.
- Codex app-server (https://developers.openai.com/codex/app-server, checked 2026-12-01, local schema 0.167.0, details in ADR-0002) has 3 categories of quota-related operations. Each has different risks.
  1. **Read quotas** without side effects using `account/rateLimits/read` (including the `rateLimitResetCredits` list) and `account/usage/read`.
  2. **Consume an earned reset** via `account/rateLimitResetCredit/consume`. This uses one granted rate-limit reset, which expires and is nonrefundable.
  3. **Email the workspace owner** via `account/sendAddCreditsNudgeEmail`. This asks ChatGPT to email the owner when credits run out or the usage limit is reached, contacting an external party on the user's behalf.
  - The upstream documentation leaves billing for groups 2 and 3 **UNKNOWN**. The upstream documentation **does not** state that these operations incur charges and provides no proof that they are free.
- Anthropic/OpenAI terms of service for subscription-based CLI automation, use of multiple accounts, and pooling **have yet to be read or reviewed by Legal → UNKNOWN**.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Strict subscription-only, fail closed. Block any path that could incur charges when billing cannot be verified. | No unexpected costs | May block valid workflows if a provider fails to report quota clearly |
| B | Allow quota overruns with a warning. The user assumes responsibility. | Flexible | Cost risk and a violation of the "no unauthorized cost" principle |
| C | Capped spending budget preauthorized by the user | Balanced | Requires measuring actual costs, while the provider supplies only estimates |

## Proposed decision (pending user input)
1. **Default to A** (in line with audit Q4) and fail closed.
   - The **env allowlist** for the provider process excludes `ANTHROPIC_API_KEY` and `OPENAI_API_KEY` unless the account is configured for API billing and the user has approved a budget.
   - The **method allowlist** for the Codex adapter is specific to the pinned version. Group 1 (read quotas) is allowed. Groups 2 (consume an earned reset) and 3 (email the workspace owner) are **denied by default** because they have irreversible side effects, either consuming a limited resource or sending an email to another person. Confirmed billing **is not** the reason for denial.
   - Deny new or unfamiliar methods in unverified versions until they are classified.
   - Enabling group 2 or 3 requires a separate audited user decision for each account. This is outside MVP scope.
   - Actual quota and zero spending remain **UNKNOWN** until measured by `P05.real`. UI and reports must avoid claiming "no cost" without evidence.
2. Automatic account pooling/routing stays **disabled** until Legal reviews the terms. Only manual account selection is allowed.
3. Cloud spending (M12) is outside MVP scope and will require a preauthorized user budget and billing reconciliation.
4. Quota and cost reports always label figures as measured / estimated / unknown.

## Consequences
Some capabilities (Claude's real-time quota, for example) may be `unknown`, so the scheduler handles them conservatively. Legal must write a note on the terms before M3.

**This ADR is the source of truth for headless node fallback.** `threat-model.md` (T04/T11, §4), `test-hardware.md` (P04/P05), and `test-checklist.md` (P04/P05) must cite the following order exactly.
1. Run the provider in a LaunchAgent belonging to a logged-in user session (ADR-0003, decision #4).
2. If `P04`/`P04.real` shows OAuth/Keychain is still unavailable, **disable the provider's OAuth capability** on that node (`unsupported`). The scheduler excludes that node from tasks for the provider.
3. Use an API key (API billing) only when the user explicitly authorizes a budget for that account. The user makes this decision (`USER-accounts-spend`).

The system never moves automatically from step 2 to step 3. Running only API-key providers on headless nodes **is excluded as a default** because it incurs API charges in violation of policy A.

## Per-CLI egress allowlist (proposal, M1-T17, decision pending)
The ADR remains **Proposed**. The measurements in [P02.md](../poc/results/P02.md) section P02-F01 (Claude Code 2.1.322) and [P03.md](../poc/results/P03.md) section P03-F01 (Codex app-server 0.167.0) were both taken on 2026-12-01 while logged out and without MITM, using only hostnames from the proxy's `CONNECT` log entries.

| CLI (version measured) | Minimum allowlist | Conditions | Evidence |
|---|---|---|---|
| Claude Code 2.1.322 | `api.anthropic.com:443` | Set `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` in the child process environment. Force traffic through Emza's internal proxy using `HTTPS_PROXY`/`HTTP_PROXY` (the CLI honors these variables). | P02-F01 observed 4 `CONNECT` requests to `api.anthropic.com:443` without the variable and 0 `CONNECT` requests in the auth-failure case with the variable set. |
| Codex app-server 0.167.0 | `chatgpt.com:443`, `github.com:443` | Use the allowlisting proxy (`HTTPS_PROXY`/`HTTP_PROXY`). No telemetry disable variable equivalent to Claude Code's was found. | P03-F01 observed 2 `CONNECT` requests (`chatgpt.com:443`, `github.com:443`) immediately after `initialize`. The `lsof` control showed direct TCP connections without the proxy. |

Rules of operation
1. Deny by default. Each CLI may reach only the destinations in its row. Audit and block unfamiliar destinations (fail closed, as in policy A).
2. The allowlist is specific to the CLI **and its pinned version**. Measure again after a version change before expanding the list.
3. The purpose of the 2 Codex connections (version check, crash report, session probe, or something else) remains **unknown**. The allowlist records observations and establishes no egress requirement.

TL addendum (2026-12-01, M1-T17)

4. **Both Codex hosts may be unnecessary.** In P03-F01 case `F01-denyall`, the proxy returned 403 for both `chatgpt.com` and `github.com`. The app-server still exited 0, the RPCs returned the same results as in the logging case, and the process did not hang. Codex 0.167.0 therefore works without these two hosts while logged out. One candidate for narrowing the allowlist is to remove `github.com:443`. Decide after `P03.real` measures egress while logged in. Keep the table entry and this note until then.
5. **Prevent bypass of the proxy.** The child process receives only `HTTPS_PROXY`/`HTTP_PROXY` pointing to Emza's loopback proxy. Remove `NO_PROXY`, `ALL_PROXY`, and their lowercase equivalents from the environment using the env allowlist mechanism in Decision #1. Proxy variables provide the first layer because P03-F01 shows that without a proxy the CLI connects directly. Enforce blocking at the OS layer. Seatbelt `(deny default)` blocks networking (P08 section 2, PASS), after which the policy should open only the loopback proxy port. **The "open only the loopback proxy port" profile remains unverified.** P08 tested only the two extremes, blocking all traffic and `(allow network*)`.
6. **The env allowlist remains necessary for cost control.** `api.anthropic.com` is both a required destination for Claude Code and an API billing endpoint. Allowing this host cannot prevent charges if `ANTHROPIC_API_KEY` reaches the environment. Policy A still relies on the env and method allowlists in Decision #1. The egress allowlist only limits where data can be sent.
7. **Match allowlist entries by `host:port` and filter destination IPs after resolution.**
   - **Port.** The P08 proxy currently matches only by hostname. `CONNECT example.com:80` can still open a tunnel (M1 review, P16-F02 Major, case R8). The entries in the table above therefore open only port `443`. Audit records must include the port. Normalize the hostname to lowercase and remove the trailing dot before matching (P16-F03).
   - **IP literal.** Deny IP literal destinations (case R1 returned 403).
   - **Resolved IP.** Deny hosts on the allowlist if DNS returns a non-public address to prevent DNS rebinding (P16-F04, Info, based only on code review, untested). Deny these ranges.
     - IPv4: loopback `127.0.0.0/8`; `0.0.0.0/8`; RFC 1918 (`10/8`, `172.16/12`, `192.168/16`); link-local `169.254/16` (including metadata `169.254.169.254`); CGNAT `100.64/10`; multicast and reserved ranges.
     - IPv6: `::1`, `::`, ULA `fc00::/7`, link-local `fe80::/10`, and IPv4-mapped addresses in the IPv4 ranges above.
   - **Additional rules.**
     - The proxy must connect to **the exact IP address it just checked** without resolving the name again. Resolving again would still allow TOCTOU rebinding.
     - If a name resolves to multiple IPs and even **one** belongs to a blocked range, deny the entire host and record that IP in the audit log.
     - Emza's proxy port is the sole loopback exception and belongs in the sandbox layer (rule 5). Keep it out of the proxy's destination rules.
   - Status remains **proposed and unverified**. Security is fixing the P08 proxy per P16-F02/F04. Run cases with a mismatched port, an IP literal, a domain resolving to `127.0.0.1`/`10.x`, and multiple IP addresses before using it as a product gateway.
8. **Deny and audit new, unclassified destinations**, as with unfamiliar methods in Decision #1. On each CLI version change, rerun the F01 measurement (`poc/P02-claude-code/scripts/run-f01.sh`, `poc/P03-codex/scripts/run-f01.py`) and update the table before opening additional destinations.

Unverified areas include egress while logged in and making real API calls (M3, `P02.real`/`P03.real`), other ways the CLI may bypass the proxy (connecting directly by IP), Linux and other operating systems, and how the P08 proxy allowlist is enforced on headless nodes.

## POCs required for closure
- **P05** (M1, mock) verifies that the env allowlist excludes API keys, the adapter rejects every method in groups 2 and 3, and the system fails closed when it cannot read the quota.
- **`P05.real`** (before M3) compares reported and estimated quotas on real accounts and reconfirms the 3-group contract with the pinned Codex version (P03 regenerates the schema).
- **P04** (M1) covers config directory isolation and Keychain with an Emza test secret.
- **`P04.real`** (before M3) covers two accounts per provider with no credential or session crossover and headless login in the fallback order above.
- If the user has yet to provide test accounts, M1 records `P04.real`/`P05.real` as `BLOCKED-USER` with a mitigation and marks mock results as PROVISIONAL (audit Q2). Mock evidence **cannot** close this ADR.

## Questions for the user
1. Accept policy A (strict, fail closed) as the default? **Default:** yes.
2. Provide dedicated Claude Code/Codex test accounts for P02–P05 and set permitted spending limits? **Default:** no test accounts → mock only.
3. Allow research into pooling multiple accounts after Legal reviews the terms? **Default:** disabled.

## Unknown
Terms of service for automation and pooling, how Claude Code reports subscription quota in headless mode, and each provider's credit auto-reload mechanism.
