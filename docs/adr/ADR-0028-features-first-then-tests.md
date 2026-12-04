# ADR-0028: Code tính năng M2 run 2 và M3 trước, test dồn về cuối (ngoại lệ có thời hạn)

- **Status:** accepted (owner 2026-12-03) · hết hạn khi pha test của M3 xong, hoặc khi owner rút lại
- **Owner:** TL (session cha) · người quyết: owner
- **Ngày:** 2026-12-03
- **Nguồn:** owner: "spawn subagent sử dụng sonnet, ưu tiên code tính năng trước, xong hết rồi test, hoàn thiện m2 + m3"; `quyet-dinh-session-cha.md`, "Lô 23".
- **Ngoại lệ của:**
  - `docs/engineering/testing-ci.md` và `review-checklist.md`: test đi cùng thay đổi;
  - "Gate chặn" mục 2 của `docs/delivery/runs/M2/plan.md`: task có test cho acceptance của chính nó.
- **Không đổi:** mọi chuẩn MUST khác, gồm kiến trúc, bảo mật, không credential thật và không hardcode.

## Context
- Run 2 của M2 (supervisor, settings, vault ACL, package registry, CI, chấm exit gate) có kế hoạch từ 2026-12-02 ([run2/plan.md](../delivery/runs/M2/run2/plan.md)) nhưng chưa có dòng code nào. M3 chưa có kế hoạch.
- Owner muốn tốc độ:
  - code tính năng của cả hai milestone trước, test sau;
  - người viết code là subagent chạy model sonnet;
  - session cha duyệt diff và gộp.
- Kế hoạch run 2 viết trên baseline `d99be2c`. Từ đó v3, v4, v5 đã dùng cho thread con, project và đính kèm, nên sổ cấp số migration phải phát lại.

## Quyết định
1. **Thứ tự:**
   - code tính năng M2 run 2, theo đợt;
   - lập kế hoạch M3 (chỉ tài liệu) song song với đợt 1;
   - code M3 sau khi đợt 2 của run 2 đã gộp;
   - cuối cùng là **pha test**: test acceptance của từng task, test bảo mật âm (R2-33, R2-45), mutation, harness chấm exit gate (R2-60, R2-61), rồi các mục test của M3.
2. **Sàn của mỗi lần gộp, không có ngoại lệ:**
   - `cargo fmt --check`;
   - `clippy -D warnings`;
   - build và check workspace;
   - **mọi test đang có vẫn xanh**;
   - `check-architecture`, `check-ui-kit`, `cargo deny`;
   - `scripts/secret-scan.sh`;
   - không trailer `Co-Authored-By`.

   Session cha chạy đủ `scripts/ci-local.sh`, `--check`, release check và e2e `--real` ở `m2/integration` sau mỗi đợt gộp.
3. **Phần không được dời sang cuối:**
   - mỗi bước migration đi cùng test của `persistence.md` (cài mới, nâng từ bước liền trước, từ chối DB mới hơn, bước bị ngắt giữa chừng) trong cùng commit, vì bước migration là một chiều và lỗi phát hiện muộn buộc xóa mọi DB dev và e2e;
   - lệnh wire mới có fixture round-trip trong `crates/protocol/tests/fixtures`, như mọi hợp đồng trước.
4. **Không task nào lên quá SUBMITTED trước pha test.** `STATUS.md` ghi rõ "code xong, chưa có test acceptance".
5. **Người làm:**
   - subagent model sonnet (owner chọn), mỗi chuỗi một worktree và một nhánh `m2/r2-<chuỗi>`;
   - thêm phụ thuộc ngoài phải hỏi session cha trước (tên, phiên bản, giấy phép, lý do);
   - commit tác giả `boykioyb`, không push.
6. **Câu hỏi mở của run 2:**
   - Q1 được owner trả lời bằng "hoàn thiện m2";
   - Q2 đến Q15 lấy mặc định ghi trong `run2/plan.md` mục 12;
   - riêng Q12 dùng `toml` 0.9.8 đã kiểm ở P13, không `proptest`.
7. **Sổ cấp số migration phát lại.** Thay bảng 6.2 của `run2/plan.md`; gộp đúng thứ tự này:

| Số | Task | Nội dung |
|---|---|---|
| v1 đến v5 | đã phát hành | thread và tin; `message.run_id`; thread con; project; đính kèm |
| v6 | R2-01 | `schema_step` và tên các bước v1 đến v5 |
| v7 | R2-02 | `audit_event` append-only |
| v8 | R2-21 | settings |
| v9 | R2-42 | package registry |
| v10 | R2-32 | vault và FTS5 |

8. **Giới hạn mà subagent không vượt được:** các mục sau ở BLOCKED-USER, kèm mặc định.

| Mục | Cần gì | Mặc định nếu chưa có |
|---|---|---|
| R2-52 CI ngoài máy (Q3) | owner chọn nơi chứa repo, public hay private, trần chi phí | chỉ gate cục bộ R2-53 |
| R2-51 Linux headless (Q13) | cho tải image container | không tải |
| Exit gate M3 với provider thật | owner cho chạy Claude Code hay Codex đã đăng nhập, kèm trần chi phí | adapter chỉ chạy trên fixture đã ghi của P02, P03 |
| A-IME, VoiceOver, cửa sổ thật | người kiểm trên máy | không đổi |

   Khi chưa có các mục trên, trạng thái thật ở cuối là "code xong và có test", không phải "M2 và M3 đã đóng".

## Hệ quả
- **Rủi ro:** lỗi lộ ra muộn, ở pha test; sửa khi đó tốn hơn.
  - Giảm bằng sàn gate ở mục 2 và hai phần không được dời ở mục 3.
  - Không lỗi đúng đắn nào được bỏ qua để giữ tiến độ.
- **Review:** session cha duyệt diff mỗi chuỗi trước khi gộp. Review QA độc lập dồn về pha test.
- **Mutation và harness:** chỉ chạy ở pha test.

## Rollback
Owner rút lại thì quay về quy trình mỗi task có test của chính nó. Code đã gộp vẫn giữ, test viết bù trước khi lên DONE.
