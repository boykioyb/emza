# Delivery status
M0 DONE — PASS có điều kiện (Re-review 3, QA-2, 2026-12-01). Các milestone khác NOT STARTED. Không có code, benchmark hay POC được xác nhận.

| Milestone | Status | Evidence | Blocker |
|---|---|---|---|
| M0 | DONE — PASS có điều kiện (Re-review 3, 2026-12-01) | docs/delivery/runs/M0/review.md:207; graph check exit 0, inject M1:~P05 và desktop:runtime exit 1; credential scan rg exit 1, 0 khớp (65 path) | Không chặn. Follow-up trước khởi động M1: xem mục "M0 đóng" |
| M1 | IN PROGRESS (theo `docs/delivery/milestones.md`) | docs/delivery/milestones.md | — |
| M2 | IN PROGRESS: run 1 (lát cắt UI trên mock) gộp ở `m2/integration`, phần lớn task SUBMITTED; run 2 theo ADR-0028: đợt 1 gộp ở lần 18, đợt 2 gộp ở lần 20 và R2-44 ở lần 21 (19 task SUBMITTED, code xong, chưa có test acceptance); pha test chưa chạy | docs/delivery/runs/M2/, mục "Tích hợp" bên dưới; [run2/break-task.md](docs/delivery/runs/M2/run2/break-task.md) | Exit gate chưa chấm; R2-51, R2-52 BLOCKED-USER (Q13, Q3) |
| M3 | IN PROGRESS (code): kế hoạch gộp ở lần 18 ([runs/M3/plan.md](docs/delivery/runs/M3/plan.md), 40 task); ADR 0029..0033 proposed (lần 19), chốt bổ sung ở lần 20; M3-T21 gộp ở lần 20; lần 21 gộp đợt 1 backend (T02..T06, T09), gói `claude-code` (T12), gói `codex` (T13) và T22, đều SUBMITTED; pin Codex CLI nâng lên 0.173.0 (owner, 2026-12-04) | docs/delivery/runs/M3/ | Exit gate cần provider thật (BLOCKED-USER, Q1 của kế hoạch M3) |
| M4 | NOT STARTED | — | — |
| M5 | NOT STARTED | — | — |
| M6 | NOT STARTED | — | — |
| M7 | NOT STARTED | — | — |
| M8 | NOT STARTED | — | — |
| M9 | NOT STARTED | — | — |
| M10 | NOT STARTED | — | — |
| M11 | NOT STARTED | — | — |
| M12 | NOT STARTED | — | — |

## M0-T05 (QA-1) — POC acceptance + fixtures + thứ tự chạy M1
Output: docs/poc/fixtures.md, docs/delivery/runs/M0/test-checklist.md. Cả 16 P (P01–P16) có acceptance pass/fail đo được, fixture (mock/test account, không credential thật), env, định dạng evidence, thứ tự chạy M1 theo dependency đề xuất, critical P01/02/03/04/05/08/10/11/12 đã đánh dấu. Chưa chạy POC nào (ngoài scope T05). Blocker: T02 (ADR-*.md, dependency-graph.md) và T04 (version-candidates.md, test-hardware.md) chưa xuất bản tại thời điểm viết (2026-12-01 13:xx) nên không đối chiếu được; các mục phụ thuộc version/hardware cụ thể (P02, P03, P05, P08, P11, P12, P13, P14, P16) đánh dấu UNKNOWN/PROVISIONAL trong 2 file trên, cần TL/DevOps bổ sung rồi QA review lại. Review độc lập (T07, QA-2) chưa thực hiện.

## Specification update v1.1
Engineering standards added; implementation and POC status unchanged. All new CI commands and dependency candidates require validation. No code or tests executed for Emza itself.

## M0-T04 (DevOps) — version candidates + test hardware
Output: docs/delivery/runs/M0/version-candidates.md, test-hardware.md (kiểm 2026-12-01 qua crates.io/GitHub/npm API và lệnh trên máy dev; không pin/cài/clone/build). Cập nhật: Rune = anomalyco/rune (owner xác nhận), pre-release, chưa tag/crates.io, toolchain upstream Rune tại commit 71add23e là Rust 1.99.1 (MSRV thực tế UNKNOWN) + git pin rev + patch 8 crate; UNKNOWN: IME Telex/VNI/Nhật, docking, multi-window giới hạn, VoiceOver, terminal widget (P01/P09/P16). Thiếu: 2 Mac Mini, tài khoản test Claude/Codex, IME VN/JP trên máy dev.

## M0-T07 (QA-2 review, PO tổng hợp) — 2026-12-01
Verdict lần 1: **FAIL**. PASS: T01. PASS có điều kiện: T02, T04. FAIL: T03 (F02), T05 (F02–F05), T06 (F08).
Evidence chạy độc lập (review.md): `python3 -I -c "<script check-graph>" docs/architecture/dependency-graph.md` exit 0; inject `desktop:runtime` exit 1; inject `P08:P02` exit 1. Quét credential `rg --hidden --no-ignore ...` exit 1, 0 dòng khớp. Chưa chạy build/CI/POC (ngoài scope M0).
Quyết định PO cho F01 (chính sách gate khi thiếu tài nguyên chỉ user cấp):
- M1 đóng được khi mỗi POC critical có evidence thật, hoặc trạng thái BLOCKED-USER + mitigation ghi rõ, chỉ khi blocker là tài nguyên chỉ user cấp (Mac Mini, tài khoản provider). Evidence mock = PROVISIONAL, không đóng ADR.
- Cạnh USER trong graph: mềm cho M1/M2; cứng cho M3 (P02–P05 cần evidence provider thật) và M5 (P11/P12 remote cần 2 Mac Mini thật).
- Tách gate local/remote: phần local của P11/P12, ADR-0006/0007 có thể đóng bằng evidence 1 máy cho M2/M4; phần remote chặn M5.
Đang sửa: F01/F05 TL; F02/F05 Security; F03/F04 QA-1; F06/F07 DevOps; F08 BA-2. Sau khi sửa: QA-2 review lại các mục đã sửa trước khi đóng M0.

## M0 rework (PO tổng hợp, 2026-12-01 13:55)
Đã sửa và tự báo cáo: F01/F05 (TL — graph exit 0, 10 đối chứng inject exit 1), F02 + nửa F05 (Security — threat-model §5 thêm TC-T05/T06/T09/T10/T13/T14/T16-01), F06/F07 + F05 test-hardware (DevOps), F08 (BA-2 — 139 MUST + 1 SHOULD, 11 gap gắn M1-07/M2-01a/M2-01b/M3-07/M7-07). Còn mở: F03/F04 (QA-1, đang làm), QA-2 review lại toàn bộ F01–F08. M0 chưa đóng.

## M0-T05 rework 2 (QA-1, 2026-12-01 ~14:10) — F02/F03/F04/F05/F10
Sửa trong `docs/delivery/runs/M0/test-checklist.md` và `docs/poc/fixtures.md` (chỉ 2 file, không chạy POC, không credential thật):
- **F02:** thêm mục "Test chuyển tiếp sau M1" — TC-T09-01 (a) M4-03a (gate chính, PASS trước khi bật delegation M4), (b) M7-07 (chạy lại); TC-T13-01 → M11-03; TC-T14-01 → M6-05; TC-T16-01 → M10-01. TC-T05/T06/T10 giữ nguyên trong Phần B (P08/P11/P12).
- **F03:** P12 header sửa "Phụ thuộc P11" → "Phụ thuộc P07, P11" (khớp `dependency-graph.md:288`); bỏ node `P14.real-account` không có trong graph, thay bằng `P02.real, P03.real, P04.real, P05.real`; Rune ghi lại là **candidate** (bản pin M1 thật UNKNOWN), khớp `fixtures.md:4`; thêm 1 nguồn duy nhất cho mọi cạnh `.real`/`.remote` trỏ `dependency-graph.md:290–296`, gồm `P12.remote: P12 P11.remote`.
- **F04:** P02/P03 thêm outcome auth 2 ca (không-account theo `dependency-graph.md:194`, và tài khoản đã cấp quyền `P0x.real`); P04 tách FAIL (1) evidence lưu trữ chưa redact (quy trình) với FAIL (2) secret lọt raw output ngoài kỳ vọng (provider/capability, ghi riêng theo tên); P13 chấp nhận evidence trap/isolation WASM, không bắt buộc process list.
- **F05:** P04 thêm bước LaunchAgent trước khi tắt OAuth (ADR-0013 dòng 45–51); P05 đổi "denylist" → method allowlist mặc định-deny (ADR-0013 dòng 34), thêm ca method lạ/chưa phân loại.
- **F10:** ghi đúng điều kiện đủ gate M1 theo quyết định PO: 16/16 POC có kết quả ghi lại (PASS/PARTIAL/FAIL/BLOCKED-USER/PROVISIONAL-mock); critical phải PASS hoặc BLOCKED-USER+mitigation; non-critical FAIL/PARTIAL không chặn M1 nhưng cần ADR/backlog follow-up và capability liên quan không được bật.
Chưa chạy POC nào (ngoài scope). Chờ QA-2 re-review lần kế tiếp.

## M0 re-review (QA-2, 2026-12-01 ~14:00) + quyết định PO
Verdict re-review: **FAIL**. Đóng: F07, F08 (traceability), F01 (gate tài nguyên). Còn mở: F02 (Critical, gate T09), F03, F04, F05, F06; mới: F10. Evidence độc lập: check-graph exit 0; inject P11:USER-hardware-p11, P02:USER-accounts-spend, desktop:runtime đều exit 1; checklist khớp 16/16 cạnh + đợt; quét credential exit 1, 0 khớp. Build/CI/POC: NOT RUN.
Quyết định PO (không bàn lại):
- **Gate T09:** tách TC-T09-01. (a) Chặn tự duyệt/tự leo quyền + audit append-only cho hành động phê duyệt/ủy quyền → item đề xuất **M4-03a** (item con M4-03 leader delegation), phải PASS trước khi bật delegation ở M4. (b) Chạy lại TC-T09-01 khi mở rộng sang Leader approve project changes/learning → **M7-07**. Owner: Security (threat), BA-2 (map), QA-1 (checklist).
- **F10 — điều kiện đủ gate M1:** mỗi POC trong 16 POC phải có kết quả tái lập được, được ghi lại (PASS / PARTIAL / FAIL / BLOCKED-USER / PROVISIONAL-mock). POC critical phải PASS, hoặc BLOCKED-USER + mitigation khi thiếu tài nguyên chỉ user cấp. POC non-critical FAIL/PARTIAL không chặn M1 nhưng phải có cập nhật ADR hoặc backlog follow-up và capability tương ứng không được bật. Cạnh cứng trong graph = "đã có kết quả ghi lại", không phải "PASS".
Đang sửa: Security (T09), BA-2 (M7-07/M4-03a), TL (F06 skeleton:34, F10 graph + decisions.md:16 + ADR-0003), DevOps (F05 allowlist, F06 license), QA-1 (F02 chuyển tiếp TC, F03, F04, F05, F10 checklist). Sau đó QA-2 re-review lần 2.

### M0 follow-up Low (QA-1, 2026-12-01 ~14:20) — F03 re-review 3
Sửa trong `docs/delivery/runs/M0/test-checklist.md` và `docs/poc/fixtures.md` (chỉ 2 file, không đổi tiêu chí chấm):
- `test-checklist.md:51` và `fixtures.md:6`: số dòng trích dẫn cũ (290–296, "dòng 296 qua dòng 295") đã lệch so với `dependency-graph.md` hiện tại — sửa thành dòng 301–307 (`P02.real`→301, `P03.real`→302, `P04.real`→303, `P05.real`→304, `P07.real`→305, `P11.remote`→306, `P12.remote`→307, "dòng 307 qua dòng 306").
- `test-checklist.md:135`: `dependency-graph.md:288` → `:299` (dòng thật của `P12: P07 P11`).
- `fixtures.md:27`: thêm "phụ thuộc P07, P11" (trước chỉ ghi P11), trích `dependency-graph.md:299`.
- `test-checklist.md:71`: "2 ca bắt buộc" sửa thành "3 ca bắt buộc" (khớp 3 ca (a)(b)(c) đã liệt kê, lỗi đếm cũ).
Chưa chạy POC, không credential thật.

### M0 rework vòng 2 — PO kiểm trên đĩa (2026-12-01 ~14:30)
- Security/BA-2/TL/DevOps/QA-1 báo xong. PO kiểm: không còn "denylist" ngoài câu giải thích trong checklist; M4-03a có ở threat-model (2), engineering map (7), checklist (1); `P14.real-account` chỉ còn trong review.md (trích dẫn finding cũ); skeleton:34 ghi 1.99.1 là toolchain upstream Rune, không phải ngưỡng sàn.
- Graph check: `python3 -I -c "$script" docs/architecture/dependency-graph.md` exit 0; `--inject-delivery 'M1:~P05'` exit 1.
- Quyết định PO: chấp nhận đề xuất TL tại dependency-graph.md:225 — POC non-critical chỉ có PROVISIONAL-mock hoặc BLOCKED-USER được xử lý như PARTIAL (không chặn M1, cần follow-up, không bật capability).
- Tồn nhỏ: version-candidates.md:128 còn câu "ghi 'chưa đối chiếu'" đã cũ (Low).
- Tiếp: QA-2 re-review lần 3.
- Quyết định user #8 (owner, 2026-12-01 ~14:35): git remote đặt trên GitHub tài khoản https://github.com/boykioyb. Tên repo mặc định `emza` (chưa xác nhận). Chưa tạo repo, chưa push; việc `git init` và tạo remote làm ở đầu M2, theo đúng quy tắc không ghi dấu AI trong commit/PR.

## M0 đóng — PASS có điều kiện (PO, 2026-12-01 ~14:50)
Re-review 3 (QA-2, review.md:207): F04 đóng; F10 đóng phần tiêu chí QA; F01/F02/F05/F07/F08 đóng. Build, CI, P01–P16 NOT RUN (ngoài scope M0).
Follow-up không chặn M0, phải xong trước khi khởi động M1:
- TL (Medium): script check-graph không bắt được cạnh cứng bị **thiếu** (bỏ `M1 → P13` vẫn exit 0). Thêm kiểm M1 có đủ 16/16 cạnh cứng P01–P16 trước khi dùng script làm gate tự động M1.
- QA-1 (Low): sửa dẫn chiếu dòng cũ ở test-checklist.md:51,135, fixtures.md:6 (graph §2.4: P12 dòng 299, .real/.remote dòng 301–307); fixtures.md:27 ghi đủ P07 + P11; P02 "2 ca bắt buộc" → 3 ca.
- DevOps (Low): version-candidates.md:128 ghi chú cũ; `interprocess` 2.4.11 dòng 64 vs 114 lệch license.
- Security (Low): threat-model.md:96 câu tổng hợp thiếu M4-03a.
- PO: đưa 6 ID đề xuất (M1-07, M2-01a, M2-01b, M3-07, M4-03a, M7-07) vào backlog.md khi lập plan M1/M2.

### M0 follow-up — PO kiểm trên đĩa (2026-12-01 ~15:00) — đóng
- TL: dependency-graph.md §2.5 `deps required` (57 cạnh), script thêm kiểm cạnh bắt buộc trực tiếp. PO chạy lại: graph thật exit 0; `--drop-delivery M1:P13` exit 1 (`ERROR required: thiếu cạnh cứng M1 -> P13`); bản tạm bỏ P13 chỉ ở dòng 332 exit 1; `--inject-delivery 'M1:~P05'` exit 1. Chưa có review độc lập của QA-2 cho phần sửa script → gộp vào review M1-T17.
- QA-1: test-checklist.md:51/71/135, fixtures.md:6/27 — PO kiểm: P02 "3 ca bắt buộc", fixtures P12 "P07, P11", dẫn chiếu 301–307 khớp graph.
- DevOps: version-candidates.md:64 `interprocess` = `0BSD OR Apache-2.0` khớp dòng 114; dòng 128 viết lại đúng hiện trạng.
- Security: threat-model.md:96 có M4-03a (chính) + M7-07 (chạy lại).
- Quét credential (sk-/ghp_/AKIA/private key) trên docs + STATUS.md: exit 1, 0 khớp.
- PO: thêm 6 ID vào backlog.md (M1-07, M2-01a, M2-01b, M3-07, M4-03a, M7-07). milestones.md: M0 DONE, M1 IN PROGRESS.

## M1 — Technical POC: bắt đầu (PO, 2026-12-01 ~15:05)
Plan: docs/delivery/runs/M1/{plan,break-task,test-checklist,review}.md. Code POC ở `poc/Pnn-<slug>/` (bỏ đi, không thuộc workspace), kết quả ở `docs/poc/results/Pnn.md`.
Đợt 0: M1-T00 toolchain pin (DevOps). Đợt 1 (P01 P08 P10 P14) mở sau khi T00 có kết quả.
Mặc định cho quyết định user #2/#3/#8: không account/chi tiêu → `.real` BLOCKED-USER; P11/P12 chạy 2 process trên 1 máy; chạy trên máy dev macOS.

### M1-T00 / M1-07 toolchain — PASS (DevOps; PO kiểm trên đĩa 2026-12-01)
- Rune rev pin `71add23e500d76f4fc62802b5b8203ed111c6c03` (upstream dev có `27807fd8` mới hơn 1 commit, không cần cho M1). Rust 1.99.1 + clippy/rustfmt/wasm32; default máy giữ 1.94.1.
- PO kiểm: `git rev-parse HEAD` trong poc/rune-upstream = rev pin; `rustup toolchain list` có 1.99.1; `cargo +1.99.1 deny --version` exit 0 (0.22.2); poc/out/hello.png là PNG 640x400. Build/run/test example `hello`: theo evidence DevOps (exit 0), PO chưa chạy lại build.
- Evidence: docs/poc/results/M1-07-toolchain.md. Chưa kiểm: GUI thật/IME/resize (P01), git dep + [patch] từ crate ngoài, build wasm32, `cargo deny check` (M2), MSRV thực của Rune.
- Tồn Low: version-candidates.md:128 còn nói cargo-deny cần ≥1.95 mà máy đang 1.94.1 — nay đã có 1.99.1 (sửa khi review M1-T17).
- Mở Đợt 1: T01 P01 (Dev-7/Dev-8), T02 P08 (Security), T03 P10 (Dev-1), T04 P14 (Dev-4).

### M1 Đợt 1 — kết quả (PO kiểm 2026-12-01 ~15:40)
| POC | Owner tự chấm | PO chấm theo gate M1 | PO chạy lại |
|---|---|---|---|
| P01 Rune UI (critical) | PARTIAL | PARTIAL — IME VI Telex / JA Hiragana thật cần thao tác tay → BLOCKED-USER (nhờ owner gõ thử); lỗi mất marker bản nháp A ở lần chạy lặp chưa rõ nguyên nhân → Dev-7 điều tra | chưa (GUI) |
| P08 sandbox (critical) | "PASS có điều kiện" | **PARTIAL** — browser whitelist chưa làm (không phải BLOCKED-USER), audit có cấu trúc PARTIAL → Security rework. Finding: `sandbox-exec (deny default)` SIGABRT trên macOS 27.0 → TL ghi ADR-0003/0008 | `run-all.sh` exit 0, ca archive REJECTED/benign EXTRACTED |
| P10 IPC (critical) | PASS local; remote BLOCKED-USER | PASS local (chờ QA-2 review) | `cargo test` 12 passed, exit 0 |
| P14 vault/SQLite | PASS | PASS (chờ QA-2 review). Ghi chú: scope FTS do hàm `search()` ép, MATCH thô lộ vault khác → phụ thuộc P13 chặn plugin chạm DB | `cargo test` 6 passed, exit 0 |
Quét credential docs + 4 thư mục POC: exit 1, 0 khớp.
Đợt 2 mở (phụ thuộc T02/T03 đã có kết quả; phần P08 còn thiếu là browser/audit, không phải thứ P02/P03/P09/P11/P13 dựa vào): P09 Dev-2, P13 Dev-3→P03 Dev-3, P02 Dev-1→P11 DevOps+Dev-1.

### M1 Đợt 1 rework + Đợt 2 (phần đầu) — PO kiểm 2026-12-01 ~16:10
| POC | Owner | QA review | PO chấm | PO chạy lại |
|---|---|---|---|---|
| P01 Rune UI | Dev-7: lỗi mất marker 0/10 lượt native, nguyên nhân cũ UNKNOWN; đã có checklist kiểm tay | — | PARTIAL, chờ owner kiểm tay IME (P01.md) | chưa (GUI) |
| P08 sandbox | Security: PASS (browser qua allowlist proxy, audit JSON 6 kênh) | chưa | **PARTIAL** — TL kiểm lại: `(deny default)` chạy được khi thêm `(allow file-read* (literal "/"))`; kết luận "default-deny không khả thi" trong P08.md sai → Security chạy lại mục 0, 2–4 dưới deny default | `run-all.sh` exit 0 |
| P10 IPC | Dev-1: PASS local | QA-2: PARTIAL — cursor tương lai nhận `caught_up` | PARTIAL → Dev-1 sửa | `cargo test` 12 passed |
| P14 vault | Dev-4: PASS | QA-2: PARTIAL — `cargo fmt --check` exit 1 | PARTIAL → Dev-4 sửa | `cargo test` 6 passed; fmt exit 1 (xác nhận) |
| P09 PTY | Dev-2: 5/5 | chưa (Dev-5) | chờ review | `cargo test` 5 passed; fmt exit 0 |
| P13 plugin | Dev-3: 5/5 | chưa (QA-2) | chờ review | `cargo test` 6 passed; fmt exit 0 |
| P02 Claude Code | Dev-1: (a)(b) PASS, (c) BLOCKED-USER; stream/interrupt PARTIAL | chưa (QA-1) | chờ review | `cargo test` 9 passed; fmt exit 0 |
- ADR: TL cập nhật ADR-0003/0005/0008/0010 + decisions.md (vẫn Proposed). PO áp mặc định TL đề xuất: B1 Seatbelt `(deny default)` làm biên chính, tắt capability làm fallback (không tự lùi về `allow default`), smoke test default-deny lúc node khởi động. owner có thể đổi.
- Phát hiện P02: lỗi auth Claude Code không có mã máy-đọc-được, adapter nhận bằng chuỗi `Not logged in` → rủi ro đổi câu chữ/locale.
- Quét credential docs + poc (trừ target, rune-upstream): 0 khớp.
- Giao tiếp: Dev-3 P03; DevOps + Dev-1 P11 (sau khi Dev-1 sửa P10).

