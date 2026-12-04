# Lô 15: giao diện "native" như demo opencode của Rune (làn UI, nhánh `m2/shell-native`)

**Kết quả: SUBMITTED, chưa DONE.** Cả 5 phần của Lô 15 đã làm (mỗi phần một commit), có test, mutation và ảnh trước | sau | demo ở `--scale 1` và `--scale 2`, sáng và tối. Chưa xem trên cửa sổ macOS thật của owner. Không đổi font, không vá rune-kit, không thêm tính năng, không đụng daemon hay wire, không thêm màn Home hay bộ chọn model/mode.

Nhánh `m2/shell-native` cắt từ `m2/integration` `b228848` (`git switch -c m2/shell-native --no-track`); không push, không merge, commit không trailer.

## Phần và commit

| Phần | Commit | Việc |
|---|---|---|
| A | `f720b8f` | Sidebar: bỏ ô tìm có viền; hàng "Tìm" (mở palette ⌘K) và "Group mới" có icon; group một dòng (huy hiệu chữ cái màu theo id, tên, chấm chưa đọc) |
| B | `aad92dd` | Một breadcrumb "[huy hiệu] Dự án / Group / Thread", bỏ thanh tab Chat/Tasks/Changes/Artifacts/Members |
| C | `4b021ab` | Feed: mỗi thread một dòng (tiêu đề, số liệu mờ, giờ tương đối bên phải), nhãn ngày giữa các dòng |
| D1 | `7837ddf` | Thread con trong chat là dòng liên kết ("↳", "›") |
| D2 | `957be69` | Tin bot nhẹ (một dòng mờ "Leader · 09:00"), "Đã dùng N công cụ ›" mờ, meta thẳng lề, "(đo được)", "Ngữ cảnh: chưa rõ" |
| test, review | `066432c`, `2e11f61`, `36e96d7` | Test bịt lỗ hổng mutation; sửa 8 mục của review độc lập (xem dưới) |
| docs | commit cuối | evidence, `docs/ui/design-system-audit.md`, `break-task`, `test-checklist`, `review`, `STATUS` |

## Ảnh trước | sau | demo

Lệnh (mỗi ảnh một lần, offscreen, mock `normal` 10 s, cửa sổ 1280×800; `--scale 2` là 2560×1600) ở [scripts/snap.sh](scripts/snap.sh), log ở [after/snap-commands.log](after/snap-commands.log):

```
env EMZA_PREFS_DIR=… EMZA_CHAT_SCENARIO=normal EMZA_CHAT_AT_MS=10000 <ENV> target/debug/emza-desktop --theme <light|dark> --size 1280x800 --scale <1|2> --at 2.0 --snap <png> --tree <txt>
```

`<ENV>`: `EMZA_DEV_EMPTY=1` (trống), `EMZA_DEV_DIALOG=group`, (không có) cho feed, `EMZA_DEV_ROUTE=thread`, **`EMZA_DEV_UNREAD=1`** (mới, chỉ để chụp: group thứ hai có tin chưa xem, để thấy chấm), `EMZA_DEV_PALETTE=1`, `EMZA_DEV_FEED_KEYBOARD=1`.

- **Trước:** [before/](before/) là `ui-polish/after/` của Lô 13, cùng mã với `m2/integration` `b228848` (Lô 15 cắt từ đó), nên không chụp lần hai. 16 ảnh `{empty,dialog,feed,thread}-{light,dark}-{1x,2x}` + `feed-keyboard-*` và `palette-*` ở 1x (kèm `.tree.txt`).
- **Sau:** [after/](after/): 24 snap exit 0 trên 24 (16 như trên + `feed-unread-{light,dark}-{1x,2x}` + `feed-keyboard`/`palette` 1x).
- **Ghép cạnh ảnh demo** (`scripts/compare.py`, mỗi ảnh co về 1280 rộng; trái = trước, giữa = sau, phải = demo Rune):

