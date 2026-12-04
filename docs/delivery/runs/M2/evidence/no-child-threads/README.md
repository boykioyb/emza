# Lô 22: bỏ thread con khỏi giao diện, hàng Leader ở đầu mọi thread (M2-T47, làn UI)

Nhánh `m2/ui-no-child-threads`, tách từ `m2/integration` (`c17ff33`, có [ADR-0027](../../../../../adr/ADR-0027-no-child-threads-in-ui.md) và mẫu `docs/ui/mockups/owner-1x` vẽ lại), để gộp riêng. Owner (2026-12-03): "các tầng thread con là hơi thừa rồi đó vì đã có tầng group -> thread rồi, tôi có thể tạo group theo ngày được mà? … khi tôi tạo thread mới thì bản chất là có botlead nhận việc luôn mà thì sao không hiển thị ảnh avatar"; chốt "Đồng ý cả hai".

## Việc đã làm
1. **Bỏ chỗ tạo thread con:** nút "Thread con" của thanh trên, `dialogs::open_child`, `Dialog::NewChild`, `Workspace::begin_child`, chế độ `child` của `slice_playback` (và `NEW_CHILD`). `Request::Thread` và `Pending::CreateThread` không còn `parent` (giao diện không bao giờ đặt nó); `OLD_DAEMON_CHILD` và đường báo "daemon cũ làm thread gốc thay thread con" đi cùng. Client giữ `create_thread_in(group, Some(parent), …)` (không đụng).
2. **Bỏ "N thread con":** hàng feed ("2 reply · 1 thread con" thành "2 reply"), nhãn truy cập của hàng, dòng phụ của đầu thread. Một thread tự là thread con (dữ liệu cũ) vẫn nói "Thread con của X" ở dòng phụ: đó là nó thuộc về ai, không phải số đếm.
3. **Giữ liên kết thread con trong dòng thời gian** cho thread gốc đã có thread con (chỉ đọc), như Lô 21: mỗi thread con một dòng, mỗi dòng một nút, mở được. Chúng đứng sau hàng Leader.
4. **Hộp thoại:** "Group mới" điền sẵn ngày hôm nay (`workspace::today`), chọn sẵn để gõ là thay; "Thread mới" để trống (đổi chỗ của hai thứ). Doc comment của `today.rs`, `dialogs.rs` và hai câu mô tả của hộp thoại đổi theo.
5. **Hàng Leader** (loại hàng mới `Row::Leader`, key `row-leader`): ngay sau dòng sự kiện "Bạn tạo thread này…", ở mọi thread (trống hay có tin), cùng điều kiện với dòng sự kiện (khi không còn run cũ có thể tới). Avatar bot 28 (cùng tile với tin của bot) và "**Leader** nhận thread này": tên 14/600 mực mạnh (`theme.text`), phần sau 14/400 mực của dòng sự kiện, dòng 20; cách dòng sự kiện 8; không giờ riêng; không nhận focus (`status`, không focusable); nhãn truy cập "Leader nhận thread này".
6. **Tên và avatar bot ở một chỗ:** `chat/bot.rs` (`NAME`, `sender()`, `avatar()`), tile do `MessageBubble::avatar` của design-system dựng, dùng chung với tin của bot. Tin của bot, hàng Leader và câu rỗng ở `shell/view.rs` đều đọc từ đó. Doc comment ghi đây là **ngoại lệ tạm** của luật không hardcode role (ADR-0027 mục 8), hết hạn ở M3. Một test quét mã để không nơi nào khác trong mã UI viết chữ ấy.
7. **Test:** `t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented` viết lại, không xóa: thread trống có đúng một hàng Leader, vẫn không có `run-text`, `copy-`, token hay "Dữ liệu mô phỏng". Test của nút và hộp thoại thread con đổi thành test khẳng định chúng không còn.