### M1 — cập nhật 2026-12-01 15:10 (PO)
PO chạy lại: P10 `cargo test` 14 passed (có `future_cursor_is_an_explicit_error_not_caught_up`), fmt exit 0; P14 fmt --check exit 0, test 6 passed; P11 bản Dev-1 test 4 passed, bản DevOps `scripts/run-local.sh` exit 0 (42 PASS, 0 FAIL); P03 test 6 passed, fmt exit 0; P08 `run-all.sh` exit 0, 0 FAIL. Quét credential docs/ + poc/: chỉ khớp regex trong lệnh quét ở M0/review.md:103 (không phải secret).

| POC | Người làm | Review độc lập | PO chấm |
|---|---|---|---|
| P01 Rune UI | PARTIAL | — | PARTIAL, chờ owner kiểm tay IME (BLOCKED-USER) |
| P08 sandbox | PASS (rework 3, dưới `(deny default)`) | TL kiểm lại cơ chế | **PASS** |
| P10 IPC | PASS local, fix FutureCursor | QA-2 re-review đang chạy | chờ re-review |
| P14 vault | PASS, fmt đã sửa | QA-2 PARTIAL (chỉ fmt) | **PASS** (finding duy nhất đã đóng, PO xác nhận fmt exit 0) |
| P09 PTY | 5/5 | Dev-5 PASS (F01–F03 Minor, Dev-2, để M2) | **PASS** |
| P13 plugin | 5/5 | QA-2 PASS | **PASS** |
| P02 Claude Code | (a)(b) PASS, (c) BLOCKED-USER | QA-1 PARTIAL — P02-F01 Major: CLI mở 3 kết nối HTTPS khi chưa đăng nhập | PARTIAL → Security xác định đích egress |
| P11 multinode | PASS local PROVISIONAL (2 bản Dev-1/DevOps), remote BLOCKED-USER | QA-2 đang review | chờ review; TL chọn bản tham chiếu + exit code |
| P03 Codex | PARTIAL (initialize thiếu capability map) | QA-1 đang review | chờ review |

Đang chạy: Security P02-F01; QA-2 re-review P10 + review P11; QA-1 review P03; TL quyết định P11. Chưa mở: P04–P07, P12, P15, P16.

### 2026-12-01 15:20 — PO chấm sau review P10/P11/P02-F01/P03; mở đợt 3
PO chạy lại: P10 `cargo test --offline` 14 passed exit 0; P11 (bản Dev-1) 4 passed exit 0; P02 9 passed exit 0. Đã đối chiếu review.md mục P10, P11, P03 và P02.md mục P02-F01, P11.md mục "Quyết định TL".

| POC | Review | PO chấm |
|---|---|---|
| P10 IPC (critical) | QA-2: PASS local, P10-F01 đóng | **PASS** local; remote BLOCKED-USER (M5) |
| P11 multinode | QA-2: PASS local cả 2 bản; DevOps sửa 5 dòng PASS vô điều kiện | **PASS** local PROVISIONAL (theo bản Dev-1); remote BLOCKED-USER. Hợp nhất theo ADR-0004 #7 là việc theo sau |
| P02 Claude Code | QA-1 PARTIAL; P02-F01 đã xác định: đích `api.anthropic.com`, tôn trọng `HTTPS_PROXY`, `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` → 0 CONNECT | **BLOCKED-USER + mitigation**: phần không-account PASS; stream/interrupt/resume/compact thật cần account → P02.real (M3). F02 locale → backlog M2 (Dev-1) |
| P03 Codex | QA-1 PARTIAL; `initialize` thiếu field là do schema upstream 0.167.0, capability ở `modelProvider/capabilities/read` | PARTIAL → Dev-3 kiểm RPC capability offline + F02; Security xác định egress P03-F01 |

PO chốt (mặc định, ADR vẫn Proposed tới T17): P11 lấy bản Dev-1 làm tham chiếu + script đo của DevOps chạy trên binary Dev-1; exit code node 64/65/76/77/78 theo ADR-0004. Claude Code con do Emza spawn mặc định đặt `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`, egress allowlist tối thiểu `api.anthropic.com:443` (đưa vào ADR-0013/P08 ở T17).

Đợt 3 mở: T10 P04 (Security + Dev-3), T11 P06 (Dev-2), T12 P15 (DevOps), T13 P16 phần browser headless (Dev-6; phần Rune semantic chờ P01). Việc sửa: Dev-1 + DevOps hợp nhất P11; Dev-3 P03-F02 + capability RPC; Security P03-F01.
Chưa mở: T14 P05 (chờ T10), T15 P07 (chờ T11), T16 P12 (chờ T15). P01 chờ owner kiểm tay IME.

### 2026-12-01 — PO chấm đợt 3 (sau khi tự chạy lại)
Lệnh PO tự chạy lại (`cargo test --offline`): P11 7 passed (exit 0), P03 8 passed (exit 0), P06 3 passed (exit 0). P16 `evidence/final-run.log` kết thúc bằng exit=0: proxy cho qua example.com và chặn example.net.

| POC | Trạng thái | Ghi chú |
|---|---|---|
| P08, P09, P13, P14 | PASS | |
| P10 | PASS local | |
| P11 | PASS local PROVISIONAL | DevOps đang sửa harness: dùng binary của Dev-1, kiểm exit code thật, dọn evidence/ |
| P02 | BLOCKED-USER + mitigation | Egress allowlist api.anthropic.com:443 + CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 |
| P03 | BLOCKED-USER + mitigation | Phần không cần account đạt. Codex gọi ra chatgpt.com và github.com, có tôn trọng HTTPS_PROXY nhưng không có cờ tắt, nên mitigation là proxy allowlist. P03.real chuyển sang M3 |
| P04 | PARTIAL | Security xong phần cô lập profile. Dev-3 làm adapter, sau đó QA-1 review |
| P06 | Self-PASS 3/3 | Chờ Dev-5 review |
| P16 | PARTIAL | Phần browser/proxy đạt. Phần Rune bị chặn vì phụ thuộc P01. Chờ Dev-5 review |
| P01 | PARTIAL | Chờ người dùng kiểm tay IME (Telex, Hiragana) |
| P07 | Đã mở | TL + Dev-4 làm, QA-2 review. TL làm thêm T17 (ADR-0013 egress) |
| P15 | Chưa bắt đầu | DevOps làm sau khi xong harness P11 |
| P05, P12 | Chưa mở | P05 mở sau P04, P12 mở sau P07 |

Blocker: DevOps chạy 2 thread ghi đè scripts/ của nhau lúc 15:19–15:20, nên evidence/ P11 đang lẫn 1 lần chạy FAIL (1/70). DevOps đang dọn.

### 2026-12-01 15:45 — PO kiểm sau review P06/P16 (Dev-5), P07 (Dev-4), P11 hợp nhất (DevOps)
| POC | Bằng chứng PO tự kiểm | Trạng thái |
|---|---|---|
| P06 | Dev-5 review: PASS, 14 ca phá; F01–F03 Minor (Dev-2) | PASS (Git local; adapter mock PROVISIONAL) |
| P16 | Dev-5: P16-A PASS; P16-F02 Major — proxy không kiểm cổng (`CONNECT example.com:80` lọt) | PARTIAL; P16-B BLOCKED-USER qua P01; F02/F04 giao Security |
| P07 | `cargo test --offline` exit 0 (2+11 passed) | Tự PASS, PROVISIONAL-mock; chờ QA-2 review |
| P11 | evidence/run-*.txt: 6 lượt cuối 71 PASS/0 FAIL, 2 lượt FAIL cũ giữ làm bằng chứng; harness/ DEPRECATED | PASS local PROVISIONAL; chờ QA-2 re-review |
| P04 | Security: phần cô lập PASS. Dev-3 dừng giữa chừng (hết hạn mức Codex tới 18:21), để lại src/lib.rs dở | PARTIAL; adapter giao lại Dev-2 |
| P15 | chưa tạo thư mục | Giao DevOps |
| P12 | — | TL + Dev-4 mở nếu break-task cho phép |
| ADR-0013 | Dev-4 chèn mục egress allowlist | TL rà lại + bổ sung host:port; Proposed |

### 2026-12-01 15:50 — Quyết định của owner: ưu tiên UI + tính năng
- Owner: "đang bị review chặn quá, ưu tiên lên UI với tính năng trước".
- M1 không còn chặn việc khởi động M2/M3. POC còn mở (P04 adapter, P05, P12, P15, sửa proxy P16-F02/F04) vẫn chạy song song; review QA chuyển sang **không chặn**: review sau, finding Major về bảo mật vẫn phải sửa trước khi bật tính năng liên quan.
- Bắt đầu lát cắt dọc UI trên mock provider: Rust workspace tối thiểu + native shell (Rune) + group/thread/chat/composer + streaming từ mock. Phần nền M2 chỉ làm phần lát cắt UI cần.
- Ngoại lệ so với quy tắc gate M1 trong dependency-graph.md/plan.md; TL ghi ADR ngoại lệ (Proposed). Không đổi chuẩn MUST về secret, egress, credential.
- Rủi ro lớn nhất: P01 (Rune IME Telex/Hiragana) chưa kiểm tay — nếu fail thì shell UI phải đổi hướng.

### 2026-12-01 ~15:50 — TL: P07 review + M1-T17
| Lệnh (TL chạy lại) | Thư mục | Exit | Kết quả |
|---|---|---:|---|
| `cargo fmt --all -- --check` | `poc/P07-handoff/` | 0 | sạch |
| `cargo clippy --all-targets --offline -- -D warnings` | `poc/P07-handoff/` | 0 | 0 warning |
| `cargo test --offline` | `poc/P07-handoff/` | 0 | 11 integration + 2 unit test pass |
| Probe TL ngoài repo, `cargo test --offline -- --nocapture` | `<scratch>/drafts/p07-review` | 0 | in quan sát: khóa PEM bị redact sót (F1), panic UTF-8 (F2), git của workspace chạy lệnh qua fsmonitor/filter/textconv/ext-diff (F3), `max_tokens=` bị nhận nhầm là secret (F4) |

- P07: TL chấp nhận PASS 3/3 checklist, PROVISIONAL-mock. Mục "Redaction" hạ xuống PARTIAL. F1/F3 High thành yêu cầu trước M4, ghi vào ADR-0006. Không sửa code POC.
- T17: ADR-0013 mục egress thêm quy tắc 4–8: deny-all của Codex vẫn chạy, chặn bypass proxy, Seatbelt chỉ mở cổng loopback (chưa kiểm), không thay env allowlist, khớp `host:port` (P16-F02). ADR vẫn Proposed.
- File TL đổi: `docs/adr/ADR-0013-cloud-cost-account-terms.md`, `docs/adr/ADR-0006-checkpoint-format-native-portability.md`, `docs/adr/decisions.md`, `docs/poc/results/P07.md` (mục "Đánh giá TL"), `STATUS.md`. Không đổi `poc/P07-*`.
- Sự cố: ~15:28 TL ghi đè `Cargo.toml` và `src/lib.rs` của Dev-4 trong `poc/P07-handoff/`, do tạo file mà không kiểm thư mục trước. Dev-4 đã viết lại.
- Còn mở: QA-2 chưa xác minh độc lập; `P07.real` BLOCKED-USER; Seatbelt chỉ mở cổng proxy loopback chưa kiểm.

### 2026-12-01 ~16:15 — TL: ADR-0013 egress + mở M1-T16/P12
- ADR-0013, mục "Egress allowlist cho từng CLI": đã đối chiếu P02-F01, P03-F01. Quy tắc 7 viết lại theo hướng sau:
  - allowlist so theo `host:port` (chỉ `:443`), chuẩn hóa host trước khi so (P16-F02/F03);
  - deny đích là IP literal;
  - deny cả khi IP sau phân giải không public: loopback, RFC 1918, link-local/metadata, CGNAT, ULA, IPv4-mapped;
  - kết nối tới đúng IP đã kiểm (P16-F04).
  - Chưa kiểm: Security đang sửa proxy P08. ADR vẫn **proposed**. `docs/adr/decisions.md` đã cập nhật theo.
- P12 được mở vì P07 và P11 đã có kết quả (`plan.md:24`).
  - Thiết kế nằm trong `docs/poc/results/P12.md`: lease và epoch đặt trong SQLite, CAS, effect journal, dedupe theo correlation_id, relay netcut (không dùng sudo/pfctl), fake clock, ca T1–T9, không HA.
  - Dev-4 triển khai trong `poc/P12-partition/` (thread "P12 partition/crash (M1-T16)").
  - Lệch break-task: owner trên break-task là Dev-1; theo PO 9f47f12d thì TL làm thiết kế, Dev-4 làm phần dữ liệu và triển khai. QA-2 xác minh.
  - Trạng thái: **ĐANG CHẠY**, chưa có kết quả.

### 2026-12-01 ~17:00 — TL: đổi ưu tiên sang M2 lát cắt UI (assignment 92b6eb48)
- **ADR-0016 (proposed):**
  - M1 không chặn việc *bắt đầu* M2/M3; lát cắt M3 (shell, group/thread/chat/composer, streaming) kéo lên chạy trên mock.
  - Review QA không chặn; gate chặn là `scripts/ci-local.sh`.
  - Finding Major bảo mật vẫn chặn tính năng liên quan.
  - Ngoại lệ "crate rỗng": crate có nội dung tối thiểu + README.
  - Không đổi `dependency-graph.md` và exit gate M2/M3; check-graph vẫn exit 0.
  - Bảng ADR trong `docs/adr/decisions.md` đã thêm dòng.
- **Run docs M2:** `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`.
  - 20 task có owner, dependency, acceptance, evidence, non-goals: UI Dev-7/Dev-8, backend Dev-3/Dev-1/Dev-4, QA Dev-6/Dev-5, CI DevOps.
  - M2-T00 (A-IME kiểm tay) là gate cho composer M2-T13.
- **Workspace skeleton (M2-T01, DONE):**
  - 15 member: `crates/{domain,application,protocol,client,transport,storage,runtime,plugin-host,design-system,telemetry}`, `sdk`, `packages/providers/mock`, `apps/{desktop,server}`, `xtask`.
  - Rust 1.99.1, edition 2024, Rune rev `71add23e` + 9 patch.
  - Lint workspace: `unsafe_code=forbid`, deny unwrap/expect/panic/todo ngoài test.
  - `cargo xtask check-architecture` kiểm graph, forbid, cycle, external allow/deny, README, `[lints]`.

| Lệnh (repo root, offline) | Exit | Kết quả |
|---|---:|---|
| `cargo generate-lockfile --offline` | 0 | 458 package, `Cargo.lock` mới |
| `cargo build --workspace --offline --locked` | 0 | gồm Rune |
| `cargo fmt --all -- --check` | 0 | sau `cargo fmt --all` |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 | sau khi tách type `ForbidRule` (lần đầu exit 101, `type_complexity`) |
| `cargo test --workspace --offline --locked` | 0 | 22 test, gồm 2 test Rune `Runtime` headless |
| `cargo xtask check-architecture` | 0 | 15 crate, 25 cạnh nội bộ, 5 cạnh ngoài |
| `cargo xtask check-architecture --inject domain:storage` (cùng `desktop:storage`, `providers-mock:storage`, `--inject-ext domain:tokio`, `application:rusqlite`) | 1 | bắt đúng cạnh cấm |
| check-graph / `--inject-crate domain:storage` | 0 / 1 | PASS |
| `scripts/ci-local.sh` | 0 | 9/9 gate đúng kỳ vọng; log `docs/delivery/runs/M2/evidence/ci-local-20261201.txt` |
| `git init -b main` | 0 | local, **chưa commit, không remote** (baseline commit + quét secret là M2-T01c) |

- **File tạo:**
  - Root: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `.editorconfig`, `.cargo/config.toml`, `.gitignore`.
  - Mỗi member: `Cargo.toml`, `src/*`, `README.md`.
  - `scripts/ci-local.sh`, `docs/adr/ADR-0016-delivery-priority-exception-ui-slice.md`, `docs/delivery/runs/M2/*`.
- **File sửa:** `docs/adr/decisions.md`, `STATUS.md`. Không đụng `poc/`.
- **P12:** HOÃN theo PO. Dev-4 đã ghi trạng thái vào `docs/poc/results/P12.md` (chưa tạo code, T1–T9 chưa chạy).
- **Chưa kiểm:**
  - `cargo deny` (cần mạng cho advisory DB, task M2-T01b).
  - Mở cửa sổ `emza-desktop` trên màn hình thật (mới test headless).
  - A-IME (BLOCKED-USER, cần người gõ).
  - Review độc lập cho T01 (DevOps, không chặn).

### 2026-12-01 16:10 — PO: kết quả đợt M1 cuối + mở việc M2 lát UI
- PO chạy lại: P04 `cargo test --offline` exit 0 (7 pass); P15 exit 0 (6 pass); `test_allowlist_proxy.py` exit 0; workspace build/clippy -D warnings/fmt --check exit 0.
- P04 adapter (Dev-2) xong, PARTIAL tổng vì P04.real BLOCKED-USER. P15 PASS local PROVISIONAL-mock (DevOps, chưa review). P16-F02/F03/F04 đã sửa ở proxy P08 (Security; TOCTOU DNS rebinding động chưa test). P11 re-review QA-2: PASS local (P11-R01 số lượt lệch, owner DevOps). P07 QA-2: PARTIAL (P07-Q1 High redaction lọt dạng biến đổi, owner Dev-4, trước M4).
- M2 giao: T02 Dev-2 (thay Dev-3 hết hạn mức), T10 Dev-8, T11 Dev-7, T03 Dev-4, T04 Dev-1, T01b/T01c DevOps. T00 (IME) chờ owner.

### 2026-12-01 16:15 — TL: ghi default PO cho A-IME (assignment 92b6eb48)
- Chưa có người gõ A-IME (M2-T00). Default PO: Dev-7 làm T11 (shell) rồi T14 (chat); **T13 composer BLOCKED** tới khi A-IME-1…4 PASS. Không dựng composer tạm ngoài Rune.
- Sửa `docs/delivery/runs/M2/break-task.md` (mục "Cập nhật 16:15"; T02 người làm Dev-3 → Dev-2 theo PO 16:10) và `test-checklist.md` dòng S4 (NOT RUN → BLOCKED).
- Không chạy lại `scripts/ci-local.sh` lúc này: Dev-7 (`apps/desktop/src/shell/`), Dev-8 (`crates/design-system/src/components/`) và `crates/application/src/ports.rs` đang được sửa song song; kết quả gate sẽ không đại diện. Gate chạy lại ở mỗi task DONE.
- Còn mở: người gõ A-IME (owner hoặc người được chỉ định); T05/T07 vẫn ghi Dev-3, PO chốt lại khi T04 xong.

## M2-T01b/T01c (DevOps, 2026-12-01)
- deny.toml + gate cargo-deny bật mặc định; `EMZA_CI_DENY=1 scripts/ci-local.sh` exit 0; secret-scan 0 finding; baseline commit local, pre-push hook cài. Chi tiết: docs/delivery/runs/M2/break-task.md (mục Evidence M2-T01b/T01c).

## M2-T05 (Dev-2, 2026-12-01)

- Plugin-host chạy mock T04 qua SDK stdio, chuyển update sang `application::provider::ProviderSession`. Đã bỏ cạnh cấm tới protocol và mở lại re-export SDK version cho server. T07/T08 chịu trách nhiệm tạo envelope.
- `cargo test -p emza-plugin-host --offline --locked` exit 0 (17 PASS), `cargo xtask check-architecture` exit 0, `scripts/ci-local.sh` exit 0 (cargo-deny dùng advisory cache offline), secret scan exit 0.
- Phạm vi thay đổi gồm `crates/plugin-host`, port ở `crates/application`, mục tương ứng trong Cargo.lock và hồ sơ T05. Chưa kiểm E2E daemon, sandbox hoặc cleanup tiến trình hậu duệ. Evidence ở `docs/delivery/runs/M2/break-task.md`.

## 2026-12-01 — M2-T16a nguồn event desktop (Dev-2)

