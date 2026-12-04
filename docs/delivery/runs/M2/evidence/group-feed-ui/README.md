# Lô 12: bố cục group feed (làn UI, nhánh `m2/feed`)

**Kết quả: SUBMITTED, chưa DONE.** Giao diện, điều hướng và luồng tạo thread xong, có test headless và đã chạy với daemon thật hợp đồng 10 (`--check` 3/3, e2e `--real`) sau khi gộp `m2/integration`. Chưa kiểm trên cửa sổ macOS thật, VoiceOver, A-IME (BLOCKED-USER). Thiết kế và quyết định: [design.md](design.md).

Nhánh `m2/feed` cắt từ `m2/integration` `8586f27`; không push, không merge vào nhánh chung. Commit không có trailer.

| Commit | Nội dung |
|---|---|
| `de1592d` | Cutover: sidebar group, feed, màn hình thread, điều hướng, tạo thread/group/thread con, Live v3, palette theo group; test cũ của sidebar bỏ hoặc chuyển |
| `2fe6167` | Sửa theo review (7 lỗi chặn) và test mới cho feed, điều hướng, luồng live |
| `78c7d0d` | Test một điểm Tab của danh sách group, tìm kiếm NFC; mutation entries; snap; thiết kế |
| `b87070d` | Gộp `m2/integration` `c181870` (daemon hợp đồng 10), không xung đột |
| `88d8ca8` | Test daemon thật theo luồng mới, log `--check` / e2e / release |
| `294e60d` | Tài liệu: README, review, break-task, test-checklist, STATUS, gap audit |
| `08c3750` | Câu tiếng Việt cho ba lỗi `invalid_request` của hợp đồng 10; `--check` có thread con |
| `2a58fd4` | Sửa 9 lỗi của review độc lập (xem dưới), 9 mutation mới |

## Việc đã làm so với hợp đồng