## Yêu cầu → test
| Yêu cầu | Test |
|---|---|
| Không nút "Thread con", không hộp thoại, trên thanh trên và ở thread bất kỳ | `lo22_there_is_no_child_thread_button_and_no_child_dialog`, `lo21_the_last_step_of_the_path_and_cmd_bracket_are_the_way_back`, `a_thread_made_by_the_composer_shows_a_child_thread_another_client_made`, `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` (không còn trong thứ tự Tab) |
| Không đếm thread con: hàng feed, nhãn truy cập, dòng phụ | `counts_leave_out_zero_and_unknown`, `the_feed_stacks_cards_oldest_to_newest_with_their_counts_and_state`, `a_card_says_its_meta_on_one_line_…`, `the_line_never_counts_child_threads_whatever_the_card_says`, `lo22_child_threads_that_already_exist_are_links_after_the_leader_row_and_are_not_counted` |
| Thread có sẵn thread con vẫn hiện liên kết, mở được, sau hàng Leader | `lo22_child_threads_that_already_exist_…`, `lo21_child_threads_are_a_list_of_flat_links_…`, `lo21_tab_walks_the_chips_…`, `a_card_opens_its_thread_and_back_returns_to_the_feed_…` (fixture `owner_screen_with_children`) |
| "Group mới" điền sẵn ngày và chọn sẵn; "Thread mới" trống | `a_group_dialog_starts_with_today_selected_and_a_thread_dialog_with_nothing`, `t23_group_dialog_is_the_kit_dialog_with_a_disabled_primary`, `t23_thread_dialog_starts_with_today_selected_and_adds_a_card_at_the_end` |
| Hàng Leader: sau dòng sự kiện, cách 8, ở thread trống và thread có tin; avatar 28 cùng tile với tin của bot; tên 14/600, phần sau 14, dòng 20; không giờ, không focus; nhãn | `lo22_an_empty_thread_has_the_form_of_a_full_one_with_the_leader_row`, `lo22_the_leader_row_is_the_bots_tile_and_one_sentence`, `lo22_the_leader_row_is_in_a_thread_with_messages_and_has_the_tile_of_the_bots_messages`, `chat::rows` (thứ tự và khóa hàng) |
| Tên và avatar bot ở một chỗ | `lo22_only_the_bot_module_spells_the_bots_name` |
| Thread trống: đúng một hàng Leader, không bịa gì | `t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented` (viết lại) |