- Thêm `apps/desktop/src/live_source.rs` và khai báo module trong `main.rs`. Selector chọn client T09 hoặc playback debug ở một điểm. Poll trả `EventEnvelope`, cung cấp trạng thái S6 và giữ reconnect khi live mất kết nối.
- `cargo test -p emza-desktop --offline` exit 0, 44 PASS lần cuối. CI exit 0 trước thay đổi song song, lần chạy sau exit 1 do fmt và test redact của telemetry. [Evidence M2-T16a](docs/delivery/runs/M2/break-task.md#evidence-m2-t16a-khang-2026-12-01).
- Chờ T08a/T16 để chọn nguồn từ startup và xác minh daemon UDS, banner thật và E2E. QA chưa xác minh độc lập.

## M2-T14 — S3 Chat preview (Dev-7, 2026-12-01)

- SUBMITTED. Replay 7/7 fixture T10a trong chat Rune, gồm Dừng/timeout/ack, Retry giữ lỗi, Unknown, cuộn bám đáy và virtual rows.
- Headless 9/9 exit 0, desktop 44/44 trong CI, build và 6 ảnh dark/light exit 0. `scripts/ci-local.sh` exit 1 chỉ ở format server, telemetry và transport. Chi tiết lệnh, file và evidence T14 (`docs/delivery/runs/M2/evidence/T14/README.md`).
- S3-2 debug p95 49,06 ms, max 51,82 ms. Còn kiểm hiệu năng native, VoiceOver và lịch sử/reconnect/reopen sau kết nối client. Composer vẫn chờ T13/IME.

### M2-T08b — Wiring daemon (Dev-3, 2026-12-01)
- Backend thật nối transport, worker runtime, SQLite và plugin-host qua cấu hình; mock chỉ bật ở kênh dev/test. Bổ sung truy vấn SQLite có scope/limit và sửa chuyển trạng thái khi mock mở tool trước delta đầu.
- `CARGO_NET_OFFLINE=true cargo test -p emza-server -p emza-storage -p emza-runtime` exit 0, 28 test gồm 9 wiring và đủ sáu scenario T04. `scripts/ci-local.sh` exit 0, gồm cargo-deny offline với advisory cache.
- Bằng chứng in-process gồm replay kể cả mở lại SQLite, interrupt ACK, provider exit thành `run.failed` và worker độc lập subscriber. E2E desktop/UDS và khôi phục run sau daemon crash chưa kiểm ở T08b.

### 2026-12-01 20:44 — TL: tách việc song song cho MVP (assignment 09be7039)
- Quyết định PO 20:32 đã ghi vào `docs/delivery/runs/M2/break-task.md`, mục "Cập nhật 2026-12-01 20:40".
  - T08 tách thành T08a (Dev-1: transport + `main.rs`) và T08b (Dev-3: `wiring.rs`).
  - T16 tách thành T16a (Dev-2: `live_source.rs`), T16b (Dev-4: `scripts/e2e-slice.sh`) và T16c (Dev-7: bật UI với daemon thật, sau T14).
  - TL thêm T02b (wire request/response trong `emza-protocol`, DONE) và T09b (Dev-4: UDS transport trong `crates/client`).
  - **T13 bỏ chặn có điều kiện:** làm sau T14 bằng ô nhập Rune, không web view. Không DONE và không phát hành tới khi A-IME-1…4 PASS. IME fail thì ghi ADR và có thể làm lại.
  - T17 QA chạy song song, không chặn.
- Đã chốt bảng ranh giới file (mỗi đường dẫn một chủ) và 6 hợp đồng: wire T02b, seam `wiring::backend() -> Result<_, (u8, String)>`, env daemon, chọn kịch bản theo daemon, pull `run_events`, exit code.
  - Env và exit code ghi theo code thật lúc 20:44: hỗ trợ cả `EMZA_PROVIDER*` tường minh và lối tắt `EMZA_MOCK_*`.
  - Mock chỉ chạy ở dev/test. Kênh stable không có provider ngầm và trả exit 78.
- Đã nhắn ranh giới và việc cụ thể cho Dev-1, Dev-3, Dev-4, Dev-2, Dev-7. Việc giao Dev-3 (đổi chữ ký `backend()`) thất bại vì tài khoản Codex của Dev-3 hết lượt tới 01:25 ngày 02/12. Lúc 20:41 đã có người sửa xong chỗ này trong `wiring/worker.rs`.
- Evidence T02b (các lệnh chạy với `CARGO_TARGET_DIR=target/tl-t02b`):
  - `cargo test -p emza-protocol --offline --locked` exit 0 (16 unit + 9 fixture).
  - `cargo clippy -p emza-protocol --all-targets --offline --locked -- -D warnings` exit 0.
  - `cargo fmt -p emza-protocol -- --check` exit 0.
- Evidence seam server (20:44, cùng target dir):
  - ~20:38 `cargo check -p emza-server --offline --locked` exit 101 (E0308); 20:44 chạy lại exit 0.
  - `cargo test -p emza-server --offline --locked` exit 0 (9 passed).
  - `cargo build -p emza-server -p emza-providers-mock --offline --locked` exit 0.
- Chạy tay daemon, socket và DB nằm trong thư mục tạm 0700 (không đụng `~/.emza`):
  - Thiếu `EMZA_PROVIDER`, kênh mặc định: exit 78.
  - `EMZA_PROVIDER=mock` với `EMZA_CHANNEL=stable`: exit 78.
  - `EMZA_PROVIDER=mock` với `EMZA_CHANNEL=test` (scenario usage): có socket, log `listening`, DB thư mục `drwx------`, file `-rw-------`. Dừng bằng SIGTERM ra exit 143: daemon chưa có xử lý tắt êm, ghi nhận để T08a xem.
- Finding (Low, `apps/server/src/wiring.rs:57-66`): ở kênh stable mà thiếu `EMZA_PROVIDER`, daemon báo "mock provider requires dev or test channel" thay vì "provider selection is missing". Mã thoát đúng nhưng thông điệp gây hiểu nhầm cho vận hành. Đã giao Dev-3, làm sau khi tài khoản Dev-3 có lại lượt dùng.
- File đã đổi: `crates/protocol/src/control.rs` (mới), `crates/protocol/src/lib.rs` (+2 dòng), `docs/delivery/runs/M2/break-task.md`, `docs/delivery/runs/M2/test-checklist.md` (dòng S4), `STATUS.md`.
- Chưa kiểm:
  - Chưa chạy lại `scripts/ci-local.sh` vì nhiều người đang sửa song song.
  - Chưa kiểm transport và client đã chuyển sang type của protocol chưa (lúc 20:44 `ThreadDto` vẫn là struct riêng; Dev-1 đang sửa transport).
  - Lỗi test redact của telemetry (Dev-2 báo) chưa xác minh lại.
  - Chưa có E2E qua UDS.

## M2-T12/T15 · Sidebar, Inspector và banner (Dev-8, 2026-12-01)

- T12 PASS headless S2-1…S2-6. Tạo group/thread, tìm Việt/Nhật, ⌘N, F2, unread và trạng thái run trên danh sách ảo hóa.
- T15 SUBMITTED mock. Inspector mở theo footer từng lần chạy, hiện observed/Unknown và che trường tự do trong Raw Events/clipboard. Banner giữ dữ liệu cũ rồi mô phỏng reconnect/restored. Điểm cắm ở `main.rs`, `shell/{mod,state,view,actions}.rs` và hook chat T14. Feature ở `apps/desktop/src/{sidebar,inspector,banner}`. Dùng lại fixture T10a cùng Theme/component của design-system.
- `scripts/ci-local.sh` exit 0, desktop 64 test pass. `cargo check -p emza-desktop --release --locked --offline` exit 0. Build và 5 ảnh `--snap` exit 0. T12 (`docs/delivery/runs/M2/evidence/T12/README.md`) · T15 (`docs/delivery/runs/M2/evidence/T15/README.md`).
- Chờ T13/T16c cho draft, Send và daemon thật. Wire hiện thiếu queue wait và full tool output an toàn. Hiệu năng native và VoiceOver chờ QA.

## M2-T13 + M2-T16c · Composer và desktop với daemon thật (TL làm thay Dev-7, 2026-12-01 21:30)

- **T13 SUBMITTED (chờ A-IME).** Composer là ô nhập Rune native (không web view): nhiều dòng, Enter gửi / Shift+Enter xuống dòng, khóa gửi khi run đang chạy (vẫn gõ được), Dừng → `run.interrupt`, hiện lỗi `run.failed`, không gửi khi IME đang preedit. 15 test headless PASS; 4 mutation (busy guard, IME guard, 2 chỗ giữ focus) đều bị test bắt. Evidence T13 (`docs/delivery/runs/M2/evidence/T13/README.md`).
- **T16c SUBMITTED.** Một lệnh `scripts/dev-desktop.sh` build và chạy daemon thật (kênh dev + mock) trên socket trong thư mục tạm 0700, rồi mở app ở chế độ live. Release luôn live; debug cần `EMZA_DESKTOP_SOURCE=live`. Token/context không có thì hiện "Unknown". Evidence T16c (`docs/delivery/runs/M2/evidence/T16c/README.md`).
- Lỗi tìm thấy nhờ test daemon thật: sau Enter ô nhập mất focus. Đã sửa bằng `TextEdit::clear()` / `replace_text()` thay vì tạo `TextEdit` mới.
- Lệnh (`CARGO_TARGET_DIR=target/tl-t02b`):
  - `scripts/ci-local.sh` exit 0, 251 test pass, 0 fail, 1 ignored (log (`docs/delivery/runs/M2/evidence/T13/ci-local-20261201.txt`)).
  - `scripts/dev-desktop.sh --check` exit 0, 3/3 kịch bản `usage`, `no_usage`, `slow` với daemon thật (log (`docs/delivery/runs/M2/evidence/T16c/dev-desktop-check-20261201.txt`)).
  - `cargo test --offline --locked -p emza-desktop` exit 0, 79 pass, 1 ignored (test daemon thật, chạy qua `--check`).
  - Mở cửa sổ native: daemon, mock và app chạy; SIGTERM → rc 130, không còn tiến trình hay thư mục tạm.
- File đổi:
  - `apps/desktop/src/chat/{composer.rs,state.rs,live.rs,mod.rs,tests_composer.rs,tests_live_daemon.rs}`
  - điểm nối live trong `apps/desktop/src/main.rs`, `apps/desktop/src/shell/{mod,state,actions,view}.rs`
  - `scripts/dev-desktop.sh` (mới)
  - `docs/delivery/runs/M2/{break-task.md,test-checklist.md}`, `docs/delivery/runs/M2/evidence/{T13,T16c}/`, `STATUS.md`
- Blocker và chưa kiểm:
  - A-IME-1…4 cần người gõ bằng bộ gõ thật (BLOCKED-USER). Headless chỉ mô phỏng preedit.
  - Gửi bằng bàn phím thật trên cửa sổ native chưa được người kiểm.
  - Chưa làm: S4-3 đính kèm, S4-4 draft theo thread và qua khởi động lại, chuẩn hóa NFC, hộp thoại "Dừng rồi gửi", tải lại lịch sử khi mở lại UI. Sidebar còn group mẫu "research".

## M2-T14-F01 + ảnh native T16c (TL làm thay Dev-7, 2026-12-01 21:50)

- **T14-F01 FIXED** (Major, chờ Dev-5 xác nhận). Lỗi run trong chat chỉ hiện mã đã biết kèm thông điệp cố định (`chat/view.rs` `safe_error`); message từ wire và mã lạ không lên màn hình hay nhãn a11y. Có test hồi quy `t14_f01_error_text_from_the_wire_is_never_shown` (3 ca, giá trị FAKE). 2 mutation đều exit 101.
- **Ảnh cửa sổ native với daemon thật** (`screencapture -l`) trong `docs/delivery/runs/M2/evidence/T16c/`:
  - `native-streaming.png`: kịch bản `slow`, đang stream, nút Dừng;
  - `native-done-usage.png`: kịch bản `usage`, Hoàn tất, `tokens: 14 (observed)`, công cụ Read;
  - `native-error-masked.png`: kịch bản `error`, `provider_quota` đã che.
  - Nhập liệu bằng sự kiện chuột/bàn phím tổng hợp chạy nền (click ô nhập, chữ, Return), đi qua đường gửi thật của app. Không có hook giả. Đây không phải người gõ, không thay A-IME.
- **T16c-F01 (mới, Minor) FIXED**: ảnh đầu cho thấy chuỗi không có chỗ ngắt tràn ra ngoài cửa sổ. Đã thêm `.wrap_anywhere()` ở `chat/view.rs` và `chat/format.rs`. Test `t16c_long_unbroken_token_wraps_inside_the_transcript`; bỏ từng fix thì test fail. Ảnh trước khi sửa: `native-streaming-overflow-before-fix.png`.
- Lệnh (`CARGO_TARGET_DIR=target/tl-t02b`):
  - `cargo test -p emza-desktop --offline --locked`: exit 0, 81 pass, 1 ignored.
  - `scripts/ci-local.sh`: exit 0, 253 pass (log (`docs/delivery/runs/M2/evidence/T16c/ci-local-20261201-f01.txt`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T16c/dev-desktop-check-20261201-f01.txt`)).
  - Sau mỗi lần mở app: SIGTERM, còn 0 tiến trình và 0 thư mục `/tmp/emza-desktop.*`.
- File đổi:
  - `apps/desktop/src/chat/{view.rs,format.rs,tests_composer.rs}`
  - `docs/delivery/runs/M2/{review.md,break-task.md,test-checklist.md}`
  - `docs/delivery/runs/M2/evidence/{T13/README.md,T16c/}`
  - `STATUS.md`
  - Không sửa `crates/design-system` (thử sửa `StreamText` rồi trả lại; phần diff còn lại của file là thay đổi font có từ trước).
- Còn mở:
  - A-IME-1…4 BLOCKED-USER.
  - Dev-8: dùng chung `safe_error` với inspector (hiện chỉ map 3 mã); chuyển `.wrap_anywhere()` vào `StreamText`; ô bảng trong `format.rs` chưa sửa.

## M2-T13/T16c rework theo 4 điểm PO (TL làm thay Dev-7, 2026-12-01 ~22:00)

- **1. T14-F01:** test hồi quy `t14_f01_error_text_from_the_wire_is_never_shown` có thêm ca dùng đúng chuỗi PO đưa: `provider_quota` + `"Bearer abc123 /Users/demo/.ssh"`. Chuỗi gốc không xuất hiện trong text hay nhãn; nhãn là `provider_quota · Provider báo đã hết hạn mức.`. Mutation thay `safe_error` bằng message gốc exit 101.
- **2. Phím không vào ô nhập trên cửa sổ thật:**
  - Nguyên nhân: sau khi mở app, không có phần tử nào được focus, nên phím (CGEvent hoặc người gõ trước khi click) không vào đâu.
  - Sửa: `chat/live.rs` gọi `tx.focus_when_shown(composer::INPUT, false)` khi bootstrap chuyển sang Ready.
  - Test `t16c_composer_has_focus_after_bootstrap_without_a_click`; mutation exit 101.
  - Native: gõ không click → Enter → thấy bubble user và câu trả lời của mock.
- **3. Titlebar:**
  - `App::titlebar(Titlebar::new(40))`, padding theo `Cx::chrome_insets()` (`shell/mod.rs`, `shell/view.rs`).
  - Test `titlebar_keeps_clear_of_the_window_controls`; 2 mutation exit 101.
  - Ảnh native: chữ không còn bị nút macOS đè.
- **4. Header, footer và sidebar:**
  - Header chat dùng `Breadcrumb` (có `Avatar`) của Design; footer cửa sổ dùng `StatusBar` (`Unknown` khi chưa có trạng thái kết nối).
  - Khi chạy live, sidebar chỉ còn group của daemon (`general`), không còn "research".
  - 3 test, 5 mutation, tất cả exit 101.
  - Không sửa `crates/design-system`, `sidebar/`.
- **Ảnh native** (daemon thật, bản build cuối) trong `docs/delivery/runs/M2/evidence/T16c/`:
  - `native-idle-breadcrumb-statusbar.png`
  - `native-streaming.png` (đang trả lời)
  - `native-done-slow.png` (đã xong)
  - `native-done-usage.png`
  - `native-error-masked.png`
  - `native-typed-no-click.png`
- Lệnh (`CARGO_TARGET_DIR=target/tl-t02b`):
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 257 pass, 1 ignored (log (`docs/delivery/runs/M2/evidence/T16c/ci-local-20261201-rework.txt`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T16c/dev-desktop-check-20261201-rework.txt`)).
  - `cargo fmt --all -- --check`: exit 0.
  - `cargo test -p emza-desktop --offline --locked`: exit 0, 85 pass, 1 ignored.
  - Sau khi chụp: 0 tiến trình emza, 0 thư mục `/tmp/emza-desktop.*`.
- File đổi:
  - `apps/desktop/src/shell/{mod.rs,view.rs,tests.rs}`
  - `apps/desktop/src/chat/{live.rs,view.rs,tests.rs,tests_composer.rs}`
  - `docs/delivery/runs/M2/{review.md,break-task.md,test-checklist.md}`
  - `docs/delivery/runs/M2/evidence/T16c/`
  - `STATUS.md`
  - Không đụng `slice_tests.rs`.
- Còn mở:
  - A-IME-1…4 và người gõ thật vẫn BLOCKED-USER; T13 không DONE.
  - Trạng thái kết nối hiện ở 2 chỗ (badge titlebar + `StatusBar`), cần Design/Dev-8 chọn một.
  - Bên trái `StatusBar` là tên project, chưa có đường dẫn workspace.
  - Chưa tải lại lịch sử khi mở lại app.
  - Dev-8: `safe_error` dùng chung với inspector; `.wrap_anywhere()` trong `StreamText`; ô bảng trong `format.rs`.

## M2-T17 follow-up: sửa finding review còn mở (Dev-8, 2026-12-02)

- **Đã sửa và có test hồi quy:**
  - Sidebar: placeholder "Tìm thread…" căn giữa (`.align_y(Align::Center)`); T12-F01 chặn ký tự control/`Cf` nguy hiểm + tên vô hình; T12-F02 đếm grapheme thay code point; T12-F03 chuẩn hoá NFC hai phía khi tìm; T12-F04 `rename` id đã xoá trả `false`, giữ dialog.
  - Shell: bỏ badge "Connected" tiếng Anh trên titlebar, chỉ còn `StatusBar` tiếng Việt; test S1 cập nhật.
  - Inspector/chat: `safe_error` dùng chung ở `src/safe_error.rs` (đủ 10 mã `error_code` + `disconnected`/`protocol`); T15-F01 `timestamp_us` kiểm ngày theo tháng/năm nhuận; T15-F02 chặn `run.started` lặp reset clock và chặn `Usage` Estimate/Unknown ghi đè số Provider (cả inspector lẫn footer chat).
  - Design-system/chat: `wrap_anywhere` chuyển vào `StreamText`; ô bảng `chat/format.rs` wrap_anywhere + test `s3_9b`.
- **Dependency mới:** `unicode-normalization =0.1.26`, `unicode-segmentation =1.13.3` (chỉ desktop; allow-list trong `dependency-graph.md` đã cập nhật, `Cargo.lock` mới).
- **Lệnh:**
  - `cargo test -p emza-desktop`: exit 0, 95 pass, 1 ignored.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T17-fixes/ci-local.txt`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T17-fixes/dev-desktop-check.txt`)).
  - Ảnh `--snap` dark/light: `docs/delivery/runs/M2/evidence/T17-fixes/native-inspector-search-{dark,light}.png` (`screencapture` không dùng được: terminal thiếu Screen Recording).
- **File đổi chính:** `apps/desktop/src/{sidebar/{state,view}.rs, shell/{view,tests}.rs, inspector/state.rs, chat/{view,state,format,tests}.rs, safe_error.rs (mới), main.rs}`, `crates/design-system/src/components/stream_text.rs`, `Cargo.toml`, `apps/desktop/Cargo.toml`, `Cargo.lock`, `docs/architecture/dependency-graph.md`, `docs/delivery/runs/M2/{review.md,evidence/T17-fixes/}`, `STATUS.md`.
- **Còn mở:** T14-F02/F03/F04, T15-F03/F04 và phần "0.000 ms observed" của T15-F05 (badge tiếng Anh đã hết). Chi tiết ở `review.md` mục T17.

## M2-T18: design system (Design, 2026-12-02)

- **Đã làm (crate `emza-design-system` + docs):** 37 icon Lucide v0.468.0 (ISC) + `Icon`/`IconButton` (tên truy cập + tooltip bắt buộc); `Appearance` (Contrast/Density/reduce_motion), palette high-contrast AAA, focus ring token, `Spinner` tĩnh khi reduced motion; re-export rune-kit qua `kit` (+ preset sidebar/titlebar/split_pane); gallery `--example gallery` (dark/light/HC/compact, `--snap`). Giữ chữ ký component cũ.
- **Lệnh:** `cargo test -p emza-design-system --locked --offline`: exit 0, 49 pass; `cargo clippy --workspace --all-targets -D warnings`: exit 0; `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T18-design-system/ci-local.txt`)).
- **Evidence:** `docs/delivery/runs/M2/evidence/T18-design-system/gallery-{dark,light,hc-dark,dark-compact}.png`; audit `docs/ui/design-system-audit.md`.
- **Dependency:** không thêm crate. Asset mới: `crates/design-system/assets/lucide/` (SVG + LICENSE ISC), `scripts/gen-lucide-icons.py`.
- **Chưa đạt:** app (`apps/desktop`) chưa dùng `IconButton`/`kit`/density/HC (việc của Dev-7); Inter/JetBrains Mono chưa bundle; responsive breakpoints, command palette chưa có; reduced motion chưa nối cài đặt macOS; chưa kiểm screen reader; Primary IconButton không phải emerald.

## M2-T19: design system trong app (TL thay Dev-7/Dev-8, 2026-12-02)

- **Đã làm (`apps/desktop/src`):**
  - Titlebar `kit::titlebar` + IconButton (⌘K, Inspector ⌘⇧I, Cài đặt ⌘,).
  - Sidebar: kit row Inbox/My Work/Calendar disabled, heading project, header nhóm có nút icon.
  - Header thread: `Breadcrumb` + tab (chỉ Chat bật).
  - Composer: toolbar icon (Đính kèm disabled, Gửi/Dừng), focus ring.
  - Theme từ `Appearance` + reduced motion hệ thống; Settings density/contrast lưu prefs.
  - ⌘K palette (thread mới, cài đặt, chuyển thread), ⌘N, ⌘⇧I, thứ tự Tab.
  - Hover Sao chép/Thử lại/Inspect trên bubble bot.
- **Sửa tối thiểu design-system:** `kit.rs` re-export `KitState`; `IconButton` disabled báo cho kit (audit mục 4).
- **Lệnh:**
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 296 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/dev-desktop-check.log`)).
  - Ảnh `--snap` 13 PNG + tree: `docs/delivery/runs/M2/evidence/T19-app-design-system/`.
- **File đổi:**
  - `apps/desktop/src/`:
    - `shell/{actions,mod,prefs,state,tests,view}.rs`, `shell/header.rs` (mới), `shell/tests_t19.rs` (mới);
    - `sidebar/view.rs`, `chat/{view,composer,tests,tests_composer}.rs`, `inspector/view.rs`;
    - `slice_ui.rs`, `slice_playback.rs`, `slice_tests.rs` (chỉ assert tiêu đề, có lý do).
  - `crates/design-system/src/{kit.rs,components/icon.rs}`.
  - Docs: `docs/ui/design-system-audit.md` (mục 1, 4, 5), `docs/delivery/runs/M2/{break-task.md,review.md,evidence/T19-app-design-system/}`, `STATUS.md`.
- **Chưa làm:**
  - `kit::split_pane` và `kit::sidebar` container (lệch có chủ ý, lý do ở audit mục 4).
  - ⌘P; palette chưa có ô tìm.
  - Project switcher, nút `@`.
  - Lưu lựa chọn Tối/Sáng qua lần mở app.
  - Nội dung các tab ngoài Chat.
- **Chưa kiểm chứng:** VoiceOver, IME thật, bàn phím và reduced motion trên cửa sổ thật, ảnh cửa sổ thật (thiếu quyền Screen Recording).
- **Không commit/push** (theo yêu cầu PO).

## M2-T20: làm mượt UI theo demo opencode (TL, 2026-12-02)

- **Đã làm (8 điểm PO, đều xong headless):**
  - Bỏ layout hộp: sidebar hoà nền cửa sổ, đèn giao thông nằm trên sidebar, content là panel bo 12 viền mảnh cách mép 8; ⌘K/Inspector/Cài đặt vào header panel; nút thu gọn sidebar ở đầu sidebar (lưu prefs `sidebar_collapsed`).
  - Cột chat giữa ≤760 (danh sách + composer), bubble user ≤560.
  - Composer 2 dòng, placeholder "Nhập tin nhắn…", gợi ý Enter/Shift+Enter ở tooltip, Gửi emerald.
  - Sidebar: bỏ "Sắp có", nhãn Cá nhân/Groups, số đếm/giờ thường trực; meta chỉ hiện khi hover hoặc đang chọn.
  - Tab phẳng cùng hàng breadcrumb; "Dữ liệu mô phỏng" chuyển xuống footer panel.
  - Tin bot: không còn chữ "Hoàn tất"; dòng "Đã dùng N công cụ ›" thu gọn, bấm để xem chi tiết.
  - Token chữ 14/22, 13/20, 11/16; token kích thước mới `USER_BUBBLE`, `TAB_INDICATOR`, `CAPTION_ICON`, `PANEL_INSET`.
  - Sửa lỗi phát hiện từ ảnh: nền pane `main` đè viền panel (T20-F01).
- **Lệnh:**
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 310 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check.log`)).
  - Ảnh `--snap` 9 PNG + tree 1440x900 và 2 ảnh ghép với demo opencode: `docs/delivery/runs/M2/evidence/T20-ui-polish/`.
