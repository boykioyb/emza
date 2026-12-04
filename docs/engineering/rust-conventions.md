# Rust coding conventions
- Pin stable toolchain/MSRV after M1; edition chosen from supported Rune/dependencies. Use workspace dependency versions, explicit features, commit Cargo.lock. Avoid wildcard versions and unpinned Git dependencies. Review license, maintenance, advisories and transitive cost.
- `snake_case` modules/functions/fields, `PascalCase` types/traits/variants, `SCREAMING_SNAKE_CASE` constants. Names describe domain intent: `GoalId`, `TaskLease`, `reserve_worker_slot`, not `Manager2`. Boolean `is_`, `has_`, `can_`; units in names (`timeout_ms`) or typed Duration. English identifiers and public API docs; Vietnamese delivery reports.
- Use rustfmt defaults unless ADR; 4-space indent. Public API rustdoc states invariants, errors, cancellation and examples. Comments explain why, not restate code. Avoid dead code, commented blocks and untracked TODO; TODO links backlog ID.
- Strong IDs/newtypes; enum state machines, exhaustive match; avoid stringly typed statuses and boolean combinations. Validate constructors; private fields for invariants. Prefer borrowed data, iterators, explicit ownership; clone only when needed. No unnecessary Arc/Mutex. Avoid `unsafe`; forbid in owned crates by default, exceptions isolated with SAFETY rationale, review and tests. Dependencies may contain unsafe, assess separately.
- Production code: no `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!` on reachable input/runtime paths. Test fixtures may use expect with reason. Invariant exceptions require documented proof/review. Use checked arithmetic for quotas, sizes, timestamps; no float for money. Use UTC timestamps, monotonic Instant for elapsed time. Inject clock/ID generator for tests where needed.
- Errors: typed domain/application errors (thiserror candidate); contextual error chaining at infrastructure boundary; anyhow only at binary/diagnostic edges. Stable error code, safe user message, retry classification, correlation ID. Never expose secret/raw provider payload. Do not swallow errors or return success on partial failure. Map NotFound/Conflict/Forbidden/InvalidInput/Unavailable/DeadlineExceeded consistently; distinguish cancellation from failure.
- Functions should have one responsibility; refactor complexity rather than enforce arbitrary 50-line limit. Avoid broad `allow` lint attributes; local exception with reason. Clippy warnings fail CI. No mock fallback silently used in production.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GoalId(uuid::Uuid);

#[derive(Debug, thiserror::Error)]
pub enum GoalError {
    #[error("goal has unmet acceptance criteria")]
    AcceptanceIncomplete,
    #[error("goal version conflict")]
    VersionConflict,
}
```
Example illustrates style, dependencies not yet approved. Prefer explicit Result and domain transitions over setters that bypass invariants.