## Lệnh và kết quả
Trên `f227219` (commit code của lô). Chỉ kịch bản `--check` đổi sau đó (xem dưới) và được chạy lại.

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS`: 966 test, 0 fail; `cargo deny check`: "advisories ok, bans ok, licenses ok, sources ok" (có `pin-project-lite` 0.2.19 từ `m2/integration`) | [ci-local.log](ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "60 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | [check-ui-kit.log](check-ui-kit.log) |
| `scripts/dev-desktop.sh --check` | 0 | `DEV-DESKTOP CHECK: PASS` 3/3 trên daemon thật. Lần đầu đỏ ở cả ba: bài thử trên daemon thật tạo thread con bằng nút "Thread con", mà nút đã bỏ. Sửa: bài thử tạo thread con bằng **một client khác trên cùng socket** (đúng điều ADR-0027 nói: giao diện không tạo, client nào cũng tạo được qua wire), rồi UI mở lại phải liệt kê và vẽ liên kết của nó từ `thread.list` kind `children`. Chạy lại: xanh. Bài thử cũng gõ tên group lúc ngày hôm nay đang chọn sẵn: gõ là thay | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [e2e-slice-real.log](e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | build release | [release-check.log](release-check.log) |
| `mutate.py L22` | 0 | **17/17 đỏ**: hàng Leader (không có, trước dòng sự kiện, chỉ ở thread trống, cách 12 thay vì 8, tên không đậm, phần sau cùng mực mạnh, nhận focus, tile không phải của bot, nhãn thiếu tên, tên viết cứng ở `head.rs`), ngày điền sẵn (group trống, thread có ngày, ngày không được chọn sẵn), nút "Thread con" quay lại, số thread con quay lại ở hàng feed, nhãn hàng và dòng phụ | [mutation.log](mutation.log) |
| `mutate.py L21` (chạy lại trên mã Lô 22) | 0 | **19/19 đỏ**: mutant của Lô 21 giữ nguyên cho liên kết thread con; ba cái đổi neo | `../thread-form/mutation.log` (đoạn "re-run") |
| `scripts/secret-scan.sh` (trước mỗi commit) | 0 | `SECRET-SCAN: PASS (0 findings)` | |

Ghi chú cho người chạy lại: `e2e-slice.sh` đòi `target/` ở gốc checkout; worktree dùng chung thư mục target của checkout chính qua liên kết mềm `target` (không commit).

### Sau khi gộp `m2/integration` (Lô 18 và Lô 21.1) vào nhánh này: commit `cb675e7`
Theo yêu cầu của session cha: gộp `m2/integration` (`9128045`, đã có Lô 18 `366cabf` và Lô 21.1 `e2f1b8b`) vào nhánh bằng merge, không rebase, rồi chạy gate trên chính commit gộp. Không có xung đột mã: chỉ xung đột tài liệu (`break-task.md`, `STATUS.md`, `review.md`, `test-checklist.md`, `mutate.py`), giữ cả hai bên; `view.rs` (`chip.view_sent` của Lô 18 và `copy_corner` của Lô 21.1 cạnh hàng Leader) tự gộp đúng.

| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (**cargo deny thật**) | 0 | `CI-LOCAL: PASS`: 1018 test, 0 fail; "advisories ok, bans ok, licenses ok, sources ok" | [after-merge/ci-local.log](after-merge/ci-local.log) |
| `cargo xtask check-ui-kit` | 0 | "62 files, 0 baseline hits in 0 entries, 2 kit-gap exemptions, 14 gaps declared" | [after-merge/check-ui-kit.log](after-merge/check-ui-kit.log) |
| `scripts/dev-desktop.sh --check` | 0 | PASS **4/4** trên daemon thật (`usage`, `no_usage`, `slow`, và `attachments` của Lô 18) | [after-merge/dev-desktop-check.log](after-merge/dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | `E2E-SLICE: PASS (real daemon)`, `CLEANUP: leftover=0` | [after-merge/e2e-slice-real.log](after-merge/e2e-slice-real.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | build release | [after-merge/release-check.log](after-merge/release-check.log) |
| `mutate.py L22` | 0 | **17/17 đỏ** trên `cb675e7` (lần chạy trước: 17/17 trên `f227219`) | [mutation.log](mutation.log) (đoạn "re-run") |
| `mutate.py LCC` (mutant của Lô 21.1, mã chạm vào cùng `view.rs`) | 0 | **7/7 đỏ** trên `cb675e7` | `../code-copy-corner/mutation.log` (đoạn "re-run") |
| mỏ neo của 79 mutant L18, L21, L22, LCC | | cả 79 khớp đúng một lần trên cây đã gộp (kiểm bằng script); L18 và L21 không chạy lại toàn bộ (mã của chúng không đổi trong lần gộp) | |

## Ảnh
1108×716, 1x. "Mẫu" là `docs/ui/mockups/owner-1x/emza-mau-1x.html` vẽ lại, dựng bằng Playwright (`mockup/`); "trước" là app ở `c17ff33`, "sau" là app ở nhánh này. Lệnh ở [scripts/snap.sh](scripts/snap.sh) và [scripts/compare.py](scripts/compare.py); log ở `before/` và `after/` (`snap-commands.log`, 5 snap mỗi bên và thêm snap (f) của bản "sau", exit 0).

| Cảnh | Ghép |
|---|---|
| (a) thread trống trong group theo ngày, sáng | [mẫu \| sau \| trước](compare/a-empty-light-1x.png) |
| (b) thread có nội dung, sáng | [mẫu \| sau \| trước](compare/b-content-light-1x.png) |
| (c) thread trống, tối | [sau \| trước](compare/c-empty-dark-dark-1x.png) |
| (d) thread cha có thread con từ dữ liệu cũ, sáng: liên kết giữ, sau hàng Leader, không đếm | [sau \| trước](compare/d-children-light-1x.png) |
| (e) feed: hàng của thread có thread con không còn đếm chúng | [sau \| trước](compare/e-feed-light-1x.png) |
| (f) hàng Leader đứng trên một tin có hai tệp đính kèm (chip của Lô 18 dưới tin), sáng; chỉ ảnh "sau" (app ở `c17ff33` chưa có đính kèm), chụp trên cây đã gộp | [after/f-attachments-light-1x.png](after/f-attachments-light-1x.png) |

## Khác với đặc tả hay mẫu, có chủ ý
- **Mực của phần sau "nhận thread này":** `std_text` (#6f6f6f, 4,9:1) như dòng sự kiện ngay trên nó, không phải `text-base` của mẫu (xám nhạt hơn, dưới 4.5:1 trên nền trắng); tên dùng `theme.text` (mực chữ chính của theme, là "strong" của Emza; theme không có token "strong" riêng).
- **Hàng Leader có đúng khi "không còn run cũ có thể tới"** (cùng điều kiện với dòng sự kiện): khi lịch sử còn trang cũ chưa nạp, cả hai chưa hiện, để không khẳng định thread bắt đầu ở run cũ nhất mới nạp.
- **Fixture:** `Workspace::owner_screen()` đổi theo mẫu mới (group "03-12-2026" có thread "13123", group "123123", không thread con); màn cũ của Lô 21 (có hai thread con) giữ ở `owner_screen_with_children()` cho các test liên kết thread con và hook ảnh `EMZA_DEV_FIXTURE=owner-children`.
- **Mutant Lô 21:** hai mutant đếm thread con (`zero-children-written`) và nút (`a-child-gets-thread-con`) bỏ vì mã của chúng không còn; ba mutant đổi neo (`no-opening-row`, `cards-row-key-by-nothing-it-follows`, `unknown-messages-as-none-yet`). Mutant liên kết thread con của Lô 21 giữ nguyên.
- **Không đụng:** daemon, storage, wire, client, e2e (`parent_id` giữ nguyên); thread con không vào feed; không có nút "+" cạnh nhãn GROUP; feed không đổi gì khác.

## Chưa kiểm
Màn thật; VoiceOver đọc hàng Leader ("Leader nhận thread này") và thứ tự Tab sau khi bỏ nút; hộp thoại "Group mới" với ngày chọn sẵn bằng bàn phím thật (test chạy bằng IME giả, `--check` gõ tên group trên daemon thật).
