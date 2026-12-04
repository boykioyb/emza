# M1 — Break task

Tiêu chí chấm của từng POC: `docs/delivery/runs/M0/test-checklist.md` (không chép lại ở đây). Output chung: `poc/Pnn-<slug>/` (code bỏ đi) + `docs/poc/results/Pnn.md` (môi trường, lệnh, exit code, log đã redact, expected/actual, trạng thái, workaround, ADR ảnh hưởng). Verify = QA đọc lại evidence và tự chạy lại ít nhất 1 lệnh chính.

| ID | Backlog | Task | Owner | Verify | Depends | Acceptance | Non-goals |
|---|---|---|---|---|---|---|---|
| M1-T00 | M1-07 | Pin toolchain: Rust (≥ yêu cầu Rune tại rev pin), Rune git rev, rustfmt/clippy; ghi `rust-toolchain.toml` dự kiến (chưa commit workspace), lệnh `rustc -V`, build Rune example, `cargo deny --version` | DevOps | QA-2 | — | Bản pin có link upstream + ngày kiểm; Rune example build & chạy trên máy dev, lệnh + exit code ghi lại; MSRV Emza = bản pin | Cargo.lock workspace, CI (M2-01b) |
| M1-T01 | M1-01 | P01 Rune IME VI/JA, resize, split, stream mock, multiwindow | Dev-7 (Dev-8 hỗ trợ) | Dev-6 | T00 | Theo checklist P01 | UI sản phẩm |
| M1-T02 | M1-04 | P08 sandbox + gateway (MCP/curl/subprocess/browser deny, cross-project, archive TC-T05-01) | Security | QA-1 | T00 | Theo checklist P08; API chưa xác nhận ghi "unsupported" | Pen-test thật |
| M1-T03 | M1-05 | P10 daemon IPC (UDS + mTLS loopback), đóng UI khi job chạy, reconnect, replay | Dev-1 | QA-2 | T00 | Theo checklist P10 (scope local) | Remote thật |
| M1-T04 | M2 prep | P14 vault + SQLite: migration, backup/restore, FTS scope, durable events | Dev-4 | QA-2 | T00 | Theo checklist P14 | Schema sản phẩm |
| M1-T05 | M1-03 | P09 native PTY: multi-tab, TUI, Unicode, resize, Ctrl+C, input lease | Dev-2 | Dev-5 | T03 | Theo checklist P09 | |
| M1-T06 | — | P13 plugin runtime: install local, dynamic settings, scoped tools, crash isolation (WASM trap evidence) | Dev-3 | Dev-5 | T02 | Theo checklist P13 | Marketplace |
| M1-T07 | M1-02 | P02 Claude Code headless (phần không-account + mock; 3 ca auth) | Dev-1 | QA-1 | T02 | Theo checklist P02; `P02.real` BLOCKED-USER | Account thật |
| M1-T08 | M1-02 | P03 Codex app-server (phần không-account + mock; 3 ca auth) | Dev-3 | QA-1 | T02 | Theo checklist P03; `P03.real` BLOCKED-USER | Account thật |
| M1-T09 | M1-05 | P11 control plane + 2 node process trên 1 máy | DevOps + Dev-1 | QA-2 | T02, T03 | Theo checklist P11; `P11.remote` BLOCKED-USER, PROVISIONAL | Mac Mini thật |
| M1-T10 | M1-02 | P04 tách profile 2 account (Keychain/LaunchAgent, secret test của Emza) | Security + Dev-3 | QA-1 | T07, T08 | Theo checklist P04; ca bắt buộc lộ secret → FAIL | `P04.real` |
| M1-T11 | M4 prep | P06 parallel workers/worktrees, conflict detection | Dev-2 | Dev-5 | T07, T08 | Theo checklist P06 | |
| M1-T12 | — | P15 resource lifecycle: idle suspend, orphan cleanup, bounded RAM/queue, GC | DevOps | QA-2 | T04, T05, T03 | Theo checklist P15 | |
| M1-T13 | — | P16 browser/UI automation: profile riêng, headless, Rune semantic | Dev-6 | Dev-5 | T01, T02, T06 | Theo checklist P16 | |
| M1-T14 | M1-02 | P05 quota/billing: method allowlist mặc định-deny trên mock | Dev-3 | QA-1 | T10 | Theo checklist P05; quota thật UNKNOWN | `P05.real` |
| M1-T15 | M1-06 | P07 handoff checkpoint cross-provider/node (mock = PROVISIONAL) | TL + Dev-4 | QA-2 | T07, T08, T11, T04 | Theo checklist P07 | `P07.real` |
| M1-T16 | M1-06 | P12 partition/crash: stale lease, checkpoint recovery, reconcile, replay TC-T10-01 | Dev-1 | QA-2 | T15, T09 | Theo checklist P12 (1 máy) | `P12.remote` |
| M1-T17 | — | Cập nhật ADR theo kết quả + `decisions.md` + graph (exit 0) | TL | QA-2 | T01–T16 | Mỗi ADR có POC đóng/không đóng + lý do | |
| M1-T18 | — | Review độc lập + tổng hợp gate | QA-2 review; PO tổng hợp | — | T00–T17 | review.md verdict có evidence | |
