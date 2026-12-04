# M0 — Break task

| ID | Task | Owner | Depends | Output | Acceptance | Non-goals |
|---|---|---|---|---|---|---|
| M0-T01 | Audit requirements + traceability (requirements ↔ architecture ↔ backlog ↔ milestones); mâu thuẫn, gap, câu hỏi mở | BA-1 | — | runs/M0/audit-requirements.md | Mỗi requirement có ID truy vết; danh sách conflict/gap có mức độ và đề xuất | Viết lại requirements |
| M0-T02 | ADR: chuyển open ADR thành proposed (context, alternatives, trade-off, decision dự kiến, POC cần để đóng) + dependency graph module & milestone + architecture skeleton đề xuất + review boundaries/naming/data/protocol | TL | T01 (song song, đối chiếu cuối) | docs/adr/ADR-*.md, docs/architecture/dependency-graph.md, runs/M0/architecture-skeleton.md | Không quyết định critical nào thiếu owner/POC; graph không có cycle; upstream Rune/provider có link nguồn | Scaffold crate, pin toolchain |
| M0-T03 | Threat model (STRIDE: assets, trust boundaries, provider CLI, plugin, vault, remote node, sandbox) | Security | — | docs/architecture/threat-model.md | Mỗi threat có mitigation + POC/test kiểm chứng (map P08/P12/P13/P14) | Pen-test thực |
| M0-T04 | Version candidates (Rust, Rune, SQLite crate, PTY, IPC/RPC, provider CLI) + test hardware/platform matrix | DevOps | — | runs/M0/version-candidates.md, runs/M0/test-hardware.md | Mỗi candidate có link upstream, ngày kiểm, license, maturity; chưa kiểm = UNKNOWN | Pin version, cài đặt |
| M0-T05 | POC acceptance + fixtures + thứ tự chạy M1 cho P01–P16 | QA-1 | T02, T04 (đối chiếu) | docs/poc/fixtures.md, runs/M0/test-checklist.md | Mỗi P có pass/fail đo được, fixture, env, evidence format; critical P được đánh dấu | Chạy POC |
| M0-T06 | Map engineering checklist (review-checklist + gates) vào backlog | BA-2 | — | runs/M0/engineering-backlog-map.md | Mỗi mục MUST map tới ≥1 backlog item/milestone | Sửa chuẩn MUST |
| M0-T07 | Review độc lập + tổng hợp gate | QA-2 review; PO tổng hợp | T01–T06 | runs/M0/review.md, STATUS.md | Findings có mức độ; exit gate đánh giá PASS/FAIL có evidence | — |
