# Lô 16.1: nút "Thread mới" và composer (làn UI, nhánh `m2/composer-polish`)

**Kết quả: SUBMITTED, chưa DONE.** Phản hồi của owner trên bản tích hợp `96b091e` (nền sáng, màn 1x, feed của một group trống): "nút thread mới hơi thô, composer khá là trống thiếu các attachment". "Thread mới" thành hành động nhẹ như "New session" của demo opencode; composer của feed và của thread dùng **một** toolbar (Đính kèm hiện ở cả hai); nền composer sáng là trắng neutral; nút Gửi tắt là ô và mũi tên mờ. Không có bộ chọn mode, model hay mức suy nghĩ (M3). **Đính kèm thật (16.2) chưa làm**, chờ owner chốt.

Nhánh cắt từ `m2/integration` `96b091e` bằng `--no-track`; chưa push, chưa gộp.

Commit: `5cfc548` (code, test, script ảnh và đột biến), commit này (evidence và tài liệu).

## Việc đã làm

| Yêu cầu của owner | Kết quả | Test |
|---|---|---|
| "Thread mới" nhẹ như "New session" trong `home.png`: icon `SQUARE_PEN` + nhãn, không viền, không nền, không bóng; nền chỉ khi hover/focus; cao bằng `IconButton`; giữ tên truy cập, tooltip ⌘N, vòng focus | `slice_ui::action_button` (kit `Button` `GhostMuted`, cỡ Large = 28 pt, `.icon()`, `.help("Thread mới  ⌘N")`, vòng focus của Emza), vẫn ở chỗ cũ trên thanh feed. Trước đây là `Button` `Neutral` mặc định (nền + viền) | `thread_moi_is_a_light_action_not_a_boxed_button` (sáng và tối: không nền/viền lúc nghỉ, có icon, hover > 0, cao 28, tên, tooltip, vẫn mở dialog) |
| Một builder toolbar cho composer của thread và của feed | `components::ComposerToolbar` (`view`, `send`): [Đính kèm] [ngữ cảnh, nếu có] ⟶ khoảng trống ⟶ [Gửi/Dừng]. Khoá cố định `composer-toolbar`, `composer-attach`, `composer-send`; `chat/composer.rs` và `workspace/feed.rs` gọi cùng một hàm. Khoá cũ `feed-composer-toolbar`/`feed-composer-send` đã bỏ | `the_feed_and_the_thread_composers_share_one_toolbar`, `lo16_the_thread_composer_toolbar_is_attach_context_then_the_action`, `lo16_the_composer_toolbar_has_attach_an_optional_context_and_the_action_last` |
| Đính kèm ở cả hai, vẫn disabled "Chưa có trong bản này" | `IconButton` PAPERCLIP disabled, có lý do, ra khỏi thứ tự Tab (như Lô 13) | cùng ba test trên |
| "Ngữ cảnh: chưa rõ" chỉ nơi có run | chỉ composer của thread truyền `Some(context)`; feed truyền `None` | `the_feed_and_the_thread_composers_share_one_toolbar` (feed không có `composer-context`) |
| Fill composer sáng neutral, bỏ xám xanh `layer_01` | `Theme::field()`: sáng thường → `window` (trắng của panel); tối và tương phản cao giữ `layer_01`. Viền mảnh giữ nguyên | `the_light_field_is_the_windows_white_and_the_others_keep_their_layer` (DS), `the_light_composer_is_neutral_white_and_the_dark_one_keeps_its_layer` |
| Gửi tắt nhạt hơn, mũi tên mờ như `session-bottom.png` | `kit::quiet_primary`: ô 8 % và mũi tên 60 % của mực secondary, không sheen/bóng; chỉ cho nút Gửi dạng icon, bật lên vẫn là accent | `lo16_send_is_a_faint_tile_when_disabled_and_the_accent_when_enabled`, `the_quiet_send_is_a_faint_neutral_tile_with_a_faint_arrow`, `the_feed_send_is_faint_until_there_is_something_to_send`, `t20_…` |
| Padding và khoảng cách toolbar | Đo lại theo demo: placeholder cách mép trên ~22 pt, tâm nút cách mép dưới ~17 pt; đã khớp, **không đổi** | ảnh ghép |
| **Không** có bộ chọn mode / model / mức suy nghĩ | Không thêm gì; không hardcode provider/model | test của toolbar kiểm không có chữ "Build", "Opus", "Sonnet", "High", "Model", "Mode" |

## Ảnh trước | sau | demo

