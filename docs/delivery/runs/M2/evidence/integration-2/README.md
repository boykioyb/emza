# Tích hợp lần 2 · `m2/integration` (2026-12-02)

TL (session cha thay TL). Owner đã duyệt việc này ("Có, làm luôn" cho lần gộp `m2/ui` thứ 2 cùng dòng "Nội dung trả lời chưa tải"; "Làm cách B" cho thread 2 cấp).

## Gộp gì
| Bước | Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|---|
| 1 | `m2/ui`, lần 2 (T31 `1c9e2b8`, T13 `90defeb`) | `90defeb` | `cdd0f3f` |
| 2 | `claude/awesome-tharp-7eb0fc`: thread 2 cấp pha 1 (ADR-0022) | `74851ca` | `f1d3512` |

- **Bước 1, xung đột code:** chỉ `apps/desktop/src/chat/state.rs`, 3 vùng, đúng như báo cáo cuối của làn UI dự báo. Ở cả ba vùng, hai bên cùng thêm vào một chỗ: T16c thêm trường lịch sử, T13 thêm trường và hàm cho "Dừng rồi gửi". Giữ cả hai bên; chú thích T16c vẫn đứng trên `next_id`. `rustfmt` xếp lại danh sách module test của `chat/mod.rs`.
- **Bước 1, xung đột tài liệu:** `STATUS.md`, `review.md`, `test-checklist.md`. Giữ cả hai bên, mục làn UI trước (giống lần 1).
- **Bước 2:** chỉ xung đột `STATUS.md`. `shell/tests_t25_requests.rs` chỉ có trên nhánh tích hợp nên làn backend không thấy nó; literal `ThreadSummary` ở đó được thêm `parent_id: None` ngay trong commit merge.
- **Trailer:** `git log --format='%(trailers:key=Co-Authored-By)' m2/run1-baseline..m2/integration` trống.

## `target/` không còn dùng chung
Ở lần 1, `target/` của worktree này là symlink sang `target/` của worktree backend. Lần này nó làm hỏng build. Cargo đặt tên artifact của crate trong workspace theo đường dẫn tương đối, và coi một artifact là còn mới khi file nguồn cũ hơn nó. Vì vậy cargo đã lấy bản `emza-protocol` mà làn backend vừa build (có `parent_id`) cho worktree này (chưa có `parent_id`). Kết quả là lỗi "missing field `parent_id`" dù code ở đây không hề có trường đó.

Ngược lại, làn backend cũng từng thấy test UI đỏ vì chạy phải code của nhánh tích hợp (README của `ADR-0022-threads`).

**Cách sửa:**
- `target/` giờ là thư mục riêng, clone bằng `cp -cR` (APFS copy-on-write, không tốn thêm chỗ ban đầu).
- `touch` mọi file nguồn trong workspace, để cargo build lại mọi crate của workspace. Rune và các crate ngoài không phải build lại.

**Hệ quả cho lần 1:**
- Gate của lần 1 chạy trên `target/` dùng chung.
- Lúc đó hai worktree trùng code ở các crate chung và làn backend không build, nên nhiều khả năng kết quả vẫn đúng. Nhưng không chứng minh được.
- **Các con số dưới đây chạy lại toàn bộ trên `target/` riêng và thay cho con số của lần 1.**