- **File đổi:**
  - `apps/desktop/src/`:
    - `shell/{view,header,mod,prefs,layout,tests,tests_t19}.rs`, `shell/tests_t20.rs` (mới);
    - `sidebar/view.rs`, `chat/{view,composer,state,mod,tests,tests_composer}.rs`, `chat/tests_t20.rs` (mới);
    - `slice_tests.rs` (chỉ assert s5_9, có lý do).
  - `crates/design-system/src/{lib.rs,components/{mod,icon,thread_row,breadcrumb,message_bubble,composer_frame}.rs}`, `components/tab_bar.rs` (mới).
  - Docs: `docs/ui/design-system-audit.md` (dòng 6, 11; mục 4, 5), `docs/delivery/runs/M2/{break-task.md,review.md,evidence/T20-ui-polish/}`, `STATUS.md`.
- **Chưa làm / chưa kiểm chứng:**
  - Vị trí đèn giao thông trên cửa sổ macOS thật; ở rail (< 800) đèn đè góc panel.
  - VoiceOver, IME thật, bàn phím trên cửa sổ thật.
  - Markdown/code block đầy đủ, chọn model/agent trong composer (ngoài slice 1).
  - Review độc lập (đề xuất Dev-6).
- **Blocker:** không.

## M2-T20-fix: đèn giao thông bị che (TL, 2026-12-02)

- **Nguyên nhân gốc:**
  - Ở chế độ rail, rail cố định 48 pt nên content panel bắt đầu ở x = 56, nằm trong dải 3 đèn macOS (x 16–76). Mép và góc bo của panel chạy dưới nút zoom.
  - Test T20 chỉ kiểm nội dung header nên không bắt được lỗi này.
- **Đã làm:**
  - Rail rộng `max(48, chrome_insets.leading)`: 76 trên macOS có cửa sổ, 48 khi fullscreen.
  - Ở drawer (< 560, gồm độ rộng tối thiểu 420), hàng header ra nền cửa sổ.
  - Thêm vùng `titlebar-drag` trong suốt cao 52, phủ hết bề rộng: kéo cửa sổ và double-click.
  - Shell dịch xuống theo `insets.top` khi fullscreen.
  - Thêm biến dev `EMZA_DEV_DRAWER` (chỉ bản debug) để chụp snap.
- **Lệnh:**
  - `cargo test -p emza-desktop --bin emza-desktop -- tests_lights`: 4/4 pass. Kiểm ngược 4 lần (gỡ từng phần sửa), mỗi lần có test đỏ; đã khôi phục.
  - `cargo clippy -p emza-desktop --all-targets -- -D warnings`: sạch. `cargo fmt --check`: sạch.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 315 pass / 0 fail / 1 ignored; `emza-desktop` 124 pass, 1 ignored (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local-fix.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check-fix.log`)).
  - 6 snap dark `--chrome`, 6/6 exit 0, tất cả "0 overlapping elements": 1440x900 sidebar mở và thu gọn, 700 rail, 420 (drawer đóng, drawer mở, pref thu gọn). Thêm ảnh ghép trước/sau ở 700.
- **File đổi:**
  - `apps/desktop/src/shell/{view,layout,mod,tests}.rs` (`tests.rs` chỉ sửa comment), `apps/desktop/src/shell/tests_lights.rs` (mới), `apps/desktop/src/slice_playback.rs`.
  - Docs: `docs/delivery/runs/M2/{break-task.md,review.md,evidence/T20-ui-polish/{README.md,ci-local-fix.log,dev-desktop-check-fix.log,snap-commands.log,compare-lights-*.png,snaps/fix-lights-*}}`, `STATUS.md`.
- **Chưa kiểm chứng:**
  - Cửa sổ macOS thật, fullscreen thật, double-click zoom và kéo thật. Hiện chỉ kiểm bằng số và snap offscreen; chủ dự án cần chạy lại `scripts/dev-desktop.sh`.
  - Chưa có review độc lập (đề xuất Dev-6).
  - UX chưa xác nhận lệch spec (rail 76 trên macOS, header ngoài panel ở drawer).
- **Blocker:** không.

## M2-T21: control polish lần 3 (TL, 2026-12-02)

- **Bối cảnh:** chủ dự án phản hồi "UI vẫn chưa đạt nhìn quá thô", kèm 2 ảnh cửa sổ thật (composer + footer, popover Cài đặt). PO giao 10 điểm a–j, so với demo Rune `opencode/session-bottom.png` và `settings-light/dark.png`.
- **Đã làm** (10/10 điểm a–j xong, kiểm headless và `--snap` offscreen):
  - Composer phẳng: fill `field`, viền 1, radius 16, không shadow.
  - Chip caption "Context: Unknown".
  - Gửi disabled muted, emerald chỉ khi bật.
  - Kẹp giấy 16, ink secondary, không dim. Mọi glyph Ghost dùng `text_secondary`.
  - Footer có icon folder.
  - Popover Cài đặt dùng kit `popover`, neo dưới nút Cài đặt, rộng 320.
  - Segmented cao 28, chữ 13.
  - Hàng "Tương phản cao" + switch phẳng, knob trắng.
  - Tiêu đề section caption; Giảm chuyển động chỉ đọc; bỏ câu thừa.
  - Lưới 16/16/8.
  - Thêm ngoài a–j: ⌘K dùng cùng popover surface; inspector dock chỉ còn 1 đường viền.
  - Token và preset mới ghi ở `docs/ui/design-system-audit.md` §4 "Bổ sung T21".
- **Lệnh:**
  - `cargo test -p emza-design-system t21`: 6/6 pass.
  - `cargo test -p emza-desktop --bin emza-desktop -- t21`: 7/7 pass.
  - Kiểm ngược test hover (d): dùng nút Ghost đang bật thì test đỏ; đã khôi phục.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 328 pass / 0 fail / 1 ignored; `emza-desktop` 131 pass + 1 ignored, `emza-design-system` 56 pass (log (`docs/delivery/runs/M2/evidence/T21-control-polish/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T21-control-polish/dev-desktop-check.log`)).
  - 12 snap @2x 1440x900 (dark/light/HC dark × chat, Cài đặt, ⌘K, inspector): 12/12 exit 0. Có 3 ảnh ghép trước/sau/demo (composer, Cài đặt, footer).
- **Assert đổi:** `apps/desktop/src/chat/tests_t20.rs` (Gửi). Trước: luôn emerald. Nay: draft rỗng thì muted, có chữ + đã kết nối thì emerald. Lý do đã ghi trong comment.
- **File đổi:**
  - `crates/design-system/src/{theme,kit,lib,icons}.rs`
  - `crates/design-system/src/components/{composer_frame,unknown,status_bar,icon,tests}.rs`
  - `crates/design-system/assets/lucide/folder.svg` (mới), `scripts/gen-lucide-icons.py`
  - `apps/desktop/src/chat/{composer,tests_t20}.rs`
  - `apps/desktop/src/shell/{view,mod}.rs`, `apps/desktop/src/shell/tests_t21.rs` (mới)
  - `apps/desktop/src/slice_playback.rs`
  - Docs:
    - `docs/ui/design-system-audit.md`
    - `docs/delivery/runs/M2/{break-task.md,review.md}`
    - `docs/delivery/runs/M2/evidence/T21-control-polish/` (README, log, snaps, composites, scripts)
    - `STATUS.md`
- **Chưa kiểm chứng:**
  - Cửa sổ macOS thật: chủ dự án cần chạy lại `scripts/dev-desktop.sh`.
  - Shadow và độ tương phản popover dark trên compositor thật.
  - VoiceOver.
  - Chưa có review độc lập (đề xuất Dev-6).
- **Finding mở:**
  - T21-F01: số px có từ trước trong `overlay_box`.
  - T21-F02: Ghost disabled không dim, cần UX xác nhận.
- **Blocker:** không. Không commit.

## M2-T22: Cài đặt thành màn riêng theo mẫu Rune (TL, 2026-12-02)

- **Bối cảnh:** chủ dự án yêu cầu "cài đặt… như rune đó, để là 1 màn riêng". PO giao T22, mẫu là demo Rune `settings-light/dark.png` và `examples/settings`.
- **Đã làm** (yêu cầu 1–5 xong, kiểm headless và `--snap` offscreen):
  - Cài đặt là route của panel nội dung (`settings_open`), thay main + inspector. Header thành nút back (Esc) + tiêu đề giữa. Sidebar và đèn giữ nguyên. Bỏ popover T21.
  - Mở bằng ⌘, , nút header, hàng sidebar, mục ⌘K. Thoát bằng Esc hoặc back về thread cũ, giữ draft và trả focus. Chọn thread, thread mới hoặc ⌘⇧I cũng rời Cài đặt. Hàng "Cài đặt" ở sidebar được chọn khi đang ở màn này.
  - Chỉ setting thật: Chủ đề (Tự động/Sáng/Tối), Mật độ, Tương phản cao, Giảm chuyển động (chỉ đọc, theo hệ thống), Kết nối (Runtime, Trạng thái; chỉ đọc, "Unknown" khi chưa biết, không đường dẫn socket).
  - Theme lưu ở prefs (`theme=`) và đọc lại khi mở app.
  - Bố cục grouped theo demo: nền xám cả panel, cột ≤640 ở giữa, caption secondary, card bo 12, hàng 44 (gọn 36), đường kẻ thụt.
  - Token và preset mới ghi ở `docs/ui/design-system-audit.md` §4 "Bổ sung T22".
- **Lệnh:**
  - `cargo fmt --all --check`: exit 0.
  - `cargo test -p emza-desktop --bin emza-desktop -- t22 prefs --nocapture`: 19/19 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/t22-tests.log`)).
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 336 pass / 0 fail / 1 ignored; `emza-desktop` 139 pass + 1 ignored, `emza-design-system` 56 pass (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/dev-desktop-check.log`)).
  - 5 snap @2x (1440x900 dark/light/HC dark, 420x800 dark/light): 5/5 exit 0. Có 2 ảnh ghép [T21 popover | T22 | demo Rune] cùng tỉ lệ @2x.
- **Assert đổi** (lý do ghi trong comment):
  - `apps/desktop/src/shell/tests.rs` s1_4: thứ tự segment theme theo demo.
  - `apps/desktop/src/shell/tests_t19.rs`: Esc thay `close_overlays` (đã bỏ).
  - `apps/desktop/src/shell/tests_t21.rs`: bỏ 5 test popover; các kiểm f–j chuyển sang `tests_t22.rs`.
- **File đổi:**
  - `apps/desktop/src/shell/settings.rs` (mới), `apps/desktop/src/shell/tests_t22.rs` (mới)
  - `apps/desktop/src/shell/{view,actions,state,prefs,mod,tests,tests_t19,tests_t21}.rs`
  - `apps/desktop/src/sidebar/view.rs`, `apps/desktop/src/slice_playback.rs` (comment)
  - `crates/design-system/src/{lib,theme,kit,icons}.rs`, `crates/design-system/assets/lucide/chevron-left.svg` (mới)
  - Docs:
    - `docs/ui/design-system-audit.md`
    - `docs/delivery/runs/M2/{break-task.md,review.md,test-checklist.md}`
    - `docs/delivery/runs/M2/evidence/T22-settings-screen/` (README, log, snaps, composites, scripts)
    - `STATUS.md`
- **Chưa kiểm chứng:**
  - Cửa sổ macOS thật, bàn phím thật (đường `on_key_capture`), VoiceOver. Chủ dự án cần chạy `scripts/dev-desktop.sh` rồi bấm ⌘, .
  - Đổi theme hệ thống lúc đang chạy khi chọn "Tự động".
  - Chưa có review độc lập (đề xuất Dev-6).
- **Finding mở:**
  - T22-F01: mở từ ⌘K thì không có đích trả focus khi thoát.
  - T22-F02: `size::POPOVER` không còn nơi dùng.
  - T21-F01, T21-F02 vẫn mở.
- **Blocker:** không. Không commit.

## M2-T23: dialog sidebar theo preset kit Rune (TL, 2026-12-02)

- **Bối cảnh:** chủ dự án nhận xét "mấy cái như tạo group các thứ đang là modal hay là gì thế thôi thấy nó thô quá". Lúc đó Tạo group, Đổi tên, Lưu trữ và Thao tác thread đều là `dialog_panel` tự vẽ: neo trên, không scrim, nút dọc full-width, không có ✕. PO giao T23.
- **Đã làm** (yêu cầu 1–5 xong, kiểm headless và `--snap` offscreen):
  - Tạo group, Đổi tên, Lưu trữ thành kit `Dialog`: scrim, căn giữa, `.fit()`, rộng ≤ 400, ✕ "Đóng".
    - Bố cục: title, mô tả màu secondary, ô nhập kit, hàng nút căn phải với Hủy (ghost) và primary emerald. Primary tắt khi tên rỗng.
    - Lưu trữ dùng nút Danger.
    - Lỗi hiện dưới ô dạng caption danger, role `alert`.
  - Chuột phải trên row mở kit `Menu` tại con trỏ (Ghim/Bỏ ghim, Đổi tên… F2, Lưu trữ… danger) theo spec S2. Lưu trữ vẫn qua dialog xác nhận.
  - Giữ hành vi:
    - Enter submit; Esc / ✕ / click ngoài / Hủy đóng.
    - Focus vào ô nhập khi mở và về nơi mở khi đóng (`El::focus_return`).
    - Tạo group xong thì scroll + focus group mới.
    - IME, đèn, Cài đặt, phím tắt.
  - Preset dùng chung trong design-system: `kit::{overlay, dialog, dialog_body, dialog_actions, primary, primary_button, dialog_button, root}`, `size::{DIALOG, PALETTE}`. Ghi ở audit §4 "Bổ sung T23".
  - Đóng T22-F01 (thoát Cài đặt mở từ ⌘K thì về composer) và T21-F01 (⌘K hết px).
- **Lệnh:**
  - `cargo test -p emza-desktop --bin emza-desktop -- t23 s2_ clamp_title --nocapture`: 23/23 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/t23-tests.log`)).
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 350 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/ci-local.log`)).
    - `emza-desktop`: 153 pass + 1 ignored; `emza-design-system`: 56 pass.
    - Lần chạy đầu exit 1 chỉ vì `fmt`; chạy `cargo fmt --all` rồi chạy lại.
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/dev-desktop-check.log`)).
  - 15 snap @2x 1440x900 (light, dark, HC dark × group, group-text, rename, archive, menu): 15/15 exit 0.
  - 2 ảnh ghép [owner | sau | kit demo] cùng tỉ lệ @2x.
- **Assert đổi** (lý do ghi trong comment): `apps/desktop/src/slice_tests.rs` s2_3. Focus nằm ở editor con `input` của kit `TextInput` bên trong `rename-title`.
- **File đổi:**
  - `apps/desktop/src/shell/tests_t23.rs` (mới)
  - `apps/desktop/src/sidebar/{view,state}.rs`, `apps/desktop/src/shell/{view,actions,mod}.rs`, `apps/desktop/src/chat/mod.rs`, `apps/desktop/src/slice_tests.rs`, `apps/desktop/src/slice_playback.rs` (hook dev `EMZA_DEV_DIALOG`)
  - `crates/design-system/src/{lib,kit}.rs`, `crates/design-system/src/components/icon.rs`
  - Docs:
    - `docs/ui/design-system-audit.md`
    - `docs/delivery/runs/M2/{break-task.md,review.md,test-checklist.md}`
    - `docs/delivery/runs/M2/evidence/T23-dialog-polish/` (README, log, snaps, composites, scripts)
    - `STATUS.md`
- **Chưa kiểm chứng:**
  - Cửa sổ macOS thật: scrim, bóng, animation, click ngoài bằng trackpad, chuột phải bằng ctrl-click hoặc hai ngón.
  - VoiceOver đọc dialog và lỗi; IME Telex thật trong ô tên.
  - Chưa có review độc lập (đề xuất Dev-6).
- **Finding mở:**
  - T23-F01: menu ngữ cảnh chưa mở được bằng phím.
  - T23-F02, T23-F03: font mô tả và title theo mặc định kit, lệch chữ spec.
  - T23-F04: "Lưu trữ" chưa khôi phục được.
  - T22-F02, T21-F02 vẫn mở.
- **Blocker:** không. Không commit.

## M2-T24: Rune kit là nền UI (TL, 2026-12-02)

- **Bối cảnh:** chủ dự án yêu cầu "lấy hết toàn bộ bộ kit Rune về … sửa lại toàn bộ emza và cả sau này dùng toàn bộ bộ kit Rune". PO giao T24 làm nền móng, chưa migrate hàng loạt.
- **Đã làm:**
  - ADR-0017 (accepted): kit trước. Ranh giới A: design-system là lớp mỏng và `pub use rune_kit::*`; app không phụ thuộc `rune-kit` trực tiếp. Tự vẽ chỉ khi kit không có, cần `GAP-NN` cùng marker `// kit-gap:`.
  - Sửa chuẩn: `docs/engineering/{ui-conventions,review-checklist,testing-ci,architecture-rules}.md`.
  - `docs/ui/rune-kit-catalog.md`: 89 mục (147 type/trait, 10 fn, 16 module), 34 ảnh demo.
  - `docs/ui/rune-kit-gap-audit.md`: 38 dòng. Trong đó 23 tự vẽ toàn phần, 8 lai, 4 đã dùng kit, 1 core, 1 chưa có. 11 GAP. Baseline guard 26 dòng ở 12 file.
  - Feature kit: `cargo deny` exit 0 cho cả 5 cấu hình. `markdown` (kéo `syntax`) bật ở T26, `mermaid` hoãn, `math` chờ Security review, `frame-profile` không bật. T24 không bật feature nào.
  - Guard `cargo xtask check-ui-kit` (5 pattern, ratchet theo file, 7 unit test). Thêm 2 gate `kit-guard` / `kit-guard-selftest` vào `scripts/ci-local.sh`.
  - Kế hoạch T25–T31 trong `plan.md` và `break-task.md`. Snap "hiện tại" cùng 7 ảnh ghép [hiện tại | sau | mẫu kit].
- **Lệnh:**
  - `cargo test -p xtask`: 11 pass.
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 357 pass / 0 fail / 1 ignored. `kit-guard` 0/0, `kit-guard-selftest` 1/1 (log (`docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/dev-desktop-check.log`)).
  - `evidence/T24-rune-kit-foundation/scripts/snap.sh`: 6/6 exit 0. `compose.sh`: exit 0.
- **File đổi:**
  - `xtask/src/ui_kit.rs` (mới), `xtask/src/main.rs`, `xtask/{Cargo.toml,README.md}`, `scripts/ci-local.sh`
  - `crates/design-system/src/kit.rs` (doc overlay viết lại cho đúng source; `pub use rune_kit::*`), `crates/design-system/README.md`
  - `docs/adr/ADR-0017-rune-kit-ui-foundation.md` (mới), `docs/adr/decisions.md`, `docs/engineering/*` (4 file), `docs/ui/rune-kit-{catalog,gap-audit}.md` (mới)
  - `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/`
- **Chưa kiểm chứng:** chi phí build của `rune-highlights`; IME preedit trong `TextArea::plain`; `SplitView` với traffic lights và `GAP-09` (POC đầu T25); blob/font của `math`. Chưa có review độc lập.
- **Blocker:** không có. Chưa commit hay push.

## M2-A2: finding backend của run 1 (TL thay Dev-2, Dev-4, Dev-3, 2026-12-02)

- **Đã làm:**
  - T02-F01 (Major): `type` của `Event`, `Command`, `ThreadCommand`, `Reply` phải là chuỗi (`strict_tag!` trong `crates/protocol`); `{"type":7}` không còn thành `run.completed`. JSON hợp lệ không đổi.
  - T02-F02: `is_rfc3339_utc` kiểm lịch thật, thêm `EventEnvelope::validate()`; client bỏ và đếm envelope không hợp lệ. Chỉ phía client (PARTIAL).
  - T03-F02: log event của run liền mạch từ `seq` 1, đóng sau trạng thái cuối (`E_SEQ_GAP`, `E_INVALID_STATE`).
  - T09-F01…F04: cursor chỉ cho run đã `subscribe` hoặc đã nhận `ack` của `start_run`; `RunLost` là trạng thái cuối; lỗi `replay_unavailable`/`invalid_request` của `run.subscribe` thành `RunLost`; cursor không lùi; `checked_add`. Kết nối vẫn thử lại vô hạn (spec §7), không thêm trạng thái "lost" cho kết nối.
  - T16b: `scripts/e2e-slice.sh` thêm interrupt giữa run, `no_interrupt`, kill -9 và khởi động lại daemon cùng socket và DB, SIGTERM rồi khởi động lại DB bền. Example thêm `interrupt`, `watch-reconnect`, `replay`; `Client::interrupt` trả request id.
- **Lệnh:**
  - `cargo test -p emza-protocol -p emza-client -p emza-storage`: exit 0 (protocol 18 + 10, client 2 + 14 + 3, storage 13).
  - `scripts/e2e-slice.sh --real`: exit 0, 36 PASS, `leftover=0`; `--self-check`: exit 0, 4 phần SKIPPED.
  - `python3 docs/delivery/runs/M2/evidence/A2-backend-findings/scripts/mutate.py`: 21 mutation (12 của A2), mỗi cái làm test hồi quy đỏ.
  - `scripts/ci-local.sh`: exit 0, 389 pass / 0 fail / 1 ignored; `scripts/dev-desktop.sh --check`: exit 0, 3/3. Một lần chạy cho cả A2 và T25 (evidence (`docs/delivery/runs/M2/evidence/A2-backend-findings/README.md`)).
