# ADR-0012: Retention và ngưỡng benchmark

- **Status:** proposed · needs-POC (baseline từ P01, P14, P15) · ngưỡng số chốt ở M8
- **Owner:** TL + DevOps (DevOps/SRE) · QA đo: QA-1/Dev-6
- **Nguồn:** decisions.md (open ADR #12), R17, `reliability.md`, `security-observability.md`, `persistence.md`, `test-strategy.md`, `runs/M0/test-hardware.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** chính sách retention trước M7-04 (archive/cleanup); ngưỡng benchmark trước M8-02 (soak/stress)

## Context
Spec đưa candidate: archive thread không hoạt động 90 ngày (trừ pinned/protected/active), trash 30 ngày, không tự xóa vĩnh viễn archive, idle timeout 15 phút; mục tiêu stress đề xuất 72h soak, 10k thread/1M message, 1k session churn; "thresholds set after baseline" trên phần cứng thật. Audit retention tách khỏi diagnostic log; legal hold/pin override; GC phải tôn trọng checkpoint ref (ADR-0006) và lease.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Chốt số ngay ở M0 từ spec | Có mục tiêu sớm | Không dựa trên đo đạc; dễ chốt sai phần cứng |
| B | Giữ các số spec làm **candidate** có thể cấu hình; đo baseline ở M1 (P01/P14/P15), chốt ngưỡng release ở M8 | Đúng "benchmark actual hardware before thresholds" | Gate M8 phụ thuộc baseline có đủ không |

## Decision dự kiến
1. **B.** Retention là settings (ADR-0011) có default = candidate trong spec, scope Vault/Project, `merge = override` nhưng tối thiểu của audit là `intersect` (không được ngắn hơn chính sách bảo vệ).
2. Phân lớp dữ liệu và retention riêng: audit (bảo vệ, chỉ append) · transcript/message · diagnostic log · checkpoint/blob (giữ khi còn được tham chiếu) · cache (TTL/LRU). Legal hold và pin luôn override.
3. Không có xóa vĩnh viễn tự động trong MVP; GC theo quy trình discover → dry run → authorize → revalidate → execute → verify/audit.
4. Benchmark: chỉ số p50/p95 UI latency, RAM slope, số process, disk growth, queue depth. M1 ghi baseline kèm cấu hình phần cứng (`test-hardware.md`); M8 chốt ngưỡng pass/fail trong ADR này.

## Consequences
M7 xây archive/cleanup với default có thể chỉnh; M8 không release nếu chưa chốt ngưỡng. Báo cáo performance phải ghi phần cứng và rev.

## POC để đóng
- **P01**: frame latency khi stream dài (baseline UI).
- **P14**: kích thước DB, thời gian backup/restore, FTS trên dữ liệu lớn.
- **P15**: idle suspend, orphan cleanup, RAM/queue bounded, GC an toàn.