| So với | Ảnh |
|---|---|
| `home.png` (danh sách, nhãn ngày, giờ tương đối, sidebar một dòng) | [compare/feed-vs-home-dark.png](compare/feed-vs-home-dark.png) |
| `session-top.png` (breadcrumb, tin bot, "Đã dùng N công cụ ›", composer) | [compare/thread-vs-session-top-dark.png](compare/thread-vs-session-top-dark.png) |
| `session-light.png` (cùng màn, theme sáng) | [compare/thread-vs-session-light.png](compare/thread-vs-session-light.png) |
| `sidebar-status.png` (chấm chưa đọc) | [compare/sidebar-unread-vs-sidebar-status.png](compare/sidebar-unread-vs-sidebar-status.png) |

Khác demo, có chủ ý: huy hiệu group theo id có 5 màu không có đỏ (demo dùng đỏ/tím/xanh); dòng thread không có huy hiệu (group là ngữ cảnh của feed); không có bộ chọn model/mode ở composer (không hardcode provider); không có màn Home. Phần chữ nhỏ trong control kit vẫn theo kit.

## Review độc lập (opus, chỉ đọc) và cách xử lý

1 lỗi thật, 4 rủi ro, 3 test yếu, vài mục nhỏ; bảng đầy đủ ở [review.md](../../review.md) (mục "Làn UI — Lô 15"). Đã sửa ở `36e96d7`, mỗi mục có test và (khi có logic) mutation; hai mục tái hiện đúng như reviewer đoán trước khi sửa: chèn trang cũ làm hàng nhảy 12 pt, breadcrumb ở cửa sổ 420 pt đẩy bước cuối ra x = 1135.

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**, `cargo fetch --locked` trước) | 0 | `CI-LOCAL: PASS`: fmt, check, clippy `-D warnings`, test (**718 pass, 0 fail**), doctest, architecture + self-test, kit-guard + self-test, graph + self-test, **cargo-deny** "advisories ok, bans ok, licenses ok, sources ok" | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | 3/3 kịch bản với daemon thật (`usage`, `no_usage`, `slow`) | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)` (không đụng daemon; chạy như Lô 13) | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `cargo xtask check-ui-kit` | 0 | "55 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | trong ci-local |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `scripts/mutate.py` (`L15/*`) | 0 | **21/21 đỏ** (19 ở lần chạy đầu + 2 chạy lại), 1 mutant tương đương (`L15/group-row-folder-icon`: kit vẽ avatar thay icon khi có cả hai) được thay bằng `L15/group-row-second-line` (chạy trong worktree riêng, chung `CARGO_TARGET_DIR`; một mutant tương đương bị thay) | [mutation.log](mutation.log) |
| `scripts/snap.sh after`, `scripts/compare.py` | 0 | 24 snap exit 0; 4 ảnh ghép | `after/snap-commands.log` |

Số test: `emza-desktop` 342 pass + 1 ignored (test daemon thật, chạy bởi `--check`), `emza-design-system` 61 pass; cả workspace 718 pass.

## Rủi ro và việc để lại

- **Chưa xem trên cửa sổ macOS thật của owner** (chữ 1x, cuộn, đèn giao thông với nút quay lại, VoiceOver, A-IME trong ô lọc palette).
- **Chưa nhất quán chữ "Unknown":** dòng ngữ cảnh ở composer là "Ngữ cảnh: chưa rõ", còn footer run ("tokens: Unknown") và Inspector vẫn viết "Unknown". Dịch hết là sửa `UnknownValue::UNKNOWN_TEXT` và các test chứa chữ đó; chờ owner quyết.
- **Giờ tương đối** dựng lại khi phút đồng hồ đổi (chỉ khi một màn có giờ hiện); "Hôm qua" theo lịch, không theo 24 giờ.
- **Màu huy hiệu** theo id nên hai group có thể trùng màu (5 màu); không có đỏ. Chữ cái là màu chữ của theme trên ô 30 % của màu.
- **Esc đóng palette sau khi mở từ drawer ở cửa sổ hẹp**: reviewer chưa chắc ❓ (Rune trả focus về nút mở drawer), chưa có test.
- Kit chỉ hiện mũi tên của "Đã dùng N công cụ" khi rê chuột; ở đây luôn hiện và đổi sang chevron bằng cách ghi đè glyph của bản sao `Kit` (không vá kit).
- Dòng thread con trong chat chưa có giờ (chỉ tên truy cập có).