- **File đổi:** `crates/protocol/{src/lib.rs,src/control.rs,tests/fixtures.rs}`, `crates/client/{src/lib.rs,tests/client.rs,examples/e2e_client.rs}`, `crates/storage/{src/lib.rs,tests/store.rs}`, `crates/application/src/ports.rs` (chỉ comment doc), `scripts/e2e-slice.sh`, `docs/delivery/runs/M2/{break-task,review}.md`, `docs/delivery/runs/M2/evidence/A2-backend-findings/`.
- **TL làm thay:** Dev-2 (`crates/protocol`), Dev-4 (`crates/client/**`, `crates/storage`, `scripts/e2e-slice.sh`), Dev-3 (comment `ports.rs`).
- **Test cũ đổi:** 7 test của `crates/client/tests/client.rs` gọi `subscribe` trước khi nạp event (assert giữ nguyên).
- **Blocker:** T05-F01 chờ parent duyệt dependency `nix` cho `crates/plugin-host`; T08a (uid peer) chờ duyệt feature `socket` của `nix` (cả hai ở lô 1 gửi parent). T16c (xem lại lịch sử) chờ parent duyệt đổi wire và migration v2 (đã gửi). Không commit.

## M2-T25: shell, sidebar, header sang kit Rune (TL, 2026-12-02)

- **Trạng thái: SUBMITTED sau lô 2** (xem mục "Làn UI" cuối file; số liệu gate bên dưới là lần chạy đầu, lần chạy lại: 401 pass, `size::HEADER` 48 pt).

- **Đã làm:** POC `SplitView` (10 test, kết luận ở `evidence/T25-shell-sidebar/POC.md`), rồi khung shell là `SplitView` với `PaneState` cho sidebar và inspector: docked, rail tự vẽ (`GAP-12`), drawer và inspector nổi tự vẽ (`GAP-09`), vùng kéo cửa sổ ở lề (`GAP-13`). Sidebar là kit `Sidebar` + `SidebarRow` (group là `listitem` bấm được có con trỏ cho ↑/↓), ô tìm là `TextInput`, header là `Toolbar` + `SegmentedControl::as_tabs`. Bỏ DS `TabBar`; app thôi dùng DS `ThreadRow`. S2-3 theo kit (↑/↓ chọn, Home/End, Enter/Space, không →/←). T23-F01 xong bằng Menu key / Shift+F10 của Rune core.
- **Lệnh:**
  - `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 389 pass / 0 fail / 1 ignored; `emza-desktop` 174 pass + 1 ignored (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/dev-desktop-check.log`)).
  - `cargo xtask check-ui-kit`: OK, baseline 26 → 13 dòng.
  - `snap.sh`: 24/24 exit 0; `--chrome` 6/6 "0 overlapping elements"; `compose.sh`: 2 ảnh ghép.
  - 9 mutation T25 đều làm đúng test đỏ.
