# ADR-0007: Lease, fencing và external side effect

- **Status:** proposed · needs-POC — local: `P11`, `P12` (1 máy); remote: `P11.remote`, `P12.remote`
- **Owner:** TL · POC executor đề xuất: Dev-2 (Backend)
- **Nguồn:** decisions.md (open ADR #7), `cluster.md`, `runtime-concurrency.md`, `protocol-events.md`, `persistence.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** tách theo `dependency-graph.md` §2.1 (rework F01, 2026-12-01):
  - `ADR-0007` (local) đóng trước **M4** (worker lease cục bộ), bằng evidence trên 1 máy.
  - `ADR-0007.remote` đóng trước **M5** (partition giữa node thật), bằng 2 Mac Mini thật.
  - Mock/PROVISIONAL không đóng ADR.

## Context
Control plane là authority duy nhất về lease và trạng thái task. Fencing chỉ có tác dụng khi sink kiểm token; shell tùy ý và API ngoài thường không kiểm. Kết quả không rõ thì không được retry mù.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Lease + epoch tăng đơn điệu trong DB, mọi state write CAS trên `(version, lease_epoch)` | Đơn giản, đúng với sink do Emza kiểm soát | Không bảo vệ sink bên ngoài |
| B | A + effect journal (intent → dispatched → confirmed / unknown) + reconciliation trước retry | Bao được side effect ngoài | Mỗi integration cần reconciler |
| C | Distributed lock service (etcd/Consul) | Chuẩn công nghiệp | Thêm hạ tầng; trái "no mandatory Redis/Kafka/K8s" |

## Trade-offs
B là tối thiểu cần thiết cho side effect ngoài mà không thêm hạ tầng. C quá nặng cho MVP một control plane.

## Decision dự kiến
1. **B**. Lease cấp atomic trong DB control plane; epoch đơn điệu; chỉ owner hiện tại được renew; mọi write CAS.
2. Phân loại sink: (a) sink Emza (DB, blob, event) bắt buộc kiểm epoch; (b) API ngoài idempotent → idempotency key ổn định theo intent; (c) không idempotent/không rõ → journal + reconcile trước khi lập lịch lại, kết quả `unknown` chuyển cho người/Leader quyết.
3. Partition: node không renew được quá grace thì dừng hành động nhạy cảm mới; giữ checkpoint.
4. Node mất → đánh dấu unavailable → xác minh lease hết hạn → khôi phục checkpoint (ADR-0006) → reschedule → verify.
5. Clock: lease dùng thời gian của control plane; test dùng fake clock.

## Consequences
Integration plugin (M10) phải khai báo loại idempotency và cung cấp reconciler hoặc bị giới hạn. Contract fixture cho stale lease, duplicate dispatch.

## POC để đóng
| Phần | POC (node trong graph) | Điều kiện | Gate |
|---|---|---|---|
| Local | `P11` (1 máy) | Control plane + 2 node process: cấp lease atomic, renew chỉ bởi owner, heartbeat, hết hạn theo fake clock | M4 |
| Local | `P12` (1 máy) | `kill -9`, partition giả lập (`pfctl` hoặc chặn loopback): ghi bằng epoch cũ bị từ chối; recovery; effect `unknown` được reconcile, không retry mù | M4 |
| Remote (`ADR-0007.remote`) | `P11.remote`, `P12.remote` | Heartbeat/lease giữa 2 Mac Mini thật; partition mạng thật; stale lease bị từ chối; side effect không rõ được reconcile (`milestones.md:45–48`) | M5 |

M1 chỉ cần trạng thái của `P11.remote`/`P12.remote`: evidence thật, hoặc `BLOCKED-USER` kèm mitigation (cạnh mềm).
