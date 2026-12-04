# ADR-0030: Mở rộng SDK additive, lỗi có kiểu và trách nhiệm của adapter

- **Status:** proposed (chờ owner; mặc định Q5 của `docs/delivery/runs/M3/plan.md` mục 10.2 áp dụng khi owner chưa trả lời: CLI ngoài danh sách pin chỉ bị cảnh báo, chạy tiếp, ghi Unknown; chặn khi contract test báo schema lệch). Chưa có dòng code nào theo ADR này.
- **Owner:** TL · người quyết: owner, qua session cha
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M3/plan.md` mục 4, 5.2, 8.1 (G3-6, G3-7), 10.1 (R1 đến R3); `docs/poc/results/P02.md`, `P03.md`; task M3-T02 và M3-T12/T13 trong `break-task.md`.
- **Liên quan:** [ADR-0002](ADR-0002-provider-protocol-auth-model-quota.md) (chọn `claude -p` stream-json và Codex `app-server` stdio), [ADR-0008](ADR-0008-plugin-isolation-wasm-vs-process.md), [ADR-0015](ADR-0015-m0-convention-resolutions.md) mục 3, [ADR-0021](ADR-0021-package-registry-and-manifest.md), [ADR-0025](ADR-0025-attachments.md) (mẫu additive đã dùng cho `attachments`), [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0031](ADR-0031-account-profile-isolation.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Không đổi:** nghĩa của mọi trường và biến thể đang có trong `sdk/src/lib.rs`; hạn interrupt 5 s (S3); cách plugin được spawn (process, stdio).

## Context
- SDK v1 (`sdk/src/lib.rs`, `SDK_PROTOCOL_VERSION = 1`) có `Hello{sdk, provider, capabilities{interrupt, steer, queue, resume, usage, attachments}}`, `HostCommand{Start, AttachmentData, AttachmentUnavailable, Interrupt, Tick, Shutdown}`, `ProviderEvent{Started, Delta, ToolStarted/Finished, Usage, Completed, Failed, Interrupted, InterruptUnsupported, ReadAttachment, Unknown}`.
- **Không có:** tham số model, resume handle, session id native, trạng thái account, danh sách model, lỗi có kiểu. `capabilities.resume` có cờ nhưng lệnh `Start` không mang gì để resume.
- Hàng engineering M3: "typed provider errors" và "real provider contract tests".
- Căn cứ về hai CLI (từ P02, P03; **O** = quan sát thật, **D** = chỉ trong tài liệu hay `--help`, **U** = Unknown):
  - Claude Code 2.1.322: lỗi chưa đăng nhập là **O** nhưng nhận bằng so khớp chuỗi `Not logged in` kèm `is_error:true` và `terminal_reason:"api_error"` (`api_error_status` là `null`; exit 1); `--resume <id lạ>` ra `SessionNotFound`, exit 1 là **O**; resume thành công giữ context là **U**; interrupt bằng SIGINT là **D** (mock 17,7 ms, CLI thật chưa đo); không có control-protocol interrupt trong `--help`; model discovery, quota còn lại, compact headless là **U**.
  - Codex app-server 0.167.0 (ghi `[experimental]`): `account/read` khi chưa đăng nhập, `model/list` (9 entry, offline) là **O**; `account/rateLimits/read` chưa đăng nhập trả `-32600` kèm message "authentication required" là **O**, mã `-32600` đứng riêng là lỗi chung nên phân loại theo **cặp** code và message; `thread/start`, `turn/start`, `thread/resume` có tên trong schema sinh từ binary nhưng payload thật là **U**; chỉ `turn/interrupt` và `thread/resume` có fixture mock (8 frame).
- Fixture của P02 là hai loại: output thật chỉ của nhánh chưa đăng nhập, và `recorded/mock-*.jsonl` viết tay (tên trường `stream_event`, `compact_boundary` chưa xác nhận trên 2.1.322). Mọi adapter chạy trên đó là **PROVISIONAL-mock**.

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **Giữ `SDK_PROTOCOL_VERSION = 1`**, chỉ thêm additive: trường mới `#[serde(default)]`, biến thể mới đi qua `Unknown` ở phía nhận cũ | Mock và provider cũ chạy nguyên; theo mẫu `attachments` đã chạy; không cần chờ nhịp phối hợp | Host phải coi mọi trường mới là tùy chọn mãi; kiểm tương thích bằng fixture, không bằng số version |
| B | Tăng lên `SDK_PROTOCOL_VERSION = 2` | Ranh giới rõ | Mọi provider (mock) phải nâng; handshake hai version; chưa có thay đổi nào *phá* tương thích để biện minh |
| C | Kênh riêng cho account và model (lệnh CLI ngoài SDK) | Không đụng SDK | Hai đường nói chuyện với provider; adapter không tự chứa trạng thái account; khó test bằng mock |

