# Evidence M2-T19: design system trong app (TL thay Dev-7, 2026-12-02)

## Gate

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | `CI-LOCAL: PASS`; 296 pass, 0 fail, 1 ignored (tổng các dòng `test result:`) | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`, 3/3 (usage, no_usage, slow) với daemon thật + mock provider | [dev-desktop-check.log](dev-desktop-check.log) |

Hai log chạy lại sau lần sửa code cuối (độ rộng tab header, chuyển hàng hover vào footer, Settings `fit`, `EMZA_DEV_PALETTE`).

## Ảnh

Chụp bằng `target/debug/emza-desktop --snap` (bản debug), 1440×800. Lệnh đầy đủ ở [snap-commands.log](snap-commands.log). Mỗi ảnh có cây a11y `*.tree.txt` cùng tên.

| Màn | Dark | Light | High contrast |
|---|---|---|---|
| Shell idle (`EMZA_SHELL_PHASE=ready`) | `dark-shell-idle.png` | `light-shell-idle.png` | `hc-shell-idle.png` |
| Chat đã trả lời (`EMZA_CHAT_SCENARIO=normal`, `EMZA_CHAT_AT_MS=10000`) | `dark-chat-answered.png` | `light-chat-answered.png` | `hc-chat-answered.png`, `hc-light-chat-answered.png` |
| Inspector mở (`EMZA_DEV_SCENARIO=normal`, `EMZA_DEV_INSPECTOR=1`, `--at 3.0`) | `dark-inspector-open.png` | `light-inspector-open.png` | `hc-inspector-open.png` |
| ⌘K mở (`EMZA_DEV_PALETTE=1`) | `dark-palette-open.png` | `light-palette-open.png` | `hc-palette-open.png` |

- `hc-*` = theme dark + `high_contrast=true` trong `shell-prefs.txt` ở thư mục tạm (`EMZA_PREFS_DIR`); `hc-light-chat-answered` = theme light + high contrast.
- `EMZA_DEV_PALETTE` chỉ có trong bản debug (`apps/desktop/src/slice_playback.rs`): `--snap` không gửi được phím ⌘K nên biến này mở sẵn palette. Hành vi phím ⌘K thật được kiểm bằng test headless `t19_palette_switches_thread_and_cmd_n_creates`.
- Dữ liệu trên ảnh là fixture dev (project "Dự án mẫu"/"dev-project", thread mẫu), không phải dữ liệu thật.

## Giới hạn

- Ảnh là render offscreen của Rune (`--snap`), **không phải** capture cửa sổ thật: terminal chưa được cấp Screen Recording nên `screencapture` không dùng được.
- Màn fixture không có chat (shell idle, inspector mở) vẫn hiện placeholder "Soạn tin sẽ có ở bước tiếp theo" ở khe composer. Đó là chế độ preview dev có từ T11; chế độ chat/live hiện composer thật (xem `*-chat-answered.png`).
- Không có ảnh compact trong app; density compact được kiểm bằng test `t19_settings_switch_contrast_and_density_and_save_them`.
- Chưa kiểm VoiceOver, IME thật, reduced motion bật từ cài đặt macOS trên cửa sổ thật.
