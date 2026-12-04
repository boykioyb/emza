# ADR-0012: Retention and benchmark thresholds

- **Status:** proposed · needs-POC (baseline from P01, P14, P15) · numeric thresholds to be set in M8
- **Owner:** TL + DevOps (DevOps/SRE) · measured by QA: QA-1/Dev-6
- **Sources:** decisions.md (open ADR #12), R17, `reliability.md`, `security-observability.md`, `persistence.md`, `test-strategy.md`, `runs/M0/test-hardware.md`
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** retention policy before M7-04 (archive/cleanup); benchmark thresholds before M8-02 (soak/stress)

## Context
The spec gives candidates: archive threads inactive for 90 days (except pinned/protected/active), 30-day trash, never automatically delete archives permanently, 15-minute idle timeout; proposed stress targets of a 72h soak, 10k threads/1M messages, 1k session churn; "thresholds set after baseline" on real hardware. Audit retention is separate from diagnostic logs; legal hold/pin override; GC must respect checkpoint refs (ADR-0006) and leases.

## Alternatives
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Set the numbers now in M0 from the spec | Early targets | No measurements to guide the choice, so the targets may be wrong for the hardware |
| B | Keep the spec numbers as configurable **candidates**; measure the baseline in M1 (P01/P14/P15), settle release thresholds in M8 | Matches "benchmark actual hardware before thresholds" | The M8 gate depends on whether the baseline is sufficient |

## Proposed decision
1. **B.** Retention is a set of settings (ADR-0011) whose defaults = the spec candidates, scope Vault/Project, `merge = override`, but the audit minimum is `intersect` (never shorter than the protection policy).
2. Separate data classes and retention: audit (protected, append-only) · transcript/message · diagnostic log · checkpoint/blob (kept while still referenced) · cache (TTL/LRU). Legal hold and pin always override.
3. No automatic permanent deletion in the MVP; GC follows discover → dry run → authorize → revalidate → execute → verify/audit.
4. Benchmarks: p50/p95 UI latency, RAM slope, process count, disk growth, queue depth. M1 records the baseline with the hardware configuration (`test-hardware.md`); M8 settles pass/fail thresholds in this ADR.

## Consequences
M7 builds archive/cleanup with adjustable defaults; M8 does not release until thresholds are settled. Performance reports must state the hardware and rev.

## POC to close
- **P01**: frame latency during long streams (UI baseline).
- **P14**: DB size, backup/restore time, FTS on large data.
- **P15**: idle suspend, orphan cleanup, bounded RAM/queues, safe GC.