## Quyết định
Chọn **A**. Nếu một thay đổi trong M3 hóa ra phá tương thích thì tăng lên 2 kèm ADR riêng; ADR này không cho phép tăng im lặng.

1. **Thêm vào SDK** (tên là đề xuất của Emza, **không** phải API của CLI nào):
   - `HostCommand::Start` mang `model` (tùy chọn) và `resume` (chuỗi mờ, tùy chọn; host không diễn giải nội dung).
   - `ProviderEvent::SessionBound{native_session}`: adapter báo id native của phiên để host lưu (vào `thread_session` của ADR-0032).
   - Cặp lệnh và sự kiện **đọc trạng thái account**: `đã đăng nhập` / `chưa` / `không rõ`, kèm loại lỗi có kiểu khi không đọc được.
   - Cặp lệnh và sự kiện **liệt kê model**: mỗi mục có nguồn, thời điểm lấy, nhãn entitlement (nếu provider nói) và ghi chú chi phí (nếu có).
   - Provider không hỗ trợ thì trả `Unsupported` hoặc `Unknown`, **không bịa**. Mock báo `resume` và danh sách model là `Unsupported`.
2. **Lỗi có kiểu `ProviderErrorKind`**: `auth_required`, `session_not_found`, `rate_limited`, `billing`, `network`, `cli_unsupported_version`, `cli_exited`, `unknown`. Mỗi loại mang mã cố định và câu cố định; không mang nội dung stderr thô, đường dẫn hay env (nối với bộ redact M3-T09). Mỗi loại gắn cờ **observed** hay **docs-only**:

   | Loại | Claude Code | Codex app-server |
   |---|---|---|
   | `auth_required` | observed (chuỗi + `is_error` + `terminal_reason`; mong manh theo CLI và locale) | observed (cặp `-32600` + message) |
   | `session_not_found` | observed (`--resume` id lạ) | docs-only (chưa thấy payload thật) |
   | `rate_limited` | docs-only (`system/api_retry`) | docs-only |
   | `billing` | docs-only (`billing_error`) | docs-only |
   | `network` | docs-only | docs-only |
   | `cli_unsupported_version` | do Emza tính (so version với danh sách pin), không phải lỗi CLI | tương tự |
   | `cli_exited` | observed (tiến trình thoát, exit 1) ở nhánh chưa đăng nhập | chưa quan sát |
   | `unknown` | mặc định an toàn: không retry vô hạn, không đoán là đã đăng nhập | tương tự |

   Loại docs-only chỉ có test trên fixture viết tay và được ghi "chưa có evidence thật" (G3-6). Bảng này sai lệch thì sửa ở đây, không sửa bằng cách đổi nhãn thành observed khi chưa thấy.
