# ADR-0016: Ngoại lệ thứ tự giao hàng — lát cắt dọc UI trên mock provider trước khi đóng M1

- **Status:** proposed · không cần POC · ngoại lệ có thời hạn
- **Owner:** TL · người quyết: owner, qua PO (assignment 92b6eb48)
- **Ngày:** 2026-12-01
- **Nguồn:** STATUS.md "2026-12-01 15:50 — Quyết định của owner"; `docs/architecture/dependency-graph.md` §2 (gate milestone); `docs/delivery/runs/M1/plan.md` (exit gate); `docs/engineering/repository-layout.md`; `docs/engineering/review-checklist.md`; `docs/ui/slice-1-screens.md` (Design)
- **Hết hạn / xem lại:** tại exit gate M2, hoặc sớm hơn nếu A-IME fail hoặc có finding Major bảo mật mới chạm lát cắt

## Context
Owner thấy review đang chặn quá, nên muốn ưu tiên UI và tính năng. Ba quy tắc hiện hành làm việc này chậm lại:

1. **Gate milestone.** M2 phụ thuộc M1 (`milestones.md`; dòng `M2: M1 ADR-0004 …` trong `deps required`). M1 chưa đóng: P04 adapter, P05, P12 (đã hoãn), P15, P16-F02/F04 vẫn mở; P01 IME còn BLOCKED vì chưa kiểm tay.
2. **Review QA chặn.** Mọi task M1 phải có QA đọc lại evidence và chạy lại ít nhất một lệnh trước khi coi là xong (`runs/M1/break-task.md`).
3. **Layout theo milestone.** Native shell và group/thread/chat/composer/streaming thuộc M3 (M3-01, M3-05, M3-06). `repository-layout.md` cấm "crate rỗng chỉ để khớp sơ đồ", trong khi brief yêu cầu dựng skeleton để Dev-7 và Dev-8 bắt đầu được ngay.

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Giữ nguyên: đóng M1 rồi mới làm M2 | Đúng quy trình | UI chưa bắt đầu được, trái quyết định owner |
| B | Sửa `deps required` để M2 không cần M1 | check-graph phản ánh đúng | Đổi policy vĩnh viễn; mất cạnh bảo vệ M2 khỏi POC chưa xong |
| **C** | **Ngoại lệ có thời hạn: được *bắt đầu* M2 và kéo lát cắt M3 lên chạy trên mock; *exit gate* M2/M3 giữ nguyên** | Không đổi policy hay graph; đảo ngược được; vẫn giữ chặn bảo mật | Có thể phải làm lại nếu POC đang mở cho kết quả xấu (nhất là P01 IME) |

## Quyết định (đề xuất): C

1. **M1 không chặn việc *bắt đầu* M2/M3.** Các task trong `runs/M2/break-task.md` mở ngay. P04 adapter, P05, P15, P16-F02/F04 chạy song song. P12 tạm hoãn (`docs/poc/results/P12.md`).
   - *Exit gate* M2 vẫn cần M1 đóng và các ADR trong `deps required`.
   - Không đổi `dependency-graph.md`, nên check-graph vẫn exit 0 như cũ.
2. **Kéo lên M2, chỉ chạy trên mock:** native shell (M3-01), group/thread/chat/composer (M3-05), streaming + interrupt + inspector tối giản (M3-06), theo `docs/ui/slice-1-screens.md` S1–S6.
   - `design-system` và `desktop` được tạo ngay ở M2.
   - Provider thật, account, onboarding (M3-02/03) và resume thật vẫn ở M3.
3. **Review QA không chặn nữa.** Gate chặn là bộ kiểm tất định trong `scripts/ci-local.sh`: fmt, check, `clippy -D warnings`, test, doctest, `xtask check-architecture` kèm self-test, check-graph kèm self-test.
   - Gate fail thì không merge.
   - QA (Dev-6, Dev-5) review sau. Finding của QA thành task mới, không chặn task đã đóng, **trừ** finding Major bảo mật (mục 4).
   - Review TL theo `review-checklist.md` vẫn diễn ra nhưng không chặn với finding Minor/Nit.
4. **Finding Major bảo mật vẫn chặn tính năng liên quan.**
   - Một finding Major/High còn mở về secret, egress, sandbox, credential, plugin↔DB hoặc phân quyền thì tính năng chạm vào nó phải **tắt** (không bật ở build/profile nào) cho đến khi sửa xong và Security xác nhận.
   - Hiện tại lát cắt **không** chạm finding nào đang mở, vì nó chỉ dùng mock provider, không chạy CLI thật, không có egress, không có side effect ngoài và không có credential:
     - P16-F02/F04 (proxy) thuộc egress và browser;
     - P07 F1/F3 thuộc checkpoint (M4);
     - P08 sandbox thuộc CLI thật.
   - Task nào nối provider thật, mở mạng hoặc chạy lệnh shell thì phải qua Security trước.
5. **Skeleton crate (ngoại lệ với "không tạo crate rỗng").** Mỗi crate trong workspace phải:
   - có nội dung thật tối thiểu kèm test khi có logic;
   - có README ghi purpose, public API, allowed deps, invariants, tests và task sẽ lấp đầy nó.

   `xtask check-architecture` kiểm README và `[lints] workspace = true`. Crate nào tới exit M2 vẫn chưa có task lấp đầy thì phải xóa.
6. **Không đổi:** mọi chuẩn MUST về secret, egress, credential; rule F1–F11 của dependency graph; quy định không hardcode provider/model; plugin không truy cập DB; mock không bao giờ là fallback production (ADR-0015 #7); không tuyên bố resume, quota, usage hay sandbox khi chưa kiểm chứng, Unknown phải hiển thị rõ.

## Hệ quả
- **Được:** Dev-7 và Dev-8 bắt đầu UI ngay trên workspace build được. Backend làm song song qua port. Gate tất định chạy dưới 2 phút trên máy dev và không cần người duyệt.
- **Mất:** không còn lớp review độc lập trước khi merge (trừ bảo mật). Lỗi logic có thể lọt cho tới khi QA review sau. Bù lại bằng test và contract fixture bắt buộc cho từng task.
- **Rủi ro lớn nhất:**
  - P01 IME (Telex/VNI/Hiragana) chưa kiểm tay. Nếu A-IME fail, composer trên Rune bị chặn: theo CLAUDE.md phải ghi ADR và đề xuất phương án, **không** âm thầm đổi sang web stack (ADR-0001, cần user duyệt).
  - Việc kiểm tay A-IME là task M2-T00, ưu tiên cao nhất, trước khi Dev-7 làm composer (M2-T13).
- **Làm lại có thể xảy ra** khi P04 hoặc P05 đổi hợp đồng provider. Giảm thiểu: UI chỉ phụ thuộc `emza-protocol`, mock đi qua SDK contract, capability tri-state (`unknown`).

## Đảo ngược
- Bỏ ngoại lệ thì quay lại quy trình M1 như trước. Code M2 vẫn giữ được vì graph và rule không đổi.
- Không có migration dữ liệu nào phải rollback: slice chỉ dùng DB local dev.

## Evidence
- `docs/delivery/runs/M2/evidence/ci-local-20261201.txt` (skeleton: 9/9 gate đạt kỳ vọng).
- `docs/delivery/runs/M2/review.md`.
