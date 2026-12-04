# M0 — Architecture review: plan
Owner: PO · Bắt đầu: 2026-12-01 · Status: IN PROGRESS

## Mục tiêu
Audit toàn bộ tài liệu, chốt các quyết định kiến trúc nền cần trước POC, để M1 chạy được theo thứ tự mà không có quyết định critical bị ẩn.

## Phạm vi
- Trong: audit requirements/architecture/engineering docs; ADR (open → proposed); dependency graph (module + milestone); threat model; version candidates (chưa pin); test hardware & POC fixtures; architecture skeleton đề xuất (tài liệu, không scaffold code); engineering checklist map vào backlog.
- Ngoài: viết code Rust, tạo crate/workspace (M2), pin toolchain (M1), chạy POC (M1), mọi external write, dùng credential thật.

## Nguồn (DoR — đã có)
README, AGENTS, CLAUDE.md, docs/product/*, docs/architecture/*, docs/engineering/*, docs/delivery/*, docs/poc/plan.md, docs/adr/decisions.md, docs/ui/*.

## Exit gate (từ milestones.md)
1. Không còn quyết định critical bị ẩn: mọi open ADR có trạng thái + owner + cần POC nào để đóng.
2. POC plan P01–P16 có acceptance đo được, fixture, hardware, thứ tự chạy, được review.
3. Engineering gate M0: target tree, dependency allowlist, naming, data/protocol conventions đã review; ADR cho xung đột; checklist map vào backlog.

## DoD
- Đủ deliverable trong break-task.md, mỗi task có evidence (đường dẫn file).
- review.md có review độc lập (không phải người viết) cho ADR, threat model, POC acceptance.
- Version/API chỉ ghi khi đã kiểm upstream (link + ngày kiểm); chưa kiểm ghi UNKNOWN.
- STATUS.md cập nhật M0 với evidence và blocker.
