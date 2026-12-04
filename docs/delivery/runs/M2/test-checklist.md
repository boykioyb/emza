# M2 — Test checklist (run 1: lát cắt dọc UI trên mock)

- Tiêu chí UI lấy từ `docs/ui/slice-1-screens.md`; tiêu chí nền lấy từ `break-task.md`. File này chỉ ghi trạng thái và evidence.
- Trạng thái hợp lệ: NOT RUN / PASS / PARTIAL / FAIL / BLOCKED / BLOCKED-USER / PROVISIONAL.
- **Chặn:** mục A (gate tất định), A-IME (chặn composer), mục Bảo mật.
- **Không chặn:** cột "QA sau" (ADR-0016 #3).

## A. Gate tất định (`scripts/ci-local.sh`, chạy lại ở mỗi task)

| Gate | Lệnh | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| fmt | `cargo fmt --all -- --check` | 0 | PASS (T01) | `evidence/ci-local-20261201.txt` |
| check | `cargo check --workspace --all-targets --locked` | 0 | PASS (T01) | như trên |
| clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | PASS (T01) | như trên |
| test | `cargo test --workspace --locked` | 0 | PASS (T01): 22 test | như trên |
| doctest | `cargo test --workspace --doc --locked` | 0 | PASS (T01) | như trên |
| check-architecture | `cargo xtask check-architecture` | 0 | PASS (T01): 15 crate, 25 cạnh nội bộ | như trên |
| arch self-test | `… --inject domain:storage` | 1 | PASS (T01). Thêm `desktop:storage`, `providers-mock:storage`, `--inject-ext domain:tokio`, `application:rusqlite` đều exit 1 | STATUS.md 2026-12-01 M2 |
| check-graph | python check-graph `dependency-graph.md` | 0 | PASS | như trên |
| graph self-test | `--inject-crate domain:storage` | 1 | PASS | như trên |
| cargo-deny | `EMZA_CI_DENY=1 scripts/ci-local.sh` | 0 | NOT RUN: cần `deny.toml` và advisory DB qua mạng (T01b) | |
| build offline | `cargo build --workspace --offline --locked` | 0 | PASS (T01), gồm Rune rev `71add23e` | STATUS.md |
| kit-guard (T24, T25) | `cargo run -p xtask -- check-ui-kit` | 0 | PASS (T25): 48 file, 13 dòng baseline / 12 mục, 2 miễn trừ `kit-gap`, 13 GAP (T24: 26 dòng / 15 mục / 11 GAP) | `evidence/T25-shell-sidebar/ci-local.log` |
| kit-guard self-test (T24) | `… check-ui-kit --inject 'apps/desktop/src/chat/view.rs:let probe = text_input(&draft, style);'` | 1 | PASS (T24): `FAIL NEW … raw-text-input` | như trên |

## B. Nền (backend)

| Item | Task | Trạng thái | Evidence | QA sau |
|---|---|---|---|---|
| Hợp đồng §9 round-trip, event lạ thành `Unknown`, usage thiếu thành `None`; `type` không phải chuỗi bị từ chối (T02-F01) | T02 | PASS · 28 test (18 unit + 10 fixture): round-trip từng event, envelope bắt buộc, event lạ giữ envelope, usage thiếu là `None`, 14 giá trị `type` lạ bị từ chối ở 5 kiểu, lịch RFC 3339. Sửa dòng này ở A2 (trước: PARTIAL "3 test skeleton"). `validate()` chỉ gọi ở client (T02-F02 PARTIAL) | `cargo test -p emza-protocol --offline --locked` exit 0 · A2 (`docs/delivery/runs/M2/evidence/A2-backend-findings/README.md`) | Dev-5 |
| Migration mới + mở lại; restart replay đủ; seq trùng bị từ chối; query có scope; log liền mạch và đóng sau trạng thái cuối | T03 | PASS · 13 test `emza-storage` (11 cũ + `a_runs_log_is_gapless_and_starts_at_one`, `a_finished_run_takes_no_more_events`). T03-F01 (file DB 0644) vẫn mở | `cargo test -p emza-storage --offline --locked` exit 0 | Dev-5 |
| Mock: 6 kịch bản tất định; không mạng/credential/CLI; chỉ kênh dev | T04 | NOT RUN | | Dev-5 |
| Plugin-host: version lệch bị từ chối; crash không sập daemon; interrupt ack/unsupported; env allowlist | T05 | NOT RUN | | Dev-5 |
| Run sống khi UI ngắt; interrupt chỉ xong khi có ack; không giả completed; hàng đợi có giới hạn | T07 | NOT RUN | | Dev-5 |
| Frame > 64 KiB bị từ chối; uid lạ bị từ chối; reconnect `since_seq` không mất/lặp | T08 | NOT RUN | | Dev-5 / QA-2 |
| Gap thì resubscribe; trạng thái kết nối đúng §4; không chặn UI thread; chỉ run đã subscribe có cursor; `RunLost` cuối | T09 | PASS · 19 test `emza-client` (2 unit, 14 mock, 3 UDS thật), cộng E2E daemon thật. Kết nối thử vô hạn theo spec §7, không có "lost" của kết nối (T09-F03 DECIDED) | `cargo test -p emza-client --offline --locked` exit 0 · `scripts/e2e-slice.sh --real` exit 0, 36 PASS | Dev-5 |
| Máy trạng thái run khớp §4 (terminal không đổi; disconnect → resync/lost, không giả completed) | domain | PASS (skeleton, 4 test) | `cargo test -p emza-domain` | Dev-5 |

## C. UI (theo ID trong `slice-1-screens.md`)

| Nhóm | Task | Trạng thái | Evidence | QA sau |
|---|---|---|---|---|
| Token: text/window, text/surface, secondary/window ≥ 4.5 (WCAG AA) dark + light | T10 | PASS (skeleton) | `cargo test -p emza-design-system` | Dev-6 |
| Shell render sidebar + main (Runtime headless) | T11 | PASS (skeleton) | `cargo test -p emza-desktop` | Dev-6 |
| S1-1…S1-6 | T11 | PASS (headless; thời gian ≤1 s của S1-1 chưa đo trên máy thật, PROVISIONAL) | `cargo test -p emza-desktop` exit 0; ảnh `evidence/T11/` | Dev-6 |
| S2-1…S2-6 | T12 | PASS headless | T12 (`docs/delivery/runs/M2/evidence/T12/README.md`) | Dev-6 |
| S3-1…S3-12 | T14 | PARTIAL · 7/7 fixture; còn mốc hiệu năng và ca cần runtime/VoiceOver | Bảng kết quả từng ca (`docs/delivery/runs/M2/evidence/T14/README.md`) | Dev-6 |
| S4-1…S4-8 | T13 | PARTIAL · PASS headless S4-1, S4-2, S4-5, S4-6, S4-7 (ô nhập → Gửi; chưa có 📎 và @), S4-8, cùng khóa khi bận, Dừng, `run.failed`. S4-3 và S4-4 chưa làm. **Không DONE, không phát hành tới khi A-IME-1…4 PASS** | T13 (`docs/delivery/runs/M2/evidence/T13/README.md`) · daemon thật: T16c (`docs/delivery/runs/M2/evidence/T16c/README.md`) | Dev-6 |
| S5-1…S5-9 | T15 | PARTIAL · suite mock exit 0, thiếu mốc queued, hiệu năng native và full output | T15 (`docs/delivery/runs/M2/evidence/T15/README.md`) | Dev-6 |
| T16c trên cửa sổ native với daemon thật: gõ không click → bubble user + trả lời mock; titlebar không bị đè; `Breadcrumb`/`StatusBar`; sidebar live không có group mẫu | T16c | PASS (sự kiện tổng hợp, không phải người gõ) · `t16c_composer_has_focus_after_bootstrap_without_a_click`, `titlebar_keeps_clear_of_the_window_controls`, `t16c_fixture_chat_has_breadcrumb_header_and_unknown_status_bar`, `t16c_live_sidebar_has_no_sample_groups`; 5 ảnh native | T16c (`docs/delivery/runs/M2/evidence/T16c/README.md`) | Dev-6 |
| S6-1…S6-3 | T15 + T09 | PARTIAL · headless mô phỏng exit 0, chờ daemon/composer và VoiceOver | T15 (`docs/delivery/runs/M2/evidence/T15/README.md`) | Dev-6 |
| §8 Unknown: không có giá trị giả cho usage/quota/cost | T10, T15 | PASS headless | T15 (`docs/delivery/runs/M2/evidence/T15/README.md`) | Dev-6 |
| T22 Cài đặt là màn riêng trong panel nội dung (không popover/dialog); mở bằng ⌘, / header / sidebar / ⌘K; Esc hoặc back về thread cũ giữ draft; hàng sidebar được chọn | T22 | PASS headless · `t22_settings_is_a_screen_in_the_content_panel_not_a_dialog`, `t22_every_entry_point_opens_the_same_screen`, `t22_escape_and_back_return_to_the_thread_with_the_draft_and_focus`, `t22_thread_new_thread_and_inspector_leave_settings`, `t22_sidebar_marks_settings_as_the_current_place` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 chỉ setting thật, không đường dẫn hay secret, Unknown khi chưa biết | T22 | PASS headless · `t22_only_real_settings_and_unknown_is_shown` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 theme lưu qua lần mở lại app (round-trip file + runtime mới) | T22 | PASS headless · `theme_round_trips_and_falls_back_to_system`, `theme_survives_a_save_and_load_through_the_file`, `t22_theme_is_saved_and_read_back_after_a_restart` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 Tab order, focus ring, tên a11y, Esc đóng; bố cục theo demo Rune ở dark/light/HC và 420 | T22 | PASS headless + `--snap` offscreen · `t22_tab_order_focus_ring_names_and_escape`, `t22_layout_follows_the_rune_settings_demo`, `t22_controls_segmented_switch_and_motion`, `t22_minimum_width_fits_without_cut_text` | T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`) | Dev-6 |
| T22 trên cửa sổ macOS thật: ⌘, bằng bàn phím thật, Esc, VoiceOver đọc hàng switch, đổi theme hệ thống khi đang ở "Tự động" | T22 | BLOCKED-USER (cần owner chạy `scripts/dev-desktop.sh`) | | Dev-6 |
| T23 Tạo group, Đổi tên, Lưu trữ là kit `Dialog`: scrim phủ cửa sổ, panel căn giữa, rộng ≤ `size::DIALOG`, ✕ "Đóng"; mô tả màu secondary; Hủy ghost trước primary, căn phải; primary tắt khi tên rỗng | T23 | PASS headless + `--snap` offscreen · `t23_group_dialog_is_the_kit_dialog_with_a_disabled_primary`, `t23_archive_dialog_uses_the_destructive_preset`, `t23_high_contrast_overlays_keep_an_edge` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 Enter submit; Esc / ✕ / click ngoài / Hủy đóng mà không đổi dữ liệu, click ngoài không lọt xuống; focus vào ô nhập khi mở và về nơi mở khi đóng; tạo group xong thì scroll + focus group mới | T23 | PASS headless · `t23_group_dialog_submits_with_enter_and_focuses_the_new_group`, `t23_every_way_out_closes_the_group_dialog_and_returns_focus`, `t23_rename_dialog_saves_with_enter_and_returns_to_the_row`, `t23_every_way_out_closes_the_rename_dialog_and_returns_to_the_row` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 ô tên: cắt theo grapheme, lỗi là caption danger role `alert` dưới ô; IME preedit không bị cắt hay submit | T23 | PASS headless (IME giả lập) · `t23_title_field_limits_graphemes_and_shows_the_error_as_a_caption`, `t23_title_field_keeps_ime_composition`, `clamp_title_cuts_at_the_grapheme_limit_and_keeps_shorter_text` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 chuột phải trên row mở kit `Menu` tại con trỏ (Ghim, Đổi tên… F2, Lưu trữ… danger); Esc / click ngoài đóng và trả focus về row | T23 | PASS headless · `t23_right_click_opens_the_kit_context_menu`, `t23_menu_pin_and_rename` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 palette ⌘K không còn px (T21-F01); thoát Cài đặt mở từ ⌘K thì focus về composer (T22-F01) | T23 | PASS headless · `t23_palette_geometry_is_tokens`, `t23_leaving_settings_opened_from_the_palette_returns_to_the_composer` | T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`) | Dev-6 |
| T23 trên cửa sổ macOS thật: scrim/bóng/animation, click ngoài bằng trackpad, chuột phải (ctrl-click, hai ngón), IME Telex thật trong ô tên, VoiceOver đọc dialog và lỗi | T23 | BLOCKED-USER (cần owner chạy `scripts/dev-desktop.sh`) | | Dev-6 |
| T23 mở menu ngữ cảnh bằng bàn phím (Menu / ⇧F10) | T23, T25 | PASS headless (T25, T23-F01 FIXED): `t25_menu_key_and_shift_f10_open_the_thread_menu_below_the_row` (cả hai phím; menu ở góc dưới-trái hàng; Esc trả focus về hàng). Hành động a11y `ShowContextMenu`: hàng có hành động (`t25_every_thread_row_offers_…`), chạy hành động và VoiceOver BLOCKED-USER. MacBook không có phím Menu: fn+Shift+F10 | T25 (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/README.md`) | Dev-6 |
| Không hex trong `apps/desktop` (trừ hàm map token) | T10 | NOT RUN (cần thêm check vào xtask hoặc grep trong ci-local) | | Dev-6 |

## A-IME: gate cho composer (chặn T13)

| Ca | Máy thật | Trạng thái | Evidence |
|---|---|---|---|
| A-IME-1 Telex | macOS 27.0, bộ gõ Vietnamese Telex | BLOCKED-USER: cần người gõ trên máy thật (P01 BLOCKED) | |
| A-IME-2 VNI | | BLOCKED-USER | |
| A-IME-3 Nhật Hiragana (Enter xác nhận không gửi; vị trí ô ứng viên) | | BLOCKED-USER | |
| A-IME-4 Backspace trong preedit, undo, dán, NFC | | BLOCKED-USER (NFC khi gửi chưa làm) | |
| A-IME-5 Giữ preedit khi bot stream | | PASS headless mô phỏng; máy thật BLOCKED-USER | T13 (`docs/delivery/runs/M2/evidence/T13/README.md`) |

Headless chỉ mô phỏng `Ime::Preedit/Commit` (Enter và Gửi khi đang preedit không gửi, xem T13 (`docs/delivery/runs/M2/evidence/T13/README.md`)). Không thay được A-IME-1…4: cần người gõ bằng bộ gõ thật trên cửa sổ mở bằng `scripts/dev-desktop.sh`.

## Bảo mật (chặn tính năng liên quan, ADR-0016 #4)

| Item | Trạng thái | Ghi chú |
|---|---|---|
| Không credential thật trong fixture, log hay commit | PASS (T01) | Skeleton không có fixture; token mẫu trong test có tiền tố `FAKE` |
| `unsafe_code = forbid`, cấm unwrap/expect/panic ở code production | PASS (T01) | lint workspace |
| Plugin không có đường tới DB (F7) | PASS (T01) | xtask: inject `providers-mock:storage` thì exit 1 |
| Desktop không gọi runtime/DB trực tiếp (F5) | PASS (T01) | xtask: inject `desktop:storage` thì exit 1 |
| Lỗi từ wire (message, mã lạ) không lên màn hình hay nhãn a11y của chat (T14-F01) | PASS headless + ảnh native | `t14_f01_error_text_from_the_wire_is_never_shown` (có ca `"Bearer abc123 /Users/demo/.ssh"`); ảnh (`docs/delivery/runs/M2/evidence/T16c/native-error-masked.png`) |
| Finding Major đang mở chạm lát cắt | Không có | P16-F02/F04 (egress), P07 F1/F3 (checkpoint M4), P08 (CLI thật): lát cắt không dùng |
| Socket daemon `0600`, kiểm uid peer | NOT RUN | T08 |
| Env allowlist khi spawn plugin | NOT RUN | T05 |

## T24: nền Rune kit (ADR-0017)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Guard bắt đủ 5 pattern (`raw-text-input`, `hand-modal`, `hand-scrim`, `abs-overlay`, `hand-role`) | phân hoạch tương đương: mỗi pattern một ca; ca hợp lệ không bị bắt: `kit::TextInput`, tên gần giống `my_text_input(`, method `dialog.scrim(`, role không tương tác `heading` | unit test pass | PASS | `ui_kit::tests::flags_each_hand_drawn_pattern`, `ignores_kit_calls_comments_and_test_modules` |
| Guard bỏ qua comment, chuỗi sau `//`, `#[cfg(test)] mod`, file test | đoán lỗi | không bắt | PASS | `ignores_kit_calls_comments_and_test_modules`, `skips_test_files` |
| Ratchet hai chiều | giá trị biên: baseline = n, n+1 (NEW), n−1 (STALE) | đúng thông báo | PASS | `baseline_holds_and_ratchets_both_ways`, `new_file_without_baseline_fails` |
| Marker `// kit-gap: GAP-NN` | bảng quyết định: gap đã khai → miễn; gap lạ → `UNKNOWN-GAP` | đúng | PASS | `declared_gap_marker_exempts_and_unknown_one_fails` |
| Gap audit hỏng (thiếu khối, rule lạ, dòng trùng) | đoán lỗi | lỗi parse | PASS | `rejects_malformed_audit_blocks` |
| `cargo deny check` theo 5 cấu hình feature kit | mỗi feature một lần | exit 0 | PASS (license/advisory/bans/sources) | `evidence/T24-rune-kit-foundation/features/deny-*.log` |
| Không bật feature kit nào ở T24 | rà `Cargo.toml` | `default-features = false`, không thêm feature | PASS | `git diff Cargo.toml` (không đổi feature) |
| `pub use rune_kit::*` không làm đổi hành vi app | toàn bộ test workspace + dev-desktop `--check` | exit 0 | xem ci-local.log | `evidence/T24-rune-kit-foundation/{ci-local,dev-desktop-check}.log` |
| Snap "hiện tại" 6 trạng thái cho T25–T30 | chạy `scripts/snap.sh` | 6 × exit 0 | PASS | `evidence/T24-rune-kit-foundation/snap-commands.log` |

**Mỗi lát T25–T31 phải điền thêm:** guard hạ baseline đúng file của lát (không `STALE`/`NEW`), test cũ về phím/IME/đèn/`live_source`/`safe_error` vẫn pass, ảnh ghép [hiện tại | sau | mẫu kit].

## T25: shell, sidebar, header trên kit (ADR-0017)

> **Trạng thái: SUBMITTED sau lô 2.** Các dòng PASS dưới đây đã chạy lại với `size::HEADER` = 48 pt (ci-local 401 pass, `--check` 3/3, 27 snap gồm Settings dark/light/HC, `--chrome` 6/6, `tests_t22` pass không đổi assert). Bổ sung ở cuối mục.

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| POC `SplitView`: 3 cách ghép theo bề rộng, `titlebar_inset`, `PaneState` ↔ prefs, grip, ⌘⇧I, viền/bán kính, peek | một test cho mỗi câu hỏi của POC | 10/10 | PASS | `tests_t25_poc.rs`, POC.md (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/POC.md`) |
| Đèn giao thông không bị che ở mọi layout | `tests_lights.rs` (12 bề rộng × mở/thu gọn, fullscreen, kéo, double-click) giữ nguyên điều kiện, chỉ đổi khoá; `--chrome` trên 6 snap | exit 0; "0 overlapping elements" | PASS headless/offscreen; cửa sổ macOS thật BLOCKED-USER | `ci-local.log`, `snap-commands.log` |
| Khung kit, nhãn tiếng Việt, toggle không hiện phím chưa nối, dải 48 pt | `t25_frame_is_the_kit_split_view_with_vietnamese_names` | pass | PASS | |
| Độ rộng và mở/đóng được lưu sau cú kéo và sau ⌘⇧I, không lưu giữa chừng | `t25_widths_and_open_states_are_saved…` (kể cả đọc lại file) | pass | PASS; `sync_prefs` trong `poll` trên cửa sổ thật chưa kiểm | |
| Kéo sidebar dưới nửa mức tối thiểu → rail, mở lại về độ rộng cũ; bố cục giữ nguyên khi đang kéo | `t25_dragging_the_sidebar_shut…`; mutation | pass, đỏ khi bỏ bản sửa | PASS | `mutation.log` |
| S2-3 theo kit: ↑/↓, Home/End, Enter/Space group, F2, Tab ra/vào ở con trỏ nhóm, không →/← | `slice_tests::s2_3_keyboard_moves_through…`; 4 mutation | pass | PASS (headless) | |
| ↑/↓ không đóng drawer/Settings; Enter mở hẳn | `t25_arrows_in_the_drawer_select_without_closing_it…` | pass | PASS | |
| Tìm kiếm: IME preedit/commit, Esc xoá trước khi đóng gì, giới hạn 200 grapheme | `t25_search_takes_ime_input…`, `t25_esc_clears_the_search…`, `t25_search_is_limited…` | pass | PASS (IME mô phỏng; A-IME-1…4 BLOCKED-USER) | |
| Drawer đóng bằng Esc, chọn thread đóng drawer | `t25_drawer_closes_with_esc…` | pass | PASS | |
| Baseline guard 26 → 13, không `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| Snap @2x: dark/light/HC × mở/thu gọn × 1440, 420; 900/700/540; drawer mở; ảnh ghép | `scripts/snap.sh` (24), `compose.sh` (2) | exit 0 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/snaps/`), composites (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/composites/`) |
| Trên cửa sổ macOS thật: kéo/zoom ở lề 8 pt, fullscreen, trackpad, VoiceOver đọc grip và menu | | | BLOCKED-USER | |

| Header 48 pt: `size::HEADER`, `tests_t22`, `tests_lights`, mọi assert cố định 44/52/23 | `cargo test -p emza-desktop -p emza-design-system` sau khi đổi token | pass, không phải đổi assert | PASS | `evidence/T25-shell-sidebar/ci-local.log` |
| Settings sau 48 pt: dark, light, HC; đèn ở y mới | `snap.sh` (`settings-1440-*`), `--chrome` | exit 0; "0 overlapping elements"; đèn y = 25 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/snaps/`) |
| Nút thu gọn trong luồng Tab | thử `hide_sidebar_toggle()` + `IconButton` (xem review) | vào luồng, S1-5 giữ | KHÔNG LÀM ĐƯỢC; quay về A: `t20_tab_order…` assert nút là Tab stop **cuối**; T25-F01 mở | `tests_t20.rs` |
| "Tạo group" focus header group mới, không đổi thread đang chọn; cả danh sách dài (80 thread, ảo hoá) | `t23_group_dialog_submits_with_enter_and_focuses_the_new_group`, `t23_a_new_group_in_a_long_list_still_takes_focus` | focus ở `Entry::Group(id)`, `cursor_group`, `selected` không đổi | PASS | `ci-local.log` |
| Giữ ↓ trong sidebar không sinh request lên daemon | `t25_holding_down_in_the_sidebar_sends_nothing_to_the_daemon` | 1 frame (thread.list lúc bootstrap), 0 frame sau 30 × ↓ | PASS (chỉ đo; debounce thuộc T16c) | `ci-local.log` |
| GAP-14 khai, guard không `UNKNOWN-GAP`/`STALE` | `check-ui-kit` | exit 0, 14 gap | PASS | `ci-local.log` |

## T26: chat và composer trên kit (ADR-0017)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Bật feature `markdown`: license/advisory, kiến trúc | `cargo deny check`, `check-architecture` | exit 0 | PASS | `evidence/T26-chat-composer/cargo-deny.log` |
| Chi phí build của `rune-highlights` | `cargo build -p emza-desktop` sau clean 3 crate | số đo | 6,0 s → 23,5 s (debug); release chưa đo | `build-time-{before,after}.log` |
| Trả lời Markdown khi stream: fence chưa đóng, caret ▍, hết caret khi xong | `t26_streaming_markdown_draws_an_open_fence_and_a_caret`; mutation | pass, đỏ khi bỏ | PASS | `mutation.log` |
| Link là chữ: không Tab stop, không tự mở | `t26_links_in_a_reply_are_text_not_tab_stops`; mutation | pass | PASS (chính sách mở ngoài: chưa có, Security) | |
| S3-9 code sao chép, bảng rộng cuộn ngang, từ dài không chạy ra ngoài cửa sổ | `s3_9_…`, `s3_9b_…` (đã đổi assert, lý do ở review) | pass | PASS (headless) | |
| T14-F02 cắt trả lời 512 KiB, F03 bỏ event run khác, F04 thoát "đang chạy công cụ" | `t14_f02_…`, `t14_f03_…`, `t14_f04_…`; 3 mutation | pass, đỏ khi bỏ | PASS | `mutation.log` |
| IME trong `TextArea::plain`: Telex, VNI, Nhật, Enter khi đang gõ, preedit khi bot stream | test A-IME hiện có chạy nguyên + `t26_textarea_commits_vni_and_telex_…` | pass | PASS mô phỏng; A-IME-1…4 máy thật **BLOCKED-USER** | |
| Tool line, lỗi run, footer, chip Unknown là kit; "Unknown" không bao giờ thành 0; `safe_error` | `t20_…`, `t14_f01_…`, `t21_context_chip_…`, `--check` | pass | PASS | `dev-desktop-check.log` |
| Baseline guard 13 → 10, không `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| Snap @2x dark/light/HC + stream, ảnh ghép | `scripts/snap.sh` (5), `compose.sh` | exit 0 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T26-chat-composer/snaps/`), composites (`docs/delivery/runs/M2/evidence/T26-chat-composer/composites/`) |



## T27: inspector trên kit (ADR-0017)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Thanh tab: một Tab stop, ←/→ đổi và chọn, Home/End về hai đầu | `t27_inspector_tabs_are_one_tab_stop_with_arrow_keys`; mutation `tabs-follow` | pass, đỏ khi bỏ | PASS (headless) | `mutation.log` |
| S5-5 redact UI và clipboard, S5-6 timeline/raw theo replay, S5-7 lỗi provider, S5-8 output tool lớn | `s5_5_…`…`s5_8_…` (đổi khoá tab) | pass | PASS | `ci-local.log` |
| T15-F03 event bị bỏ được đếm và báo ở Timeline + Raw | `t15_f03_…`, `t27_inspector_says_dropped_events_…`; mutation | pass, đỏ khi bỏ | PASS | `mutation.log` |
| T15-F04 trả lời trong inspector cắt 64 KiB, có ghi chú | `t15_f04_…`; mutation | pass, đỏ khi bỏ | PASS | `mutation.log` |
| T15-F05 một delta không có thời gian stream (Unknown, không "0.000 ms") | `t15_f05_…`; mutation | pass, đỏ khi bỏ | PASS | `mutation.log` |
| Unknown không bao giờ thành 0; `safe_error`; Raw chỉ `SafeEvent` đã lọc | `s5_5_…`, `t14_f01_…`, `--check` | pass | PASS | `dev-desktop-check.log` |
| Baseline guard 10 → 8, không `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| Snap @2x Overview dark/light/HC + Timeline, Tools, Raw, ảnh ghép | `scripts/snap.sh` (6), `compose.sh` | exit 0 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T27-inspector/snaps/`), composites (`docs/delivery/runs/M2/evidence/T27-inspector/composites/`) |
| Nhãn "Raw" so với wireframe "Raw Events" | xem wireframe S5 | khớp hoặc có quyết định | Parent chọn (a), tạm; **Design duyệt hình** (T27-F01) | `quyet-dinh-session-cha.md` Lô 4 |
| Cửa sổ macOS thật, VoiceOver đọc `tablist`/`Collapsible` | | | BLOCKED-USER | |


## T28: palette ⌘K trên kit (ADR-0017)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| ⌘K mở, focus ở ô lọc; lệnh trước, thread sau; đặt lại mỗi lần mở | `t28_opens_on_the_field_…`; mutation `reset-on-open`, `focus-field` | pass, đỏ khi bỏ | PASS (headless) | `evidence/T28-palette/mutation.log` |
| Lọc theo nhãn lệnh và tiêu đề thread, NFC/NFD, mọi từ, rỗng thì nói rõ | `t28_filter_matches_commands_and_threads_across_nfc_and_nfd`; mutation `nfc-fold` | pass, đỏ khi bỏ | PASS | |
| ↑/↓ vòng, Home/End (chỉ khi rỗng), Enter chạy hàng sáng, bấm chuột chạy hàng | `t28_arrows_…`, `t28_enter_on_a_thread_…`, `t28_home_and_end_…` | pass | PASS | |
| IME: phím khi preedit không chạm danh sách | `t28_keys_during_an_ime_composition_do_not_reach_the_list` (mô phỏng); mutation `ime-guard` | pass, đỏ khi bỏ | PASS mô phỏng; **IME thật BLOCKED-USER** | |
| Lọc thấy cả thread sidebar đang ẩn (nhóm thu gọn, ô tìm của sidebar) | `t28_filter_finds_threads_the_sidebar_hides`, `threads_in_order_…`; mutation `hidden-threads` | pass, đỏ khi bỏ | PASS | `mutation.log` |
| Hàng sáng giữ theo id khi danh sách đổi bên dưới | `t28_the_highlight_stays_on_its_row_when_the_list_changes_under_it` | Enter mở đúng hàng đã sáng | PASS | |
| 9 hàng vừa thân không cuộn; cửa sổ thấp không tràn | `t28_a_full_list_fits_the_body_and_a_short_window_keeps_the_dialog_inside` | trong khung | PASS | |
| "Tìm thread…" mở lại sidebar đã thu gọn thành rail (cửa sổ rộng) | `t28_tìm_thread_opens_a_sidebar_folded_to_the_rail`; mutation `expand-folded-sidebar` | sidebar mở, focus ở ô tìm | PASS | `mutation.log` |
| Hàng không chạy được bị bỏ qua và không chọn được | `t28_rows_that_cannot_run_…`; mutation `skip-disabled` | pass, đỏ khi bỏ | PASS | |
| Panel không đổi kích thước khi lọc | `t28_the_panel_keeps_one_height_…` | rect không đổi | PASS | |
| "Tìm thread…" đưa focus vào ô tìm sidebar (drawer ở cửa sổ hẹp) | `t28_tìm_thread_moves_focus_to_the_sidebar_search` | focus ở `thread-search` | PASS | |
| Esc, ✕, bấm ngoài đóng và trả focus về nơi mở | `t28_esc_closes_and_focus_goes_back_…` | `palette-open` giữ focus | PASS | |
| Phím hiển thị khớp phím thật | `t28_the_shown_shortcuts_are_the_real_ones` (qua `actions::map_key`) | ⌘N, ⌘, | PASS | |
| Hình học: rộng `size::PALETTE`, căn giữa, thân `size::PALETTE_H`; bề mặt từ kit | `t23_palette_geometry_is_tokens`, `t21_palette_uses_…` | pass | PASS | |
| Mở Cài đặt từ palette, rời Cài đặt về composer | `t22_every_entry_point_…`, `t23_leaving_settings_opened_from_the_palette_…`; mutation `settings-focus` | pass | PASS | |
| Baseline guard 8 → 4, không `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| Snap @2x dark/light/HC, lọc, cửa sổ hẹp, ảnh ghép | `scripts/snap.sh` (5), `compose.sh` | exit 0 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T28-palette/snaps/`), composites (`docs/delivery/runs/M2/evidence/T28-palette/composites/`) |
| IME thật trong ô lọc, VoiceOver, cửa sổ macOS thật | | | BLOCKED-USER | |


## T29: Settings trên kit (ADR-0017)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Núm và viền switch đọc được ở HC (≥ 7:1 núm trên track accent; viền tắt mạnh) | `t29_high_contrast_switch_knob_and_off_outline_read_against_the_track` (design-system); mutation `hc-knob` | pass, đỏ khi bỏ | PASS | `mutation.log` |
| Dòng "Tương phản cao" là kit `Switch`: Space và Return bật tắt, một Tab stop, nhãn đọc như dòng khác, track ở mép phải | `t29_the_high_contrast_row_is_a_kit_switch_that_reads_like_the_other_rows`, `t22_controls_segmented_switch_and_motion`; 4 mutation | pass, đỏ khi bỏ | PASS (headless) | `evidence/T29-settings/mutation.log` |
| Header chừa đèn giao thông (T20-fix) | `tests_lights.rs`, `--chrome` | pass nguyên | PASS | `ci-local.log` |
| Baseline guard 4 → 3, không `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| Snap @2x dark/light/HC, HC bật, cửa sổ hẹp, ảnh ghép | `scripts/snap.sh` (5), `compose.sh` | exit 0 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T29-settings/snaps/`), composites (`docs/delivery/runs/M2/evidence/T29-settings/composites/`) |
| VoiceOver đọc dòng, cửa sổ macOS thật | | | BLOCKED-USER | |


## T30: banner, status bar, toast trên kit (ADR-0017)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Banner là Card: vạch đúng màu trạng thái, nút kit cùng dòng (gồm "Chi tiết"), `role=status` | `t30_the_banner_is_a_card_…`; mutation `banner-tint`, `banner-details` | pass, đỏ khi bỏ | PASS (headless) | `evidence/T30-banner-status-toast/mutation.log` |
| Banner ở 420 pt xuống dòng, không ra khỏi panel; tên dài không dấu cách không đẩy nút ra | `t30_the_banner_wraps_…`, `a_long_unbroken_provider_name_stays_inside_the_banner` (design-system) | pass | PASS | |
| Banner: chữ không có số lần thử (nhiều lần thử = một thông báo); vạch ≥ 3:1 (HC ≥ 7:1); hiện/ẩn không lấy focus composer, chat ở đáy vẫn ở đáy | `consecutive_retries_do_not_change_the_text`, `t30_banner_state_colours_read_on_the_panel`, `t30_a_banner_coming_and_going_…` (chat); mutation `attempt-in-text` | pass | PASS | `mutation.log` |
| Banner giữ khoá, role, nhãn, hành vi S6 (mất kết nối, thử lại, khôi phục) | `s6_1_through_s6_3_…`, `banner_is_status_role_with_text_and_action`, `runtime_down_banner_offers_restart_…` | pass nguyên | PASS | `ci-local.log` |
| Status bar: chữ trong Badge, "Chưa rõ" không bao giờ là "Đã kết nối" | `t30_the_status_bar_says_…` | pass | PASS | |
| Toast sau mỗi lần sao chép (mã, trả lời, JSON event) | `s3_9_…`, `t19_bot_hover_…`, `s5_5_…` (thêm assert); mutation `inspector-copy` | có toast | PASS | |
| Toast chỉ báo thành công khi clipboard nhận; từ chối thì nói không sao chép được | `t30_a_copy_reports_what_the_clipboard_said`; mutation `copy-lies` | pass, đỏ khi bỏ | PASS | |
| Toast tự tắt, không có nút nào (không ✕), lần hai đếm lại; không cướp focus; không lặp lại thứ vừa chép; đúng chỗ (trên phải); vùng không chặn click xung quanh | `t30_a_copy_shows_a_toast_…`, `t30_a_second_copy_…`, `t30_a_toast_takes_no_focus_…`, `t30_the_toast_sits_top_right_…`; mutation `toast-expires`, `toast-restart` | pass, đỏ khi bỏ | PASS | |
| Reduced motion: hiện và tắt với bật/tắt | `t30_a_toast_shows_and_goes_away_with_reduced_motion_on_and_off` | pass (slide không quan sát được headless) | PASS một phần; máy thật **BLOCKED-USER** | |
| Baseline guard 3 → 2, không `STALE`/`NEW` | `check-ui-kit` | exit 0 | PASS | `ci-local.log` |
| Snap @2x banner dark/light/HC, 4 loại, hẹp; toast; ảnh ghép | `scripts/snap.sh` (9), `compose.sh` | exit 0 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/snaps/`), composites (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/composites/`) |
| VoiceOver đọc live region banner/toast, cửa sổ macOS thật | | | BLOCKED-USER | |


## T31: dọn design-system, `kit-baseline` rỗng (ADR-0017)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| `kit-baseline` rỗng; mọi dòng tự vẽ còn lại bị guard bắt mang `kit-gap:` | `check-ui-kit` | exit 0, "0 baseline hits in 0 entries" | PASS | `evidence/T31-ds-cleanup/ci-local.log` |
| Guard chấp nhận khối rỗng, vẫn lỗi khi thiếu khối | `an_empty_baseline_block_is_valid_and_a_missing_one_is_not` | pass | PASS | |
| Không còn tham chiếu tới `ThreadRow`/`StreamText` của DS; dữ liệu hàng sidebar chạy như cũ | `cargo check`, `sidebar::row::tests`, `tests_t19`, `slice_tests::s2_*` | exit 0, pass | PASS | `ci-local.log` |
| Nút ✕ của `AttachmentChip` là kit (`IconButton`), giữ khoá `chip-remove` | `too_large_chip_states_reason_in_text` | pass | PASS | |
| Gallery chạy (4 biến thể) | `scripts/snap.sh` (4), tests gallery của design-system | exit 0 | PASS (offscreen) | snaps (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/snaps/`) |
| Design/owner xem ảnh ghép T25–T30 và chấp nhận | xem ảnh | chấp nhận | **CHỜ OWNER** | |


## Lô 12: group feed (làn UI, nhánh `m2/feed`, 2026-12-02)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Sidebar group: thứ tự, xem trước, giờ, chấm chưa đọc, một điểm Tab, 1000 hàng cửa sổ, tên dài cắt | `workspace::tests_screens::*`, `tests_state::news_in_a_group_…` | pass | PASS (headless) | `evidence/group-feed-ui/` |
| Feed: cũ trên mới dưới, ↑/↓/Home/End/Enter, Tab sidebar → feed → composer, composer cục bộ | `tests_screens::the_feed_*`, `the_composer_makes_a_card_*` | pass | PASS (headless) | |
| Thread: breadcrumb, quay lại (nút, Esc, ⌘[), Esc nhường IME, bước breadcrumb cắt ngăn xếp, cuộn feed và transcript được giữ | `tests_screens::a_card_opens_…`, `esc_during_an_ime_…`, `a_breadcrumb_step_…`, `back_restores_the_scroll_…`, `chat::tests_t16c::lo12_back_from_a_child_…` | pass | PASS (headless; vị trí thẻ ±30 điểm) | |
| Xen thẻ con theo giờ tạo; thẻ chờ trang cũ, không chờ "chưa tải"; thread không có history vẫn hiện thẻ | `chat::rows::tests` (8), `tests_t16c::lo12_*`, `tests_feed::a_thread_made_by_the_composer_*`, `child_cards_show_when_the_history_is_refused_*` | pass | PASS (headless) | |
| Thẻ con trong chat là Tab stop, Enter/Space mở | `tests_screens::child_cards_among_the_messages_*` | pass | PASS (headless) | |
| Tạo thread: composer (tiêu đề dòng đầu, run sau thread), dialog, thread con ở group của cha; chặn submit trùng; timeout rồi gửi lại; ack trễ không đóng dialog mới / không xoá nháp mới / không đổi màn hình; mất link | `chat::tests_feed::*` (17), `tests_state::*` (24), `shell::tests_t23::*` | pass | PASS (headless, `Mock` theo câu trả lời thật của dây) | |
| Daemon cũ: `group.list` "unknown command type", `thread.list` thiếu `list_kind`, thread con tạo nhầm thread gốc | `tests_feed::an_old_daemon_*`, `a_roots_list_without_its_echo_*`, `a_refused_roots_list_*` | nói rõ, không RuntimeDown, không lộ text dây | PASS (headless) | |
| Với daemon thật hợp đồng 10 (group, thread, thread con, mở lại) | `scripts/dev-desktop.sh --check` | exit 0 (3 kịch bản) | PASS | `evidence/group-feed-ui/dev-desktop-check.log` |
| E2E backend | `scripts/e2e-slice.sh --real` | exit 0 | PASS | `evidence/group-feed-ui/e2e-slice-real.log` |
| Bản release | `cargo check -p emza-desktop --release --locked --offline` | exit 0 | PASS | `release-check.log` |
| Mutation Lô 12 | `A2-backend-findings/scripts/mutate.py` (37 `L12/*`, 15 chuyển từ sidebar) | 52/52 đỏ | PASS | `evidence/group-feed-ui/mutation.log` |
| Cuộn khi quay lại trên cửa sổ macOS thật, VoiceOver đọc thẻ, A-IME | thủ công | | **BLOCKED-USER** | |

## Lô 13: chỉnh giao diện (làn UI, nhánh `m2/polish`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Scrim 12 % sáng, 30 % tối, 45 % HC; dialog sáng trắng + viền mảnh | `kit::tests::*`, `t23_high_contrast_overlays_keep_an_edge` | pass | PASS (headless) | `evidence/ui-polish/` |
| Nút chính luôn accent (nhạt khi tắt), Gửi và dialog cùng nguồn (đảo T21/T23) | `the_disabled_primary_is_the_accent_faded`, `lo13_send_is_…`, `t23_…disabled_primary` | pass | PASS (headless) | |
| Bỏ Inbox/My Work/Calendar; chrome gọn (tên dự án một lần, footer chấm + chữ) | `the_sidebar_has_no_fake_…`, `the_chrome_names_the_project_once_…`, `t30_…` | pass | PASS (headless) | |
| Trạng thái trống, ✕ tìm kiếm có điều kiện | `the_empty_main_pane_explains_a_group_…`, `the_search_clear_button_shows_only_when_there_is_text` | pass | PASS (headless) | |
| Thẻ feed: meta một dòng, ẩn 0, caption 12, focus chỉ khi bàn phím | `a_card_says_its_meta_on_one_line_…`, `captions_are_twelve_points_on_screen`, `the_feed_list_shows_focus_only_from_the_keyboard` | pass | PASS (vòng focus: điều kiện đi trước + ảnh `feed-keyboard-*`) | |
| Mutation Lô 13 | `A2-backend-findings/scripts/mutate.py` (13 `L13/*`) | 13/13 đỏ | PASS | `evidence/ui-polish/mutation.log` |
| Chữ 1x trên màn thật của owner, VoiceOver, A-IME | thủ công | | **BLOCKED-USER** | |

## Lô 15: giao diện native theo demo opencode (làn UI, nhánh `m2/shell-native`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Sidebar: hàng "Tìm" (mở palette, đóng drawer) và "Group mới" có icon; không còn ô tìm; thu về rail không có hàng "Tìm" | `t28_the_sidebar_find_row_opens_the_palette_on_its_field`, `t28_a_sidebar_folded_to_the_rail_has_no_find_row`, `the_sidebar_has_find_and_new_group_rows_and_no_search_field`, `t20_sidebar_*` | pass | PASS (headless) | `evidence/shell-native/` |
| Group một dòng, huy hiệu chữ cái màu theo id, không icon thư mục/dòng hai/giờ; tooltip + tên truy cập có giờ | `a_group_is_one_line_with_a_letter_badge`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` | pass | PASS (headless) | |
| Huy hiệu: năm màu khác nhau, chữ ≥ 4,5:1 trên mọi ô/nền, sáng/tối/HC | `every_tint_reads_on_the_layers_and_the_letter_reads_on_its_tile`, `a_keyed_tint_follows_the_key_not_the_name` | pass | PASS (độ chói WCAG, pha sRGB) | |
| Breadcrumb một dòng "Dự án / Group / Thread", bước cuối đậm, không tab, co và cắt "…" ở 420 pt | `t19_thread_header_is_one_breadcrumb_with_the_project_first_and_no_tabs`, `t20_the_thread_screen_has_no_view_tabs`, `t20_a_long_breadcrumb_is_cut_before_it_reaches_the_header_actions` | pass | PASS (headless) | |
| Feed: thread một dòng, giờ tương đối, nhãn ngày, trang cũ chèn không làm nhảy hàng | `a_feed_row_is_one_line_with_the_time_at_the_right`, `a_day_heading_stands_over_the_first_row_of_each_day_only`, `an_older_page_in_front_leaves_the_row_in_view_where_it_is`, `time::tests::*`, `card::tests::*` | pass | PASS (headless) | |
| Giờ tương đối chạy tiếp theo phút đồng hồ | `the_times_on_screen_move_on_each_minute_without_any_other_change` | pass | PASS (headless) | |
| Thread con trong chat: dòng liên kết, Tab/Enter/Space/bấm | `a_child_thread_in_a_chat_is_a_link_row_with_a_hook_and_a_chevron` | pass | PASS (headless) | |
| Tin bot một dòng mờ, "Đã dùng N công cụ ›" mờ, meta thẳng lề, "(đo được)", "Ngữ cảnh: chưa rõ" (sáng và tối) | `lo15_bot_reply_has_a_one_line_dim_header_aligned_meta_and_dim_tools`, `t21_context_chip_is_one_dim_caption_line_saying_chua_ro`, `s5_2_and_s5_3_*` | pass | PASS (headless) | |
| Mutation Lô 15 | `evidence/shell-native/scripts/mutate.py` (`L15/*`) | 21/21 đỏ (+ 1 mutant tương đương được thay) | PASS | `evidence/shell-native/mutation.log` |
| Ảnh trước | sau | demo, 1x và 2x, sáng và tối | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen) | `evidence/shell-native/{before,after,compare}/` |
| Chữ 1x trên màn thật, VoiceOver (tên hàng group/thread/liên kết), A-IME trong ô lọc palette | thủ công | | **BLOCKED-USER** | |

## Lô 14.2: bộ chuyển dự án (làn UI, nhánh `m2/shell-native`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Nút + menu: dự án, ✓, "Dự án mới"; bàn phím (Enter mở, ↓/↑, Enter chọn, Esc đóng và trả focus) | `the_menu_lists_the_projects_…`, `the_menu_opens_from_the_keyboard_…`, `a_project_is_picked_from_the_keyboard_…`, `in_the_drawer_the_menu_opens_over_it_…` | pass | PASS (headless) | `evidence/project-ui/` |
| Sidebar chỉ group của dự án đang mở; "Group mới" trong đó; breadcrumb có dự án | `the_sidebar_lists_the_groups_of_the_project_on_screen_and_names_it`, `picking_another_project_swaps_the_groups_…` | pass | PASS (daemon giả) | |
| Câu trả lời muộn không lẫn dự án: `group.list` đọc cùng poll với cú chọn, `group.create` muộn, `project.create` muộn | `groups_still_being_listed_for_a_project_left_…`, `a_late_group_answer_goes_to_its_own_project`, `a_late_project_answer_adds_the_project_without_moving_the_user` | pass | PASS (daemon giả) | |
| "Dự án mới": tên bắt buộc, mở dự án mới trống, từ chối có câu riêng, hết hạn như group | `a_new_project_needs_a_name_…`, `a_refused_project_name_…`, `a_project_that_is_never_answered_times_out_like_a_group` | pass | PASS (daemon giả) | |
| Nhớ dự án (prefs, id an toàn, kiểm với danh sách, fixture không ghi đè) | `the_project_of_last_time_is_chosen_…`, `the_last_project_is_kept_only_when_it_is_a_safe_id`, `a_run_without_a_daemon_does_not_overwrite_the_saved_project` | pass | PASS (headless) | |
| Daemon cũ hoặc bị hạ cấp: không có bộ chuyển, không gọi `*_in`; từ chối khác giữ bộ chuyển | `a_daemon_that_predates_projects_…`, `a_daemon_downgraded_under_the_user_…`, `a_transient_refusal_of_project_list_keeps_the_switcher` | pass | PASS (daemon giả) | |
| Esc thuộc về menu đang mở (không đóng inspector/Settings/thread phía sau) | `escape_belongs_to_the_open_menu_not_to_the_screens_behind_it` | pass | PASS (headless) | |
| Con trỏ cũ: liệt kê lại một lần | `a_stale_cursor_lists_the_projects_and_the_groups_again_…` | pass | PASS (daemon giả) | |
| Thật: dự án mặc định, tạo dự án + group trong đó, quay lại | `t16c_real_daemon_round_trip_through_the_composer` (pha Lô 14.2) | exit 0 | PASS | `evidence/project-ui/dev-desktop-check.log` |
| Mutation Lô 14.2 | `evidence/shell-native/scripts/mutate.py L142` (`L142/*`) | 20/20 đỏ | PASS | `evidence/project-ui/mutation.log` |
| Ảnh trước | sau | demo, 1x và 2x, sáng và tối | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen) | `evidence/project-ui/{before,after,compare}/` |
| Menu trên cửa sổ macOS thật, VoiceOver (nút, menu, ✓ qua `menuitemcheckbox`), sidebar thu về rail | thủ công | | **BLOCKED-USER** | |

## Lô 14.3 (UI): đổi tên dự án (làn UI, nhánh `m2/shell-native`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Dialog (tên hiện tại chọn sẵn), gửi `project.rename`, đổi tên ở nút, menu, breadcrumb; không đổi `last_activity_at` | `renaming_the_project_on_screen_asks_the_daemon_and_shows_the_new_name_everywhere`, `a_rename_dialog_needs_a_project_on_screen_and_a_rename_changes_the_title_only` | pass | PASS (daemon giả) | `evidence/rename-ui/` |
| Daemon chưa đổi tên được: câu tiếng Việt, tên không đổi, gửi lại được; tên sai, dự án không còn (liệt kê lại) | `a_daemon_that_cannot_rename_says_so_and_nothing_changes`, `a_refused_new_name_and_a_project_that_is_gone_…` | pass | PASS (daemon giả) | |
| Tên trống hoặc giữ nguyên không gửi gì; hết hạn như các lần tạo khác | `a_blank_name_or_the_same_name_asks_the_daemon_for_nothing`, `a_rename_that_is_never_answered_times_out` | pass | PASS (daemon giả) | |
| Chế độ fixture đổi tên tại chỗ | `in_fixture_mode_the_switcher_swaps_projects_…` (phần đổi tên) | pass | PASS (headless) | |
| Thật: đổi tên dự án qua UI trên daemon thật (daemon đã phục vụ `project.rename`): bắt buộc thành công, tên mới ở nút, menu, breadcrumb; daemon giữ tên (liệt kê lại); `last_activity_at` không đổi | `t16c_real_daemon_round_trip_through_the_composer` (pha Lô 14.3, siết lại ở `41e4c63`) | exit 0 | PASS | `evidence/rename-ui/real-daemon/` |
| Mutation Lô 14.3 | `evidence/shell-native/scripts/mutate.py L143` (`L143/*`) | 7/7 đỏ | PASS | `evidence/rename-ui/mutation.log` |
| Đường từ chối "Runtime chưa hỗ trợ đổi tên dự án" | các test `Mock` ở trên (daemon thật không còn từ chối) | pass | PASS (daemon giả) | |
| VoiceOver đọc mục menu mới | thủ công | | **BLOCKED-USER** | |

## Lô 18.1: tệp đính kèm thành thẻ hai dòng xếp ngang (làn UI, nhánh `m2/ui-attachment-cards`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Thẻ 196 x 44, bo 8, nền trắng như mẫu (`Theme::field`; không phải lớp `surface` xám), một viền như nhau ở mọi trạng thái (không đổi màu khi đỏ) | `a_card_is_196_by_44_with_the_same_neutral_edge_in_every_state`, `the_cards_edge_is_weak_in_light_and_visible_in_dark_and_high_contrast` | pass | PASS (headless, sáng và tối) | `evidence/attachment-cards/` |
| Ô icon 28, bo 6, nền sunk khác nền thẻ; icon tệp, cảnh báo đỏ khi tệp không gửi được | `the_icon_cell_is_sunk_and_shows_the_file_or_the_warning`, `a_card_that_cannot_go_is_red_in_words_and_icon_and_keeps_the_same_neutral_edge` | pass | PASS | |
| Tên 13/600 màu mạnh; dòng 2 12/16 `text-base` hoặc `danger`; mọi chữ ≥ 4.5:1 trên nền thẻ và nền panel | `chip_status_words_are_readable_text_in_every_state` (viết lại cho thẻ) | pass | PASS (sáng và tối) | |
| Dòng 2: cỡ / "Đang tải N%" / "25 MB, quá 20 MB" / lý do không có "Lỗi:"; nhãn truy cập đủ tên, cỡ, trạng thái và không đọc cỡ hai lần; tooltip đủ tên và dòng 2 | `the_second_line_and_the_accessible_name_say_the_state`, `attach::tests::sizes_are_said_in_binary_units_and_the_size_over_a_limit_rounds_up`, `a_refusal_of_the_daemon_is_a_red_chip_with_its_reason_in_words` | pass | PASS | |
| Tên và lý do dài cắt bằng "…", thẻ giữ 196 x 44, tooltip đủ chữ | `a_long_name_or_reason_is_cut_and_the_tooltip_says_it_whole` | pass | PASS | |
| ✕ 24, luôn hiện, Tab tới được, tên theo tệp | `the_remove_button_is_24_points_always_shown_and_named`, `too_large_chip_states_reason_in_text` | pass | PASS | |
| Xếp: hàng ngang, xuống dòng, cách 8 mỗi chiều; 5 tệp thành 3 + 2 trong composer thread; feed 760 cũng 3 một hàng | `five_cards_make_two_rows_of_three_and_two_with_eight_points_between`, `five_files_in_the_thread_composer_make_two_rows_of_three_and_two`, `the_feed_composer_wraps_its_cards_too_and_says_the_provider_line_once` | pass | PASS (headless 1100 x 720 và 1108 x 716: `at_the_owners_window_the_five_demo_cards_are_three_and_two_…`) | |
| Dòng cảnh báo provider một lần mỗi composer, dưới thẻ (cách 6) trên ô nhập (cách 8), chữ 12 màu `warning`, icon 13; chỉ khi có tệp đã lưu và provider chưa nói; có / không theo `capabilities.attachments` | `the_provider_line_shows_once_under_the_cards_until_the_provider_says_it_can`, `the_provider_line_is_one_row_of_twelve_between_the_cards_and_the_field`, `a_provider_that_says_nothing_about_attachments_is_unknown_not_a_yes`, `attach::tests::a_stored_file_is_a_plain_card_and_the_provider_line_is_owed_once_while_it_never_said`, `attach::tests::the_provider_line_waits_for_a_stored_file_…` | pass | PASS | |
| Provider nói không: thẻ đỏ như Lô 18, Gửi tắt | `a_provider_that_said_it_takes_no_attachments_blocks_them` | pass | PASS | |
| Dưới tin đã gửi: cùng thẻ, không ✕, dòng 2 chỉ cỡ tệp, cách chữ 6, các thẻ cách 8 | `the_cards_under_a_sent_message_are_the_same_with_the_size_alone_six_below_its_words`, `the_chips_under_a_sent_message_have_no_remove_button` | pass | PASS | |
| Thẻ không đổi cha khi dòng cảnh báo hiện hay mất (không nháy) | `the_provider_line_shows_once_under_the_cards_…` (đếm `chip-remove` không còn bản `exiting`) | pass | PASS | |
| Thật: tệp thả, ảnh dán, tệp chọn tới daemon thật; dòng cảnh báo hiện một lần ở feed | `t18_real_daemon_takes_a_file_and_a_pasted_image` (`dev-desktop.sh --check`) | pass | PASS (daemon thật, 4/4, trên `23120a6`) | `evidence/attachment-cards/dev-desktop-check.log` |
| Mutation Lô 18.1 | `evidence/shell-native/scripts/mutate.py LAC` (`LAC/*`) | 33/33 đỏ | PASS (chạy đủ trên commit merge `23120a6`; lần chạy trước trên mã có nền thẻ xám bị bỏ khi ảnh cho thấy lỗi nền) | `evidence/attachment-cards/mutation.log` |
| Mutation Lô 18 trên mã mới | `mutate.py L18` | 36/36 đỏ | PASS (35 trong lần chạy đủ; mutant thứ 36 `uploading-counts-as-stored` không áp dụng vì neo khớp hai lần sau khi có `provider_may_not_read`, đã làm neo duy nhất và chạy riêng: đỏ) | `evidence/attachment-cards/mutation-l18.log` |
| Ảnh mẫu | sau | trước, 1108×716, 1x/2x, sáng/tối; thread (a) và feed (c); thẻ cạnh mẫu màn 3 | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen); **chờ session cha duyệt** | `evidence/attachment-cards/{mockup,after,before,compare}/` |
| Tooltip khi rê chuột (macOS dựng bằng AppKit), VoiceOver đọc thẻ và dòng cảnh báo, màn thật | thủ công | | **BLOCKED-USER** | |

## Lô 21.1: nút copy của khối code ở góc trên phải (làn UI, nhánh `m2/ui-copy-corner`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Nút trong khối, sát góc trên phải; không còn hàng dưới khối | `lo211_the_copy_button_is_in_the_blocks_top_right_corner_and_there_is_no_row_under_it` | pass | PASS (headless) | `evidence/code-copy-corner/` |
| Hiện khi rê lên khối (không phải lên chữ khác của tin) hoặc khi nút có focus; ẩn khi nghỉ; nền bằng nền khối; bấm chép đúng nguồn, có toast | `lo211_the_copy_button_shows_on_hover_or_focus_covers_the_code_and_copies_the_source` | pass | PASS (headless, sáng và tối) | |
| Khối rộng cuộn ngang: nút đứng yên; Tab: nút sau khối | `lo211_the_button_stays_in_the_corner_when_a_wide_block_scrolls_sideways` | pass | PASS | |
| Đang stream: nút ở góc, chép phần đã tới | `lo211_a_block_that_is_still_arriving_has_the_button_in_the_corner_too` | pass | PASS | |
| Biểu tượng ≥ 3:1 trên nền khối | `the_copy_glyph_reads_on_the_code_blocks_fill` | pass | PASS | |
| Mutation Lô 21.1 | `evidence/shell-native/scripts/mutate.py LCC` (`LCC/*`) | 7/7 đỏ | PASS (mutant thứ tám tương đương, đã bỏ) | `evidence/code-copy-corner/mutation.log` |
| Ảnh trước \| sau, 1x, sáng và tối, nghỉ và rê chuột | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen); **chờ session cha duyệt** | `evidence/code-copy-corner/compare/` |
| Màn thật (chuột, Tab); VoiceOver | thủ công | | **BLOCKED-USER** | |

## Lô 22: bỏ thread con khỏi giao diện, hàng Leader (làn UI, nhánh `m2/ui-no-child-threads`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Không nút "Thread con", không hộp thoại (thanh trên, thứ tự Tab, thread bất kỳ) | `lo22_there_is_no_child_thread_button_and_no_child_dialog`, `lo21_the_last_step_of_the_path_and_cmd_bracket_are_the_way_back`, `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` | pass | PASS (headless) | `evidence/no-child-threads/` |
| Không đếm thread con (hàng feed, nhãn truy cập, dòng phụ) | `counts_leave_out_zero_and_unknown`, `the_feed_stacks_cards_…`, `a_card_says_its_meta_on_one_line_…`, `the_line_never_counts_child_threads_whatever_the_card_says` | pass | PASS | |
| Thread cha có thread con từ dữ liệu cũ: liên kết vẫn hiện, mở được, sau hàng Leader; Tab theo thời gian | `lo22_child_threads_that_already_exist_…`, `lo21_child_threads_are_a_list_of_flat_links_…`, `lo21_tab_walks_the_chips_…`, `a_card_opens_its_thread_and_back_…` | pass | PASS | |
| "Group mới" điền sẵn ngày, chọn sẵn; "Thread mới" trống | `a_group_dialog_starts_with_today_selected_and_a_thread_dialog_with_nothing`, `t23_group_dialog_…`, `t23_thread_dialog_…` | pass | PASS | |
| Hàng Leader: vị trí, cách 8, ở thread trống và thread có tin, tile của bot, chữ 14/600 và 14/400 dòng 20, không giờ, không focus, nhãn | `lo22_an_empty_thread_has_the_form_…`, `lo22_the_leader_row_is_the_bots_tile_and_one_sentence`, `lo22_the_leader_row_is_in_a_thread_with_messages_…`, `chat::rows::tests` | pass | PASS | |
| Tên bot ở một chỗ | `lo22_only_the_bot_module_spells_the_bots_name` | pass | PASS | |
| Thread trống đúng một hàng Leader, không bịa gì (viết lại) | `t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented` | pass | PASS | |
| Thật: thread con do client khác tạo hiện thành liên kết khi mở lại UI; tên group gõ thay ngày chọn sẵn | `t16c_real_daemon_round_trip_through_the_composer` (`dev-desktop.sh --check`) | pass | PASS (daemon thật) | `evidence/no-child-threads/dev-desktop-check.log` |
| Mutation Lô 22 và Lô 21 chạy lại | `evidence/shell-native/scripts/mutate.py L22`, `L21` | 17/17 và 19/19 đỏ | PASS | `evidence/no-child-threads/mutation.log`, `evidence/thread-form/mutation.log` |
| Ảnh mẫu \| sau \| trước, 1x, sáng; trống tối; dữ liệu cũ; feed | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen); **chờ session cha duyệt** | `evidence/no-child-threads/compare/` |
| Màn thật; VoiceOver đọc hàng Leader và thứ tự Tab | thủ công | | **BLOCKED-USER** | |

## Lô 21: khuôn màn thread theo mẫu owner duyệt (làn UI, nhánh `m2/composer-polish`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Neo top, composer ghim đáy (stick_bottom bật) | `lo21_short_content_starts_at_the_top_of_the_list_with_stick_bottom_on` | pass | PASS (headless) | `evidence/thread-form/` |
| Đầu thread, dòng phụ bỏ phần vắng, dòng mở đầu (không giờ khi `created_at` vắng) | `the_line_says_only_what_the_summary_told`, `the_line_says_when_a_thread_with_messages_last_had_news`, `the_opening_line_says_when_and_stops_at_this_without_a_time`, `lo21_an_empty_thread_has_the_form_of_a_full_one`, `lo21_the_head_leaves_out_what_the_daemon_did_not_tell` | pass | PASS (headless) | |
| `Row::Opening` chỉ khi không còn run cũ; thread con liền nhau là một hàng ảo (bên trong một cột), key theo hàng đứng trước, thêm thẻ không đổi key; mỗi dòng là liên kết phẳng 26, cách 2, không viền không nền | `the_opening_event_is_first_and_only_once_nothing_older_can_come`, `cards_that_follow_one_another_are_one_row_keyed_by_what_they_follow`, `lo21_child_threads_are_a_list_of_flat_links_each_a_button_in_time_order`, `a_child_thread_in_a_chat_is_a_flat_link_with_a_hook_and_no_chevron` | pass | PASS (headless) | |
| Thread con: mỗi dòng một nút, Tab theo thời gian, tên đọc được, "chưa có tin" hoặc "N trả lời · cuối HH:MM" bỏ phần vắng, màu liên kết ≥ 4.5:1 | `lo21_tab_walks_the_chips_in_time_order_and_enter_opens_one`, `child_cards_among_the_messages_are_reachable_and_open_with_enter_and_space`, `a_child_threads_line_says_what_it_holds_and_leaves_out_what_is_not_known`, `the_standard_palettes_come_from_the_opencode_theme_with_aa_fallbacks`, `all_text_tokens_meet_aa_on_all_layers` | pass | PASS (headless) | |
| Composer 640, gợi ý theo thread, ở đáy | `lo21_the_composer_says_what_the_thread_needs_and_is_640_wide_at_the_bottom`, `t20_messages_and_composer_share_a_centred_reading_column` | pass | PASS (headless) | |
| Không nút quay lại: bước cuối của path (nút, có tên) và ⌘[ quay lại; Esc không rời thread khi đang gõ; "Thread con" trên thanh (không ở thread con) | `lo21_the_last_step_of_the_path_and_cmd_bracket_are_the_way_back`, `lo21_esc_does_not_leave_a_thread_while_a_draft_is_being_typed`, `t19_thread_header_is_one_breadcrumb_…` | pass | PASS (headless) | |
| Khung: sidebar 256, "GROUP", ghi chú mô phỏng ở trái | `lo21_the_frame_has_the_mockups_sidebar_label_and_status_line` | pass | PASS (headless) | |
| Dòng số đo của run theo mẫu, "token: Unknown" khi không đo được | `RunFooter` test, `all_seven_protocol_fixtures_project_into_headless_chat`, `s5_2_and_s5_3_distinguish_unknown_from_observed_usage` | pass | PASS (headless) | |
| Mutation Lô 21 | `evidence/shell-native/scripts/mutate.py L21` (`L21/*`) | 21/21 đỏ | PASS | `evidence/thread-form/mutation.log` |
| Ảnh mẫu | sau | trước, 1108×716, 1x/2x, sáng/tối; (a) trống, (b) có nội dung, (c) dài | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen); **chờ session cha duyệt** | `evidence/thread-form/{mockup,after,before,compare}/` |
| `--check` gửi file thật | `t18_real_daemon_takes_a_file_and_a_pasted_image` | | **DONE ở Lô 18** | `evidence/attachments-ui/` |
| Màn thật; VoiceOver đọc chip, bước path, hàng mở đầu | thủ công | | **BLOCKED-USER** | |

## Lô 18: đính kèm trong composer của thread và của feed (làn UI, nhánh `m2/composer-polish`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Dò `attachment.limits` mỗi kết nối; tắt kèm lý do tới khi có câu trả lời; daemon cũ không file không id (cả ở `dispatch`) | `the_paperclip_is_off_with_its_reason_until_the_daemon_has_answered_and_then_it_works`, `a_daemon_that_predates_attachments_gets_no_file_and_no_id` | pass | PASS (daemon giả trả đúng như thật) | `evidence/attachments-ui/` |
| Hộp thoại nhiều tệp, thả, dán ảnh, dán tệp; chip theo thứ tự; Gửi chờ tới khi lưu xong; byte daemon lưu = byte của tệp | `files_chosen_in_the_dialog_…`, `a_message_goes_with_its_files_in_chip_order_…`, `files_dropped_on_the_thread_and_an_image_pasted_…`, `files_pasted_are_chips_…` | pass | PASS (headless) | |
| Chip đỏ trước khi gửi byte (quá lớn, rỗng, không đọc được, quá số tệp, quá nhiều tệp một lúc, daemon từ chối), ✕ trả chỗ | `a_file_over_the_limit_or_past_…`, `a_refusal_of_the_daemon_is_a_red_chip_…`, `attach::tests::*` | pass | PASS | |
| ✕ hủy upload đang chạy; reply của upload ở thread đã rời và ở feed được nhận; link rớt tải lại | `x_on_a_chip_that_is_going_up_cancels_…`, `uploads_of_a_thread_the_user_left_…`, `a_link_cut_during_an_upload_…` | pass | PASS | |
| Tin chỉ có tệp bị từ chối; id theo thứ tự chip; `run.start` bị từ chối trả tệp về cùng id; id hết hạn tải lại; thử lại tải lại | `files_alone_are_not_a_message`, `a_refused_start_…`, `an_id_the_daemon_calls_invalid_…`, `retrying_a_message_with_files_…` | pass | PASS | |
| Feed: tệp đi cùng tin đầu của thread mới, feed chờ tệp xong | `the_new_thread_made_by_the_feed_…`, `the_feed_does_not_start_a_thread_while_…` | pass | PASS | |
| Chip trong tin (không ✕) và của lịch sử (không thử lại được); provider chưa nói / nói không | `the_chips_under_a_sent_message_…`, `the_files_of_a_run_from_history_…`, `a_stored_chip_says_the_provider_…`, `a_provider_that_said_it_takes_no_attachments_…` | pass | PASS | |
| Poll không nghỉ khi tệp đang đọc hay tải; focus sau Dừng về ô nhập | `the_poll_keeps_coming_…`, `after_dừng_the_focus_is_in_the_field_…` | pass | PASS | |
| Thật: tệp thả, ảnh dán, tệp chọn, provider đọc lại đủ byte (tên, cỡ, sha256), chip trong lịch sử sau khi mở lại UI | `t18_real_daemon_takes_a_file_and_a_pasted_image` (`dev-desktop.sh --check`) | pass | PASS (daemon thật) | `evidence/attachments-ui/dev-desktop-check.log` |
| Mutation Lô 18 | `evidence/shell-native/scripts/mutate.py L18` (`L18/*`) | 36/36 đỏ | PASS (chạy đủ 36 trên `5643c90`: 35, mutant sống sót duy nhất có test riêng và đỏ khi chạy lại; các lần chạy trước có 4 sống sót đã xử lý) | `evidence/attachments-ui/mutation.log` |
| Hộp thoại chọn tệp native của macOS, kéo thả từ Finder, dán ảnh chụp thật, VoiceOver đọc chip và kẹp giấy | thủ công | | **BLOCKED-USER** | |

## Lô 17.1: huy hiệu, header, feed giống demo Rune (làn UI, nhánh `m2/composer-polish`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Huy hiệu: nền đặc, viền, chữ trắng từ token `v2-avatar-*`, ≥ 4.5:1 ở cả 14 màu, màu theo id, HC giữ tint dẫn xuất | `the_standard_tints_are_the_themes_avatar_tokens`, `badge_letters_are_white_and_read_at_four_and_a_half_to_one_on_their_tile`, `a_keyed_tint_follows_the_key_not_the_name`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` | pass | PASS (headless) | `evidence/demo-parity/` |
| Header chỉ còn Inspector (và số token đo được), ⌘K và Cài đặt vẫn mở được; rail có nút tìm | `t19_titlebar_actions_are_named_icon_buttons`, `t20_actions_and_breadcrumb_share_the_panel_header`, `t28_a_sidebar_folded_to_the_rail_has_no_find_row`, các test T22 (mọi lối vào Settings, Tab, Esc) | pass | PASS (headless) | |
| Số token ở header chỉ khi mọi run `Observed` và đã tải; không "$" | `lo17_measured_tokens_is_the_sum_only_when_every_run_observed`, `lo17_the_header_says_the_threads_tokens_only_when_they_were_measured` | pass | PASS (headless) | |
| Feed: nhãn nhóm, giờ ngắn một kiểu, hàng 32 pt cách 40, không dòng đếm, thanh Thread mới mỏng ở mép cột, trống một dòng mờ, lỗi là lỗi, nhãn đọc lại khi qua nửa đêm | `buckets_are_today_yesterday_then_older_by_the_readers_day`, `ago_reads_minutes_hours_days_then_the_date_in_one_short_style`, `a_heading_stands_over_the_first_row_of_each_group_only`, `lo17_feed_rows_are_32_tall_…`, `lo17_an_empty_feed_is_one_dim_line_…`, `lo17_the_groups_move_on_when_the_day_changes`, `feed_secondary_text_uses_…` | pass | PASS (headless) | |
| Mutation Lô 17.1 | `evidence/shell-native/scripts/mutate.py L17` (`L17/*`) | 13/14 đỏ | PASS (1 mutant phòng thủ không chứng minh được, xem README) | `evidence/demo-parity/mutation.log` |
| Ảnh trước | sau | demo, 1280×820, 1x và 2x, sáng và tối; reply giàu (markdown, khối code) | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen) | `evidence/demo-parity/{after,compare}/` |
| Màn thật, VoiceOver đọc hàng feed và nút rail mới, focus ring của hàng 32 pt cạnh hàng kế | thủ công | | **BLOCKED-USER** | |

## Lô 20: màn thread kiểu Slack (làn UI, nhánh `m2/composer-polish`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Tin của người dùng và của bot: cùng một hàng phẳng căn trái, avatar + tên + giờ, nội dung thẳng một cột, không nền, không viền; nhãn nhóm "Bạn, 09:00" / "Leader, 09:00" | `lo20_both_senders_are_flat_left_aligned_rows_with_an_avatar_a_name_and_a_time`, `t20_messages_and_composer_share_a_centred_reading_column`, `lo15_bot_reply_has_a_one_line_dim_header_aligned_meta_and_dim_tools`, test `labels` của `MessageBubble` | pass | PASS (headless, sáng và tối) | `evidence/slack-thread/` |
| Không khoảng trống giữa tên và nội dung của bot | `lo15_bot_reply_…` | pass | PASS (headless) | |
| Thread con là chip gọn, thẳng hàng với chữ, vẫn Tab stop/Enter/Space/bấm | `a_child_thread_chip_is_as_wide_as_its_content_and_lined_up_with_the_text`, `a_child_thread_in_a_chat_is_a_link_row_…` | pass | PASS (headless) | |
| Mutation Lô 20 | `evidence/shell-native/scripts/mutate.py L20` (`L20/*`) | 6/6 đỏ | PASS | `evidence/slack-thread/mutation.log` |
| Ảnh trước | sau | demo, 1280×820, 1x và 2x, sáng và tối | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen) | `evidence/slack-thread/{after,compare}/` |
| Màn thật, VoiceOver đọc hàng tin, nội dung giàu (markdown, khối code) | thủ công / kịch bản `demo` | | **BLOCKED-USER** / chưa kiểm | |

## Lô 19: theme OpenCode của Rune làm nền (spike, làn UI, nhánh `m2/composer-polish`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| Kit chuẩn là kit của theme (kiểu chữ, màu), kit HC vẫn dựng từ hạt giống; vòng focus của Emza trên kit | `kit_cache_is_per_scheme_and_contrast`, `the_type_scale_is_the_opencode_themes`, `the_kit_carries_emzas_focus_ring_colour` | pass | PASS (headless) | `evidence/opencode-theme/` |
| Palette chuẩn từ theme; màu chữ không đạt 4.5:1 dùng màu Emza cũ; mọi màu chữ ≥ 4.5:1 trên 4 lớp, kể cả `success` | `the_standard_palettes_come_from_the_opencode_theme_with_aa_fallbacks`, `all_text_tokens_meet_aa_on_all_layers`, `the_fallback_palettes_meet_aa_on_all_layers` | pass | PASS (headless) | |
| Font nạp qua `AppSpec` (Inter, IBM Plex Mono, 3 file) | `lo19_the_app_loads_the_themes_fonts` | pass | PASS (headless) | |
| Huy hiệu từ token `avatar-*`; màu theo id; HC giữ tint dẫn xuất ≥ 4.5:1 | `the_standard_tints_are_the_themes_avatar_tokens`, `the_themes_badge_letters_keep_three_to_one_on_their_tile`, `in_high_contrast_every_tint_…`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` | pass | PASS (headless) | |
| Chấm "Đã kết nối" là `success`, không phải accent | `lo19_the_connected_dot_is_the_success_colour` | pass | PASS (headless) | |
| Mutation Lô 19 | `evidence/shell-native/scripts/mutate.py L19` (`L19/*`) | 9/9 đỏ | PASS | `evidence/opencode-theme/mutation.log` |
| Ảnh trước | sau | demo, 1280×820, 1x và 2x, sáng và tối | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen); **chờ session cha duyệt** | `evidence/opencode-theme/{before,after,compare}/` |
| Màn 1x thật, VoiceOver, thời gian khung sau khi `Theme::kit()` hết cache | thủ công | | **BLOCKED-USER** / chưa đo | |

## Lô 16.1: nút "Thread mới" và composer (làn UI, nhánh `m2/composer-polish`, 2026-12-03)

| Item | Kỹ thuật | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| "Thread mới" nhẹ: icon + nhãn, không nền không viền ở trạng thái nghỉ, nền khi hover, cao 28, tên và tooltip ⌘N, vẫn mở dialog; "Thread con" cùng kiểu | `thread_moi_is_a_light_action_not_a_boxed_button` | pass | PASS (headless, sáng và tối) | `evidence/composer-polish/` |
| Một toolbar cho hai composer: cùng khoá, cùng thứ tự, cùng lề; Đính kèm disabled có lý do, ngoài Tab; ngữ cảnh chỉ ở thread; Gửi/Dừng cuối hàng | `the_feed_and_the_thread_composers_share_one_toolbar`, `lo16_the_thread_composer_toolbar_is_attach_context_then_the_action`, `lo16_the_composer_toolbar_has_attach_an_optional_context_and_the_action_last` (không có chữ mode/model/mức suy nghĩ) | pass | PASS (headless) | |
| Fill composer sáng neutral, tối giữ `layer_01` | `the_light_composer_is_neutral_white_and_the_dark_one_keeps_its_layer`, `the_light_field_is_the_windows_white_and_the_others_keep_their_layer` | pass | PASS (headless) | |
| Gửi tắt là ô mờ + mũi tên mờ, bật là accent (feed và thread) | `lo16_send_is_a_faint_tile_when_disabled_and_the_accent_when_enabled`, `the_quiet_send_is_a_faint_neutral_tile_with_a_faint_arrow`, `the_feed_send_is_faint_until_there_is_something_to_send`, `t20_composer_is_taller_…` | pass | PASS (headless) | |
| Mutation Lô 16.1 | `evidence/shell-native/scripts/mutate.py L16` (`L16/*`) | 8/8 đỏ | PASS | `evidence/composer-polish/mutation.log` |
| Ảnh trước | sau | demo, 1x và 2x, sáng và tối | `scripts/snap.sh`, `scripts/compare.py` | ảnh có | PASS (offscreen) | `evidence/composer-polish/{before,after,compare}/` |
| Màn 1x thật của owner; VoiceOver đọc nút "Thread mới" và Đính kèm | thủ công | | **BLOCKED-USER** | |
| Đính kèm thật (16.2) | | | **NOT DONE** (chờ owner chốt M2 hay M3; hợp đồng 12) | |

## Acceptance UI chạy được headless: T13, T14, T15 (làn UI; không ca nào đổi trạng thái tổng thành PASS)

| Ca | Trạng thái | Kỹ thuật / lý do | Evidence |
|---|---|---|---|
| T13 hộp thoại "Dừng rồi gửi" | PASS headless (fixture + mock daemon) | `t13_enter_while_running_…`, `t13_stop_then_send_…`, `t13_nothing_is_asked_…`, `t13_only_a_safe_end_…`, `t13_a_question_that_went_moot_…`, `t13_after_confirming_…`, `t13_the_dialog_is_a_real_modal`, `t13_the_question_does_not_outlive_the_thread`, `tests_composer::t13_stop_then_send_over_the_daemon_…`; 11 mutation | `evidence/T13-acceptance/` |
| T13 NFC khi gửi | PASS headless | `t13_the_sent_message_is_nfc` | |
| T13 S4-4 nửa đầu (đổi thread rồi quay lại, nháp còn) | PASS headless | `t13_the_draft_survives_…` (chỉ chứng minh không bị xoá; chat là một đối tượng) | |
| T13 S4-4 nửa sau (khởi động lại, nháp còn) | **NOT DONE** | nháp không lưu ra đĩa; cần quyết định nơi lưu | |
| T13 S4-3 (kéo thả file, dán ảnh, chip) | **NOT DONE** | đính kèm chưa làm (nút tắt kèm lý do) | |
| T14 S3-7 phần UI | PASS headless | `t14_s3_7_…` (mất link giữa lúc stream: banner, nháp còn, offline note) | |
| T14 S3-8 | **BLOCKED** | cần lịch sử/replay từ daemon (làn backend, T16c) | |
| T14 S3-10 | PASS headless | `t14_s3_10_…`, `s1_1_…`, `s3_10_two_thousand_…` | |
| T14 S3-11 | PASS test có sẵn; VoiceOver **BLOCKED-USER** | | |
| T14 S3-2 hiệu năng | **NOT RUN** | cần đo native (release, GPU, máy chuẩn) | |
| T15 mốc queued, full output | **NOT DONE** | cần event `queued` (đổi wire); full output do thiết kế cắt 64 KiB | |
| T20-FIX-F01 | FIXED | `t20_fix_f01_the_dock_rule_uses_the_real_rail_width` | |

## Làn backend (M2 run 1, 2026-12-02)

| Kịch bản | Lệnh / test | Kết quả mong đợi | Kết quả | Evidence |
|---|---|---|---|---|
| Tiến trình cháu của provider chết khi drop và khi timeout (T05-F01) | `cargo test -p emza-plugin-host --test descendants` | pass; đỏ khi bỏ `killpg` | PASS | `evidence/T05-F01-T08a/` |
| Peer khác uid bị đóng, daemon vẫn phục vụ (T08a) | `cargo test -p emza-transport --test uds a_peer_of_another_uid` | pass; đỏ khi bỏ kiểm | PASS macOS · Linux `SO_PEERCRED` **NOT RUN** | `evidence/T05-F01-T08a/` |
| Event sai (`seq` 0, giờ không có thật) không ra wire (T02-F02) | `… an_event_that_fails_validation_is_never_sent` | pass; đỏ khi bỏ | PASS | `evidence/T02-F02/` |
| DB 0600 / thư mục 0700 / wal-shm / symlink (T03-F01) | `cargo test -p emza-storage --test store private_files` | pass; đỏ khi bỏ | PASS | `evidence/T03-F01/` |
| Migration v2: cài mới, nâng v1, rollback v2→v1, bước lỗi giữ v1, sao lưu/khôi phục, dòng cũ không có text | `cargo test -p emza-storage` | pass | PASS | `evidence/T16c-backend/` |
| `create_run` + message trong một transaction; thứ tự ổn định cùng ms và khi đồng hồ lùi; truy vấn trong phạm vi thread; EXPLAIN dùng index | `cargo test -p emza-storage --test history` | pass | PASS | như trên |
| Quét `lost` suy từ log, không ghi event, idempotent; khóa một daemon một DB | storage `history` + `emza-server` (`wiring::tests::t16c`, `tests/db_lock.rs`) | pass; daemon thứ hai exit 75, run của A không đổi | PASS | như trên |
| `thread.history`: frame ≤ 64 KiB với text 40 KiB, nối trang đủ, giới hạn 20/50/1, lỗi, log không lộ text | `cargo test -p emza-transport --test uds history` | pass | PASS | như trên |
| Run `lost`: replay hết event rồi nhận error reply, không có event cuối; run xong/đã bắt kịp thì không poll mãi; lỗi tạm giữ subscription | `… uds` (3 test) | pass | PASS | như trên |
| Client: lỗi đến sau ack → `RunLost`; subscribe lúc reconnect cũng vậy; run xong không resubscribe | `cargo test -p emza-client --test client` | pass | PASS | như trên |
| UI mở lại: câu hỏi + trạng thái cuối đúng, `lost` không thành hoàn tất, replay có giới hạn, id duy nhất, Retry tắt khi không có text, debounce, reconnect chỉ thêm run mới, daemon cũ/im lặng không lặp, watchdog | `cargo test -p emza-desktop tests_t16c` | pass (14) | PASS | `counts.log`, `mutation.log` |
| Thật: đóng UI, mở lại với daemon thật (usage, no_usage, slow) | `scripts/dev-desktop.sh --check` | exit 0 | PASS | `dev-desktop-check.log` |
| Thật: kill -9 daemon giữa run → khởi động lại: run `lost`, không event cuối, `thread.history` khớp; SIGTERM → completed + đủ text và số event | `scripts/e2e-slice.sh --real` | exit 0 | PASS | `e2e-slice.log` |
| Cửa sổ macOS thật: đóng/mở app, VoiceOver đọc trạng thái | tay | | BLOCKED-USER | |

## Phân trang `thread.list` (hợp đồng chốt 9, 2026-12-02)

| Kịch bản | Lệnh / test | Kết quả mong đợi | Kết quả | Evidence |
|---|---|---|---|---|
| Gộp các trang bằng đúng thứ tự không phân trang, với limit 1, 2, 3, 7, 50, 255, có và không lọc group | `cargo test -p emza-storage --test thread_page pages_concatenate_to_the_whole_order_for_every_limit` | pass | PASS | `test-paging.log` |
| TL nhau ở từng cấp: activity, gốc trước con, rồi id | `… thread_page ties_are_ordered_activity_then_root_before_child_then_id` (limit 1..8) | pass | PASS | như trên |
| Cha luôn trước con trong thứ tự và ở cùng trang hoặc trang trước | `… thread_page a_parent_is_never_after_its_child_in_the_order_or_on_a_later_page`; daemon: `cargo test -p emza-server pages_of_any_size_concatenate_to_the_same_order_with_parents_first` | pass | PASS | như trên |
| `more` đúng ở biên trang; thread mới không làm lệch trang sau; thread nhảy lên trong lúc lấy trang chỉ có thể bị bỏ sót, không lặp | `… thread_page more_is_exact_at_the_page_boundary`, `a_new_thread_does_not_shift_the_pages_that_follow`, `a_thread_that_moves_while_paging_is_missed_at_worst_never_listed_twice` | pass | PASS | như trên |
| Hơn 256 thread không còn là lỗi: 300 thread ra 2 trang (mặc định) và 3 trang (limit 100), không lặp | `cargo test -p emza-server more_than_256_threads_page_instead_of_failing`; thật: `scripts/e2e-slice.sh --real` mục `[paging]` | pass; exit 0 | PASS | `test-paging.log`, `e2e-slice.log` |
| Khung ≤ 64 KiB: tiêu đề 512 ký tự điều khiển (6 byte mỗi ký tự khi escape), 100 thread nhiều trang qua socket; cắt theo byte và cursor chỉ thread cuối còn lại; một thread không vừa là lỗi `internal`, không cắt tiêu đề | `cargo test -p emza-transport` (`server::paging::tests::*` (tên cũ `server::thread_list`, đổi ở hợp đồng 10), `uds list_pages_follow_the_frame_budget_and_cover_every_thread_once`) | pass | PASS | như trên |
| `limit`: mặc định 256, sàn 1, trần 256 | `cargo test -p emza-transport --test uds list_limit_defaults_to_the_old_ceiling_and_is_capped` | pass | PASS | như trên |
| Tương thích: frame trang đầu giống từng byte frame client cũ; client cũ đọc ack mới và bỏ qua `next_before`; client mới đọc ack cũ là một trang; daemon cũ quá 256 là error reply, không lặp | `cargo test -p emza-protocol --test fixtures paged_thread_list`; `cargo test -p emza-client` (`uds a_list_page_is_sent…`, `thread_pager`) | pass | PASS | như trên |
| Lỗi cursor: sai dạng, số viết lệch, loại lạ, id sai, thread không có, group khác, sai loại gốc/con: **cùng một** `invalid_request` "invalid cursor" (so từng byte) | `cargo test -p emza-server every_bad_cursor_is_byte_identical`, `wiring::thread_cursor`; storage `every_bad_cursor_is_the_same_error_with_the_same_message`; transport `a_bad_cursor_is_an_invalid_request_and_the_connection_stays_up` | pass | PASS | như trên |
| `ThreadPager` không lặp vô hạn: trang rỗng còn cursor, cursor lặp, quá 100 trang | `cargo test -p emza-client --test thread_pager` | pass | PASS | như trên |
| Đột biến: 20 đột biến ở protocol, storage, transport, server, client (19 sửa một chỗ, 1 sửa hai chỗ là gỡ cả hai chốt ngân sách khung) đều đỏ | `docs/delivery/runs/M2/evidence/thread-list-paging/mutation.sh` | killed=20 survived=0 | PASS | `mutation.log` |
| Kế hoạch truy vấn và thời gian một trang với 20 000 thread | `cargo test -p emza-storage --test thread_page --release -- --ignored --nocapture` | ghi lại số đo, không có ngưỡng | ĐO | `measure.log` |
| Thật: sidebar desktop nạp nhiều trang | chưa làm (sau khi gộp `m2/threads`) | | NOT RUN | |


## Group feed (hợp đồng chốt 10, 2026-12-02)

| Kịch bản | Lệnh / test | Kết quả mong đợi | Kết quả | Evidence |
|---|---|---|---|---|
| Wire cộng thêm: frame cũ không đổi; client cũ đọc ack mới; client mới đọc ack cũ không có `list_kind`; `kind` lạ thành `Unknown` | `cargo test -p emza-protocol --test fixtures group_feed` | pass | PASS | `test-feed.log` |
| Group xếp theo hoạt động rồi id; đếm thread gốc; tiêu đề xem trước; hoạt động của con kéo cha lên; group chưa có thread dùng giờ tạo | `cargo test -p emza-storage --test feed groups_are_listed…`, `a_childs_activity_lifts…` | pass | PASS | như trên |
| Dev-7 group và trang feed gộp lại bằng đúng thứ tự không phân trang với limit 1, 2, 3, 7, 50, 255; `more` đúng ở biên; thread/group mới không làm lệch trang sau; group nhảy lên chỉ có thể bị bỏ sót | `… feed group_pages_…`, `feed_pages_…`, `…more_is_exact…`, `a_group_that_moves…`, `a_new_thread_does_not_shift…`, `a_busy_group_pages…` | pass | PASS | như trên |
| Feed: gốc của group / con của cha, mới tạo trước, id giảm dần khi hòa; thống kê (số run, số con, trạng thái run mới nhất) | `… feed roots_are_newest…`, `children_are_of_their_parent_only…`, `cards_carry_run_count…` | pass | PASS | như trên |
| Một câu cho mọi scope sai và một câu cho mọi cursor sai (storage: `E_INVALID_SCOPE`/`E_INVALID_CURSOR`; daemon: so từng byte) | `… feed every_wrong_scope…`, `every_bad_feed_cursor…`, `a_bad_group_cursor…`; `cargo test -p emza-server feed every_wrong_scope…`, `every_bad_group_cursor…` | pass | PASS | như trên |
| `group.create`: id hợp lệ, tiêu đề NFC (nhập NFD), giới hạn byte tính theo NFC, mọi từ chối cùng một câu, tiêu đề trùng được | `cargo test -p emza-server a_group_is_made…`, `every_refused_title…` | pass | PASS | như trên |
| Tổ hợp `thread.list` sai (kind lạ, thiếu/thừa id, group/cha lạ, cha là con, group khác) cùng một câu từng byte; cursor sai là câu khác | `cargo test -p emza-transport --test uds every_wrong_thread_list_combination…` | pass | PASS | như trên |
| Khung ≤ 64 KiB cho `group.list` (~6 KiB một group) và feed (~3 KiB một thread) qua socket thật; `limit` mặc định 100 / 50, sàn 1, trần 256 | `… uds group_list_pages_follow…`, `feed_pages_follow…`, `group_list_limit_defaults…`; `server::paging::tests::*` | pass | PASS | như trên |
| `group.create` lỗi thân vs lệnh lạ: "malformed group command" khác "unknown command type"; backend không phục vụ thì trả như daemon cũ | `… uds group_create_returns_the_group…`, `a_backend_that_does_not_serve_groups…` | pass | PASS | như trên |
| Client: daemon cũ → `unsupported` (group.list, group.create, ack không có `list_kind`, ack khác loại); từ chối nội dung giữ `invalid_request`; hàng đợi bị chặn và xóa khi rớt link | `cargo test -p emza-client --test groups` | pass | PASS | như trên |
| `GroupPager`/`ThreadPager` không lặp vô hạn | `cargo test -p emza-client --test thread_pager` | pass | PASS | như trên |
| Thật: group.create NFC, group.list từng trang, roots hai trang, children, không lặp | `scripts/e2e-slice.sh --real` mục `[feed]` | exit 0 | PASS | `e2e-slice.log` |
| Tiêu đề thread cũng NFC ở daemon (NFD vào, NFC ra, giới hạn byte tính sau NFC) | `cargo test -p emza-server a_thread_title_is_stored_in_nfc…` | pass | PASS | như trên |
| Đột biến: 38 sửa ở protocol, storage, transport, server, client đều đỏ (cộng 20 của hợp đồng 9, mẫu đã chỉnh theo mã mới, vẫn 20/20) | `evidence/group-feed-wire/mutation.sh` | killed=38 survived=0 | PASS | `mutation.log` |
| Số đo 20 000 thread: group.list, roots 20 000 gốc, children 5 000 con | `cargo test -p emza-storage --test feed --release -- --ignored --nocapture` | ghi số; ngưỡng 10 ms đặt trước | ĐO | `measure.log` |
| Thật: UI feed/sidebar bằng group.list | làn UI (m2-impl) | | NOT RUN (làn khác) | |

## Project (hợp đồng chốt 11, 2026-12-03)

| Kịch bản | Lệnh / test | Kết quả mong đợi | Kết quả | Evidence |
|---|---|---|---|---|
| Wire cộng thêm: frame cũ không đổi; client cũ đọc ack mới; ack cũ không có `project_id`; ba câu lỗi khác nhau | `cargo test -p emza-protocol --test fixtures project_wire` | pass | PASS | `test-project.log` |
| Bộ chạy migration: bước dựng lại bảng chạy với khóa ngoại tắt và bật lại sau thành công, sau bước hỏng, sau bước để lại hàng treo (không commit); không có cờ thì chính SQL đó hỏng | `cargo test -p emza-storage --lib migrations` (6 test) | pass | PASS | như trên |
| Nâng v3 có đủ dữ liệu lên v4: group vào project mặc định, thời gian lấy từ dữ liệu, thread/con/message/run/trigger còn, `foreign_key_check` rỗng; `grp.project_id` NOT NULL có khóa ngoại và khóa ngoại được thực thi; DB rỗng đóng dấu bằng đồng hồ một lần; lùi v4 → v3 → v4 | `cargo test -p emza-storage --test projects` (4 test đầu) | pass | PASS | như trên |
| Project xếp theo hoạt động rồi id; đếm group; hoạt động theo mọi ghi vào thread và tạo group; thuộc tính sau 500 thao tác ngẫu nhiên; phân trang với limit 1, 2, 3, 6, 7; cursor theo vị trí | `… projects projects_are_listed…`, `a_projects_activity_follows…`, `a_projects_stored_activity_equals…`, `project_pages_concatenate…` | pass | PASS | như trên |
| Group theo project: danh sách riêng, cursor chỉ dùng được trong project của nó, project lạ là lỗi phạm vi, group không nêu project vào project mặc định | `… projects groups_are_listed_per_project…`, `a_group_made_without_a_project…`; daemon: `cargo test -p emza-server projects` | pass | PASS | như trên |
| `project.create`: id `p-<32 hex>`, NFC, giới hạn byte sau NFC, một câu lỗi; tiêu đề trùng được | `cargo test -p emza-server a_project_is_made…`, `every_refused_project_title…` | pass | PASS | như trên |
| `project.rename`: đổi tên project mặc định (NFC), không đổi hoạt động/thứ tự/số group, lưu xuống đĩa; project kiểm trước tiêu đề; hai câu lỗi, không có câu thứ ba | storage `… projects renaming_a_project…`, `a_rename_names_a_project_first…`; `cargo test -p emza-server projects` (`renaming_the_default_project…`, `every_refused_rename…`); `cargo test -p emza-transport --test uds project_rename…`; `cargo test -p emza-client --test projects rename`; `cargo test -p emza-protocol --test fixtures project_wire` | pass | PASS | `test-project.log` |
| Daemon gặp DB do bản mới hơn tạo (`user_version` 99): một câu cố định (nguyên nhân + cách xử lý, không đường dẫn/mã/SQL), thoát 78, không bind socket, file không đổi byte. Trước khi sửa: `internal error`, thoát 70 (đo) | `cargo test -p emza-server a_database_from_a_newer` (binary `emza-server` thật + mức `open_locked`) | pass | PASS | `test-project.log` |
| Một câu cho project sai ở từng lệnh và một câu cho mọi cursor sai (so từng byte) | `cargo test -p emza-server a_project_that_is_not_one…` | pass | PASS | như trên |
| Qua socket thật: khung ≤ 64 KiB với 80 project tiêu đề nặng; limit 100/1/7/256; echo `project_id` ở `group.list`/`group.create`; `project.create` lỗi thân vs lệnh lạ | `cargo test -p emza-transport --test uds project_` , `group_calls_name_a_project…` | pass | PASS | như trên |
| Client: daemon cũ → `unsupported` (project.*, ack không echo đúng project, rỗng cũng vậy, project khác); từ chối nội dung giữ `invalid_request`; dạng mặc định không bị kiểm; hàng đợi xóa khi rớt link | `cargo test -p emza-client --test projects` | pass | PASS | như trên |
| `ProjectPager` không lặp vô hạn | `cargo test -p emza-client --test thread_pager project_` | pass | PASS | như trên |
| Thật: project mặc định, `project.create` và `project.rename` NFC, group theo project, thứ tự hoạt động, một câu lỗi | `scripts/e2e-slice.sh --real` mục `[project]` | exit 0 | PASS | `e2e-slice.log` |
| Đột biến (55 của hợp đồng 11, gồm 18 cho `project.rename` và DB mới hơn; hợp đồng 10: 37, đã gộp hai đột biến NFC thành một khi `clean_title` dùng chung; hợp đồng 9: 20) | `evidence/project-wire/mutation.sh` (và hai script kia, mẫu đã chỉnh theo mã mới) | survived=0 | PASS (55/55, 37/37, 20/20 ở `491411d`) | `mutation.log` |
| Feed dùng index từng phần, không `TEMP B-TREE`, trang sau cursor là khoảng của index | `cargo test -p emza-storage --test feed the_feeds_use_their_partial_indexes_and_never_sort_a_group` | pass | PASS | `test-project.log` |
| Số đo: `project.list`, `group.list` theo project; hình dạng hợp đồng 10 trước và sau hai index (ngưỡng 10 ms vượt khi máy tải, nên có index) | `cargo test -p emza-storage --test projects --release -- --ignored --nocapture` (và `--test feed`) | ghi số; ngưỡng 10 ms đặt trước | ĐO: trước 26 đến 31 ms một trang khi tải, sau 0,21 ms | `measure.log`, `measure-contract-10-before-index.log`, `measure-contract-10.log` |
| Thật: bộ chuyển project ở UI | làn UI (Lô 14.2) | `scripts/dev-desktop.sh --check`: pha tạo dự án, tạo group trong đó, quay lại dự án mặc định | PASS | `evidence/project-ui/dev-desktop-check.log` |

## Đính kèm thật và kịch bản mock `demo` (hợp đồng chốt 12 và Lô 17.2, 2026-12-03)

| Kịch bản | Lệnh / test | Kết quả mong đợi | Kết quả | Evidence |
|---|---|---|---|---|
| `demo`: ba lượt khác nhau rồi lặp, Markdown đủ loại, công cụ; sáu kịch bản cũ không đổi; `dev-desktop.sh` không `--check` dùng `demo` | `cargo test -p emza-providers-mock`; `scripts/e2e-slice.sh --real` mục `[demo]` | pass | PASS | `test-attachments.log`, `e2e-slice.log` |
| Wire đính kèm: năm lệnh, `attachment_ids` (rỗng không có khóa), echo, lịch sử, năng lực ba trạng thái, mười ba câu lỗi, khúc 32 KiB vừa khung | `cargo test -p emza-protocol` (`attachments_wire`, `attachment::tests`) | pass | PASS | `test-attachments.log` |
| Trần 16 file: ack, trang lịch sử, dòng khởi động provider ở ca xấu nhất đều vừa 64 KiB | `…fixtures the_worst_case…`; `-p emza-transport history`; `-p emza-plugin-host the_start_line…` | pass | PASS (13 195 / 62 598 / 62 233 byte) | `measure.log` |
| Transport một mình chặn khúc rỗng, quá cỡ, sai base64 | `cargo test -p emza-transport --test uds the_transport_alone…`, `every_way_an_upload_can_be_wrong…` | pass | PASS | `test-attachments.log` |
| Client: cửa sổ 8 khúc, hash dần, link rớt, daemon nói dối, hủy, echo, daemon cũ → `unsupported` | `cargo test -p emza-client --test attachments` | pass | PASS (18) | như trên |
| Ngân sách gửi chung: mười file một lúc, daemon chậm, link không rớt | `cargo test -p emza-tests-harness --test attachments_uds` | pass | PASS (đỉnh 630 036 byte chưa ack) | `measure.log` |
| Schema v5, `CHECK`, lùi v5 → v4; gắn cùng giao dịch với run; tuổi; hết hạn | `cargo test -p emza-storage --test attachments` | pass | PASS (7) | `test-attachments.log` |
| Kho file: offset, kích thước, hash, rename, 0700/0600, dedupe, dọn, đọc theo khúc, tên không là đường dẫn | `cargo test -p emza-storage --test blobs` | pass | PASS (10) | như trên |
| Runtime: gắn cùng run, từ chối khi provider nói không, nguồn byte | `cargo test -p emza-runtime` | pass | PASS | như trên |
| Host chỉ phục vụ file của tin; đọc có trần 32 KiB; provider nói không bị từ chối; 20 MiB đọc không tốn một lần thăm mỗi khúc | `cargo test -p emza-plugin-host --test mock_provider attachments` | pass | PASS (0,89 đến 0,92 giây cho 20 MiB) | `measure.log` |
| Mock đọc theo khúc, báo tên/size/sha8, báo lệch và không đọc được | `cargo test -p emza-providers-mock` | pass | PASS | `test-attachments.log` |
| Daemon: giới hạn, tên sạch (NFC, đường dẫn, bidi), kiểu, env sai thì thoát 78, khởi động lại dọn phiên và blob mồ côi, hết hạn, mỗi DB một thư mục, lịch sử | `cargo test -p emza-server attachments`; `--test db_lock` | pass | PASS | như trên |
| Thật qua UDS có khởi động lại; log daemon không có nội dung file hay tên file | `scripts/e2e-slice.sh --real` mục `[attachments]` | exit 0 | PASS | `e2e-slice.log` |
| Đột biến (65 mới; 55, 37, 20 của ba hợp đồng trước) | `evidence/attachments-wire/mutation.sh` (và ba script kia) | survived=0 | PASS (65/65, 55/55, 37/37, 20/20 ở `6016f55`) | `mutation.log` |
| Số đo: 20 MiB lên (103 đến 111 khung hình ở 60 Hz), mười file một lúc, 20 MiB qua host và qua daemon | các lệnh trong `measure.log` | ghi số | ĐO | `measure.log` |
| Thật: nút Đính kèm, kéo thả, dán ảnh, chip, Gửi chờ tải xong | làn UI (Lô 18.2) | | NOT RUN (làn khác) | |