3. **Adapter là process plugin** theo SDK stdio (ADR-0008, ADR-0015 mục 3). Gói `emza/claude-code` và `emza/codex` phụ thuộc `emza-sdk` và `emza-protocol`, **không** import crate POC; chép có chọn lọc mã POC (parser tổng của `poc/P02-claude-code/src/lib.rs`, `poc/P03-codex/src`). Parser không panic với event lạ: giữ và đếm event lạ, hiển thị Unknown.
4. **Interrupt của Claude = SIGINT** tới tiến trình con của adapter (không có control-protocol interrupt trong `--help`; trạng thái *unsupported-by-docs* ở mức control-protocol). Hạn 5 s theo S3 giữ nguyên; quá hạn thì host kill nhóm tiến trình (T05-F01). Hiệu quả SIGINT trên CLI thật chưa đo.
5. **Codex chỉ gọi tập method đã liệt kê** trong adapter; method lạ bị từ chối mặc định; nhóm method có side effect (`account/rateLimitResetCredit/consume`, `account/sendAddCreditsNudgeEmail`) deny mặc định, mỗi method có test (ADR-0002 quyết định 6, ADR-0013 mục 1).
6. **Cờ chặn cấu hình repo cho Claude** (`--setting-sources`, `--strict-mcp-config`, `--settings`) nằm trong acceptance của M3-T12. Chúng là **D** (có trong `--help`); hiệu quả thật chưa kiểm.
7. **Version CLI:** danh sách pin ở manifest gói. Ngoài danh sách thì cảnh báo và chạy tiếp (Q5); contract test báo schema lệch thì chặn (`cli_unsupported_version`). Hai ngưỡng này khác nhau có chủ đích.

## Hệ quả
- **Code:** M3-T02 (SDK, `crates/application/src/provider.rs`, `crates/plugin-host`, mock), M3-T12, M3-T13.
- **Migration:** không có bước riêng. `native_session` lưu ở `thread_session` của ADR-0032 (v11 trở đi, số cấp lúc gộp, test `persistence.md` cùng commit).
- **Wire:** lỗi có kiểu và trạng thái account đi qua lệnh/event wire mới ở M3-T11, mỗi lệnh kèm fixture round-trip trong `crates/protocol/tests/fixtures` cùng commit (ADR-0028 mục 3).
- **Test:** provider cũ (mock) không đổi hành vi; dòng cũ vẫn decode; event lạ vẫn `Unknown`; `Usage` thiếu số là `None`, không phải 0. Contract test theo phiên bản CLI pin (M3-T40) với cột "Loại dữ liệu" (thật / mock viết tay / schema).
- **Rủi ro:** R1 (hình dạng event Claude chưa từng thấy thật), R2 (nhận lỗi auth bằng chuỗi), R3 (Codex experimental). Giảm thiểu như plan mục 10.1.
- **Non-goals:** compact, steer, queue qua SDK (M4/M7); login trong app; đọc quota ngoài nhóm (1) của Codex.

## Rollback
Trường và biến thể mới đều tùy chọn, nên rollback là ngừng gửi chúng và revert M3-T02. Dữ liệu `native_session` đã lưu vô hại: không có lệnh resume thì không ai đọc.

## Chưa biết
- Mọi payload thật của Claude khi **đã đăng nhập**: `stream_event`, tool, delta, `compact_boundary` mới chỉ có ở fixture viết tay.
- Lệnh đăng nhập của `claude auth` (chưa chụp `claude auth --help`); `account/login/start` của Codex chưa chạy.
- Resume thành công và giữ context của cả hai CLI.
- SIGINT có kết thúc turn của Claude thật trong 5 s hay không.
- Model discovery của Claude; danh sách model theo entitlement của Codex.
- Payload thật của `thread/start`, `turn/start`, `thread/resume` của Codex 0.167.0; bản candidate 0.172.0 chưa chạy; app-server vẫn `[experimental]` nên có thể đổi.
- Hiệu quả thật của `--setting-sources`, `--strict-mcp-config`, `--settings` với repo độc hại.
- Các loại lỗi docs-only trong bảng trên chưa có quan sát thật.
- Ngưỡng cảnh báo hay chặn version CLI chờ Q5.
