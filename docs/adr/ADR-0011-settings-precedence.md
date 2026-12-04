# ADR-0011: Settings precedence

- **Status:** proposed · no POC needed in M1 · to close at the M0 review (M0-T07) and be checked with property tests in M2-06
- **Owner:** TL
- **Sources:** decisions.md (open ADR #11), `plugins-settings.md`, `test-strategy.md` ("settings resolution", "policy intersection")
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** close before M2-06 (settings schema)

## Context
`plugins-settings.md`: "Defaults→User→Vault→Project→Team/Membership→Thread→Task/Run; device separate. Explicit precedence for overlapping team/member, security intersection. Effective inspector source/lock/reason/reset." The spec does not say: (a) which side wins when Team and Membership conflict; (b) how security/spend settings are handled when a lower scope wants to "widen" them; (c) locks.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | One override chain for every key: the most specific scope wins | Simple, easy to explain | A lower scope can widen permissions/spend → violates "no privilege expansion" |
| B | Two layers: **preferences** override by scope; **security/spend** take the intersection (strictest wins); locks from higher scopes | No privilege expansion; matches "security intersection" | The registry must attach a merge kind to every key |
| C | Every change at a lower scope needs approval | Safe | Too heavy for ordinary preferences |

## Trade-offs
B adds one attribute (`merge`) per key but is the only way to keep the override UX while preventing privilege expansion.

## Proposed decision
1. **B.** The settings registry declares for each key: `merge = override | intersect | union_deny`, `lockable`, `sensitivity`, `apply_mode`.
2. **Override order** (low → high): `Defaults < User < Vault < Project < TeamInstance < Membership < Thread < Task/Run`. Membership (a bot in a specific team) is more specific than TeamInstance, so it wins. **Device** is a separate dimension, used only for keys with `scope = device` (fonts, windows, local paths), and does not take part in the chain.
3. **Intersect** for permissions, capabilities, network/file allowlists, spend/quota, allowed providers/accounts: the effective value = the intersection of every scope that set it; deny lists are unioned.
4. **Lock:** a higher scope sets `locked` → lower scopes cannot override; the inspector shows the source, the lock reason and how to reset.
5. Widening permissions at any scope → requires human approval (as in `security-observability.md`).
6. The resolver is a pure function in `crates/settings` (no I/O), with property tests: an `intersect` result is never wider than any scope that set it; locks always win.

## Consequences
Plugins declaring keys through the SDK must choose `merge`; the default for keys with `sensitivity = security|spend` is `intersect` and CI blocks wrong declarations. The settings inspector in M3/M6 uses the resolver output (source + reason).

## POC to close
No POC is needed in M1. Close at the M0 review (T07). Collect evidence in M2-06 (property tests + unit tests for Team/Membership conflicts, locks, and intersection).