- **Baseline `kit-baseline`:** `sidebar/view.rs` hand-role 3 → 0 và raw-text-input 1 → 0; `shell/view.rs` abs-overlay 4 → 1, hand-modal 3 → 1, hand-role 4 → 2 (palette, T28); `tab_bar.rs` 2 → 0 (xoá); `thread_row.rs` 1 (T31).
- **GAP/ADR mới:** `GAP-12` (rail), `GAP-13` (kéo cửa sổ ở lề) trong khối `kit-gaps` và mục "Ngoại lệ đã duyệt" của ADR-0017 ở trạng thái **chờ TL duyệt**.
- **File đổi:**
  - `apps/desktop/src/shell/{view,header,state,actions,settings,mod}.rs`, `shell/{tests,tests_lights,tests_t19…t23}.rs`, `shell/tests_t25.rs` (mới), `shell/tests_t25_poc.rs` (mới)
  - `apps/desktop/src/sidebar/{view,state}.rs`, `inspector/view.rs`, `slice_playback.rs`, `slice_tests.rs`, `chat/tests.rs`
  - `crates/design-system/src/{kit.rs,lib.rs,components/mod.rs}`, `components/tab_bar.rs` (xoá)
  - docs: `docs/ui/rune-kit-gap-audit.md`, `docs/adr/ADR-0017-*.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `docs/delivery/runs/M2/evidence/T25-shell-sidebar/`
- **TL làm thay:** Dev-7 (`shell/**`), Dev-8 (`sidebar/state.rs`, `inspector/view.rs`, `slice_playback.rs`, `crates/design-system`).
- **Assert đổi (lý do trong test và `review.md` mục T25):** S1-3 resize, role `listitem` của hàng kit, tab bị khoá, nút thu gọn, thứ tự Tab, inspector một viền, tiêu đề Settings, nền Settings, 6 test dialog/menu T23 (focus), S2-3 viết lại, S2-5 khoá cuộn, đổi tên khoá cơ học ở 10 file. `tests_lights.rs` chỉ đổi khoá.
- **Chưa kiểm chứng:** cửa sổ macOS thật (kéo, zoom, fullscreen, lề 8 pt), trackpad, VoiceOver (nhất là hành động `ShowContextMenu`), IME thật, chi phí frame của `SplitView`, `sync_prefs` trong `poll` trên cửa sổ thật. Chưa có review độc lập.
- **Finding mở:** T25-F01 (Tab tới nút thu gọn sau cùng), T25-F02 (focus về thread đang chọn sau menu từ chuột phải, group mới không được focus), T25-F03 (dải 48 pt so với 44 của `workspace.md`, chờ parent), T25-F04 (viền HC 1 pt), T25-F05 (✕ hiện khi ô tìm rỗng), T25-F06 (`titlebar_inset` headless).
- **Blocker:** chờ parent: dải 48 pt, GAP-12/13, hệ quả UX T25-F01/F02. Không commit.

## M2-T26: chat và composer sang kit Rune (TL thay Dev-7, 2026-12-02)

- **Đã làm:** bật feature `markdown` của `rune-kit` (ADR-0017 #5); trả lời là `Markdown` (stream, fence chưa đóng, bảng cuộn ngang, nút sao chép mã, con trỏ ▍, link là chữ); composer là `TextArea::plain().auto_grow(2, 8)`; "Đã dùng N công cụ" là `Collapsible`; lỗi run là `Card::accent(danger)`; `RunFooter` là `Button`; chip context là `Badge`. Xoá `chat/format.rs`. Đóng T14-F02 (cắt trả lời ở 512 KiB), T14-F03 (bỏ event của run khác), T14-F04 (thoát "đang chạy công cụ" khi có chữ).
- **Lệnh:**
  - `cargo deny check`: exit 0 sau khi bật `markdown` (log (`docs/delivery/runs/M2/evidence/T26-chat-composer/cargo-deny.log`)); `Cargo.lock` thêm 4 crate (`pulldown-cmark`, `rune-highlights`, `unicase`, `wasmparser`).
  - Build debug `cargo build -p emza-desktop --offline` sau clean `rune-kit`/`emza-design-system`/`emza-desktop`: 6,0 s → 23,5 s (trước (`docs/delivery/runs/M2/evidence/T26-chat-composer/build-time-before.log`), sau (`docs/delivery/runs/M2/evidence/T26-chat-composer/build-time-after.log`)).
  - `scripts/ci-local.sh`: exit 0, 395 pass / 0 fail / 1 ignored; desktop 180 pass + 1 ignored (log (`docs/delivery/runs/M2/evidence/T26-chat-composer/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: lần đầu exit 1 (2/3, `tests_live_daemon` tìm chữ "Unknown" riêng, chip nay là "Context: Unknown"), sửa rồi exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T26-chat-composer/dev-desktop-check.log`)).
  - `cargo xtask check-ui-kit`: OK, baseline 13 → 10 dòng. `snap.sh` 5/5 exit 0, `compose.sh` exit 0. 5 mutation T26 đều đỏ.
- **Baseline:** `chat/composer.rs` raw-text-input 1 → 0; `chat/view.rs` hand-role 1 → 0; `run_footer.rs` hand-role 1 → 0.
- **Assert cũ đổi (lý do trong test và `review.md` mục T26):** đọc chữ trả lời qua khối con, "Xin chào,▍", khoá nút sao chép mã và bảng, từ dài trong ô bảng, nhãn a11y trả lời, focus composer trên editor `input`, viewport composer, dòng công cụ (`group` + nút), cỡ chữ trả lời 14/22,4 và dòng công cụ 13/19,5, chip "Context: Unknown", `tests_live_daemon`.
- **File đổi:** `Cargo.toml`, `Cargo.lock`, `apps/desktop/src/chat/{view,composer,state,mod}.rs`, `chat/format.rs` (xoá), `chat/{tests,tests_composer,tests_t20,tests_live_daemon}.rs`, `shell/{tests_t22,tests_t23}.rs`, `crates/design-system/src/components/{run_footer,unknown,tests}.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/adr/ADR-0017-*.md`, `docs/delivery/runs/M2/{break-task,review,test-checklist,plan}.md`, `docs/delivery/runs/M2/evidence/T26-chat-composer/`.
- **TL làm thay:** Dev-7 (`chat/*`), Dev-8 (`crates/design-system`).
- **Chưa kiểm chứng:** A-IME-1…4 với bộ gõ thật (BLOCKED-USER), VoiceOver, hiệu năng stream dài với `Markdown`, build release. Chưa có review độc lập.
- **Finding mở:** T26-F01 (cỡ chữ dòng công cụ và chip lớn hơn caption T20), T26-F02 (chip mất ⓘ), T26-F03 (bảng không rộng cố định, từ dài trong ô cuộn ngang).
- **Blocker:** không có việc nào mới; chờ parent (T05-F01, T08a, T16c, dải 48 pt, GAP-12/13). Không commit.


## M2-T27: inspector sang kit Rune (TL thay Dev-7/Dev-8, 2026-12-02)

- **Đã làm:** thanh tab là `SegmentedControl::as_tabs` (xoá DS `InspectorTab`); Overview là hai `Card` + `Divider`; chi tiết tool là `Collapsible::ghost`; Timeline/Raw giữ kit `Button`. Đóng T15-F03 (đếm và báo event bị bỏ), T15-F04 (giới hạn 64 KiB, có ghi chú), T15-F05 (một delta không có thời gian stream). Nhãn tab "Raw Events" → "Raw" + tooltip (lệch wireframe; parent chọn giữ, tạm, Design duyệt hình).
- **Lệnh:**
  - `scripts/ci-local.sh`: exit 0, 399 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T27-inspector/ci-local.log`)).
  - `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T27-inspector/dev-desktop-check.log`)).
  - `cargo xtask check-ui-kit`: OK, baseline 10 → 8 dòng (`inspector/view.rs`, `inspector_tab.rs` về 0). `snap.sh` 6/6 exit 0, `compose.sh` exit 0. 4 mutation T27 đều đỏ (log (`docs/delivery/runs/M2/evidence/T27-inspector/mutation.log`)).
- **Assert cũ đổi (lý do trong test và `review.md` mục T27):** khoá tab `inspector-overview|timeline|tools|raw` → `inspector-tabs/segment0…3` (`s5_5`…`s5_8`); bỏ test DS `disabled_tab_is_not_focusable` cùng `InspectorTab`.
- **File đổi:** `apps/desktop/src/inspector/{view,state}.rs`, `slice_tests.rs`, `slice_playback.rs` (hook dev `EMZA_DEV_INSPECTOR_TAB`), `crates/design-system/src/components/{mod,tests}.rs`, `gallery.rs`, `crates/design-system/README.md`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{break-task,review,test-checklist,plan}.md`, `docs/delivery/runs/M2/evidence/T27-inspector/`. `inspector_tab.rs` xoá.
- **TL làm thay:** Dev-7 (`inspector/*`), Dev-8 (`crates/design-system`).
- **Chưa kiểm chứng:** cửa sổ macOS thật, VoiceOver đọc tab và `Collapsible`. Chưa có review độc lập.
- **Finding mở:** T27-F01 (nhãn "Raw": parent chọn giữ, tạm; chờ Design xem hình), T27-F02 (khoảng cách tiêu đề và `Card`), T27-F03 (ảnh T24 không so được nội dung).
- **Blocker:** không có việc mới chặn T28; không còn câu hỏi mở với parent. Không commit.


## M2 — điểm xanh trước khi tách làn (TL, 2026-12-02)

- **Backend:**
  - T02-F01: **xong** (chờ Dev-5 xác nhận). T02-F02: **xong một phần** (chỉ client gọi `validate()`). T03-F02: **xong**. T09-F01, F02, F04: **xong**. T09-F03: **xong, quyết định không sửa phần kết nối** (spec §7: thử lại vô hạn). T16b: **xong** (`e2e-slice.sh --real` 36 PASS).
  - T05-F01: **chưa đụng** (parent đã duyệt `nix`). T08a: **chưa đụng** (đã duyệt feature `socket`). T16c: **chưa đụng** (đã duyệt phương án A kèm 3 điểm phải sửa).
- **UI:** T25 **đang làm** tại thời điểm đó; đã hoàn tất ở mục "Làn UI". T26 **SUBMITTED**. T27 **SUBMITTED**. T28 **chưa đụng** (không có dòng code; phương án (a) của parent, ghi chú thiết kế ở thư mục ghi chú chung). T29–T31 **chưa đụng**.
- **Gate cuối:** xem `docs/delivery/runs/M2/evidence/T27-inspector/ci-local.log` và `…/dev-desktop-check.log` (exit 0).
- **Quyết định của parent:** `review.md`, mục "Quyết định của session cha thay TL".
- **Không commit.** HEAD vẫn `add2035`.


## Làn UI (nhánh `m2/ui`)

### M2-T25 hoàn tất sau lô 2 của parent (TL, 2026-12-02)

- **Trạng thái: SUBMITTED.** Đã chạy lại trọn gói sau khi `size::HEADER` 44 → 48 pt.
- **Đã làm:** `size::HEADER` 48 và `docs/ui/workspace.md`; "Tạo group" focus header group mới (không chọn thread; kể cả danh sách dài ảo hoá, test `t23_a_new_group_in_a_long_list_still_takes_focus`); GAP-14 (khai trong gap audit và ADR-0017, marker ở hàng nhóm); test đo request khi giữ ↓ (1 frame lúc bootstrap, 0 sau 30 × ↓); Tab order của nút thu gọn: thử đặt vào luồng không được (xem `review.md`), quay về A, assert chặt hơn (Tab stop cuối), T25-F01 mở.
- **Lệnh:** `scripts/ci-local.sh` exit 0, 401 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/dev-desktop-check.log`)); `snap.sh` 27/27 exit 0 (thêm Settings dark/light/HC); `--chrome` 6/6 "0 overlapping elements"; `compose.sh` exit 0; `check-ui-kit` OK, 14 gap.
- **File đổi:** `crates/design-system/src/lib.rs`, `apps/desktop/src/sidebar/view.rs`, `shell/{tests_t20,tests_t23,mod}.rs`, `shell/tests_t25_requests.rs` (mới), `docs/ui/{workspace,rune-kit-gap-audit}.md`, `docs/adr/ADR-0017-*.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/T25-shell-sidebar/`.
- **Chưa kiểm chứng:** cửa sổ macOS thật, VoiceOver, Design xem hình 48 pt / HC 1 pt / inspector dock / Settings nền xám.

### M2-T28: palette ⌘K sang kit Rune (TL thay Dev-8, 2026-12-02)

- **Trạng thái: SUBMITTED.**
- **Đã làm:** kit `Dialog` (mount qua `kit::root`) + `TextInput` lọc + `PopupList::build_list`; `Keybind` làm phím hiển thị; lọc NFC phía client trên mọi thread (kể cả nhóm thu gọn và thread ô tìm sidebar ẩn); ↑/↓/Home/End/Enter đọc từ ô lọc, bỏ qua khi IME preedit; focus ô lọc khi mở, trả về nơi mở khi đóng. `shell/palette.rs` mới; xoá code palette khỏi `shell/view.rs`; token `size::PALETTE_H`, preset `kit::palette`. Bỏ tiêu đề nhóm "Chuyển thread"; vị trí dọc căn giữa theo kit.
- **Lệnh:** `scripts/ci-local.sh` exit 0, 417 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T28-palette/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T28-palette/dev-desktop-check.log`)); `check-ui-kit` OK, baseline 8 → 4; `snap.sh` 5/5 exit 0; `compose.sh` exit 0; 8 mutation đều đỏ (log (`docs/delivery/runs/M2/evidence/T28-palette/mutation.log`)).
- **Assert cũ đổi (lý do trong test và `review.md` mục T28):** khoá `cmd-*` → `palette-list-option-*` (tests, t19, t22, t23); bề mặt (t21) và hình học dọc (t23) theo kit.
- **File đổi:** `apps/desktop/src/shell/{palette(mới),view,state,actions,mod}.rs`, `shell/{tests,tests_t19,tests_t21,tests_t22,tests_t23,tests_t28(mới)}.rs`, `slice_playback.rs` (hook dev), `crates/design-system/src/{lib,kit}.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T28-palette/`.
- **TL làm thay:** Dev-8 (`shell/palette.rs` và điểm gọi trong `shell/view.rs`), Dev-7 (`crates/design-system`).
- **Chưa kiểm chứng:** IME thật trong ô lọc, VoiceOver, cửa sổ macOS thật, Design xem hình (vị trí giữa, bỏ tiêu đề nhóm).
- **Finding mở:** T28-F01…F04 (xem `review.md`).

### M2-T29: Settings sang kit Rune (TL thay Dev-8, 2026-12-02)

- **Trạng thái: SUBMITTED.**
- **Đã làm:** dòng "Tương phản cao" là kit `Switch` làm cả dòng (preset `kit::switch_row`, `press_on_return`, `justify_between`); `settings.rs` hand-role về 0. `Page`/`grouped` không đổi (đã là kit).
- **Lệnh:** `scripts/ci-local.sh` exit 0, 419 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T29-settings/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T29-settings/dev-desktop-check.log`)); `check-ui-kit` OK, baseline 4 → 3; `snap.sh` 5/5 exit 0; `compose.sh` exit 0; 5 mutation đều đỏ (log (`docs/delivery/runs/M2/evidence/T29-settings/mutation.log`)).
- **Assert cũ đổi (lý do trong test và `review.md` mục T29):** khoá nút gạt `settings-contrast-switch` → `settings-contrast/control` (`t22_controls_segmented_switch_and_motion`).
- **File đổi:** `apps/desktop/src/shell/{settings,tests_t22}.rs`, `crates/design-system/src/kit.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T29-settings/`.
- **TL làm thay:** Dev-8 (`shell/settings.rs`, `crates/design-system`).
- **Chưa kiểm chứng:** VoiceOver, cửa sổ macOS thật, Design xem hình.
- **Finding mở:** T29-F01 (preset ghi đè kiểu nhãn của kit), T29-F03/F04 (Info). **T29-F02 đóng:** núm switch ở HC dưới 3:1 (từ T21), sửa trong `kit::switch`.

### M2-T30: banner, status bar, toast sang kit Rune (TL thay Dev-7, 2026-12-02)

- **Trạng thái: SUBMITTED.**
- **Đã làm:** banner kết nối = kit `Card::accent` + `Button` (hand-role về 0); chữ kết nối của status bar là kit `Badge`; toast "Đã sao chép" (kit `Toast` + `ToastRegion`, `shell/toast.rs`, ghim góc trên phải, không có ✕) cho ba chỗ sao chép, chỉ báo sau khi clipboard trả lời (`copy_then`), từ chối thì "Không sao chép được".
- **Lệnh:** `scripts/ci-local.sh` exit 0, 434 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/dev-desktop-check.log`)); `check-ui-kit` OK, baseline 3 → 2; `snap.sh` 9/9 exit 0; `compose.sh` exit 0; 8 mutation đều đỏ (log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/mutation.log`)).
- **Assert cũ đổi:** `slice_tests` s6 (`"lần 1"` → `"Đang thử lại"`) và test design-system đổi tên `reconnecting_says_it_is_retrying_…` (chữ banner không còn số lần thử, điều kiện của TL); thêm assert chặt hơn vào ba test sao chép.
- **File đổi:** `crates/design-system/src/components/{connection_banner,status_bar,tests}.rs`, `apps/desktop/src/{banner/mod,chat/view,chat/tests,inspector/view,slice_playback,slice_tests}.rs`, `shell/{toast(mới),tests_t30(mới),mod,state,view}.rs`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T30-banner-status-toast/`.
- **TL làm thay:** Dev-7 (`banner/*`, `chat/view.rs` ba dòng sao chép, `inspector/view.rs`), Dev-8 (`crates/design-system`).
- **Chưa kiểm chứng:** VoiceOver (live region), reduced motion trên máy thật, Design xem hình.
- **Finding mở:** T30-F01…F03 (xem `review.md`); điều kiện Lô 6 của TL đã áp ở commit sửa tiếp.

### M2-T31: dọn design-system, `kit-baseline` rỗng (TL thay Dev-7, 2026-12-02)

- **Trạng thái: SUBMITTED**; chờ Design/owner xem ảnh ghép T25–T30 và chấp nhận.
- **Đã làm:** xoá DS `ThreadRow` (dữ liệu sang `apps/desktop/src/sidebar/row.rs`) và `StreamText`; nút ✕ của `AttachmentChip` là `IconButton` (kit); gallery cập nhật (preset switch row, toast); guard chấp nhận khối `kit-baseline` rỗng; baseline **0 dòng**.
- **Lệnh:** `scripts/ci-local.sh` exit 0, 432 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/dev-desktop-check.log`)); `check-ui-kit` OK, 0 dòng; `snap.sh` 4/4 exit 0 (gallery).
- **Assert cũ đổi:** bốn test design-system (hai bỏ cùng component, hai giữ ý định trên đối tượng khác), lý do ở `review.md` mục T31.
- **File đổi:** `crates/design-system/src/{components/{mod,attachment_chip,tests},gallery,system_tests}.rs` (+ `thread_row.rs`, `stream_text.rs` xoá), `apps/desktop/src/sidebar/{row(mới),mod,state,view}.rs`, `inspector/state.rs`, `slice_tests.rs`, `xtask/src/ui_kit.rs`, `crates/design-system/README.md`, `docs/ui/rune-kit-gap-audit.md`, `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `evidence/T31-ds-cleanup/`.
- **TL làm thay:** Dev-7 (`crates/design-system`, `sidebar/*`).
- **Chưa kiểm chứng:** Design/owner xem ảnh ghép; GAP-12/13/14 chờ TL duyệt.
- **Finding mở:** T31-F01, T31-F02.

### Acceptance T13/T14/T15 chạy được headless và finding T20/T21 (TL thay Dev-7/Dev-8, 2026-12-02)

- **Không việc nào nâng T13/T14/T15 lên DONE.** Bảng từng ca (xong, PASS headless, chưa làm, BLOCKED) ở evidence (`docs/delivery/runs/M2/evidence/T13-acceptance/README.md`).
- **Đã làm:** hộp thoại "Dừng rồi gửi" (kit `Dialog` modal, gửi đúng văn bản đã xác nhận sau khi run kết thúc bình thường, mọi trường hợp không an toàn không gửi và nói lý do); NFC khi gửi; T20-FIX-F01 (luật dock inspector dùng bề rộng rail thật). Test headless: S4-4 nửa đầu, S3-7 phần UI, S3-10.
- **Chưa làm / chặn:** S4-3 (đính kèm), S4-4 khởi động lại (nháp không lưu ra đĩa), S3-2 hiệu năng (cần đo native), S3-8 và lịch sử (làn backend T16c), T15 mốc queued (cần event mới) và full output, VoiceOver, IME thật (BLOCKED-USER).
- **Đề xuất, chưa sửa (cần Design):** T20-FIX-F02 (cập nhật spec: rail 48 pt, rộng hết vùng đèn 76 pt), T21-F02 (làm mờ Ghost disabled 50%).
- **Lệnh:** `scripts/ci-local.sh` exit 0, 446 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T13-acceptance/ci-local.log`)); `scripts/dev-desktop.sh --check` exit 0, 3/3; `cargo check -p emza-desktop --release` exit 0; 11 mutation đều đỏ (log (`docs/delivery/runs/M2/evidence/T13-acceptance/mutation.log`)); `snap.sh` 3/3 exit 0.
- **File đổi:** `apps/desktop/src/chat/{state,composer,mod,tests_t13(mới),tests_composer}.rs`, `shell/{actions,layout,mod,view}.rs`, `slice_playback.rs` (hook dev), `docs/delivery/runs/M2/{plan,break-task,test-checklist,review}.md`, `STATUS.md`, `evidence/A2-backend-findings/scripts/mutate.py`, `evidence/T13-acceptance/`.
- **TL làm thay:** Dev-7 (`chat/*` composer và state), Dev-8 (`shell/layout.rs`). Biên giới file: `chat/state.rs` chỉ thêm trường và hàm của composer, không đụng đường history/reload; `chat/view.rs`, `live.rs` không sửa.

## Làn backend M2 (nhánh worktree `claude/awesome-tharp-7eb0fc`, cắt từ `m2/run1-baseline` `d99be2c`, 2026-12-02)

Người làm: làn backend (TL làm thay Dev-2, Dev-1, Dev-4). Không push, không merge. Gate commit: `scripts/secret-scan.sh` exit 0 trước mỗi commit.

| Mục | Trạng thái | Lệnh → exit | Evidence |
|---|---|---|---|
| T05-F01 host kill cả process group | **SUBMITTED** | `cargo test -p emza-plugin-host --offline --locked` → 0 (2 test mới `descendants`; đỏ khi bỏ `killpg`) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 | T05-F01-T08a (`docs/delivery/runs/M2/evidence/T05-F01-T08a/`) |
| T08a kiểm uid của peer | **SUBMITTED** (macOS `LOCAL_PEERCRED` đã chạy; Linux `SO_PEERCRED` **NOT RUN**) | `cargo test -p emza-transport --offline --locked` → 0 (13 test; `a_peer_of_another_uid_is_refused…` đỏ khi bỏ kiểm) | cùng thư mục |
| T02-F02 `validate()` ở transport | **SUBMITTED** | `cargo test -p emza-transport` → 0 (`an_event_that_fails_validation_is_never_sent` đỏ khi bỏ) | T02-F02 (`docs/delivery/runs/M2/evidence/T02-F02/`) |
| T03-F01 storage tự tạo DB 0600 / thư mục 0700 | **SUBMITTED** | `cargo test -p emza-storage --offline --locked` → 0 (3 test `private_files`, đỏ khi bỏ `prepare`) | T03-F01 (`docs/delivery/runs/M2/evidence/T03-F01/`) |
| T16c lịch sử và trạng thái run khi mở lại UI (gồm T09-F03 phía server) | **SUBMITTED** (gồm hook cuộn của `chat/view.rs` theo Lô 5; kiểm tay macOS và A-IME vẫn BLOCKED-USER) | `cargo test -p emza-desktop tests_t16c` → 0 (10) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (kill -9: run `lost`, không event giả) · 8 đột biến đều đỏ | design (`docs/delivery/runs/M2/evidence/T16c/design.md`), evidence (`docs/delivery/runs/M2/evidence/T16c-backend/`) |

Điểm cần biết khi merge: `nix` chỉ thêm feature `socket` (đúng mục đã duyệt; uid mặc định lấy từ chủ của file socket, không dùng `geteuid`). Không thêm crate nào; `memoffset` vào lock vì `socket` kéo theo. `Cargo.lock` chỉ đổi dòng `nix` của `emza-plugin-host`, `emza-transport` và phụ thuộc `memoffset` của `nix`.

### Thread 2 cấp, pha 1 (làn backend, 2026-12-02)
[ADR-0022](docs/adr/ADR-0022-two-level-threads.md) · Hợp đồng chốt 8 (break-task). **SUBMITTED** phần dữ liệu và wire; UI (pha 2) chưa làm.
- Migration v3 (`thread.parent_id`, index, 2 trigger, rollback v3→v2), protocol `parent_id` tùy chọn (fixture cũ không đổi), storage (`create_child_thread`, hoạt động của cha cùng transaction, `thread.list` phẳng kèm `parent_id`, hòa thì cha trước con), ports, transport, daemon, client (`create_thread_in`, ack lệch → `unsupported`).
- Lệnh: `scripts/ci-local.sh` → 0 (473 pass) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0. Evidence: ADR-0022-threads (`docs/delivery/runs/M2/evidence/ADR-0022-threads/`).
- `DROP COLUMN` kiểm với SQLite 3.54.1: chạy được (kể cả cột có `REFERENCES`, sau khi bỏ index/trigger). Đính chính lý do ghi sai trong T16c về `message.run_id`.
- File `apps/desktop` bị chạm tối thiểu (bắt buộc để biên dịch, thêm `parent_id: None` vào hai literal `ThreadSummary` trong test): `chat/tests_composer.rs`, `chat/tests_t16c.rs`.

## Nhánh tích hợp `m2/integration` (2026-12-02, TL thay TL)

- **Gộp:** cắt từ `m2/ui` `6a4e926`; gộp làn backend `195afef` (merge `84450f1`) và làn tài liệu `cbf94a1` (merge `c0bc875`). Xung đột chỉ ở ba file tài liệu dùng chung; giữ cả hai bên.
- **Gate:** `scripts/ci-local.sh` exit 0, 488 pass, 0 fail, 1 ignored. `scripts/dev-desktop.sh --check` exit 0.
- **Sửa khi tích hợp:** `shell/tests_t25_requests.rs` chờ thêm một `thread.history` lúc khởi động (hợp đồng T16c); phần giữ ↓ vẫn 0 request.
- **Evidence:** integration-1 (`docs/delivery/runs/M2/evidence/integration-1/README.md`).
- **Lần 2:**
  - Gộp `m2/ui` `90defeb` (T31, T13), merge `cdd0f3f`; rồi thread 2 cấp pha 1 `74851ca` (ADR-0022), merge `f1d3512`.
  - Thêm dòng "Nội dung trả lời chưa tải" (Lô 7) cho run cũ chưa replay: nút "Tải nội dung" tải đúng run đó; nếu watchdog bỏ cuộc thì event đến muộn vẫn được nhận.
  - `target/` không còn symlink sang worktree khác, vì cargo dùng nhầm artifact; con số mới thay cho lần 1.
  - Gate cuối: `scripts/ci-local.sh` exit 0, 528 pass, 0 fail, 1 ignored. `--check` exit 0. `cargo check --release` exit 0. Đột biến Lô 7: 9/9 đỏ.
  - Evidence: integration-2 (`docs/delivery/runs/M2/evidence/integration-2/README.md`).
- **Lần 3:**
  - Gộp phân trang `thread.list` (hợp đồng 9) từ `6ccbfe9`, merge `7b6cfa4`, không xung đột.
  - Gate: ci-local exit 0, 565 pass, 0 fail, 2 ignored. `--check` exit 0. e2e `--real` exit 0.
  - Evidence: integration-3 (`docs/delivery/runs/M2/evidence/integration-3/README.md`).
- **Lần 4:**
  - Gộp lát 1 hợp đồng 10 (kiểu dữ liệu và API client cho feed) từ `2e0832f`, merge `1bc9d5c`, không xung đột. Daemon lúc đó trả `unsupported` cho mọi lời gọi mới.
  - Gate: ci-local exit 0, 588 pass, 0 fail, 2 ignored. `--check` exit 0. `cargo check --release` exit 0.
  - Evidence: integration-4 (`docs/delivery/runs/M2/evidence/integration-4/README.md`).
- **Lần 5:**
  - Gộp phần daemon của hợp đồng 10 (storage `a2fc68d`, transport và server `25879c6`), merge `96c5552`, không xung đột. Daemon giờ phục vụ `group.list`, `group.create`, `thread.list` theo `kind`. Cạnh mới `emza-server → unicode-normalization`.
  - Gate: ci-local exit 0 (gồm `cargo deny`), 619 pass, 0 fail, 3 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - Evidence: integration-5 (`docs/delivery/runs/M2/evidence/integration-5/README.md`).
- **Lần 6 (2026-12-03):**
  - Gộp phần còn lại của hợp đồng 10 từ `74ec729` (merge `19ddcc4`), rồi giao diện feed Lô 12 / M2-T32 từ `m2/feed` `ab7e51b` (merge `779dfad`). Chỉ `STATUS.md` xung đột; giữ cả hai mục.
  - Gate: ci-local lần đầu exit 1, chỉ vì `cargo deny` thiếu `jiff-static` trong cache (`deny.toml` bật `all-features`). Sau `cargo fetch --locked`, ci-local exit 0: 690 pass, 0 fail, 3 ignored, `cargo deny` ok. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0, có mục `[feed]`.
  - Evidence: integration-6 (`docs/delivery/runs/M2/evidence/integration-6/README.md`).
- **Lần 7 (2026-12-03):**
  - Gộp lượt chỉnh giao diện Lô 13 / M2-T33 từ `m2/polish` `f2c36d8`, merge `63deeac`, không xung đột. Nội dung: scrim nhẹ ở theme sáng, nút chính luôn accent, bỏ mục giả, viết lại câu chữ, thẻ feed gọn, caption 12px.
  - Gate: ci-local exit 0 (gồm `cargo deny`), 703 pass, 0 fail, 3 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - Evidence: integration-7 (`docs/delivery/runs/M2/evidence/integration-7/README.md`).
- **Lần 8 (2026-12-03):**
  - Gộp lát 1 hợp đồng 11 (kiểu dữ liệu và API client cho project, Lô 14) từ `m2/project-wire` `5b0e713`, merge `69fd6b0`, không xung đột. Daemon chưa phục vụ `project.*` (trả `unsupported`).
  - Gate: ci-local exit 0 (gồm `cargo deny`), 723 pass, 0 fail, 3 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - Evidence: integration-8 (`docs/delivery/runs/M2/evidence/integration-8/README.md`).
- **Lần 9 (2026-12-03):**
  - Gộp phần daemon của hợp đồng 11 (schema v4 có project, `project.list`, `project.create`, `project_id` trên `group.*`) cùng kiểu dữ liệu `project.rename`, từ `m2/project-wire` `1ebda0f`, merge `a189d2a`, không xung đột. Daemon chưa phục vụ `project.rename`.
  - Gate: ci-local exit 0 (gồm `cargo deny`), 752 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0, có mục `[project]`.
  - Evidence: integration-9 (`docs/delivery/runs/M2/evidence/integration-9/README.md`).
- **Lần 10 (2026-12-03):**
  - Gộp phần còn lại của hợp đồng 11 (`project.rename` end to end, DB mới hơn thì một câu và thoát 78) từ `61630ce`, merge `fb71903`; rồi `m2/shell-native` `cb62f13` (Lô 15 giao diện theo demo opencode, Lô 14.2 bộ chuyển dự án, Lô 14.3 đổi tên dự án), merge `d27ebf0`. Chỉ `STATUS.md` xung đột (giữ mục backend bản mới, giữ ba mục làn UI).
  - Gate: ci-local exit 0 (gồm `cargo deny`), 811 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0.
  - Pha đổi tên trong `--check` chấp nhận cả thành công lẫn từ chối, nên đường thành công qua UI trên daemon thật chưa được chứng minh; đã giao làn UI siết lại.
  - Evidence: integration-10 (`docs/delivery/runs/M2/evidence/integration-10/README.md`).
- **Lần 11 (2026-12-03):**
  - Gộp `m2/rename-check` `5a70bea` (M2-T36: pha đổi tên của `--check` bắt buộc thành công trên daemon thật; 3/3 đột biến UI làm `--check` đỏ), merge `9fa0872`. Không xung đột.
  - Gate: ci-local exit 0 (gồm `cargo deny`), 811 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (39 PASS).
  - Giới hạn "đường thành công qua UI trên daemon thật chưa được chứng minh" của lần 10 đã đóng.
  - Evidence: integration-11 (`docs/delivery/runs/M2/evidence/integration-11/README.md`).
- **Lần 12 (2026-12-03):**
  - Gộp `m2/attachments-wire` `1705d8a`, merge `a3beb1c`, không xung đột. Gồm lát 1 của hợp đồng 12 (đính kèm thật: năm lệnh `attachment.*`, `attachment_ids` ở `run.start`, client `AttachmentUpload`, ADR-0025) và kịch bản mock `demo` (Lô 17.2).
  - Gate: ci-local exit 0 (gồm `cargo deny`), 861 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (47 PASS, có `[demo]`).
  - Daemon thật chưa phục vụ đính kèm (lát 2); UI chưa có đính kèm (Lô 18).
  - Evidence: integration-12 (`docs/delivery/runs/M2/evidence/integration-12/README.md`).
- **Lần 13 (2026-12-03):**
  - Gộp `m2/composer-polish` `c3d4adb`, merge `2f9e1dd`: Lô 16.1 (nút "Thread mới" nhẹ, một toolbar composer), Lô 19 (theme OpenCode của Rune làm nền, ADR-0026), Lô 20 (thread kiểu Slack). Chỉ `docs/adr/decisions.md` xung đột (giữ cả ADR-0025 và ADR-0026).
  - Gate: ci-local exit 0 (gồm `cargo deny`), 879 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (47 PASS).
  - Huy hiệu chữ chưa giống demo (nền đặc, chữ trắng) và phần bố cục của Lô 17.1 còn chờ làn UI.
  - Evidence: integration-13 (`docs/delivery/runs/M2/evidence/integration-13/README.md`).
- **Lần 14 (2026-12-03):**
  - Gộp `m2/attachments-wire` `73b01eb` (lát 2 hợp đồng 12: daemon, storage v5, provider đọc byte qua host, e2e `[attachments]`), merge `78dd5f0`. Gộp `m2/composer-polish` `51bdb9f` (Lô 17.1: huy hiệu, header, feed giống demo), merge `d7c2a25`. Xung đột chỉ ở `STATUS.md` và `docs/adr/decisions.md`.
  - Gate: ci-local exit 0 (gồm `cargo deny`), 947 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS, có `[attachments]`).
  - Bộ đệm gửi 1 MiB giờ chỉ ở client (sửa điều lần 12 ghi). DB v5 một chiều; `~/.emza` của máy chưa bị đụng.
  - Evidence: integration-14 (`docs/delivery/runs/M2/evidence/integration-14/README.md`).
- **Lần 15 (2026-12-03):**
  - Gộp `m2/composer-polish` `6905832` (Lô 21: màn thread theo mẫu owner duyệt ở `docs/ui/mockups/owner-1x/`; nội dung neo top, composer ghim đáy, thread con là liên kết phẳng kiểu Slack, mỗi thread con một dòng), merge `6b8dfc0`. Không có xung đột.
  - Lần chạy đầu: `cargo deny` đỏ vì `pin-project-lite 0.2.18` bị tác giả rút (lỗi soundness, sửa ở 0.2.19). `1a14f3b` nâng lockfile lên 0.2.19, không thêm ngoại lệ.
  - Gate trên `1a14f3b`: ci-local exit 0 (gồm `cargo deny`), 963 pass, 0 fail, 4 ignored. `--check` exit 0. `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS).
  - Evidence: integration-15 (`docs/delivery/runs/M2/evidence/integration-15/README.md`).
- **Lần 16 (2026-12-03):**
  - Gộp `m2/composer-polish` `8d16c68` (Lô 18: đính kèm trong composer của thread và của feed; `rfd 0.17.2` qua tính năng `native-file-dialog` của Rune), merge `366cabf`, không xung đột.
  - Gộp `m2/ui-copy-corner` `0cd2356` (Lô 21.1: nút copy của khối code ở góc trên phải), merge `e2f1b8b`. Xung đột ở `components/tests.rs`, `break-task.md` và `mutate.py`; giữ cả hai bên.
  - Gate trên `e2f1b8b`: ci-local exit 0 (gồm `cargo deny`), 1015 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4, có `attachments`). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS).
  - Evidence: integration-16 (`docs/delivery/runs/M2/evidence/integration-16/README.md`).
  - ADR-0027 (owner bỏ thread con khỏi giao diện, thêm hàng Leader) ở `c17ff33`; Lô 22 của làn UI chưa gộp.
- **Lần 17 (2026-12-03):**
  - Gộp `m2/ui-no-child-threads` `8ce571a` (Lô 22, ADR-0027: giao diện không tạo thread con; hàng "Leader nhận thread này"; "Group mới" điền sẵn ngày; tên bot ở một chỗ), merge `c93febb`, không xung đột.
  - Gate trên `c93febb`: ci-local exit 0 (gồm `cargo deny`), 1018 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS).
  - Evidence: integration-17 (`docs/delivery/runs/M2/evidence/integration-17/README.md`).
  - Mẫu thẻ tệp xếp ngang (owner chọn) ở `e0bab16`; Lô 18.1 của làn UI chưa gộp.
- **Lần 18 (2026-12-03): đợt 1 của M2 run 2 và kế hoạch M3** (ADR-0028: code trước, test sau; người viết là subagent sonnet).
  - Gộp bảy chuỗi:
    - CI `f00aa15` → `c1af818`;
    - registry `e147181` → `f284663`;
    - kế hoạch M3 `f6b9f6f` → `7884d41`;
    - settings `fea6319` → `e0eaff3`;
    - vault `dfac139` → `b1b7fff`;
    - nền `da2964c` → `9221521`;
    - supervisor `4e0d72c` → `8f2c259`.
  - Commit của session cha `4cf9bf5`: `E_SCHEMA_MISMATCH` thoát 78; thêm dòng ADR-0019.
  - Duyệt trả lại hai lỗi trước khi gộp:
    - lock của settings làm rộng giá trị `intersect`;
    - vault cho người có `grant` tự cấp quyền mình không có.
  - Gate trên `4cf9bf5`: ci-local exit 0 (gồm `cargo deny`), 1044 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS). secret-scan exit 0.
  - Task R2-01, 02, 03, 10, 11, 12, 20, 30, 31, 40, 41, 50, 53: **SUBMITTED, code xong, chưa có test acceptance**. R2-51, R2-52: BLOCKED-USER.
  - Evidence: integration-18 (`docs/delivery/runs/M2/evidence/integration-18/README.md`); trạng thái từng task ở [run2/break-task.md](docs/delivery/runs/M2/run2/break-task.md).
- **Lần 19 (2026-12-03): năm ADR của M3 và Lô 18.1.**
  - Gộp `m3/adrs` `2a6075a` (ADR-0029..0033 proposed), merge `cfbdffa`.
  - Gộp `m2/ui-attachment-cards` `9b4fbc8` (Lô 18.1: thẻ tệp hai dòng xếp ngang theo màn 3 của mẫu; viền tối dùng `border`, đã duyệt), merge `ce4034b`. Không xung đột.
  - Gate trên `e6c7f06`: ci-local exit 0 (gồm `cargo deny`), 1058 pass, 0 fail, 5 ignored. `--check` exit 0 (4/4). `cargo check --release` exit 0. e2e `--real` exit 0 (53 PASS). secret-scan exit 0.
  - Evidence: integration-19 (`docs/delivery/runs/M2/evidence/integration-19/README.md`).
- **Lần 20 (2026-12-04): đợt 2 của run 2, M3-T21, chốt kế hoạch M3.**
  - Gộp:
    - `m3/i18n` `5d7395f` (M3-T21), merge `33f3aa6`;
    - `m2/r2-store` `1fefabe` (R2-21 v8, R2-42 v9, R2-32 v10, mã lỗi mở DB), merge `f5e1b7d`;
    - `m2/r2-settings-wire` `6622016` (R2-22, hợp đồng 14), merge `51b6e55`;
    - `m2/r2-pkg-lifecycle` `3c1a9d1` (R2-43), merge `3309c20`.

    Không xung đột.
  - Session cha:
    - nối daemon cho R2-22 và kiểm khói trên daemon thật;
    - chốt key `emza.core.locale` (ADR-0033);
    - chốt liên kết membership với account, bảng `run_snapshot` và health theo session (ADR-0032 mục 10 đến 12, ADR-0029 mục 5).
  - Gate trên `fa8523f`:
    - ci-local exit 0 (gồm `cargo deny`), 1071 pass, 0 fail, 5 ignored;
    - `--check` exit 0 (4/4);
    - `cargo check --release` exit 0;
    - e2e `--real` exit 0 (53 PASS);
    - secret-scan exit 0.
  - R2-21, 22, 32, 42, 43: **SUBMITTED, code xong, chưa có test acceptance**. R2-44 đang code.
  - Evidence: integration-20 (`docs/delivery/runs/M2/evidence/integration-20/README.md`).
- **Lần 21 (2026-12-04): đợt 1 backend của M3, R2-44, M3-T22.**
  - Gộp:
    - `m3/store` `04f387d` (M3-T04 v11, T05 v12, T06 v13), merge `b20d7a6`;
    - `m3/provider-base` `e58df8c` (M3-T02, T03, T09), merge `3324f18`;
    - `m3/pkg-claude-code` `0bdf799` (M3-T12), merge `b367622`;
    - `m2/r2-pkg-select` `cde7bd8` (R2-44, hợp đồng 15 `package.*`), merge `c63324b`;
    - `m3/i18n-strings` `8780dc5` (M3-T22), merge `a6fb5c4`;
    - `m3/pkg-codex` `25082c9` (M3-T13), merge `be5e34b`.
  - Xung đột:
    - R2-44: `plugin-host/src/env.rs` và `apps/server/src/wiring.rs`. Giữ cả hai phía: env tiêm theo account, env chỉ dành cho dev/test, redactor gắn cho cả hai đường spawn.
    - M3-T13: `Cargo.toml` (giữ cả hai member mới), `Cargo.lock` (cargo thêm mục codex ở chế độ offline, đúng 8 dòng).
  - Gate trên `be5e34b`:
    - ci-local exit 0 (gồm `cargo deny`), 1240 pass, 0 fail, 5 ignored;
    - `--check` exit 0 (4/4);
    - `cargo check --release` exit 0;
    - e2e `--real` exit 0 (55 PASS, gồm 2 dòng `package` mới);
    - secret-scan exit 0.
  - Chờ owner hoặc Security:
    - manifest hai gói first-party lệch kênh (`claude-code` mở `stable`, `codex` đóng) và cách giữ chỗ hash; M3-T14 thống nhất khi chốt Q4;
    - duyệt bảo mật R2-44.
  - Sau lần gộp, owner chốt pin Codex CLI là 0.173.0 (2026-12-04, kế hoạch M3 mục 10.2) và cho đo lại phần chưa đăng nhập (evidence (`docs/delivery/runs/M3/evidence/codex-pin-0.173.0/README.md`); `probe.py` exit 0 cả hai lượt, 7 ca):
    - quan sát O của P03 mà gói Codex dùng vẫn đúng trên 0.173.0; `model/list` 11 entry; `account/read` thêm `userId`, `workspaceRouting` (null);
    - app-server đồng bộ plugin từ GitHub mỗi lần khởi động (`github.com`; `api.github.com`, `chatgpt.com` khi GitHub bị chặn); tắt bốn feature flag thì 0 kết nối trong khung đo;
    - owner duyệt, gói Codex nay tạo profile mới với bốn flag đó tắt (`config.rs`, 2 test mới, test gói 59 pass; cấu hình trùng từng byte với cấu hình đã đo trên binary thật; `scripts/ci-local.sh` exit 0, 1242 pass, 0 fail, 5 ignored; secret-scan exit 0). Bắt profile có sẵn và allowlist egress chờ Security (P03-F01, M3-T14).
  - Sự cố: đĩa đầy giữa chừng; owner duyệt xóa `target/` của 6 worktree subagent đã gộp. Subagent T13 tự xóa `target/` của chính nó qua terminal panel của owner mà không hỏi.
  - Task gộp ở lần này: **SUBMITTED, code xong, chưa có test acceptance**.
  - Evidence: integration-21 (`docs/delivery/runs/M2/evidence/integration-21/README.md`).
- **Còn lại:**
  - Owner xem giao diện (Lô 13, 15, bộ chuyển dự án) bằng `scripts/dev-desktop.sh` trên màn 1x, và duyệt bảng câu chữ (tên dự án mặc định "Emza" là đề xuất, đổi được bằng "Đổi tên dự án"). Các kiểm tay macOS/VoiceOver/A-IME vẫn BLOCKED-USER, kể cả dòng "chưa tải".
  - Lô 12 còn mở: request danh sách chưa có timeout riêng (L12-F06); dấu chưa đọc không lưu qua phiên; trần 20 trang thẻ con bị cắt mà không báo.
  - `main` vẫn ở `add2035`.

### Phân trang `thread.list` (làn backend, 2026-12-02)
Hợp đồng chốt 9 (break-task) · **SUBMITTED**, chưa DONE (desktop chưa nạp nhiều trang). Nhánh `claude/exciting-kowalevski-5531f9` cắt từ `m2/integration` `fd06738`; chưa push, chưa merge.
- `thread.list` nhận `before`/`limit` và trả `next_before`; bỏ `MAX_THREADS = 256` và lỗi "select a group with fewer threads". Thứ tự giữ nguyên (activity giảm dần, gốc trước con, id); cursor là vị trí `<ms>:<0|1>:<id>`, không phải tra theo id; mỗi trang vừa 64 KiB kể cả tiêu đề 512 ký tự điều khiển; cursor sai là một `invalid_request` "invalid cursor"; hai chiều tương thích (fixture, test).
- Storage `list_local_thread_page`, ports `ThreadCursor`/`ThreadPage`, `Backend::thread_list(group, before, limit)` đổi chữ ký, client `list_threads_page` + `ThreadPager`. Không migration, không crate mới, `Cargo.lock` không đổi. `apps/desktop`: 0 file đổi.
- Lệnh (commit mã nguồn `4139580`): `scripts/ci-local.sh` → 0 (565 pass, 2 ignored; ignored thêm là phép đo) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (mục `[paging]`: 300 thread, 2/3/43 trang) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · đột biến 20/20 đỏ. Evidence: thread-list-paging (`docs/delivery/runs/M2/evidence/thread-list-paging/README.md`).
- Cần biết khi gộp với `m2/threads`: `Client::list_threads` vẫn chỉ là trang đầu, nên `chat/live.rs` (dựng sidebar từ một ack) phải chuyển sang `list_threads_page` + `ThreadPager`; con có thể đến mà không có cha nếu cha nhảy lên trên cursor giữa hai trang. Đo: 20 000 thread ~1,2 ms một trang (release), không thêm index.

### Group feed (làn backend, 2026-12-02)
[ADR-0023](docs/adr/ADR-0023-group-feed-layout-and-wire.md) · Hợp đồng chốt 10 (break-task) · **SUBMITTED** phần wire, storage, daemon, client; UI (m2-impl, `m2/feed`) chưa dùng. Nhánh `claude/exciting-kowalevski-5531f9` trên `6ccbfe9`; chưa push, chưa merge.
- `group.list` (cursor theo vị trí, theo hoạt động), `group.create` (NFC ở daemon, id `g-<32 hex>`, một câu lỗi), `thread.list` thêm `kind` `roots`/`children` (mới tạo trước, trường thẻ, echo `list_kind`); `ThreadSummary` thêm `created_at`, `last_activity_at`, `run_count`, `child_count`, `last_run_state`; một bộ cắt khung 64 KiB cho cả ba danh sách. Daemon cũ: client báo `unsupported`, không bịa. Không migration (ngưỡng 10 ms đặt trước; trang chậm nhất 4,6 ms ở 20 000 thread).
- Đụng ngoài lô: cạnh ngoài mới `emza-server → unicode-normalization` (allowlist, `Cargo.lock` +1 dòng); `apps/desktop` chỉ test (một nhánh `match`, literal `ThreadSummary`).
- Lệnh (commit mã nguồn `d0a9b85`, có thêm NFC tiêu đề thread ở daemon theo đề nghị của session cha): `scripts/ci-local.sh` → 0 (622 pass, 3 ignored) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (mục `[feed]`) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · đột biến 38/38 (hợp đồng 10) và 20/20 (hợp đồng 9). Số đo 20 000 thread: trang chậm nhất 4,6 ms (`group.list`), roots có lần 8,9 ms (một trang lạc, thường 2,8 ms), dưới ngưỡng 10 ms nhưng biên mỏng. Evidence: group-feed-wire (`docs/delivery/runs/M2/evidence/group-feed-wire/README.md`).
- Cho UI: dựng `ThreadSummary`/`GroupSummary` bằng `..Default::default()`; chế độ `all` không điền trường thẻ; thẻ mới lấy từ ack `thread.create`; "invalid cursor" thì làm mới từ trang đầu.

### Group feed UI (làn UI, Lô 12, 2026-12-02)
T32 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/feed` cắt từ `m2/integration` `8586f27`, đã gộp `m2/integration` `c181870` (daemon hợp đồng 10).
- Sidebar liệt kê group; feed thẻ thread gốc; thread thay màn hình (breadcrumb, quay lại bằng nút/Esc/⌘ giữ cuộn); chat xen thẻ thread con theo giờ tạo; composer của feed tạo thread rồi run; dialog Group mới / Thread mới / + Thread con. Bỏ `Tree`, bỏ cây thread trong sidebar.
- Sửa theo review: Esc nhường IME, thẻ con hiện cả khi history không nạp, thẻ con Tab được, breadcrumb cắt ngăn xếp, ack trễ không đụng dialog mới (phiếu `ticket`).
- Lệnh (HEAD `2a58fd4`): `EMZA_CI_DENY=0 scripts/ci-local.sh` → 0 (687 pass, 3 ignored; cargo-deny SKIPPED) · `scripts/dev-desktop.sh --check` → 0 (3/3, gồm thread con) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 (0 dòng baseline) · mutation 52/52 đỏ · 14 snap offscreen · review độc lập 2 lượt (20 lỗi sửa, 1 ghi nhận: request danh sách không timeout).
- Evidence: [group-feed-ui (`docs/delivery/runs/M2/evidence/group-feed-ui/README.md`); review: `review.md` mục "Làn UI — Lô 12".
- Chưa kiểm: cửa sổ macOS thật, VoiceOver, A-IME (BLOCKED-USER); daemon thật với nhiều trang. Rủi ro gộp: viết lại `chat/live.rs`, xoá `sidebar/`; `m2/threads` (WIP `887b0d6`) không gộp cùng.

### Chỉnh giao diện sau khi owner xem (làn UI, Lô 13, 2026-12-03)
T33 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/polish` cắt từ `m2/integration` `846bb78`.
- Theo chẩn đoán 13.1: scrim nhẹ (12 % sáng), nút chính luôn accent (đảo T21/T23), bỏ mục giả Inbox/My Work/Calendar, câu chữ viết lại (bảng trước → sau), trạng thái trống, ✕ tìm kiếm có điều kiện, footer chấm + chữ, thẻ feed gọn (meta một dòng, ẩn 0, vòng focus chỉ khi bàn phím), caption 12, nền dialog sáng trắng.
- Lệnh: `EMZA_CI_DENY=0 scripts/ci-local.sh` → 0 (703 pass; cargo-deny SKIPPED) · `scripts/dev-desktop.sh --check` → 0 (3/3) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 · mutation 17/17 đỏ · ảnh trước/sau 1x và 2x · review độc lập (6 lỗi sửa).
- Evidence: ui-polish (`docs/delivery/runs/M2/evidence/ui-polish/README.md`). Chưa xem trên màn 1x thật; chữ 1x vẫn mềm hơn 2x (Rune vẽ như CoreText, ngoài phạm vi).

### Giao diện native theo demo opencode (làn UI, Lô 15, 2026-12-03)
T34 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/shell-native` cắt từ `m2/integration` `b228848`.
- Sidebar: hàng "Tìm" (mở palette ⌘K) và "Group mới" có icon, không còn ô tìm; mỗi group một dòng (huy hiệu chữ cái màu theo id, tên, chấm chưa đọc). Header: một breadcrumb "Dự án / Group / Thread", bỏ thanh tab. Feed: thread một dòng, giờ tương đối, nhãn ngày. Chat: thread con là dòng liên kết, tin bot nhẹ, "(đo được)", "Ngữ cảnh: chưa rõ".
- Lệnh: `scripts/ci-local.sh` → 0 (718 pass; **cargo deny thật** ok) · `scripts/dev-desktop.sh --check` → 0 (3/3) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 (0 dòng baseline) · mutation 21/21 đỏ · 24 snap + 4 ảnh ghép với demo · review độc lập (1 lỗi thật, 4 rủi ro, đã sửa).
- Evidence: shell-native (`docs/delivery/runs/M2/evidence/shell-native/README.md`). Chưa xem trên màn thật; "Unknown" ở footer và Inspector chưa dịch (chờ owner).

### Project (làn backend, 2026-12-03)
[ADR-0024](docs/adr/ADR-0024-project-minimal-in-m2.md) · Hợp đồng chốt 11 (break-task) · **SUBMITTED** phần wire, storage, daemon, client, gồm `project.rename` và câu báo lỗi rõ khi DB do bản mới hơn tạo; UI (bộ chuyển project, "Đổi tên dự án") chưa dùng. Nhánh `m2/project-wire` cắt `--no-track` từ `m2/integration` `b228848`; chưa push, chưa merge.
- Cây project → group → thread → thread con. Migration **v4** (bảng `project`, `grp.project_id NOT NULL REFERENCES project`, group cũ vào project mặc định `p-default` tên "Emza" là một hằng số; bộ chạy migration có cờ `rebuilds_tables`: khóa ngoại tắt quanh bước dựng lại `grp`, `foreign_key_check` trước commit, bật lại mọi đường; rollback và test tiến/lùi). `project.list` / `project.create` / `project.rename`, `project_id` ở `group.list` / `group.create` (thiếu = project mặc định) với echo `result.project_id`; một câu lỗi mỗi lệnh; client `list_projects`, `create_project`, `rename_project`, `list_groups_in`, `create_group_in`, `ProjectPager`; daemon cũ: `unsupported`, không bịa.
- **Hai index từng phần trên `thread` trong v4** cho feed của hợp đồng 10, vì đo lại sau v4 vượt ngưỡng 10 ms đặt trước khi máy tải (trang roots 31 ms, children 15 ms); sau đó roots 0,075 ms mỗi trang, chậm nhất 0,21 ms. Hình dạng mới của hợp đồng 11 dưới ngưỡng.
- Đụng ngoài lô: `apps/desktop` chỉ test (hai `match` đầy đủ trên `ThreadCommand` thêm ba biến thể). `Cargo.lock`, `Cargo.toml`, allowlist kiến trúc không đổi.
- **`project.rename{request_id, project_id, title}`** (thêm theo yêu cầu session cha, để chủ máy đổi tên project mặc định "Emza" mà không cần migration v5): ack `project` như đã lưu; kiểm project trước tiêu đề ("invalid project" rồi "invalid project title", không có câu thứ ba); NFC; **không phải hoạt động** (`last_activity_at`, thứ tự, `group_count` giữ nguyên); daemon chưa biết lệnh thì client báo `unsupported` "the daemon cannot rename projects". E2E `[project]` đổi tên project mặc định qua UDS thật.
- **DB v4 một chiều với binary cũ, hai trường hợp khác nhau, đừng đọc thành "mọi bản đều báo rõ":**
  - **Build trước `7bdcda2`** (mọi binary đã build trước đó) gặp DB v4 chỉ in **`internal error`** và thoát **70**: đo bằng chạy `emza-server` thật trên DB có `user_version` 99 ở mã ngay trước commit sửa; bản gốc `b228848` suy ra từ mã (đoạn khởi động giống hệt), chưa chạy riêng. Không sửa được binary đã build.
  - **Build từ `7bdcda2` trở đi** in một câu cố định (nguyên nhân và cách xử lý, không đường dẫn/mã/SQL), thoát **78**, không bind socket, file không đổi byte. Test chạy binary thật (`apps/server/tests/db_lock.rs`) và mức `open_locked`; 4 đột biến đều đỏ.
  - **Chạy daemon này trên `~/.emza/emza.sqlite` thật nâng DB lên v4 và khóa mọi build cũ khỏi nó** (về lại: khôi phục bản sao DB; rollback `migrate_down_to(3)` chỉ có trong mã và làm mất liên kết group-project). **Chủ máy chép DB trước lần chạy đầu.** `scripts/dev-desktop.sh` và `scripts/e2e-slice.sh` dùng thư mục tạm, không đụng `~/.emza`, nên chạy chúng không ảnh hưởng bản app đang dùng thử.
  - Chưa làm: cách desktop hiển thị khi daemon thoát 78 lúc khởi động (làn UI); R2-11/HLT-11 (`schema_newer_exits_78`) vẫn NOT RUN, chỉ phần DB mới hơn có test.
- Lệnh (mã nguồn không đổi từ `7bdcda2`, gate chạy ở `491411d`): `scripts/ci-local.sh` → 0 (759 pass, 4 ignored; gồm `cargo deny` thật) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (mục `[project]` có rename) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · `cargo check --release --workspace --locked` → 0 · đột biến 55/55 (hợp đồng 11, 18 mới), 37/37 (10), 20/20 (9), mỗi dòng nêu test hỏng. Evidence: project-wire (`docs/delivery/runs/M2/evidence/project-wire/README.md`).
- Commit của lô rename kể từ `1ebda0f`: `1ebda0f` (protocol + client + fixture), `9e8c7ef` (storage, transport, daemon, e2e), `7bdcda2` (DB mới hơn: một câu, thoát 78), `491411d` (đột biến, ADR, break-task), cùng commit evidence cuối. Phải gộp cả chuỗi tới hash cuối: một DB migrate bởi commit giữa chừng sẽ thiếu index v4.
- **Cần biết:** `list_groups(None)` giờ chỉ trả group của project mặc định; với daemon hợp đồng 10 `create_group_in` tạo group rồi mới báo `unsupported`, nên UI gọi `list_projects` trước; `rename_project` cũng nên chỉ hiện khi `list_projects` thành công và xử lý `unsupported`.

### Bộ chuyển dự án (làn UI, Lô 14.2, 2026-12-03)
T35 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/shell-native`, đã gộp `m2/integration` `c5c2ace` (daemon hợp đồng 11) bằng `d05ef8b`.
- Hàng đầu sidebar là bộ chuyển dự án khi daemon liệt kê được project: menu (✓ ở dự án đang mở, "Dự án mới" là dialog tên bắt buộc, tạo xong mở dự án mới trống); sidebar chỉ có group của dự án đang mở; "Group mới" tạo trong đó; breadcrumb bắt đầu bằng dự án; nhớ dự án qua prefs. Daemon cũ: không có bộ chuyển, group như trước (không bao giờ gọi `*_in`).
- Lệnh: `scripts/ci-local.sh` → 0 (798 pass; **cargo deny thật** ok) · `scripts/dev-desktop.sh --check` → 0 (3/3, mỗi kịch bản có pha tạo dự án, tạo group trong đó, quay lại dự án mặc định) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 (0 dòng baseline) · mutation 20/20 đỏ · 18 snap + 4 ảnh ghép · review độc lập (4 lỗi thật, 2 rủi ro, đã sửa).
- Evidence: project-ui (`docs/delivery/runs/M2/evidence/project-ui/README.md`). Chưa xem trên màn thật; sidebar thu về rail không có bộ chuyển; `menuitemcheckbox` thay cho radio (kit gap).

### Đổi tên dự án (làn UI, Lô 14.3, 2026-12-03)
T36 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/shell-native`.
- Mục "Đổi tên dự án" cuối menu dự án: dialog tên (tên hiện tại chọn sẵn), `Client::rename_project`, đổi ở nút/menu/breadcrumb; tên trống hoặc giữ nguyên không gửi; từ chối có câu riêng, trong đó daemon chưa phục vụ: "Runtime chưa hỗ trợ đổi tên dự án".
- Lệnh: `scripts/ci-local.sh` → 0 (804 pass; **cargo deny thật** ok) · `scripts/dev-desktop.sh --check` → 0 (3/3, pha đổi tên: lúc đó daemon chưa phục vụ, đường từ chối; **siết lại ở `41e4c63`**, xem dưới) · `scripts/e2e-slice.sh --real` → 0 · `cargo check -p emza-desktop --release --locked --offline` → 0 · `cargo xtask check-ui-kit` → 0 · mutation 7/7 đỏ.
- Evidence: rename-ui (`docs/delivery/runs/M2/evidence/rename-ui/README.md`). Từ `41e4c63` (nhánh `m2/rename-check`) pha thật **bắt buộc** đổi tên thành công trên daemon thật và kiểm tên mới ở nút/menu/breadcrumb, daemon giữ tên, `last_activity_at` không đổi: real-daemon (`docs/delivery/runs/M2/evidence/rename-ui/real-daemon/README.md`).

### Nút "Thread mới" và composer (làn UI, Lô 16.1, 2026-12-03)
T37 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/composer-polish` cắt từ `m2/integration` `96b091e`.
- "Thread mới" (và "Thread con") là hành động nhẹ như "New session" của demo; một `ComposerToolbar` cho composer của feed và của thread (Đính kèm disabled ở cả hai, ngữ cảnh chỉ ở thread); fill composer sáng trắng neutral; Gửi tắt là ô và mũi tên mờ. Không bộ chọn mode/model; đính kèm thật (16.2) chờ owner.
- Lệnh: `scripts/ci-local.sh` exit 0 (819 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L16` 8/8 đỏ, `check-ui-kit` 57 file 0 baseline hit.
- Evidence: composer-polish (`docs/delivery/runs/M2/evidence/composer-polish/README.md`).

### Theme OpenCode của Rune làm nền (làn UI, Lô 19 spike, 2026-12-03)
T38 · **SUBMITTED** (spike), chưa DONE, chưa push, chưa gộp. Nhánh `m2/composer-polish`, commit `4e4b618` (code, test, ADR-0026) và một commit evidence; revert `4e4b618` là hoàn tác.
- `Kit` và `Palette` lấy từ `rune-theme-opencode` (cùng repo và rev với `rune`), font InterVariable + IBM Plex Mono qua `AppSpec`, huy hiệu từ token `avatar-*`, accent theo theme (xanh dương), `success` token riêng; chữ dưới 4.5:1 dùng màu Emza cũ. High contrast, scrim, vòng focus, "Unknown": không đổi. Các mục 17.1 chỉ đổi token bỏ; phần bố cục của 17.1 làm sau khi session cha duyệt ảnh.
- Lệnh: `scripts/ci-local.sh` exit 0 (827 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L19` 9/9 đỏ, `check-ui-kit` 58 file 0 baseline hit.
- Evidence: opencode-theme (`docs/delivery/runs/M2/evidence/opencode-theme/README.md`); [ADR-0026](docs/adr/ADR-0026-opencode-theme-as-ui-base.md).

### Màn thread kiểu Slack (làn UI, Lô 20, 2026-12-03)
T39 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/composer-polish`, commit `77355da` (code, test) và một commit evidence; dựa trên spike Lô 19.
- Owner: "cái thread hiển thị style giống thread slack hoặc mausbot đi". Tin của người dùng và của bot là một hàng phẳng căn trái (avatar, tên + giờ, nội dung); thread con là chip gọn thẳng hàng với chữ. Feed không đổi.
- Lệnh: `scripts/ci-local.sh` exit 0 (829 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L20` 6/6 đỏ, `check-ui-kit` 58 file 0 baseline hit.
- Evidence: slack-thread (`docs/delivery/runs/M2/evidence/slack-thread/README.md`).

### Đính kèm thật (hợp đồng 12) và mock `demo` (Lô 17.2) (làn backend, 2026-12-03)
[ADR-0025](docs/adr/ADR-0025-attachments.md) · Hợp đồng chốt 12 (break-task) · **SUBMITTED** phần wire, client, transport, daemon, storage v5, SDK, plugin-host, mock và e2e; UI (nút Đính kèm, kéo thả, dán ảnh, chip) chưa dùng. Nhánh `m2/attachments-wire` cắt `--no-track` từ `m2/integration` `96b091e`; chưa push, chưa merge.
- Byte đi qua wire theo khúc base64 (32 KiB thô), daemon không bao giờ mở đường dẫn do client gửi; năm lệnh `attachment.limits|begin|chunk|finish|cancel`, `attachment_ids` ở `run.start` với echo, `thread.history` trả đính kèm của từng tin, `capabilities.attachments` ba trạng thái (vắng = chưa rõ). Client: `AttachmentUpload` (cửa sổ 8 khúc, hash dần), `attachment_limits`, `start_run_with`, ngân sách gửi chung 640 KiB.
- Storage **v5** (bảng `attachment`) và kho file `<DB>.attachments/` (blob theo hash, ghi tạm rồi rename, 0700/0600, một thư mục cho mỗi DB); provider đọc byte qua host (`read_attachment` / `attachment_data`), host chỉ phục vụ file của tin đang chạy; mock đọc, băm và nói `Đã nhận N tệp:` kèm tên, size, 8 chữ số đầu sha256. Daemon: giới hạn qua `EMZA_ATTACH_*` (sai thì thoát 78), tên làm sạch, dọn phiên dở, file chưa gắn quá 24 giờ, blob mồ côi.
- **Trần 16 file mỗi tin, vì khung** (ADR-0025 mục 10a): ca xấu nhất là 13 195 / 62 598 / 62 233 byte cho ack, trang lịch sử, dòng khởi động provider. Lúc đầu của lô trần là 100; review bắt trước khi chạy cổng.
- **Đo** (`measure.log`, macOS, debug, máy dùng chung): 20 MiB lên trong 103 đến 111 khung hình ở 60 Hz (1299 khi chưa có buffer lớn ở client; bộ đệm chỉ đặt ở client: **daemon không đổi**); mười file một lúc với daemon chậm lên đủ, link không rớt; provider đọc lại 20 MiB trong khoảng 0,9 giây. Linux chưa đo.
- Commit kể từ `96b091e`, mỗi commit một dòng:
  - `52b8b08` mock `demo` (ba lượt, Markdown, công cụ), `dev-desktop.sh` không `--check` dùng nó, e2e `[demo]`
  - `5b8fba4` protocol và transport: wire đính kèm, fixture, `MemoryBackend`, ADR-0025, hợp đồng 12 (lát 1)
  - `5579cf5` client: `AttachmentUpload`, `attachment_limits`, `start_run_with`, buffer socket (lát 1)
  - `1705d8a` client: ngân sách gửi chung cho mọi upload (lát 1; đã gộp vào `m2/integration`)
  - `04bf29d` SDK, plugin-host, mock: provider đọc byte qua host
  - `5ef34d4` storage: schema v5 và kho file
  - `d18f120` runtime, server: daemon nhận đính kèm, e2e `[attachments]`
  - `85d946a` tài liệu lát 2 và script đột biến
  - `6016f55` sửa các giới hạn lát 2 để hở (trần 16 file, host phục vụ chuỗi đọc, buffer chỉ ở client, test cũ của hợp đồng 11 hay hỏng)
  - commit evidence cuối (README, log sáu cổng, đột biến, số đo, STATUS, checklist)
- Lệnh (mã nguồn không đổi từ `6016f55`): `scripts/ci-local.sh` → 0 (923 pass, 4 ignored; gồm `cargo deny` thật) · `scripts/dev-desktop.sh --check` → 0 · `scripts/e2e-slice.sh --real` → 0 (53 PASS, mục `[demo]` và `[attachments]`) · `cargo xtask check-architecture` → 0 · `cargo deny check` → 0 · `cargo check --release --workspace --locked` → 0 · đột biến 65/65 (hợp đồng 12), 55/55 (11), 37/37 (10), 20/20 (9), mỗi dòng nêu test hỏng. Evidence: attachments-wire (`docs/delivery/runs/M2/evidence/attachments-wire/README.md`).
- **DB v5 một chiều với binary cũ, hai trường hợp khác nhau:** build từ `7bdcda2` gặp DB v5 in một câu rõ ràng và thoát **78**; build cũ hơn chỉ in **`internal error`** và thoát **70** (đo ở lô trước). Chạy daemon này trên `~/.emza/emza.sqlite` thật nâng DB lên v5 và khóa mọi build cũ khỏi nó; **chủ máy chép `emza.sqlite` cùng `emza.sqlite.attachments/` (nếu có) trước lần chạy đầu.** `scripts/dev-desktop.sh` và `scripts/e2e-slice.sh` dùng thư mục tạm, không đụng `~/.emza`.
- `SDK_PROTOCOL_VERSION` vẫn 1: provider cũ bỏ qua `attachments` ở `Start` (đúng nghĩa "chưa rõ") và không bao giờ gửi `read_attachment`.
- Đụng ngoài lô: `apps/desktop` chỉ test (hai `match` đầy đủ trên `ThreadCommand` thêm năm biến thể; literal `RunSummary` thêm `attachments`); `Cargo.lock` +56 dòng, allowlist `dependency-graph.md` (`base64: protocol sdk`, `sha2: protocol storage`, `nix: … client`, cạnh `providers-mock → protocol`); test hợp đồng 11 `groups_are_per_project_…` hết hỏng ngẫu nhiên.
- **Cần biết:** UI chỉ hiện đính kèm khi `attachment_limits` thành công (daemon cũ chạy tin không file nếu gửi `attachment_ids`); `AttachmentLimits.max_per_message` không quá 16; file chưa gắn hết hạn sau 24 giờ; không có hạn mức tổng cho file chưa gắn (rủi ro đã biết); `RunService` đòi `text` không rỗng, nên tin chỉ có file chưa gửi được.

### Lô 17.1: huy hiệu, header, feed giống demo Rune (làn UI, 2026-12-03)
T40, T41, T42 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/composer-polish`, mỗi phần một commit (`5bc7c22`, `95c894e` và `f10add5`, `5a4d47d`) kèm test và hook ảnh, rồi gộp `m2/integration` `a2dcf63` (`12bab06`) và một commit evidence.
- Huy hiệu nền đặc, viền, chữ trắng từ token `v2-avatar-*` (≥ 4.5:1 cả 14 màu); header chỉ còn Inspector và số token đo được (không "$"), rail có nút tìm; feed: nhãn nhóm, giờ ngắn, hàng 32 pt, không dòng đếm, thanh "Thread mới" mỏng, trống một dòng mờ.
- Lệnh: `scripts/ci-local.sh` exit 0 (885 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L17` 13/14 đỏ (1 sống sót giải trình), `check-ui-kit` 58 file 0 baseline hit.
- Evidence: demo-parity (`docs/delivery/runs/M2/evidence/demo-parity/README.md`).

### M3-T22: chuyển chuỗi sang khóa, VI (làn UI, 2026-12-04)
**SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m3/i18n-strings` (từ `m2/integration` `e302414`, `--no-track`): `248bc27` (lõi tra khóa vào design system, DS, shell, banner, lỗi, inspector), `518e782` (workspace), `0b3dee7` (chat, attach) và một commit evidence. Mã do ba subagent sonnet viết, tôi duyệt từng diff; ADR-0028: không viết test mới.
- 348 khóa VI (`ds.*` 28, `shell.*` 58, `banner.*` 2, `error.*` 17, `inspector.*` 51, `workspace.*` 84, `chat.*` 79, `attach.*` 29), chữ không đổi một ký tự: 23 snap trước và sau giống hệt từng điểm ảnh, 23 cây trợ năng giống hệt từng byte. Chuỗi tra: chọn, en, vi, khóa. Nhãn của DS: tra khóa chuyển vào DS (lý do ở `runs/M3/review.md`). Chữ cố định lưu trong state nay lưu khóa và vẽ bằng `t(..)`; còn đóng băng vài chỗ (J-2).
- Lệnh (trên cây trước commit cuối): fmt, `clippy -D warnings`, `cargo test -p emza-desktop -p emza-design-system` (80 + 469 pass, 2 ignored), `check-ui-kit` (78 file, 0 baseline hit), `check-architecture`, `secret-scan`: tất cả exit 0. 18 assert của test cũ phải đổi, mỗi chỗ có lý do (không xoá, không nới). Chưa chạy `ci-local`, `--check`, e2e (ngoài sàn của đợt này).
- Evidence: i18n-strings (`docs/delivery/runs/M3/evidence/i18n-strings/README.md`). Chưa làm: T23 (EN và JA đầy đủ, đo phông JA); chọn `ja` hay `en` vẫn hiện tiếng Việt ngoài Cài đặt.

### M3-T21: hạ tầng i18n (làn UI, 2026-12-04)
**SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m3/i18n` (từ `m2/integration` `e6c7f06`, `--no-track`). ADR-0033 còn **proposed** (mặc định Q8, Q9 áp dụng); ADR-0028: không viết test hay mutation mới ở đợt này.
- `apps/desktop/src/i18n/` (mới): `Locale`/`LocalePref`, `t(key)` (ngôn ngữ chọn, rồi en, rồi chính khóa), catalog `vi` (nguồn), `en` (dự phòng), `ja` (dịch máy chưa duyệt); `Prefs::locale` (`locale=system|vi|ja|en`, tạm tới R2-22); bộ chọn "Ngôn ngữ" trong Cài đặt; cả màn Cài đặt đã chuyển khóa (28 khóa). Ngôn ngữ hệ thống lấy từ `Cx::locale()` của Rune, không crate mới. Đổi ngôn ngữ vẽ lại ở khung kế, không khởi động lại.
- Lệnh: fmt, `clippy -D warnings` (desktop, design-system), `cargo test -p emza-desktop -p emza-design-system` (80 + 469 pass), `check-ui-kit` (67 file, 0 baseline hit), `check-architecture`, `secret-scan`: tất cả exit 0, trên cây trước commit. Chưa chạy `ci-local`, `--check`, e2e (không có trong sàn của đợt này).
- Evidence: i18n-infra (`docs/delivery/runs/M3/evidence/i18n-infra/README.md`). Chưa làm: T22 (chuyển hết chuỗi), T23 (JA đầy đủ); nhãn của `crates/design-system` chưa đụng (câu hỏi mở cho T22 ở README).

### Lô 18.1: tệp đính kèm thành thẻ hai dòng xếp ngang (làn UI, 2026-12-03)
T48 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/ui-attachment-cards` (từ `m2/integration` `e0bab16`): `35356b2` (code, test), `776fdfa` (nền thẻ trắng như mẫu, test ở 1108 x 716), `8a97d39` (tài liệu), merge `23120a6` (gộp `m2/integration` `c93febb`, Lô 22) và một commit evidence.
- Thẻ 196 x 44 xếp ngang (3 một hàng ở composer 640 và feed 760, xuống dòng, cách 8): ô icon 28 (tệp, cảnh báo đỏ khi không gửi được), tên 13/600, dòng 2 là cỡ / "Đang tải N%" / "25 MB, quá 20 MB" / lý do không có "Lỗi:", một viền mỏng cho mọi trạng thái, tooltip đủ chữ, ✕ 24 luôn hiện; cảnh báo provider là một dòng dưới các thẻ (không còn trên từng thẻ); dưới tin đã gửi cùng thẻ, không ✕, dòng 2 chỉ cỡ tệp. Nhận, tải, gửi không đổi.
- Lệnh (trên `23120a6`): `scripts/ci-local.sh` exit 0 (1032 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (4/4 trên daemon thật), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `check-ui-kit` 63 file 0 baseline hit, `mutate.py LAC` 33/33 đỏ, `mutate.py L18` 36/36 đỏ.
- Evidence: attachment-cards (`docs/delivery/runs/M2/evidence/attachment-cards/README.md`).
- Khác mẫu (có chủ ý): viền ở chế độ tối dùng `border` thay `border_weak` (xem ADR-0025 mục 34). Chưa thử: tooltip khi rê, VoiceOver, màn thật.

### Lô 21.1: nút copy của khối code lên góc trên phải (làn UI, 2026-12-03)
T46 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/ui-copy-corner` (từ `m2/integration` `c17ff33`): `0e42e90` (code, test), `9f7d21e` (test bổ sung) và một commit evidence.
- Nút "Sao chép mã" ở góc trên phải, bên trong khối, hiện khi rê chuột lên khối hoặc Tab tới nút, có nền của khối che chữ code; bỏ hàng dưới khối; tên, key, toast, thứ tự Tab giữ nguyên.
- Lệnh: `scripts/ci-local.sh` exit 0 (968 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py LCC` 7/7 đỏ, `check-ui-kit` 59 file 0 baseline hit.
- Evidence: code-copy-corner (`docs/delivery/runs/M2/evidence/code-copy-corner/README.md`).

### Lô 22: bỏ thread con khỏi giao diện, hàng Leader ở đầu mọi thread (làn UI, 2026-12-03)
T47 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/ui-no-child-threads` (từ `m2/integration` `c17ff33`): `f227219` (code, test), một commit test của `--check` và một commit evidence.
- Bỏ nút "Thread con", hộp thoại, `begin_child`, chế độ `child`, và mọi số đếm thread con (hàng feed, nhãn, dòng phụ); giữ liên kết của thread con có sẵn trong dòng thời gian; "Group mới" điền sẵn ngày, "Thread mới" trống; hàng "Leader nhận thread này" ở đầu mọi thread; tên và avatar bot ở `chat/bot.rs`.
- Lệnh: `scripts/ci-local.sh` exit 0 (966 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L22` 17/17 và `L21` 19/19 đỏ, `check-ui-kit` 60 file 0 baseline hit.
- Sau khi gộp `m2/integration` (Lô 18, Lô 21.1) vào nhánh (`cb675e7`, merge, không rebase): ci-local exit 0 (1018 test), `--check` 4/4, e2e `--real` exit 0, release check, `check-ui-kit` 62 file 0 baseline, `mutate.py L22` 17/17 và `LCC` 7/7 đỏ.
- Evidence: no-child-threads (`docs/delivery/runs/M2/evidence/no-child-threads/README.md`).

### Lô 21: khuôn màn thread theo mẫu owner duyệt (làn UI, 2026-12-03)
T44 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/composer-polish`: `68ad142` (code, test), `55b8fa2` và một commit evidence; spike neo top rồi revert (`9f28391`, `b97bcf5`, `b225635`) giữ nguyên.
- Một khuôn cho mọi thread: tiêu đề và dòng phụ, dòng sự kiện mở đầu, thread con là liên kết phẳng kiểu Slack một dòng một thread, composer 640 ghim đáy; thanh trên không nút quay lại; "GROUP", ghi chú mô phỏng ở trái; dòng số đo của run theo mẫu. Nội dung neo top.
- Lệnh: `scripts/ci-local.sh` exit 0 (963 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (3/3), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L21` 21/21 đỏ, `check-ui-kit` 59 file 0 baseline hit.
- Evidence: thread-form (`docs/delivery/runs/M2/evidence/thread-form/README.md`).

### Lô 18: đính kèm trong composer của thread và của feed (làn UI, 2026-12-03)
T45 · **SUBMITTED**, chưa DONE, chưa push, chưa gộp. Nhánh `m2/composer-polish`, sau Lô 21 (`6905832`); commit của lô: `fbd0991` (nâng `pin-project-lite`, bị yank), `c9c3299` (`rfd`), `d35156d` (code), `ce6e0a0` (focus sau Dừng), `d2b160b` (`--check`), `9754438`, `854fcdc`, `495eba7`, `dd8c7c5` (test bổ sung, giới hạn 32 chip, mutant sống sót), `20f5deb` (màu chữ trạng thái chip), `cb59ac8` (lỗi `cfg` của build release), `5643c90` (poll mỗi khung, focus khi Dừng biến mất), `663e812` (test cho mutant cuối) và hai commit evidence.
- `Live` dò `attachment.limits` mỗi kết nối và không gửi id trước câu trả lời; nút "Đính kèm" mở hộp thoại nhiều tệp, thả tệp, dán ảnh hay tệp; chip có tên, cỡ, ✕, tiến độ, đỏ khi quá giới hạn / quá số tệp / rỗng / lỗi, "Provider có thể không đọc được"; Gửi chờ mọi chip lưu xong; id theo thứ tự chip qua `start_run_with`, ở cả thread và feed; chip dưới tin và trong lịch sử; "Thử lại" tải lại; `run.start` bị từ chối trả tệp về.
- Lệnh: `scripts/ci-local.sh` exit 0 (1010 test, `cargo deny` thật), `scripts/dev-desktop.sh --check` exit 0 (4/4, kịch bản `attachments` gửi tệp thả, ảnh dán và tệp chọn tới daemon thật), `scripts/e2e-slice.sh --real` exit 0, `cargo check -p emza-desktop --release --locked --offline` exit 0, `mutate.py L18` 36/36 đỏ, `check-ui-kit` 61 file 0 baseline hit.
- Evidence: attachments-ui (`docs/delivery/runs/M2/evidence/attachments-ui/README.md`).
- Chưa thử: hộp thoại native, kéo thả từ Finder, dán ảnh chụp thật, VoiceOver.


### Dọn đường dẫn máy dev và tên người khỏi repo (2026-12-04)
**SUBMITTED**. Chỉ thay chuỗi, không đổi hành vi.
- Log/evidence: `/Users/user/emza` thành `<repo>`, `/Users/user/.openmausbot` và `~/.openmausbot/workspaces/…` thành `<scratch>`, `/Users/user/` còn lại thành `~/` (250 file, không file nào được tham chiếu bằng SHA-256 trong repo).
- `compose.sh` của T21/T23: ảnh owner không còn trỏ vào máy dev mà bắt buộc truyền qua `OWNER_C`/`OWNER_S`/`OWNER`.
- Fixture test: `C:\Users\hoa`, `/Users/ann`, `/Users/user/.ssh` đổi thành `demo`; docs nhắc chuỗi của PO (T14-F01) cập nhật theo.
- Không đổi: fixture giả trung tính (`/Users/someone`, `/Users/x`, `/Users/fixture`, `/home/me`), `/private/tmp/p02-…` trong stream thu thật, tài khoản `boykioyb`, mô tả máy trong ADR-0003.
- Lệnh: `cargo test -p emza-telemetry -p emza-server -p emza-protocol` exit 0, `cargo test -p emza-desktop -- t14_f01 inspector` exit 0 (19 pass), `cargo build -p emza-client --examples` exit 0, `scripts/secret-scan.sh` exit 0, `bash -n` hai `compose.sh` exit 0.

### Raw evidence removed from git (ADR-0034, 2026-12-04)
**SUBMITTED**. Owner decision: raw evidence is not committed.
- Removed `docs/delivery/runs/M2/evidence/`, `docs/delivery/runs/M3/evidence/`, `poc/P01-rune-ui/evidence/`, `poc/P11-multinode/evidence/`, `poc/P15-lifecycle/evidence/`, `poc/P16-browser/evidence/` (1743 files, ~179 MB) and git-ignored `docs/delivery/runs/**/evidence/`, `poc/**/evidence/`.
- 291 Markdown links to evidence became inline paths; the files stay in git history.
- Commands: `scripts/secret-scan.sh`, dependency-graph check, `rg` for links to `evidence/` (0 left); results in the PR.

## English as the source and default UI language (owner, 2026-12-04)
Owner decision: English is the default and source language; Vietnamese and Japanese stay selectable (ADR-0033 amendment). Branch `devin/1796357780-english-default` was rebased onto `main` `d1e46a9` after ADR-0034 merged.
- Catalogs: app `apps/desktop/src/i18n/en/` (one file per area, 320 keys, mirrors `vi/`), components `crates/design-system/src/i18n/en.rs` (28 keys). Lookup is the chosen language, then `en`, then the key; "Auto" is English unless the system is Vietnamese or Japanese; the design-system current language starts as `en`; the daemon's `emza.core.locale` defaults to `en`.
- Plurals: `t_args` with `count` = 1 uses `<key>.one` when the current language has it (`Translator::singular`); English has `.one` forms for counts of replies, threads, groups, messages, tokens, tools, steps, fields and times ("1 hour" / "2 hours"). The feed's short time is now the word form ("1 hour") so the row's name ("active 1 hour ago") still contains what the row shows.
- New tests: `english_is_the_source_of_every_app_key`, `english_is_the_source_of_every_component_key` (`Translator::catalog_gaps`), `auto_is_english_unless_the_system_is_vietnamese_or_japanese`, `a_count_of_one_takes_the_singular_only_where_the_language_has_it`.
- Hardcoded Vietnamese in desktop code (run error messages in `chat/live.rs`, the fixture prompt) and doc comments quoting UI text are English. Vietnamese and Japanese test inputs (titles, file names, IME/NFC/NFD cases) are kept on purpose.
- Not in this change: translating Markdown docs, and a CI gate for Vietnamese text.
- Checks (Linux VM, 2026-12-04): `cargo fmt --all -- --check` exit 0; `cargo test -p emza-design-system -p emza-desktop` exit 0 (82 and 471 passed, 2 ignored); `cargo test --workspace --locked --no-fail-fast` exit 101: 1245 passed, 1 failed, 5 ignored; `scripts/ci-local.sh` exit 1 with every gate as expected except `test` (fmt, check, clippy, doctest, architecture, kit-guard, graph and their self-tests, cargo-deny all pass); `scripts/secret-scan.sh` PASS (0 findings).
- Blocker (not from this change): `emza-plugin-host` `attachments::the_largest_file_is_read_without_waiting_a_poll_for_every_chunk` takes ~3.5 s on this VM against its 3 s bound; it fails the same way on `main` `1f91f26`. No file under `crates/plugin-host` or `packages/` changed here.
