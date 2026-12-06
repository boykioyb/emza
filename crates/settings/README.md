# emza-settings

- **Purpose:** the settings registry and resolver of ADR-0011. Pure: no IO, no async, no serde, no clock.
- **Public API (R2-20):** `SettingKey` (namespace `<publisher>.<name>.<key>`), `SettingDecl::new(..).validate()`, `SettingType` / `SettingValue` (+ `validate_value`), `Scope` (chain `Default < User < Vault < Project < TeamInstance < Membership < Thread < TaskRun`, `Device` apart), `Merge` / `Sensitivity` / `ApplyMode` / `Sync`, `Registry`, `resolve(&decl, &[Layer]) -> Effective` (value, source, lock, reason, reset hint, per-layer report), `would_widen` (for the later "no privilege expansion" check of `set`).
- **Allowed deps:** none internal (the graph lists `application domain` as the ceiling; nothing is used yet). No external crates.
- **Invariants:** `intersect` is never wider than any scope in effect; `union_deny` is the union; a lock pins the value (scopes above it are ignored); `security`/`spend` keys cannot use `merge = override`; `secret` keys take a reference only, never a value; a `device` key lives outside the chain.
- **Not here:** storage (R2-21), service and wire (R2-22), UI.
- **Tests:** resolver/declaration and service unit tests cover the pure precedence rules, widening/lock denials, audit redaction, duplicate chains, no-op reset, and M2 apply-mode reporting; storage, wire and process-level acceptance remains separate test-phase work.