| Yêu cầu Lô 12 | Trạng thái | Test |
|---|---|---|
| Sidebar liệt kê group (icon, tên, xem trước, giờ, chấm), "Group mới", Inbox/My Work/Calendar tắt, không `Tree`/fold | Xong | `workspace::tests_screens::the_sidebar_lists_groups…`, `a_group_with_news_shows_a_dot…`, `inbox_my_work_and_calendar_stay_inert…`, `a_long_unicode_group_title…`, `a_thousand_groups…`, `shell::tests_t23::t23_group_dialog_*` |
| Feed: thẻ cũ trên mới dưới, dính đáy, cuộn lên nạp trang cũ (kiểu T16c) | Xong | `the_feed_stacks_cards…`, `chat::tests_feed::scrolling_the_feed_to_the_top_loads_the_older_page_once_in_order` |
| Thẻ: tiêu đề, giờ tạo, "N reply", "N thread con", "Reply cuối …", "đang trả lời" | Xong | `the_feed_stacks_cards…` (tên truy cập), `workspace::tests_state::a_run_started_counts_a_reply…` |
| Composer của feed: `thread.create` (tiêu đề = dòng đầu, NFC, ≤512 B) rồi `run.start` cả tin; thẻ ở cuối, không tự mở | Xong | `chat::tests_feed::the_composer_makes_a_thread_titled_by_the_first_line_and_starts_the_run`, `workspace::title::tests` |
| "Thread mới": Dialog điền sẵn `dd-mm-yyyy` | Xong | `shell::tests_t23::t23_thread_dialog_starts_with_today_selected…` |
| Màn hình thread: breadcrumb, quay lại (nút, Esc, ⌘[) giữ vị trí cuộn | Xong (headless) | `a_card_opens_its_thread_and_back_returns_to_the_feed_by_button_esc_and_cmd_bracket`, `back_restores_the_scroll_of_the_feed_…`, `chat::tests_t16c::lo12_back_from_a_child_thread_restores_the_transcript_scroll` |
| Chat xen thẻ thread con theo giờ tạo (chỉ thread gốc; nạp mọi trang con, trần 20) | Xong | `chat::rows::tests` (8), `chat::tests_t16c::lo12_*` (4) |
| "+ Thread con" (Dialog, tiêu đề bắt buộc, thẻ ở cuối, không mở) | Xong | `chat::tests_feed::a_thread_made_by_the_composer_shows_the_child_threads_made_in_it`, `t23_child_dialog_needs_a_title…` |
| Bàn phím: feed là một danh sách (↑/↓/Home/End/Enter), Tab sidebar → feed/thread → composer, thẻ có tên đủ | Xong | `the_feed_is_one_list_arrows_move_the_card_and_enter_opens_it`, `child_cards_among_the_messages_are_reachable…`, `shell::tests_t19::t19_tab_order_…` |
| Daemon cũ: câu `unsupported` rõ, không phải RuntimeDown | Xong | `chat::tests_feed::an_old_daemon_*`, `a_roots_list_without_its_echo_*`, `a_refused_roots_list_*` (dùng câu trả lời thật của dây) |

## Đã lấy từ `m2/threads` `887b0d6`

Lấy (viết lại cho mô hình group/feed, không `git cherry-pick`):

- `today()` bằng `jiff` (`workspace/today.rs`) và phụ thuộc `jiff` `=1.0.3` + dòng `allow jiff: desktop` trong `docs/architecture/dependency-graph.md` (áp bằng `git apply`).
- Ba lỗi High của dialog (review pha 2): nhóm của thread con lấy từ **thread cha**; ack trễ vẫn thêm thread (thêm: không đóng dialog mới, không xoá nháp, không chuyển màn hình; xem phiếu `ticket` trong design.md 5b); chặn submit trùng khi đang chờ; giới hạn tiêu đề theo byte của daemon (512) + grapheme (200) + NFC; báo rõ daemon cũ tạo thread gốc nhầm (`OLD_DAEMON_CHILD`) và nạp lại feed.
- `safe_error` cho `unsupported` (viết lại ở `safe_error.rs`); lỗi `thread.list` không thành RuntimeDown.
- Ý tưởng một chat mỗi thread, chat thread đã rời đậu ở `Live::parked` (đổi khoá sang id daemon).

Không lấy: `Tree`/`TreeModel` và trạng thái gập, GAP-15/16 (bỏ theo hợp đồng), `closed.rs`, đổi tên/lưu trữ/ghim thread, tạo thread trong sidebar.

## Test cũ bị bỏ (và vì sao)

Bỏ cùng mã nó phủ (sidebar dạng cây theo thread):

- `tests_t23`: `t23_rename_dialog_saves_with_enter…`, `t23_every_way_out_closes_the_rename_dialog…`, `t23_right_click_opens_the_kit_context_menu`, `t23_menu_pin_and_rename`, `t23_archive_dialog_uses_the_destructive_preset` (không còn đổi tên/ghim/lưu trữ/menu thread), `t23_a_new_group_in_a_long_list_still_takes_focus` (tiêu điểm vào header nhóm trong cây ảo; thay bằng `a_thousand_groups…`).
- `tests_t25`: `t25_menu_key_and_shift_f10_open_the_thread_menu_below_the_row`, `t25_every_thread_row_offers_the_show_context_menu_action`. `tests_t20`: `t20_thread_meta_rests_hidden_unless_selected_or_hovered`.
- `slice_tests`: `s2_1`…`s2_6`, `s2_searches_vietnamese_japanese_and_cmd_n_creates_thread`, `s2_load_error_retries_without_resetting_selection`, `s2_creates_group_and_opens_a_new_thread_in_it` (trạng thái thread trong sidebar, đánh dấu đọc, gập nhóm, đổi tên). Phần còn đúng của chúng được chuyển: s2_4 (tên dài cắt trong hàng), s2_5 (1000 hàng), s2_6 (hàng cá nhân vô hiệu, Tab bỏ qua) → `workspace::tests_screens`; tìm Việt/Nhật → `shell::tests_t25`.
- `sidebar/state.rs` (6 test đơn vị): giới hạn tiêu đề → `workspace::title::tests`; `search_matches_across_nfc_and_nfd` → `workspace::tests_state`; `threads_in_order…`, `rename…` bỏ.
- `chat::tests_t16c::holding_an_arrow_key_sends_nothing_until_the_selection_rests` (chống rung khi giữ ↓ chọn thread) → `holding_an_arrow_key_on_the_feed_sends_nothing`: mở thread nay là hành động rõ (Enter/click) nên debounce của T16c không còn đối tượng.

Chuyển (đổi đối tượng, giữ ý): T19/T21/T28 (palette chuyển thread → group), T22 (Settings), T25 (drawer, tìm kiếm, Esc), T20, `tests_lights`, `tests_t25_requests`, T13 (nháp giữ khi rời thread).

## Review độc lập (opus, chỉ đọc) và cách xử lý

Hai lượt: (1) advisor sau cutover, 11 mục (7 chặn), đã sửa ở `2fe6167` (bảng ở `review.md`); (2) một reviewer opus chỉ đọc trên toàn bộ diff `8586f27..HEAD`, 9 lỗi thật, không lỗi panic/lộ chuỗi dây, đã sửa ở `2a58fd4`:

| # | Mức | Lỗi | Sửa / test / mutation |
|---|---|---|---|
| 1 | Trung bình | Ack giải mã xong trước khi link rớt bị bỏ (`notices` xoá `pending` trước `take_replies`): mất `thread.create`, `run.start` chưa gắn id (rồi run bị chèn hai lần), tin composer không gửi | Đọc trả lời trước khi xử lý rớt link · `an_answer_that_came_just_before_the_link_dropped_is_not_thrown_away` · `L12/replies-before-notices` |
| 2 | Trung bình | Nạp lại trang con mới nhất chèn **trước** (phá thứ tự hàng) | `apply_children(.., Page)`: `Newest` thêm ở cuối · `a_refreshed_newest_page_of_children_…` · `L12/children-refresh-order` |
| 3 | Trung bình | Thẻ con tạo sau tin vừa gửi lại đứng trước tin đó (run trong phiên không có giờ) | Đóng dấu giờ ack cho run trong phiên · `a_child_made_after_a_message_sent_here_stands_after_it` · `L12/stamp-session-run` |
| 4 | Thấp-trung | Dialog và composer chung một khe `request`, bị xoá nhau → composer "đang tạo" mãi | Hai khe, `requests()` lặp · `a_dialog_and_the_composer_asking_in_one_poll_…` · `L12/request-slots` |
| 5 | Thấp-trung | Trang cũ trả lời thiếu `threads`: cả feed thành lỗi, hỏi lại mỗi 33 ms | Giữ thẻ, tắt `older_wanted` · `an_older_page_answered_without_threads_…` · `L12/older-without-threads` |
| 6 | Thấp-trung | Danh sách lỗi không bao giờ hỏi lại; nạp lại bị từ chối giấu hết thẻ cũ | Giữ dữ liệu + dòng `feed-note`; hỏi lại khi link về / mở lại group / "Thử lại" · `a_refused_refresh_keeps_the_cards_…` · `L12/refresh-keeps-cards`, `L12/failed-feed-retry` |
| 7 | Thấp | Request danh sách không có timeout riêng | **Chưa sửa**, ghi nhận (L12-F06) |
| 8 | Thấp | ⌘N thay dialog đang mở, mất chữ đã gõ | `new_thread` không làm gì khi có dialog · `cmd_n_does_not_replace_a_dialog_that_is_open` · `L12/cmd-n-over-dialog` |
| 9 | Thấp (UX) | Bước breadcrumb là đường quay lại rơi xuống đáy thay vì vị trí cũ; nghi ngờ `restore` | `go_to` trả `Scroll` của khung · `a_breadcrumb_step_that_is_a_way_back_restores_…` · `L12/crumb-scroll`. Nghi ngờ thứ tự `restore`/`sync_shown`: đã có test chấp nhận (`lo12_back_from_a_child_thread_restores_the_transcript_scroll`, thẻ lệch ≤ 40 điểm) |

Reviewer cũng xác nhận ổn: logic `ticket`, khoá hàng `row-card-*`, băm `virtual_rows_version`, không panic, không lộ chuỗi dây.

## Lệnh và kết quả

Điền sau khi chạy xong; xem các log cùng thư mục. Gate không chạy được hoặc bỏ qua thì ghi "không chạy", không ghi PASS.

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `EMZA_CI_DENY=0 scripts/ci-local.sh` (HEAD `2a58fd4`, đã gộp daemon) | 0 | **687 pass, 0 fail, 3 ignored**; fmt, check, clippy `-D warnings`, test, doctest, architecture + self-test, kit-guard + self-test, graph + self-test PASS; **cargo-deny SKIPPED** (cần mạng, `EMZA_CI_DENY=0` theo hợp đồng, không ghi PASS) | [ci-local-head.log](ci-local-head.log); [ci-local.log](ci-local.log) là lần chạy trước khi gộp daemon (645 pass) |
| `cargo test -p emza-desktop` (HEAD) | 0 | 321 pass, 0 fail, 1 ignored (test daemon thật, chạy bởi `--check`) | |
| `cargo clippy -p emza-desktop --all-targets -- -D warnings` (debug và `--release`) | 0 | sạch | |
| `cargo xtask check-ui-kit` | 0 | "55 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | |
| `cargo run -p xtask -- check-architecture` | 0 | 16 crate, 24 cạnh trong | |
| `scripts/dev-desktop.sh --check` (HEAD, daemon hợp đồng 10 sau khi gộp `m2/integration` `c181870`) | 0 | 3/3 kịch bản (usage, no_usage, slow): "Group mới", composer của feed tạo thread + run, mở thẻ, **"+ Thread con" trên daemon thật**, replay và thẻ con lấy lại từ `thread.list kind=children` khi mở lại | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | PASS (real daemon) | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | | [release-check.log](release-check.log) |
| `mutate.py` (52 mutation: 37 `L12/*`, 15 của sidebar cũ chuyển sang sidebar group) | 0 | **52/52 đỏ** (43 ở lần 1-2, 9 mutation của review độc lập ở lần 3). Lần đầu 3 mutation lộ lỗ hổng, đã sửa: `T25/sync-prefs` (neo cũ không khớp), `T25/group-cursor` (thêm `the_group_list_is_one_tab_stop_on_the_current_row`), `L12/open-marks-seen` (bộ lọc test sai, đổi sang `news_in_a_group_not_open_is_unread…`). Chạy trong worktree riêng (`git worktree`, chung `CARGO_TARGET_DIR`; sau đó `touch` nguồn để cargo không dùng artifact đột biến) | [mutation.log](mutation.log) |
| `scripts/snap.sh` (thư mục `scripts/` của evidence này) | 0 | 14 snap exit 0 (feed, thread × dark/light/HC; 4 dialog; 420 hẹp; palette; drawer) | [snap-commands.log](snap-commands.log), `snaps/` |

Sửa test để chạy với daemon thật (không đổi hành vi app): kịch bản `slow` của `tests_live_daemon.rs` huỷ câu hỏi "Dừng rồi gửi" trước khi bấm Dừng, vì run bắt đầu từ composer của feed nên lúc bấm Enter daemon đã báo hỗ trợ dừng (trước đây Enter diễn ra ngay sau khi gửi).

## Rủi ro và việc để lại

- Các test live chạy trên `Mock` dựng theo câu trả lời thật của dây (kể cả câu daemon cũ); phần daemon thật chỉ phủ bằng `--check` (một group, một thread, vài run), chưa có kịch bản nhiều trang (thread/group > 50) trên daemon thật ở phía desktop.
- Dấu chưa đọc không lưu qua phiên (`seen_at` lấy từ lần `group.list` đầu).
- Trần `MAX_PAGES = 20` trang con/group bị cắt im lặng, chưa báo trên màn hình.
- Request danh sách (`group.list`, `thread.list`) không có timeout riêng: daemon im lặng mà link còn thì "Đang tải" kéo dài tới khi link rớt (L12-F06).
- Vị trí cuộn sau quay lại lệch vài điểm (hàng đo lại khi dựng lại); test so vị trí thẻ (±30 điểm).
- Chưa xem bằng mắt trên cửa sổ macOS thật, VoiceOver, A-IME: BLOCKED-USER như các lô trước. Ảnh `--snap` offscreen ở `snaps/`.
- Rủi ro khi gộp: `chat/live.rs` viết lại gần hết, `chat/view.rs`, `shell/{view,header,actions,palette}.rs`, `inspector/*`, `slice_playback.rs`; xoá `sidebar/`. `m2/threads` (WIP `887b0d6`) dùng cùng các tệp nên không gộp được cùng lúc.
