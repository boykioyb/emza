# Emza Master Specification
Baseline 2026-12-01 — tài liệu thiết kế, chưa có implementation hay POC đã pass.

Emza là nền tảng đội ngũ AI tự chủ, local-first, remote-capable, distributed-ready; desktop Rust/Rune là client, runtime Rust chạy local hoặc trên cụm Mac Mini/cloud. Người dùng giao mục tiêu cho Leader, không phải điều khiển từng worker.

## Bắt đầu
1. Đọc CLAUDE.md, AGENTS.md và docs/product/requirements.md.
2. Đọc docs/delivery/milestones.md và docs/poc/plan.md.
3. Review kiến trúc, ghi ADR và các giả định chưa xác minh. Không code toàn bộ MVP ngay.
4. Thực hiện M0 rồi từng milestone; cập nhật STATUS.md với bằng chứng và blocker.

## Chỉ mục
- product: tầm nhìn, yêu cầu, phạm vi, thuật ngữ.
- architecture: domain, runtime, provider, context, learning, governance, cluster, vault, security, plugins, settings, reliability.
- ui: design system, workspace, composer, workbench, settings.
- delivery: milestones, backlog, test strategy, DoD.
- poc: thử nghiệm kỹ thuật và tiêu chí pass.
- adr: quyết định và câu hỏi mở.

Quy tắc ưu tiên: yêu cầu người dùng và quyết định mới nhất > đề xuất cũ. Các ngưỡng số, thư viện và UI trong tài liệu là ứng viên, không phải kết quả benchmark. Không coi demo UI trước đây là code sản phẩm.

## v1.1 Engineering standards
See [Engineering index](docs/engineering/README.md), [Repository layout](docs/engineering/repository-layout.md), [Rust conventions](docs/engineering/rust-conventions.md), [CI](docs/engineering/testing-ci.md) and [DoD](docs/engineering/review-checklist.md). These are mandatory implementation baselines subject to documented POC/ADR decisions.