Lệnh ở [scripts/snap.sh](scripts/snap.sh) (offscreen, mock `normal` 10 s, cửa sổ 1280×800; `--scale 2` là 2560×1600), log ở [after/snap-commands.log](after/snap-commands.log): 12 snap exit 0 trên 12 (feed, feed có chữ trong composer, thread × sáng/tối × 1x/2x). `feed-draft` dùng hook debug `EMZA_DEV_FEED_DRAFT` (chỉ bản debug, trong `slice_playback.rs`) để Gửi hiện accent. [before/](before/) là ảnh feed của Lô 14.2 và thread của Lô 15 (cùng `96b091e`).

Ghép cạnh bằng [scripts/compare.py](scripts/compare.py) (trái = trước, giữa = sau, phải = demo Rune):

| Ảnh | So với |
|---|---|
| [compare/feed-dark-vs-home.png](compare/feed-dark-vs-home.png) | `home.png`: "Thread mới" và composer trống |
| [compare/feed-light-vs-session-light.png](compare/feed-light-vs-session-light.png) | `session-light.png`: nền composer sáng, nút Gửi tắt |
| [compare/feed-draft-dark-vs-session-bottom.png](compare/feed-draft-dark-vs-session-bottom.png) | `session-bottom.png`: Gửi bật |
| [compare/thread-dark-vs-session-bottom.png](compare/thread-dark-vs-session-bottom.png) | `session-bottom.png`: toolbar thread |
| [compare/thread-light-vs-session-light.png](compare/thread-light-vs-session-light.png) | `session-light.png` |

Khác demo, có chủ ý: hàng dưới của composer demo có ba bộ chọn "Build", "Claude Opus 5.5", "High" (mode, model, mức suy nghĩ: thuộc M3, không hardcode) và không có nút đính kèm; Emza có Đính kèm (disabled) và, ở thread, dòng "Ngữ cảnh: chưa rõ", không có bộ chọn nào. Mũi tên Gửi tắt của demo là mũi tên xám mờ không có ô nền rõ; của Emza là ô 8 % + mũi tên 60 %.

## Lệnh và kết quả

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS` ở `5cfc548`: fmt, check, clippy `-D warnings`, test (**819 pass, 0 fail**), doctest, architecture + self-test, kit-guard + self-test, `cargo deny check` ("advisories ok, bans ok, licenses ok, sources ok") | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "57 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | trong ci-local |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS`: 3/3 kịch bản `usage`, `no_usage`, `slow` với daemon thật + mock provider, không mở cửa sổ | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `mutate.py L16` | 0 | **8/8 đỏ**: 4 test chặn "Thread mới" (nút có khung, mất icon, mất gợi ý ⌘N, feed bịa dòng ngữ cảnh), 1 test chặn fill composer sáng quay lại `layer_01`, 1 chặn Gửi tắt quay lại accent nhạt, 2 chặn lệch cấu trúc toolbar (khoá Đính kèm khác nhau, nút gửi của feed tên "Gửi" thay vì "Bắt đầu thread") | [mutation.log](mutation.log) (`mutate.py` ghi nhầm "L15" ở dòng đầu; đã sửa tay thành "L16") |
| `scripts/snap.sh after`, `scripts/compare.py` | 0 | 12 snap exit 0 trên 12; 5 ảnh ghép | [after/snap-commands.log](after/snap-commands.log) |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |
| `git log --format='%(trailers:key=Co-Authored-By)' 96b091e..HEAD` | | rỗng | |

## Quyết định cần owner biết, rủi ro và việc để lại

- **Đảo một phần quyết định Lô 13:** Lô 13 đặt "nút chính luôn accent, nhạt khi tắt". Với nút Gửi dạng icon tôi đổi thành ô trung tính mờ + mũi tên mờ để giống `session-bottom.png`; nút chính dạng chữ ở dialog ("Tạo", "Đổi tên"…) vẫn là accent nhạt vì đứng cạnh "Hủy". Cần owner nhìn trên màn thật.
- **"Thread con" cũng đổi sang kiểu hành động nhẹ** (icon + nhãn, không viền) dù owner chỉ nêu "Thread mới", để hai nút thêm ở hai thanh không khác nhau. Dễ hoàn tác (đổi một lời gọi trong `chat/view.rs`).
- **Khoá của composer feed đổi** (`feed-composer-*` → `composer-*`); không test hay script nào dùng khoá cũ.
- **Chưa xem trên cửa sổ macOS thật** (màn 1x, hover/focus bằng mắt, VoiceOver đọc "Thread mới" và Đính kèm). Mọi nhận xét thị giác dựa trên snap offscreen; hover và ring chỉ kiểm bằng test headless.
- **16.2 (đính kèm thật) chưa làm:** cần owner chốt M2 hay M3 và hợp đồng 12; Đính kèm vẫn disabled với "Chưa có trong bản này".
- Tối và tương phản cao giữ fill `layer_01`; chỉ nền sáng thường đổi.