## Gate sau hai lần gộp (trước dòng "chưa tải")
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | 520 pass, 0 fail, 1 ignored | [ci-local-after-merge.log](ci-local-after-merge.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check-after-merge.log](dev-desktop-check-after-merge.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | build release sạch (làn UI đề nghị thêm bước này) | [release-check-after-merge.log](release-check-after-merge.log) |

## Dòng "Nội dung trả lời chưa tải" (Lô 7)
**Trước đây:** run đã kết thúc mà không nằm trong 3 run replay đầu hiện ra với bong bóng trả lời trống, và chỉ tải khi cuộn tới hàng đầu tiên.

**Bây giờ:**
- **Run chưa tải trả lời:** hiện "Nội dung trả lời chưa tải." kèm nút kit "Tải nội dung" (`slice_ui::button`, cỡ Large, có focus ring, vùng chạm ≥ 28 pt).
- **Khi trả lời đang về:** hiện "Đang tải nội dung…" (`role=status`, live region polite).
- **Bấm nút:** chỉ replay đúng run đó (1 `run.subscribe`), không cần chờ lô cuộn, kể cả khi đang có một `thread.history` chưa trả lời. Run đó bị gỡ khỏi hàng đợi cuộn, nên không bao giờ replay hai lần.
- **Bấm khi mất kết nối:** yêu cầu nằm chờ trên run (dòng chữ báo đang tải) và chỉ gửi khi kết nối lại. Gửi qua đường của chat, để watchdog được bật. Nếu để client tự gửi lại khi nối lại, watchdog sẽ không chạy.
- **Watchdog bỏ cuộc** (10 s tính từ lúc subscribe):
  - replay được đánh dấu "treo" (`Replay::stalled`), không bị xoá;
  - run chưa có chữ hiện lại nút;
  - event đến muộn vẫn được nhận vào nội dung, và event cuối (`seq` = `last_seq`) xoá dòng "chưa tải".

**Lỗi đã tránh nhờ cách xử lý "treo"** (advisor phát hiện khi review trước commit):
- Trước đó, khi watchdog bỏ, replay bị xoá; event đến muộn bị bỏ qua vì run đã ở trạng thái cuối.
- Trong khi đó cursor của client vẫn tiến theo những event này. Lần bấm sau chỉ xin event sau cursor, nên chữ không bao giờ hiện, và nút cứ hiện lại mãi.

**Khác với kế hoạch ở scratchpad:**
- Yêu cầu tải là cờ `load_requested` trên từng run, thay cho `Chat.request_replay`. Như vậy nút phản hồi ngay cả khi mất kết nối, và nhiều run có thể chờ cùng lúc.
- Test nằm trong mục "Lô 7" của `chat/tests_t16c.rs` (cạnh mục "Lô 5"), thay vì file mới `tests_unloaded.rs`. Lý do là dùng lại `Mock`/`Ui` của T16c mà không phải mở quyền truy cập.

**File đổi:** `apps/desktop/src/chat/{state.rs, live.rs, view.rs, tests_t16c.rs}`.

### Test (`cargo test -p emza-desktop lo7_`)
| Test | Chốt điều gì |
|---|---|
| `lo7_an_older_run_says_its_reply_is_not_loaded_and_offers_to_load_it` | 17 run cũ có dòng và nút; 3 run đã replay thì không |
| `lo7_pressing_load_replays_exactly_that_run_and_the_scroll_batch_skips_it` | bấm run thứ 2 trong hàng đợi: đúng 1 subscribe cho run đó; "Đang tải…" rồi chữ; lô cuộn sau đó bỏ qua run này |
| `lo7_a_load_asked_while_the_link_is_down_goes_out_once_it_is_back` | không gửi khi mất kết nối; gửi đúng 1 lần khi nối lại; watchdog vẫn chạy |
| `lo7_a_load_that_stalls_offers_the_button_again` | treo thì nút hiện lại; bấm lần 2 thì gửi lại |
| `lo7_events_that_arrive_after_the_watchdog_still_fill_the_reply` | event muộn vẫn vào nội dung, dòng biến mất |
| `lo7_pressing_again_after_a_stall_resumes_from_what_already_arrived` | bấm lại gửi `since_seq = 1` (cursor) và chữ hiện ra |
| `lo7_a_late_log_without_text_still_ends_the_note` | log muộn không có chữ vẫn xoá dòng "chưa tải" |
| `lo7_a_live_run_or_a_run_without_events_never_shows_the_note` | run đang chạy, run `last_seq = 0`, run Unknown không bao giờ có dòng |

Để bấm được, test cuộn danh sách từng đoạn tới khi nút vào vùng nhìn thấy (`Ui::reveal`), như người dùng thật. Nó không cuộn tới hàng đầu, nên lô tải tự động không chạy.

### Đột biến
`python3 docs/delivery/runs/M2/evidence/integration-2/scripts/mutate_lo7.py` → exit 0, **9/9 đỏ** ([mutation-lo7.log](mutation-lo7.log)).
- Đột biến "run replay hai lần" bỏ cùng lúc `retain` trong hàng đợi và điều kiện trong `begin_replay`. Mỗi lớp một mình đã đủ chặn, nên bỏ riêng một lớp là đột biến tương đương.

## Gate sau dòng "chưa tải"
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | 528 pass, 0 fail, 1 ignored (thêm 8 test `lo7_`). `check-ui-kit`: 0 dòng baseline | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | build release sạch | [release-check.log](release-check.log) |
| `mutate_lo7.py` | 0 | 9/9 đỏ | [mutation-lo7.log](mutation-lo7.log) |

## Chưa làm / giới hạn
- **Chưa xem bằng mắt:** chưa có ảnh `--snap`, chưa mở cửa sổ macOS thật, chưa kiểm VoiceOver. Mới kiểm cây phần tử headless (key, role).
- **Watchdog đo từ lúc subscribe**, không từ event cuối (có từ T16c). Một replay chậm nhưng vẫn chạy cũng bị đánh dấu treo sau 10 s, nhưng nhờ cách xử lý "treo", chữ vẫn tiếp tục vào.
- **Run treo đã có một phần chữ:** không hiện nút (dòng chỉ hiện khi chưa có chữ nào). Phần còn lại chỉ về nếu daemon gửi muộn, hoặc khi kết nối lại (client tự subscribe lại cursor chưa xong).
- **Thread 2 cấp:** mới có pha 1 (dữ liệu, wire, client). Pha 2 (cây trong sidebar, tạo thread thật từ UI) chưa làm.
- Dòng `M2-T22` trong `break-task.md` lệch cột từ trước, không do merge.
