# ADR-0014: Engineering baseline v1.1 — modular monolith + ports/adapters

- **Status:** proposed · không cần POC · đóng ở review M0 (M0-T07); thực thi bằng xtask/CI ở M2-01
- **Owner:** TL
- **Nguồn:** decisions.md ("v1.1 proposed engineering baseline"), `docs/engineering/README.md`, `architecture-rules.md`, `repository-layout.md`, `rust-conventions.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M2-01 (Rust workspace)

## Context
Baseline v1.1: modular monolith + ports/adapters, module theo feature, domain có kiểu, wire DTO tách riêng, lint/CI cho workspace, tạo crate dần dần. Runtime phải chạy độc lập với UI, ở chế độ local/remote/cluster. "Không tạo crate rỗng chỉ để khớp sơ đồ."

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Modular monolith, nhiều crate theo capability, ports ở application, adapters ở crate riêng, composition root ở `apps/*` | Ranh giới kiểm được bằng `cargo metadata`; compile song song; một binary cho mỗi vai trò | Nhiều crate → cần xtask kiểm graph |
| B | Một crate lớn chia module | Đơn giản lúc đầu | Không ép được ranh giới; compile chậm dần |
| C | Microservice | Scale độc lập | Trái "no speculative microservices"; vận hành nặng cho local-first |

## Decision dự kiến
1. **A**, đúng `architecture-rules.md`. Graph phụ thuộc và rule cấm nằm ở `docs/architecture/dependency-graph.md` (dạng máy đọc được) và sẽ được xtask ở M2 kiểm bằng `cargo metadata --format-version 1`.
2. Crate tạo theo milestone khi có nội dung thật (kế hoạch ở `docs/delivery/runs/M0/architecture-skeleton.md`), không scaffold hàng loạt.
3. Ngoại lệ ranh giới phải có owner, lý do, ngày review; ghi ở ADR-0015 hoặc ADR mới.

## Consequences
M2-01 phải có xtask `check-architecture` trước khi thêm crate thứ ba. Graph trong docs và graph thực tế phải khớp (xtask so sánh; lệch → CI fail hoặc cập nhật docs trong cùng PR).

## POC để đóng
Không cần POC. Bằng chứng: review M0-T07 chấp nhận graph; M2 xtask chạy trên workspace thật, exit 0.
