# M1 — Technical POC: plan
Owner: PO · Bắt đầu: 2026-12-01 · Status: IN PROGRESS (lập plan; chưa chạy POC)

## Mục tiêu
Chạy P01–P16 theo đúng thứ tự dependency để có kết quả tái lập được cho từng POC, đóng hoặc đổi hướng các ADR cần POC, và pin toolchain trước khi M2 dựng workspace.

## Phạm vi
- Trong: M1-01..M1-06 (16 POC, gom theo work package trong backlog.md) + **M1-07** (pin Rust/Rune toolchain, ghi lệnh lint/test/platform thật). Code POC là code bỏ đi, đặt ở `poc/Pnn-<slug>/` ở root, **không** phải crate của workspace, không được crate sản phẩm import. Kết quả ghi ở `docs/poc/results/Pnn.md`.
- Ngoài: Rust workspace/CI/xtask (M2-01, M2-01a, M2-01b), UI sản phẩm, provider thật cần account/chi tiêu (`P02.real`–`P05.real`, `P07.real` → BLOCKED-USER tới M3), 2 Mac Mini thật (`P11.remote`, `P12.remote` → BLOCKED-USER tới M5), mọi external write, git init/push (đầu M2).

## Nguồn (DoR — đã có, M0 PASS có điều kiện 2026-12-01)
- Acceptance + thứ tự chạy: `docs/delivery/runs/M0/test-checklist.md` (nguồn duy nhất cho tiêu chí chấm), fixture: `docs/poc/fixtures.md`, dependency: `docs/architecture/dependency-graph.md` §2.4–§2.5 (script check-graph §3), threat: `docs/architecture/threat-model.md`, version: `docs/delivery/runs/M0/version-candidates.md`, phần cứng: `runs/M0/test-hardware.md`, ADR: `docs/adr/`.
- Follow-up M0 đã xong và PO kiểm trên đĩa (STATUS.md 2026-12-01 ~15:00).

## Exit gate (milestones.md + quyết định PO F10)
1. 16/16 POC có kết quả ghi lại, tái lập được (lệnh, OS/hardware/version, log đã redact, expected/actual): PASS / PARTIAL / FAIL / BLOCKED-USER / PROVISIONAL-mock.
2. POC critical (P01 P02 P03 P04 P05 P08 P10 P11 P12): chỉ **PASS** hoặc **BLOCKED-USER + mitigation** (khi thiếu tài nguyên chỉ user cấp). PARTIAL không đủ.
3. POC non-critical FAIL/PARTIAL/PROVISIONAL-mock/BLOCKED-USER: không chặn, nhưng có cập nhật ADR hoặc backlog follow-up và capability không được bật.
4. Engineering gate M1: Rust/Rune/toolchain pinned (M1-07); lint/test/platform matrix và sandbox đã kiểm; lệnh thật được ghi.
5. Không có capability không an toàn được bật; không credential thật trong fixture/log.
6. Script check-graph exit 0 trên graph cuối M1; review độc lập (QA-2) PASS.

## Quy tắc chạy
- Thứ tự theo đợt (test-checklist M0): **Đợt 0** M1-07 toolchain · **Đợt 1** P01 P08 P10 P14 · **Đợt 2** P02 P03 P09 P13 P11 · **Đợt 3** P04 P06 P15 P16 · **Đợt 4** P05 P07 · **Đợt 5** P12. Một POC chỉ bắt đầu khi mọi POC nó phụ thuộc đã có kết quả ghi lại.
- Mock luôn là PROVISIONAL, không đóng ADR. Không tuyên bố hard token cap, sandbox, resume, quota, zero spend khi chưa đo; chưa biết ghi UNKNOWN.
- POC thất bại: ghi ADR (đổi trạng thái/đề xuất phương án), không âm thầm thay Rust/Rune bằng Electron/web stack.
- Không cài phần mềm trả phí, không chi tiêu, không dùng account thật. Cài toolchain miễn phí (rustup) được phép.

## Mặc định đang áp dụng cho 8 quyết định chờ user
Theo danh sách đã gửi; ảnh hưởng M1: #2 không có account test/chi tiêu → `.real` BLOCKED-USER; #3 chưa có 2 Mac Mini → P11/P12 chạy 2 process trên 1 máy, nhãn PROVISIONAL cho phần remote; #8 runner → chạy trên máy dev macOS, ghi env.

## DoD
- break-task.md: mọi task có evidence (đường dẫn `docs/poc/results/Pnn.md` + lệnh + exit code).
- test-checklist.md (M1) điền trạng thái 16/16 + M1-07.
- ADR liên quan cập nhật trạng thái theo kết quả; `docs/adr/decisions.md` khớp.
- review.md có review độc lập; STATUS.md ghi lệnh, exit code, file thay đổi, blocker.
- Ước lượng M2–M8 lập sau M1 (milestones.md), không trước.
