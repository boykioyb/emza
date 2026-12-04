# Lô 14.3: đổi tên dự án trên daemon thật (siết lại, nhánh `m2/rename-check`)

Session cha báo daemon đã phục vụ `project.rename` (`m2/integration` `2017242`) và chỉ ra pha đổi tên trong `chat/tests_live_daemon.rs` chấp nhận cả thành công lẫn từ chối, nên đường thành công qua UI trên daemon thật chưa được chứng minh. Commit `41e4c63` (cắt từ `m2/integration` `2017242` bằng `git switch -c m2/rename-check --no-track`; không push, không merge, không trailer).

## Pha đổi tên của `--check` sau khi siết

1. Liệt kê lại dự án ("Thử lại") và ghi `last_activity_at` mà **daemon** nói trước khi đổi tên (hàng do `project.create` tạo chưa biết group đã làm dự án hoạt động). Các hàng được đánh dấu trước khi liệt kê, nên câu trả lời của daemon nhận ra bằng việc dấu biến mất; daemon im thì `until` hết hạn.
2. Menu → "Đổi tên dự án" → gõ tên mới → Enter. **Bắt buộc** dialog đóng và không có câu từ chối (`create_error == None`).
3. Tên mới ở **hàng của bộ chuyển**, **nhãn của nút** ("Dự án {tên}"), **breadcrumb** ("{tên} › …"), và **trong menu** (mở lại menu, đóng bằng Esc).
4. Liệt kê lại dự án một lần nữa: **daemon giữ tên mới** (tên lấy từ câu trả lời của daemon, không phải từ UI) và `last_activity_at` **bằng giá trị trước khi đổi tên** (đổi tên không phải hoạt động).

Đường từ chối "Runtime chưa hỗ trợ đổi tên dự án" vẫn được kiểm ở các test `Mock` (`a_daemon_that_cannot_rename_says_so_and_nothing_changes` và các test khác trong `chat/tests_projects.rs`); daemon thật không còn từ chối.

## Chứng minh pha mới bắt được lỗi

`scripts/check-mutate.py` áp từng đột biến lên UI trong worktree riêng của `HEAD` (`41e4c63`) và chạy `scripts/dev-desktop.sh --check` (daemon thật); `--check` phải đỏ. [mutation.log](mutation.log):

| Đột biến | Kết quả | Chỗ đỏ |
|---|---|---|
| `R143/ui-ignores-the-ack`: UI bỏ qua câu trả lời đổi tên | **đỏ 3/3 kịch bản** | `assert_eq!(title(&app), new_name, "the switcher's row")` |
| `R143/rename-sent-with-swapped-arguments`: gửi `rename_project(title, project)` (daemon từ chối `invalid project`) | **đỏ 3/3** | `create_error == None` ("the daemon serves project.rename: no refusal") |
| `R143/name-shown-is-not-the-daemons`: nút và breadcrumb dùng tên cũ của app thay tên daemon trả | **đỏ 3/3** | nhãn nút |

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/dev-desktop.sh --check` (pha siết) | 0 | 3/3 kịch bản (`usage`, `no_usage`, `slow`) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/ci-local.sh` (cargo deny thật) | 0 | `CI-LOCAL: PASS`, **811 pass, 0 fail**; "advisories ok, bans ok, licenses ok, sources ok" | [ci-local.log](ci-local.log) |
| `python3 scripts/check-mutate.py` | 0 | **3/3 đỏ** | [mutation.log](mutation.log) |

Còn lại: VoiceOver đọc mục menu mới (BLOCKED-USER).
