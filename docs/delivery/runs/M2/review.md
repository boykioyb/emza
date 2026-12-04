# M2 — Review (run 1: lát cắt dọc UI trên mock)

Theo ADR-0016 #3: gate chặn là `scripts/ci-local.sh`. Review QA và TL ghi ở đây **sau** khi task DONE và không chặn, trừ finding Major bảo mật. Mỗi review ghi đủ: verdict PASS/FAIL/BLOCKED, finding (mức độ + file:dòng + evidence + ảnh hưởng + cách sửa), test đã chạy, rủi ro còn lại, bước tiếp (`review-checklist.md`).

## M2-T01 — Workspace skeleton (TL tự review, 2026-12-01)

**Verdict:** PASS (gate tất định). Review độc lập: **chưa có** (DevOps verify sau, không chặn).

### Test đã chạy (máy dev macOS 27.0, Rust 1.99.1, offline)
| Lệnh | Exit |
|---|---:|
| `cargo generate-lockfile --offline` | 0 (458 package) |
| `cargo build --workspace --offline --locked` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 |
| `cargo test --workspace --offline --locked` | 0 (22 test) |
| `cargo xtask check-architecture` | 0 |
| `cargo xtask check-architecture --inject domain:storage` / `desktop:storage` / `providers-mock:storage` | 1 / 1 / 1 |
| `cargo xtask check-architecture --inject-ext domain:tokio` / `application:rusqlite` | 1 / 1 |
| `cargo xtask bogus` | 2 (usage) |
| check-graph `dependency-graph.md` / `--inject-crate domain:storage` | 0 / 1 |
| `scripts/ci-local.sh` | 0 (9/9 gate đạt kỳ vọng) |

### Checklist (`review-checklist.md`)
- Task ID, acceptance, non-goals: có (`break-task.md` M2-T01).
- Dependency graph: đúng. 25 cạnh nội bộ thực tế đều nằm trong `deps crate`; không có cạnh cấm, không có cycle.
- Typed invariants: `RunState::transition` từ chối chuyển trạng thái sai; ID được validate. Cancellation và bounded resource: N/A (chưa có IO).
- Bảo mật: `unsafe_code = forbid`; cấm unwrap/expect/panic ngoài test; không có secret; `Redacted<T>`. Authorization: N/A (chưa có transport).
- DB/migration: N/A (T03).
- Protocol: unknown event an toàn, usage thiếu là `None`. Replay: N/A (T08/T09).
- UI: token và contrast AA có test; shell headless có test. Responsive, a11y: N/A (T10/T11).
- Plugin: capability tri-state; mock khai `resume: unknown`.
- Tài liệu: README cho từng crate (xtask kiểm), ADR-0016, STATUS.

### Finding (tự review, tất cả Minor/Info, không chặn)
| # | Mức | File | Finding | Hướng xử lý |
|---|---|---|---|---|
| R1 | Minor | `crates/domain/src/run.rs:89` | `Interrupting` → `Disconnected` → `ResyncedStreaming` → `Streaming` làm mất ý định dừng của người dùng | T07: giữ cờ `interrupt_pending` ở run service, hoặc thêm trạng thái resync riêng; thêm test |
| R2 | Minor | `crates/protocol/src/lib.rs:30` | Chưa có envelope (`event_id`, `occurred_at` cho mọi event) và `provider.capabilities`; `Unknown` làm mất tên type | T02 |
| R3 | Minor | `crates/application/src/ports.rs:56` | Trùng với `emza_sdk::Support`. Cố ý, vì F2 cấm application → sdk | T05 map 1–1 kèm test |
| R4 | Minor | `xtask/src/main.rs:293` | Kiểm `[lints]\nworkspace = true` bằng so chuỗi, dễ lệch khi có CRLF hoặc khoảng trắng | Đổi sang parse TOML khi T01b thêm dependency `toml`, hoặc chấp nhận |
| R5 | Info | `Cargo.lock` | Lock tạo offline lấy "bản cao nhất có trong cache", có thể khác `poc/P01-rune-ui/Cargo.lock`; Rune vẫn build và test headless pass | T01b: diff với lock P01, ghi lý do khác biệt |
| R6 | Info | `crates/storage`, `runtime`, `plugin-host` | Mới có hằng số hoặc re-export (ngoại lệ ADR-0016 #5) | Task T03/T05/T07 lấp đầy; crate nào tới exit M2 chưa có nội dung thì xóa |

### Chưa kiểm
- `cargo deny` (T01b), remote CI, Linux headless.
- Chạy `emza-desktop` có cửa sổ trên màn hình thật: mới test headless `Runtime`, chưa mở cửa sổ.
- IME (T00).

## Review QA sau (Dev-6, Dev-5)
_Chưa có._ Mỗi task DONE thêm một mục theo mẫu trên.

### M2-T17 · Dev-6 · Review UI T10, T10a, T11 · 2026-12-01

**PARTIAL cho cả ba task. Review không chặn.** Bốn finding chức năng/UI dưới đây không phải vấn đề bảo mật. Review trên baseline `add2035` của `crates/design-system`, `apps/desktop/src/{dev_source.rs,shell/}` và fixture T02. Các file này khớp HEAD khi đối chiếu. Module `live_source` đang được thêm song song thuộc T16. Nguồn acceptance là [break-task](break-task.md) và [đặc tả Slice 1](../../../ui/slice-1-screens.md#2-s1--shell-chính).

| Task | Verdict | Lệnh chạy lại và exit code | Ca bất lợi trên bản sao từ `git archive HEAD` ở `/tmp/emza-t17-ui.NUob24` |
|---|---|---|---|
| T10 · Design system | **PARTIAL** | `cargo test -p emza-design-system --locked --offline` → **0**, 24 pass. Bao gồm `UnknownValue`, contrast chữ chính, a11y mức Rune và không có hex trong desktop. | `cargo test -j 6 -p emza-design-system --locked --offline t17_` → **101**, 1 fail. Ca `t17_banner_action_contrast_light` thử contrast chữ nhỏ của action banner trên nền thực tế. F01. |
| T10a · Dev event source | **PARTIAL** | `cargo test -p emza-desktop --locked --offline` → **0**, 33 pass gồm 7 dev-source test. `cargo check -p emza-desktop --release --locked --offline` → **0**, 2 warning shell (`unused_mut`, `Loading` không được dựng). `main.rs` bảo vệ `mod dev_source` bằng `cfg(debug_assertions)`. | `cargo test -j 6 -p emza-desktop --locked --offline t17_` → **101**. Ca `t17_tiny_positive_speed_returns_without_panicking` bắt được panic với tốc độ dương rất nhỏ. F02. |
| T11 · Shell | **PARTIAL** | Cùng lệnh test desktop → **0**, 26 test shell pass. So 9 PNG với S1. Loading có skeleton và thông báo, Empty có CTA, Down có banner và nút khởi động lại, Ready có khung header/main/composer, ảnh 560 px chuyển sidebar sang rail và khung composer còn trong ảnh. Ảnh T11 (`docs/delivery/runs/M2/evidence/T11/`) | Cùng lệnh `cargo test -j 6 -p emza-desktop --locked --offline t17_` → **101**, hai ca shell fail. `t17_nan_preference_keeps_default_widths` thử prefs hỏng. `t17_tab_reaches_thread_header` gửi Tab thật vào Rune headless và ghi chuỗi focus. F03, F04. |

`cargo clippy -p emza-design-system -p emza-desktop --all-targets --locked --offline -- -D warnings` → **0**. `EMZA_CI_DENY=0 CARGO_BUILD_JOBS=4 scripts/ci-local.sh` → **0**, 9 gate đúng exit kỳ vọng, gồm fmt/build/clippy/test và các kiểm tra graph. `cargo deny` SKIPPED theo phạm vi review UI offline. Ca âm nằm riêng trong bản sao, không đi vào CI workspace.

| Finding | Severity · Owner | Bằng chứng, tác động và hướng xử lý |
|---|---|---|
| F01 · T10 | **Minor · Dev-8** | [ConnectionBanner](../../../../crates/design-system/src/components/connection_banner.rs#L76) tô nền `surface`, chữ action dùng [accent](../../../../crates/design-system/src/components/connection_banner.rs#L99). `LIGHT.accent.contrast(LIGHT.surface)` cho **3,33:1**, dưới **4,5:1** với chữ thường. Người dùng light theme khó đọc nhãn hành động. Dùng token chữ đủ contrast và giữ accent cho viền hoặc focus nếu phù hợp. Thêm assertion cho action trên cả hai theme. |
| F02 · T10a | **Minor · Dev-8** | [Playback](../../../../apps/desktop/src/dev_source.rs#L118) kiểm tra speed hữu hạn và dương rồi chia offset và gọi `Duration::from_secs_f64`. `catch_unwind(|| Playback::new(Scenario::Normal, f64::MIN_POSITIVE))` ghi panic `cannot convert float seconds to Duration: value is either too big or NaN`. Caller debug có thể làm gián đoạn replay. Dùng chuyển đổi có kiểm tra và trả lỗi, hoặc ràng buộc speed và tổng thời gian. |
| F03 · T11 | **Minor · Dev-7** | [Prefs::decode](../../../../apps/desktop/src/shell/prefs.rs#L42) parse thành công `NaN`, clamp giữ `NaN`. Với `sidebar_w=NaN\ninspector_w=NaN\ninspector_open=true`, assertion width mặc định nhận `NaN` thay vì `260.0`. Sidebar ở layout rộng nhận số không hữu hạn, gây sai hoặc bất định hình học khi khởi động với prefs hỏng. Kiểm `is_finite()` cho cả hai độ rộng trước khi clamp. |
| F04 · T11 | **Minor · Dev-7** | S1-5 yêu cầu sidebar → header → message list. [Thread header](../../../../apps/desktop/src/shell/view.rs#L309) chỉ có text. Ca Tab trên Ready 1100×720 báo `palette-open → appearance → settings-open → sidebar-settings → sidebar-resize → message-list → composer-slot` rồi lặp, thiếu header. [Test hiện tại](../../../../apps/desktop/src/shell/tests.rs#L212) bắt đầu so sidebar với message list nên bỏ sót bước này. Khi gắn header controls, đưa header vào thứ tự focus và kiểm S1-5 đầy đủ; trước đó giữ tiêu chí ở PARTIAL. |

**Chưa kiểm chứng:** S1-1 ≤1 s trên app native với runtime thật và điều hướng VoiceOver thực tế. Ảnh 560 px và ca headless chỉ xác nhận khung composer; composer thật thuộc T13, nguồn runtime và luồng tạo project đầu cuối cần chờ các phần tích hợp. Ảnh T11 là evidence đã lưu, không đo latency. Mục này chỉ ghi vào `review.md` theo phạm vi phân công.

## Review QA backend M2-T17 (Dev-5, 2026-12-01) — T02, T03, T04, T05, T07, T09

**Kết luận:** không có Major bảo mật, không chặn M2. Bản đã chạy là working tree lúc ~21:00 (chưa commit). T03 và T04 PASS; T02, T05, T07, T09 PARTIAL vì có finding cần sửa trước khi nối T08/T16. Ca phá chạy trên bản copy `/tmp/m2qa` (rsync, bỏ `target` và `.git`); không sửa code trong repo. Chạy thật trên repo dùng `CARGO_TARGET_DIR=/tmp/m2qa-target-real`.

| Task | Verdict | Lý do ngắn |
|---|---|---|
| T02 protocol (Dev-2) | PARTIAL | Acceptance đạt; `"type":7` giải mã thành `run.completed` (T02-F01) |
| T03 storage (Dev-4) | PASS | Acceptance đạt; DB mode 0644 (T03-F01), seq nhảy cóc/sau terminal (T03-F02) |
| T04 mock (Dev-1) | PASS | 6 kịch bản tất định, kênh bị chặn đúng; chỉ Info |
| T05 plugin-host (Dev-2) | PARTIAL | Tiến trình hậu duệ sống sót sau drop (T05-F01) |
| T07 runtime (Dev-3) | PARTIAL | Input hợp lệ ở runtime bị host từ chối, run thành `failed` (T07-F01) |
| T09 client (Dev-4) | PARTIAL | Chỉ mock transport; 3 Minor (T09-F01..F03) |

### Lệnh chạy lại trên repo (exit code)
| Lệnh | Exit | Kết quả |
|---|---:|---|
| `cargo test -p emza-protocol --offline --locked` | 0 | 19 pass (10 unit + 9 fixture) |
| `cargo test -p emza-storage --offline --locked` | 0 | 11 pass |
| `cargo test -p emza-providers-mock --offline --locked` | 0 | 15 pass |
| `cargo test -p emza-plugin-host --offline --locked` | 0 | 17 pass (2 + 15) |
| `cargo test -p emza-runtime --offline --locked` | 0 | 8 pass |
| `cargo test -p emza-client --offline --locked` | 0 | 9 pass (1 + 8) |
| `cargo clippy` 6 package trên, `--all-targets -D warnings` | 0 | sạch |
| `cargo xtask check-architecture` | 0 | |
| `cargo fmt -p <pkg> -- --check`, 5 package (trừ client) | 0 | |
| `cargo fmt -p emza-client -- --check` | **1** | do `crates/client/src/uds.rs` (file mới của T08/Dev-1), không phải `lib.rs` của T09. `cargo fmt --all` cũng exit 1 do `apps/server`, `crates/transport`, `crates/telemetry` (T08 đang làm dở) |

### Ca phá (test tạm trong `/tmp/m2qa/**/tests/qa_break*.rs`, mỗi lệnh `cargo test -p <pkg> --offline --locked --test qa_break -- --nocapture`, exit 0, kết quả là in ra để đọc, không phải assert)

**T02 protocol**
| Ca | Kết quả | Đánh giá |
|---|---|---|
| Thiếu envelope (`event_id`), kể cả event lạ | lỗi `missing field` | đúng |
| `seq` âm, 2^64, 1.5; `usage` âm; `source` lạ; thiếu `type`; `type` null/bool/mảng/object; khóa trùng | lỗi giải mã | đúng |
| `usage` thiếu hoặc null | `None` | đúng |
| `"type":""` | `Unknown` | đúng |
| **`"type":7`** (số nguyên) | **giải mã thành `RunCompleted`** | **sai**, T02-F01 |
| `seq:0` | giải mã được (spec: bắt đầu từ 1) | T02-F02 |
| `occurred_at:"hôm qua"` | giải mã được; `is_rfc3339_utc("2026-13-45T99:99:99Z")` = true | T02-F02 (đã ghi là "shape check") |
| `Unknown` serialize lại | `"type":"Unknown"` (mất tên type gốc) | R2 cũ, Info |
| Command `run.nuke` | lỗi `unknown variant` | đúng |

**T03 storage**
| Ca | Kết quả |
|---|---|
| Event cho run không tồn tại | `E_NOT_FOUND` (FK bật) |
| `seq` 0 và `u64::MAX` | `E_INVALID_INPUT` |
| Payload 10 MB | `E_INVALID_INPUT` |
| Replay run của thread khác | 0 event (scope đúng) |
| Tiêu đề thread `x'); DROP TABLE run;--` | lưu như chuỗi, bảng `run` còn nguyên |
| Run `Completed` → `record_run_state(Streaming)` | `E_INVALID_STATE` |
| seq 1, rồi 9, rồi 3 | **cả ba Ok**, T03-F02 |
| Append event sau khi run đã `Completed` | **Ok**, T03-F02 |
| Quyền file DB vừa tạo | **0644**, T03-F01 |

**T04 mock**
| Ca | Kết quả |
|---|---|
| `EMZA_CHANNEL` = rỗng, `prod`, `production`, `DEV`, `dev ` (có dấu cách), không đặt | exit 78, không in hello |
| `dev`, `test` | exit 0 |
| `--scenario nope`, `--bogus` | exit 64 |
| Mỗi kịch bản (usage, no_usage, error, slow, disconnect, no_interrupt) chạy 3 lần, fake clock, băm stdout | 3 hash giống nhau ở cả 6 kịch bản |
| stdin rác + dòng 10 MB + 2 lệnh `start` | bỏ qua rác; lệnh start thứ hai trả `failed E_BUSY`; thoát sạch, 20 s alarm không kích hoạt |

**T05 plugin-host** (provider giả bằng shell script)
| Ca | Kết quả |
|---|---|
| Provider sinh tiến trình con (`sleep 300`) rồi host bị drop | **tiến trình con vẫn sống** (pgrep thấy pid), T05-F01; tôi đã kill thủ công |
| Provider gửi `{"type":N,...}` với N = 0,1,5,6,7,8 | bị bỏ qua, không thành event (khác T02) |
| Dòng 70 000 byte không xuống dòng | `Failed(provider_failed, "invalid frame")` |
| Provider im lặng, `idle_timeout` 700 ms | `Failed(timeout)` sau 702 ms |
| Đường dẫn tương đối `sh` | từ chối ("must be an absolute path") |
| Hello không phải JSON | từ chối ("invalid hello") |
| `start` lần hai khi run đang chạy | `invalid_state` |
| `SpawnSpec.env` chứa `AWS_SECRET_ACCESS_KEY` (giá trị giả) | **provider thấy biến đó**; host chỉ `env_clear` rồi truyền đúng thứ caller đưa, T05-F02 |

**T07 runtime** (thêm test vào bản copy của `service/tests.rs`)
| Ca | Kết quả |
|---|---|
| Hai run cùng run id | `E_ALREADY_EXISTS` (mã của storage), hàng đợi không đổi |
| Text 65 536 / 65 537 byte / chỉ khoảng trắng | Ok / `invalid_request` / `invalid_request` |
| Interrupt sai thread, sai run, trước khi dispatch | `invalid_request` cả ba |
| `ToolFinished` không có `ToolStarted` | `invalid_provider_event`, run vẫn sống, delta kế tiếp seq liền mạch |
| Delta đến muộn khi đang `Interrupting`, rồi ack | delta nhận, ack → `Interrupted` |
| Event sau khi run đã terminal | `None`, không vọng lại |
| Provider gửi `Completed` khi chưa có `Started`/`Delta` | **`run.completed` được phát** (T07-F03) |
| Ghép với host: text 65 000 / 65 530 / 65 536 byte | Ok / **từ chối** / **từ chối** |
| Ghép với host: 40 000 dấu `"`, 33 000 xuống dòng (JSON nở gấp đôi), 20 000 emoji (80 000 byte) | **từ chối** (T07-F01) |

**T09 client** (transport giả)
| Ca | Kết quả |
|---|---|
| 10 000 event từ run chưa từng subscribe | **cả 10 000 được apply**, 10 000 cursor, T09-F01 |
| Gap vĩnh viễn (server gửi seq 5.. không bao giờ gửi 1..4), 400 event | `RunLost` **7 lần**, `RunSubscribe` **25 lần**, T09-F02 |
| 200 lần reconnect thất bại (~66 phút) | vẫn `Reconnecting{attempt:200, 15000}`, không có trạng thái cuối, T09-F03 |
| `subscribe(since_seq=0)` sau khi đã apply 1..3 | server gửi lại 1..3 → **apply lại cả 3** (T09-F04) |
| `observe(0)` | `Duplicate`, bỏ qua |
| `from_last(MAX-1)`: `observe(MAX)` hai lần | `InOrder` cả hai lần (T09-F04, không với tới được vì storage chặn > i64) |

### Finding
| Mã | Mức · Owner | Finding · evidence | Cách sửa |
|---|---|---|---|
| T02-F01 | **Major (đúng đắn, không phải bảo mật) · Dev-2** | [`Event`](../../../../crates/protocol/src/lib.rs#L67) dùng `#[serde(tag="type")]` cùng `#[serde(flatten)]` trong envelope: tag số nguyên được hiểu là chỉ số variant. `{"type":7,...}` ra `RunCompleted`, vi phạm bất biến "run.completed không bị giả". Input hợp lệ không gặp; peer lỗi hoặc độc hại thì gặp. Cùng kiểu có thể có ở `Command` (không thử). `ProviderEvent` của sdk không bị (thử type 0,1,5,6,7,8) | Giải mã envelope qua `serde_json::Value`, lấy `type` phải là chuỗi rồi mới dispatch; hoặc `deserialize_with` cho tag. Thêm fixture `type` số vào `tests/fixtures/` |
| T02-F02 | Minor · Dev-2 | Giải mã không kiểm `seq>=1` và `occurred_at`. `is_rfc3339_utc` nhận tháng 13 (đã ghi "shape check"). Client tự bỏ seq 0 nhờ `SeqTracker`, nhưng bên khác dùng protocol thì không | Thêm `EventEnvelope::validate()` và gọi ở biên (client, transport) |
| T03-F01 | Minor · Dev-4 (Dev-1 khi làm T08) | File DB tạo với mode **0644**, chứa nội dung chat; thư mục cha do caller tạo. An toàn chỉ khi T08 tạo thư mục `0700`. Lên **Major bảo mật** nếu T08 không làm | `open` đặt `umask 077` hoặc `chmod 0600` file và `-wal`/`-shm`; T08 test mode thư mục |
| T03-F02 | Minor · Dev-4 | `append_run_event` chấp nhận seq nhảy cóc (1, 9, 3) và event sau khi run đã `Completed`. Đã ghi ở "Chưa kiểm chứng (3)". `replay` vẫn sắp theo seq nên đọc ra đúng thứ tự, nhưng client sẽ thấy gap giả | Từ chối `seq != max+1` trong transaction, hoặc ghi rõ đây là việc của runtime (T07 đã tự đảm bảo `+1`) và thêm test ở T07 |
| T04 | — | Không có finding mức Minor trở lên. Info: cổng kênh chỉ là biến môi trường (ai đặt `EMZA_CHANNEL=dev` cũng chạy được); mock đọc nguyên dòng 10 MB vào RAM. Chấp nhận được vì không phát hành mock | Kiểm tra bằng cargo feature/không đóng gói mock vào release ở T01c |
| T05-F01 | Minor cho M2, **Major cho M3 · Dev-2** | Host chỉ `child.kill()` tiến trình trực tiếp. Provider thật (CLI Claude/Codex) sinh tiến trình con; chúng sống sót và giữ tài nguyên. Test hậu duệ ở "Chưa kiểm chứng" nay có kết quả: **fail** | Chạy provider trong process group riêng (`process_group(0)`) và `killpg` khi drop/timeout; Windows dùng Job Object. Thêm test pgrep như trên |
| T05-F02 | Info · Dev-2 → Dev-1 (T08) | Host không tự lọc env: acceptance "không truyền env secret" thành đúng chỉ khi caller truyền allowlist. Test hiện có chỉ chứng minh `env_clear` | T08 dựng allowlist cố định; thêm test ở `apps/server` |
| T07-F01 | **Minor→Major chức năng · Dev-3 + Dev-2** | Runtime nhận text ≤ 65 536 byte, host từ chối khi frame JSON ≥ 65 536 byte (JSON nở: `"`, xuống dòng, emoji). Tin nhắn hợp lệ ~32 K ký tự đã gây `run.failed` với lỗi chung "provider failed" (`invalid_input` bị map thành `provider_failed`). Người dùng không biết vì sao | Thống nhất một giới hạn: runtime tính độ dài sau mã hóa JSON (hoặc hạ `MAX_TEXT_BYTES` ~ 16 KiB), trả `invalid_request` ngay khi `start`; map `invalid_input` thành `invalid_request`, không thành `provider_failed` |
| T07-F02 | Info · Dev-3 | `RunService` trả mã storage (`E_ALREADY_EXISTS`) và mã riêng (`invalid_provider_event`, `queue_full`, `run_busy`) ngoài tập `protocol::error_code`. T08 cần ánh xạ trước khi lên wire | Bảng ánh xạ + test ở T08 |
| T07-F03 | Info · Dev-3 (PO quyết) | Provider gửi `Completed` ngay sau `Starting` (chưa có `Started`/`Delta`) vẫn ra `run.completed`. Có thể hợp lệ với run rỗng; chưa rõ chủ đích | Ghi quyết định vào T07 hoặc đòi `Started` trước |
| T09-F01 | Minor · Dev-4 | `on_event` tạo cursor cho mọi `run_id` (`entry().or_default()`) và apply cả event của run chưa subscribe; map phình theo số run_id server gửi | Bỏ qua event của run không có trong `runs`; chỉ `subscribe` mới tạo cursor |
| T09-F02 | Minor · Dev-4 | Gap vĩnh viễn: `RunLost` rồi cursor bị xóa, event kế tạo cursor mới (`expected=1`) → gap lại → chu kỳ lặp. 400 event: 7 `RunLost`, 25 `RunSubscribe`. `RunLost` không phải trạng thái cuối | Giữ run ở trạng thái `Lost` (tombstone), bỏ qua event sau đó cho đến khi UI gọi `subscribe` lại (Retry) |
| T09-F03 | Minor · Dev-4 | Acceptance "`disconnected` → `reconnecting` → `resumed`/`lost`": có `Resumed`, nhưng kết nối không bao giờ ra `lost` (200 lần thất bại vẫn `Reconnecting`), và `Transport` không có đường cho server báo `replay_unavailable` hay run không tồn tại → Lost (S3-8, `slice-1-screens.md` dòng 141) | Thêm `ClientEvent::RunLost` khi nhận lỗi `replay_unavailable`/`invalid_request` cho run đã subscribe; quyết định ngưỡng "mất hẳn" (số lần hoặc thời gian) cho kết nối |
| T09-F04 | Info · Dev-4 | `subscribe(run, Some(s))` ghi đè cursor kể cả khi nhỏ hơn cursor hiện có → apply lại event cũ (UI cần dedupe, `Dedupe` của T10a có làm). `observe(u64::MAX)` hai lần cùng trả `InOrder` (`saturating_add`) | `max(cursor, s)`; dùng `checked_add` |

### Chưa kiểm chứng
- **T09 và T07 với UDS/SQLite thật:** chỉ mock transport và repository giả; `crates/client/src/uds.rs` và `crates/transport` (T08) mới có, tôi không review.
- **T05 trên Linux/Windows**, sandbox OS, provider thật (Claude Code/Codex); mock chỉ chạy trên macOS 27.0.
- **T03:** `kill -9` giữa lúc ghi, hiệu năng, DB hỏng một phần.
- **T02:** `Command` với tag số (chưa thử); fixture của T10a ngoài các fixture hiện có.
- **Hiệu lực ca phá:** test tạm nằm ở `/tmp/m2qa` (ngoài repo), kết quả đọc từ output in ra, chưa thành test tự động. Nếu muốn giữ làm hồi quy, Dev-2/Dev-4/Dev-3 chuyển các ca T02-F01, T05-F01, T07-F01, T09-F01/F02 thành test trong crate của mình.
- **`ci-local.sh` đầy đủ:** không chạy lại vì T08 (`apps/server`, `crates/transport`) đang đổi giữa lúc review; chỉ chạy test/clippy/arch theo từng package ở bảng trên.

## M2-T12/T15 · Tự review 2026-12-01

Kết luận PASS cho phạm vi fixture, PARTIAL cho acceptance cần tiếp nối T13/T16c hoặc kiểm native. Không thêm cạnh dependency. Giới hạn 10.000 thread, 256 group, 256 event mỗi run và 64 KiB text fixture ở projection Inspector. Raw/clipboard chia sẻ một bản chiếu theo allowlist, trường văn bản tự do che trước khi lưu cho Inspector. Đã review và ghép các điểm cắm module trong shell của Dev-7, cùng hook envelope/footer/read-state trong Chat T14. Đã xem 5 ảnh Rune, CI đầy đủ exit 0. Chờ QA độc lập. T12 (`docs/delivery/runs/M2/evidence/T12/README.md`) · T15 (`docs/delivery/runs/M2/evidence/T15/README.md`).

## Trạng thái finding sau sửa (2026-12-01, Dev-1; nối thêm, không sửa mục trên)

Crate `runtime` của Dev-3 được sửa theo giao việc của PO (Dev-3 đang dừng). `apps/server/src/wiring.rs` không đụng (Dev-2, T08b).

| Finding | Trạng thái | Thay đổi | Test hồi quy |
|---|---|---|---|
| T07-F01 | **FIXED** (chờ Dev-5 xác nhận) | `RunService::start` đo độ dài **sau escape JSON** (`json_escaped_len`, `MAX_TEXT_JSON_BYTES = 48 KiB`, chừa 16 KiB cho envelope + run id), trả `invalid_request` ngay với thông điệp "message is too large (limit 49152 bytes after encoding)"; text rỗng có thông điệp riêng; không tạo run row khi bị từ chối. `invalid_input` từ host khi đang chạy nay thành `invalid_request` "provider host rejected the input", không còn `provider_failed` chung | `emza-runtime` `start_limit_counts_json_escaped_bytes_and_says_why`; `tests/tests/limits.rs`: `json_escaped_len` khớp serde_json, và text lớn nhất được nhận với 7 bảng ký tự (`"`, xuống dòng, emoji, control, `\`, é, a) vẫn có frame host < 64 KiB |
| T07-F02 | **FIXED** | `emza_transport::error_map::{TABLE, port_to_wire}`: mã runtime/storage → tập protocol; thêm `QUEUE_FULL`, `RUN_BUSY`, `PROVIDER_QUOTA` vào `protocol::error_code`; mã lạ thành `internal` với thông điệp cố định (không lộ đường dẫn) | `error_map::tests` (3): mọi đích nằm trong tập protocol; ánh xạ ghi trong bảng; mã lạ không lộ message |
| T05-F02 | **FIXED ở mức công cụ, CHƯA nối vào daemon** | `emza_plugin_host::env::{ALLOWED_ENV, allowlisted}` (PATH, LANG, LC_ALL, LC_CTYPE, TZ, TMPDIR, EMZA_CHANNEL, EMZA_MOCK_SCENARIO). Hiện `ProviderConfig::new` chỉ đẩy `EMZA_CHANNEL`, nên chưa có rò rỉ; hàm này là chốt chặn cho khi thêm env | `secret_env_is_dropped_by_the_daemon_allowlist` (tiến trình con thật không thấy `AWS_SECRET_ACCESS_KEY`/`OPENAI_API_KEY`; ca đối chứng không lọc thì thấy) |

**Việc còn lại cho Dev-2 (wiring.rs, ngoài vùng của mình):** (1) `wire_error` dùng `emza_transport::error_map::port_to_wire` thay cho match riêng; (2) `ProviderConfig::new` bọc env bằng `emza_plugin_host::env::allowlisted`; (3) thêm test ở `apps/server` cho cả hai. Cho tới khi làm vậy, `queue_full`/`run_busy` vẫn ra wire dưới mã cũ của runtime (đã khớp tên mã mới) còn `E_ALREADY_EXISTS` chưa ánh xạ.

Lệnh: `cargo test -p emza-runtime -p emza-transport -p emza-plugin-host -p emza-tests-harness --offline` exit 0; `scripts/ci-local.sh` exit 0 (log `evidence/review-fixes/ci-local-20261201.txt`).

## Review QA UI M2-T17 (Dev-5 thay Dev-6, 2026-12-01) — T12, T14, T15

Đã đọc code `apps/desktop/src/{sidebar,inspector,banner,chat}`, evidence T12/T14/T15, 2 ảnh T12/T15 (sidebar-light, inspector-dark). Không sửa code. Ca phá chạy trên bản copy `/tmp/m2qa-ui` (test tạm `qa_break` nằm trong 3 file state.rs của bản copy, chưa vào repo). Tôi chưa mở bản native, chưa kiểm tay phím/VoiceOver/IME.

| Task | Verdict | Lý do |
|---|---|---|
| T12 Sidebar (Dev-8) | **PASS headless**, PARTIAL tổng thể | S2-1…S2-6 có test pass. S2-5 mượt native, VoiceOver chưa kiểm. Có 3 finding Minor |
| T14 Chat (Dev-7) | **PARTIAL** | S3-7/S3-8 NOT RUN (cần T16), S3-2 vượt 16 ms ở debug, S3-10/11 một phần. Có 1 finding **Major** (T14-F01) |
| T15 Inspector + banner (Dev-8) | **PARTIAL** | Redaction đứng vững qua ca phá. S5-4 thiếu queue, S5-6/8, S6-1…3 một phần. Có 4 finding Minor |

### Lệnh đã chạy (repo thật, `CARGO_TARGET_DIR=/tmp/m2qa-target-real`)

| Lệnh | Exit | Kết quả |
|---|---:|---|
| `cargo test -p emza-desktop --offline --locked` | 0 | 64 passed (khớp evidence T12/T15; chat 9, slice 22+) |
| `cargo clippy -p emza-desktop --all-targets --offline --locked -- -D warnings` | 0 | sạch |
| `cargo fmt -p emza-desktop -- --check` | 0 | sạch |
| `cargo test -p emza-desktop --offline --locked qa_break -- --nocapture --test-threads=1` (bản copy) | 0 | 10 ca phá chạy, kết quả ở bảng dưới |

### Ca phá

| Ca | Kết quả |
|---|---|
| Inspector: secret trong `error.code`, `error.message`, tên tool, `tool_call_id`, `input_summary` (`sk-live-…`, `Bearer abc123`, `password=hunter2`) | PASS: không có trong Raw JSON; mã lỗi lạ thành `unknown_error` |
| Inspector: timestamp `2026-02-31`, `2026-04-31`, `2026-02-29` (năm 2026) | Chấp nhận, ra số µs khác nhau → T15-F01 |
| Inspector: 400 delta liên tiếp | Giữ 256 event, mất `run.started` khỏi Timeline/Raw (thời gian vẫn đúng vì lưu riêng) → T15-F03 |
| Inspector: `Usage` Provider (5/6) rồi `Usage` Estimate (1/None) sau `run.completed` | Giá trị observed bị ghi đè thành Estimate/None → Unknown → T15-F02 |
| Inspector: `run.started` 2 lần | `start` bị đặt lại, tổng thời gian 1 s thay vì 10 s → T15-F02 |
| Inspector: delta 40.000 × emoji ZWJ rồi delta "tail" | Cắt đúng tại 65.536 byte, UTF-8 hợp lệ, "tail" bị bỏ không báo → T15-F04 |
| Inspector: `seq` nhảy 1→900, `seq=u64::MAX` rồi seq 2 | Nhảy cóc được nhận không cảnh báo (T09 lo gap). Sau `u64::MAX` mọi event bị từ chối (Info) |
| Chat: 64 × 1 MiB delta | Giữ đủ 64 MiB trong `Run.text` → T14-F02 |
| Chat: delta lúc `Interrupting`, sau `Interrupted` | Lúc Interrupting vẫn nối (đúng S3-4: chỉ khóa khi runtime xác nhận); sau Interrupted không nối: PASS |
| Chat: `run.failed` với message `Bearer abc123 /Users/demo/.ssh` | State giữ nguyên chuỗi; view in ra màn hình → T14-F01 |
| Chat: `Usage` input = `u64::MAX`, output = 1 | `checked_add` → Unknown, không panic: PASS |
| Sidebar: tên thread có `\n`, `\0`, U+202E (đảo chiều), U+200B | Đều được nhận → T12-F01 |
| Sidebar: 60 × emoji ZWJ gia đình (300 code point) | Bị từ chối dù chỉ 60 ký tự nhìn thấy → T12-F02 |
| Sidebar: tìm bằng chuỗi NFD với tiêu đề NFC; "İ" | NFD: 0 kết quả → T12-F03. Hoa/thường có dấu: PASS |
| Sidebar: 10.000 thread rồi tạo thêm | Từ chối, `capacity_error=true`, danh sách không đổi: PASS. 300 lần tạo group dừng ở 256: PASS |
| Sidebar: archive 2 lần, chọn thread đã xoá, đổi tên id không tồn tại | Không panic. Đổi tên id không tồn tại trả `true` và đóng hộp thoại → T12-F04 |

### Finding

| Mã | Mức | Owner | Mô tả, file:dòng |
|---|---|---|---|
| T14-F01 | **Major** (bảo mật nhẹ) | Dev-7 | `chat/view.rs:181` và `:194` in `error.code` và `error.message` nguyên bản vào màn hình và nhãn accessibility. T15 coi cùng trường này là không tin cậy và che hết (`inspector/state.rs:129-131`, `:264`). Ca phá: message chứa `Bearer abc123` và đường dẫn vẫn nằm trong state, được render. **Đề nghị**: dùng mã/thông điệp từ danh sách an toàn như `safe_error`, hoặc che message. Đang chỉ có fixture nên chưa lộ thật. Không có kênh ra ngoài máy, nên tôi không đề nghị chặn M2, nhưng phải sửa trước T16c vì khi đó message là của provider thật. **PO quyết định có chặn hay không.** |
| T14-F02 | Minor | Dev-7 | `chat/state.rs:97` `Run.text` không có giới hạn (inspector giới hạn 64 KiB). Provider lỗi có thể làm đầy bộ nhớ. Thêm cap và dấu "đã cắt". |
| T14-F03 | Minor | Dev-7 | `chat/state.rs:76` `Run::apply` không kiểm `run_id`; chỉ inspector kiểm (`inspector/state.rs:88`). Khi T16c có event của nhiều run, event của run khác sẽ nối vào bubble cuối. Hiện không xảy ra vì `Dedupe` khoá theo (run_id, seq) và fixture 1 run. |
| T14-F04 | Minor | Dev-7 | `chat/state.rs:112-123` trạng thái "Đang chạy công cụ" kẹt tới hết run nếu mất `tool.finished` (gap). Cần quy tắc thoát khi có delta hoặc khi có gap. |
| T12-F01 | Minor | Dev-8 | `sidebar/state.rs:181,209` chỉ `trim()`. Tên có xuống dòng, NUL, U+202E (giả đuôi file) và chuỗi chỉ gồm U+200B đều được nhận. Nên chặn ký tự điều khiển/định dạng và coi tên chỉ có ký tự vô hình là rỗng. |
| T12-F02 | Minor | Dev-8 | `sidebar/state.rs:182,210` giới hạn 200 đếm code point (`chars().count()`), không phải grapheme. Emoji ZWJ 60 ký tự thấy được đã bị từ chối. |
| T12-F03 | Minor | Dev-8 | `sidebar/state.rs:241-244` tìm kiếm không chuẩn hoá NFC. Chuỗi NFD dán từ tên file macOS không khớp tiêu đề NFC. T13 chuẩn hoá NFC khi gửi; nên dùng cùng quy tắc cho tìm kiếm. |
| T12-F04 | Minor | Dev-8 | `sidebar/state.rs:208-219` `rename` trả `true` và đóng hộp thoại khi id không còn (thread bị xoá lúc dialog mở). Nên trả false. |
| T15-F01 | Minor | Dev-8 | `inspector/state.rs:308-310` chỉ kiểm tháng 1–12, ngày 1–31. `2026-02-31`, `2026-04-31`, `2026-02-29` được nhận và chuyển thành thời điểm khác. Cần kiểm ngày theo tháng/năm nhuận (hoặc sửa tại `emza_protocol::is_rfc3339_utc`, Dev-2). |
| T15-F02 | Minor | Dev-8 | `inspector/state.rs:102-106` `run.started` thứ hai đặt lại `start` (tổng 1 s thay vì 10 s). `:114-122` `Usage` sau cùng ghi đè hết kể cả khi trường là `None` hoặc nguồn thấp hơn, nên số observed biến thành Unknown. Nên chỉ nhận `run.started` đầu và gộp usage theo trường. Chat footer có cùng kiểu ghi đè (`chat/state.rs:78-89`). |
| T15-F03 | Minor | Dev-8 | `inspector/state.rs:138-140` giữ 256 event cuối, bỏ event đầu như `run.started` mà không báo trên Timeline/Raw. Cần dòng "đã bỏ N event cũ". |
| T15-F04 | Minor | Dev-8 | `inspector/state.rs:110-112` cắt text ở 64 KiB và bỏ các delta sau đó, không có dấu hiệu trên UI. |
| T15-F05 | Info | Dev-8 | Ảnh `inspector-dark.png`: "Thời gian stream 0.000 ms (observed)" khi run chỉ có 1 delta. Nên hiện "—" thay vì số 0 có nhãn observed. Nhãn "Connected/Disconnected" ở thanh trên là tiếng Anh, còn lại tiếng Việt. |

### Đối chiếu acceptance

- **S2-1…S2-6:** có test pass khớp evidence. Không có test tự động cho: kéo trackpad 1.000 dòng native, VoiceOver.
- **S3-1, 3, 4, 5, 6, 9, 12:** test pass. **S3-2:** PARTIAL đúng như evidence (p95 49 ms ở debug, chưa đo native/release). **S3-7, S3-8:** NOT RUN, chờ T16. **S3-10, S3-11:** PARTIAL.
- **S5-1…S5-3, S5-5, S5-7, S5-9, §8:** test pass, ca phá không làm lộ secret. **S5-4:** thiếu mốc queued (đã ghi Unknown). **S5-6, S5-8:** PARTIAL. **S6-1…S6-3:** chỉ mô phỏng.

### Evidence còn thiếu

- **T12:** không có log lệnh riêng (README trỏ `T15/ci-local.txt`, không có exit code của lệnh `--snap`), chỉ 1 ảnh mỗi theme ở trạng thái mặc định. Thiếu ảnh/cây cho tìm kiếm, đổi tên, hộp thoại group, trạng thái empty, `load_error`, danh sách 1.000 dòng, rail/drawer. Không có cây accessibility cho S2-3 dù README nói đã kiểm.
- **T15:** không có log test riêng cho phần inspector/banner (chỉ `ci-local.txt` 3.382 dòng), không có ảnh Raw Events/Timeline/Tools, ảnh banner Reconnecting/Restored, ảnh light cho overlay, không có file cây Rune. Chỉ thấy Overview ở trạng thái Unknown/Disconnected, nên S5-3 (observed), S5-5 (redaction), S6-2 (restored) chỉ có bằng chứng ở test, chưa có ảnh.
- **T14:** evidence đầy đủ hơn (6 ảnh, 6 cây JSON, log headless exit 0). Con số "44/44" trong README T14 khác số hiện tại (64); đó là thời điểm khác nhau, không phải lỗi.

### Chưa kiểm chứng

Bản native (phím, trackpad, VoiceOver, IME), `scripts/ci-local.sh` (không chạy lại), release build, S3-7/S3-8/S6 với daemon thật (T16c), duplicate tên group trên sidebar mới (ca chạy lúc đã đủ 256 group nên kết quả không có giá trị), T13 composer (chưa có).

## Trạng thái finding T14-F01 và finding mới T16c-F01 (TL thay Dev-7, 2026-12-01; nối thêm, không sửa mục trên)

| Finding | Mức | Trạng thái | Thay đổi | Test hồi quy |
|---|---|---|---|---|
| T14-F01 | Major | **FIXED** (chờ Dev-5 xác nhận) | `apps/desktop/src/chat/view.rs` `safe_error`: hiện mã đã biết của `emza_protocol::error_code` cộng `disconnected`/`protocol` của desktop, kèm thông điệp cố định; mã lạ thành `unknown_error · Run gặp lỗi.`. `error.message` không bao giờ được render hay đưa vào nhãn a11y | `chat::tests_composer::t14_f01_error_text_from_the_wire_is_never_shown`: 3 ca (`run.failed` có `Bearer FAKE_tok_123` + `.ssh`, mã lạ `sk-FAKE-in-code`, start bị từ chối). 2 mutation (hiện nguyên message; hiện nguyên mã lạ) đều exit 101. Ảnh native với daemon thật: `evidence/T16c/native-error-masked.png` |
| T16c-F01 | Minor | **FIXED** (chờ Dev-5 xác nhận) | Tìm thấy trên ảnh native: chuỗi không có chỗ ngắt (hash, URL, base64) chạy ra ngoài cửa sổ vì `.wrap()` chỉ ngắt ở khoảng trắng. Thêm `.wrap_anywhere()` (Rune rev `71add23e`) ở thân run (`chat/view.rs`) và đoạn văn rich view (`chat/format.rs`) | `chat::tests_composer::t16c_long_unbroken_token_wraps_inside_the_transcript`: 600 glyph, pha stream/xong/rich phải nằm trong transcript và cao hơn 150 px. Bỏ từng fix thì test fail (22 px, 91 px). Ảnh trước/sau: `evidence/T16c/native-streaming-overflow-before-fix.png`, `native-streaming.png` |

**Còn mở, ngoài vùng của tôi (Dev-8):**

- `inspector/state.rs` `safe_error` chỉ map 3 mã lỗi. Nên dùng chung một hàm với chat để hai nơi hiển thị cùng một lỗi giống nhau.
- `crates/design-system` `StreamText` vẫn dùng `.wrap()`. Chat đã bọc `.wrap_anywhere()` ở ngoài; nên chuyển vào component.
- Ô bảng trong `chat/format.rs` (rộng 144 px) chưa sửa và chưa có test.

Lệnh: `cargo test -p emza-desktop --offline --locked` (81 pass, 1 ignored). `scripts/ci-local.sh` exit 0, 253 pass (`evidence/T16c/ci-local-20261201-f01.txt`). `scripts/dev-desktop.sh --check` exit 0, 3/3 (`evidence/T16c/dev-desktop-check-20261201-f01.txt`).

## T16c rework theo 4 điểm PO (TL thay Dev-7, 2026-12-01 ~22:00; nối thêm)

| Finding | Mức | Trạng thái | Nguyên nhân / thay đổi | Test hồi quy |
|---|---|---|---|---|
| T14-F01 (ca PO) | Major | **FIXED** (chờ Dev-5 xác nhận) | Không đổi code: `safe_error` đã che từ lượt trước. Thêm ca message `"Bearer abc123 /Users/demo/.ssh"` theo PO | `t14_f01_error_text_from_the_wire_is_never_shown`: chuỗi gốc và từng mảnh (`Bearer`, `abc123`, `.ssh`, `/Users/`) không có trong text hay nhãn. Mutation exit 101 |
| T16c-F02: phím không vào ô nhập trên cửa sổ thật | Major | **FIXED** | Sau khi mở app, không có phần tử nào được focus, nên phím người gõ trước khi click (và CGEvent) bị bỏ. Headless không thấy lỗi vì test gửi phím thẳng vào phần tử đã focus. Sửa: `chat/live.rs` `focus_when_shown(composer::INPUT)` khi bootstrap chuyển sang Ready | `t16c_composer_has_focus_after_bootstrap_without_a_click`; mutation exit 101. Native: `evidence/T16c/native-typed-no-click.png`, `native-streaming.png`, `native-done-slow.png` (gõ không click) |
| T16c-F03: nút macOS đè chữ titlebar | Minor | **FIXED** | Dùng `App::titlebar(Titlebar::new(40))` của Rune và padding `Cx::chrome_insets()` hai bên | `titlebar_keeps_clear_of_the_window_controls`; 2 mutation exit 101. Ảnh trước/sau: `window-idle.png` / `native-idle-breadcrumb-statusbar.png` |
| T16c-F04: sidebar live hiện group mẫu "research" | Minor | **FIXED** | `chat/live.rs` thay group mẫu bằng group của thread daemon khi chưa có thread nào (dùng API công khai của sidebar) | `t16c_live_sidebar_has_no_sample_groups`; mutation exit 101 |

- **Điểm 4 (Breadcrumb, StatusBar, Avatar):** header chat dùng `Breadcrumb` (có `Avatar`), footer cửa sổ dùng `StatusBar`. Test `t16c_fixture_chat_has_breadcrumb_header_and_unknown_status_bar` và ca live trong `t16c_bootstrap_lists…`; 4 mutation exit 101.
- **Ghi chú review:** trạng thái kết nối giờ hiện ở 2 chỗ (badge titlebar và `StatusBar`). Có thể bị VoiceOver đọc 2 lần, chưa thử. Design/Dev-8 chọn một chỗ.
- **Lệnh:**
  - `scripts/ci-local.sh` exit 0, 257 pass (`evidence/T16c/ci-local-20261201-rework.txt`).
  - `scripts/dev-desktop.sh --check` exit 0, 3/3 (`evidence/T16c/dev-desktop-check-20261201-rework.txt`).
- **Chưa kiểm:** người gõ thật, A-IME-1…4, VoiceOver.

## T17 follow-up: finding còn mở của T12/T15 + điểm "còn mở ngoài vùng" (Dev-8, 2026-12-02)

| Finding | Mức | Trạng thái | Thay đổi | Test hồi quy |
|---|---|---|---|---|
| Placeholder "Tìm thread…" lệch trên | Minor | **FIXED** | `sidebar/view.rs` `field()` thêm `.align_y(Align::Center)` (Rune `text_align_y`: mặc định top) | ảnh `evidence/T17-fixes/native-inspector-search-{dark,light}.png` |
| T12-F01: tên thread nhận `\n`, `\0`, U+202E, chuỗi vô hình | Minor | **FIXED** | `sidebar/state.rs` `valid_title`: chặn control + `Cf` nguy hiểm (giữ ZWNJ/ZWJ cho emoji/Indic), chặn U+2028/2029, tên chỉ gồm ký tự vô hình coi như rỗng | `sidebar::state::tests::title_rejects_controls_formats_and_invisible_only_text` |
| T12-F02: giới hạn 200 đếm code point, emoji ZWJ bị từ chối | Minor | **FIXED** | Đếm grapheme cluster (`unicode-segmentation`) thay `chars().count()` | `title_limit_counts_graphemes_not_code_points` (60 cụm gia đình ZWJ = 200 grapheme, >200 code point vẫn nhận) |
| T12-F03: tìm kiếm không chuẩn hoá NFC | Minor | **FIXED** | `refresh()` chuẩn hoá NFC cả query lẫn title trước khi `to_lowercase` (`unicode-normalization`) | `search_matches_across_nfc_and_nfd` (cả 2 chiều NFD/NFC) |
| T12-F04: đổi tên id đã xoá trả `true`, đóng dialog | Minor | **FIXED** | `rename()` trả `false` và giữ dialog khi id không còn | `rename_of_a_missing_thread_keeps_the_dialog` |
| Trạng thái kết nối hiện 2 nơi (badge Anh + StatusBar Việt) | Minor | **FIXED** | Bỏ `connection_badge` khỏi titlebar; chỉ còn `StatusBar` với nhãn tiếng Việt (`Health::word`) | `connection_status_lives_only_in_the_status_bar`, `unknown_connection_says_unknown_never_connected` |
| `inspector/state.rs` `safe_error` chỉ map 3 mã (điểm còn mở T16c) | Minor | **FIXED** | Đưa `safe_error` đầy đủ của chat ra `apps/desktop/src/safe_error.rs`, chat và inspector dùng chung; inspector giờ map đủ 10 mã `error_code` + `disconnected`/`protocol` | `inspector::state::tests::failed_run_never_shows_the_wire_message_or_an_unknown_code` (message `Bearer abc123 /Users/demo/.ssh` → `unknown_error`, không lọt vào Raw JSON) |
| T15-F01: `2026-02-31` được nhận | Minor | **FIXED** | `timestamp_us` kiểm ngày theo tháng + năm nhuận (`days_in_month`) | `timestamp_rejects_impossible_calendar_dates` |
| T15-F02: `run.started` thứ hai reset clock; `Usage` Estimate ghi đè Provider | Minor | **FIXED** | `Run::apply` inspector: chỉ nhận `start` đầu; usage nguồn Provider là authoritative, Estimate/Unknown sau đó không ghi đè. `chat/state.rs` `Run::apply` thêm `usage_source` cùng luật cho footer | `duplicate_run_started_does_not_reset_the_clock`, `late_usage_cannot_downgrade_provider_numbers`, `chat::tests::late_usage_cannot_downgrade_observed_tokens` |
| `StreamText` vẫn `.wrap()` (điểm còn mở T16c) | Minor | **FIXED** | `crates/design-system` `StreamText::view` dùng `.wrap_anywhere()`; bỏ `.wrap_anywhere()` ngoài ở `chat/view.rs` | test `s3_9b` + `t16c_long_unbroken_token_wraps…` hiện hữu |
| Ô bảng `chat/format.rs` (144 px) không ngắt từ dài | Minor | **FIXED** | Cell text đổi `.wrap()` → `.wrap_anywhere()` | `s3_9b_table_cells_break_long_words_inside_the_fixed_width` (200 ký tự không ngắt phải wrap, cao > 40 px) |

**Dependency mới:** `unicode-normalization =0.1.26`, `unicode-segmentation =1.13.3` (pin exact, chỉ `emza-desktop` dùng; đã thêm `allow` trong `docs/architecture/dependency-graph.md`, `Cargo.lock` cập nhật). `unicode-segmentation` vốn đã là transitive dep của Rune nên không thêm binary nào ngoài `unicode-normalization`.

**Còn mở (ngoài scope lần này):** T14-F02 (cap `Run.text`), T14-F03 (run_id ở chat), T14-F04 (kẹt ToolRunning), T15-F03 (dòng "đã bỏ N event"), T15-F04 (dấu hiệu cắt 64 KiB), T15-F05 phần "0.000 ms observed" (phần badge tiếng Anh đã hết vì bỏ badge). T15-F02 phần "gộp usage theo trường" chỉ chặn downgrade nguồn, chưa merge từng field.

**Lệnh:**

- `cargo test -p emza-desktop`: exit 0, 95 pass, 1 ignored (`chat::tests_live_daemon`, chạy qua `--check`).
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T17-fixes/ci-local.txt`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T17-fixes/dev-desktop-check.txt`)).
- Ảnh: `evidence/T17-fixes/native-inspector-search-{dark,light}.png` (`--snap` headless; `screencapture` không khả dụng vì terminal thiếu Screen Recording).

## M2-T18 — Design system (Design tự review, 2026-12-02)

**Verdict:** PASS cho phần crate/docs (gate tất định). Review độc lập: **chưa có**. App chưa áp dụng nên "giao diện đạt yêu cầu" **chưa** được xác nhận.
- Test: `cargo test -p emza-design-system` exit 0 (49 pass, gồm HC AAA, focus ring ≥3:1, icon có tên + vùng chạm ≥28 pt, reduced motion, density, gallery 16 appearance). `scripts/ci-local.sh` exit 0.
- Dependency graph: không đổi (không crate mới); rune-kit chỉ qua design-system.
- Finding đã sửa trong lúc làm: HC-light accent `#005A3C` 6.66:1 → `#004D33`.
- Còn mở: xem `docs/ui/design-system-audit.md` mục 5.

## M2-T19 — Design system trong app (TL thay Dev-7/Dev-8, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS (ci-local exit 0; `dev-desktop.sh --check` exit 0; 10 test `t19_*` mới). Review độc lập: **chưa có** (chờ Dev-6). Ảnh là `--snap`, không phải cửa sổ thật.

| Mục PO | Trạng thái | Thay đổi chính | Test headless |
|---|---|---|---|
| 1. Titlebar | **Xong** | `shell/view.rs` `titlebar()` = `kit::titlebar` + `IconButton` ⌘K "Bảng lệnh", "Inspector" (⌘⇧I, pressed khi mở), "Cài đặt" (⌘,); bỏ nút chữ "appearance" | `t19_titlebar_actions_are_named_icon_buttons`, `t19_inspector_toggle_button_and_shortcut_agree` |
| 2. Sidebar | **Xong** (trừ project switcher) | `sidebar/view.rs`: Inbox/My Work/Calendar là `SidebarRow` disabled (opacity, không phải Tab stop), header project (heading), `SidebarHeader` nhóm với nút icon Tạo group/Thread mới; footer "Cài đặt" là `SidebarRow` | `t19_sidebar_uses_kit_rows_and_icon_actions` |
| 3. Header thread | **Xong** | `shell/header.rs` (mới): `Breadcrumb` + `SegmentedControl::as_tabs` 5 tab, chỉ Chat bật; tab `fit` khi pane ≥ 440 + pad, hẹp hơn thì co theo pane (giữ S1-2 ở 400 px) | `t19_thread_header_has_breadcrumb_and_chat_tab_only` |
| 4. Composer | **Xong** (trừ nút `@`) | `chat/composer.rs`: Đính kèm `IconButton` disabled có lý do, Gửi `ARROW_UP` Primary, Dừng `SQUARE`; focus ring theo token; luật T13 giữ nguyên | `t19_composer_toolbar_is_icon_buttons_with_names_and_focus_ring` + test T13 cũ |
| 5. Theme | **Xong** headless | `state.rs` `theme()` từ `Appearance` (prefs `high_contrast`, `compact`) + `cx.is_reduced_motion()`; Settings: Theo hệ thống/Tối/Sáng (phiên), Gọn/Thoải mái và Tương phản cao (lưu prefs) | `t19_settings_switch_contrast_and_density_and_save_them`, `t19_reduced_motion_follows_the_system`, `prefs` round-trip |
| 6. Inspector | **Lệch có chủ ý** | Giữ handle px riêng (360, 320–480, đóng mặc định, nổi dưới 1100); **không** dùng `kit::split_pane` (theo tỉ lệ, chưa đo frame đầu) | `t19_inspector_toggle_button_and_shortcut_agree` (rộng 360) + test S1/S5 cũ |
| 7. Phím tắt, palette | **Xong** (trừ ⌘P) | Palette ⌘K: Thread mới, Cài đặt, chuyển tới ≤6 thread; ⌘N; ⌘⇧I; thứ tự Tab sidebar → tab header → message list → composer → inspector | `t19_palette_switches_thread_and_cmd_n_creates`, `t19_tab_order_reaches_header_tabs_between_sidebar_and_messages` |
| 8. Hover bot | **Xong** | `chat/view.rs` `bot_actions`: Sao chép (clipboard), Thử lại (chỉ failed/interrupted, luôn hiện), Inspect; hiện khi hover/focus trong bubble (`hover_group` + `group_opacity`) | `t19_bot_hover_actions_copy_inspect_and_retry_only_when_failed` |

**Sửa tối thiểu `crates/design-system`** (ghi trong audit mục 4): `kit.rs:12` re-export `KitState`; `components/icon.rs:138` `IconButton` disabled giờ báo cho kit (mờ 0.5, ra khỏi Tab order). Trước đó nút disabled trông như nút bật: đây là **lỗi của T18**, đã sửa.

**`slice_tests.rs`** chỉ đổi assert: 4 chỗ đọc tiêu đề thread qua helper `header_title()` vì tiêu đề giờ nằm trong `Breadcrumb` (lý do ghi ở doc comment). `shell/tests.rs` s1_4 đổi sang chọn Tối/Sáng trong Settings vì nút appearance trên titlebar đã bỏ.

**Tự review (review-checklist):**
- Ranh giới: app chỉ dùng rune-kit qua `emza_design_system::kit`; không thêm dependency; `check-architecture` và `check-graph` exit 0.
- Bảo mật: không đổi luồng dữ liệu; nút Sao chép chép `run.text` đã hiển thị (không chép lỗi wire thô; `safe_error` giữ nguyên). Không credential trong fixture/log.
- Debug-only: `EMZA_DEV_PALETTE` nằm trong `slice_playback.rs` (`cfg(debug_assertions)`), không vào release.
- Rủi ro còn lại (Minor):
  - Palette chưa có ô tìm/lọc.
  - Lựa chọn Tối/Sáng không lưu qua lần mở app.
  - Nút Gửi Primary không phải màu emerald (audit mục 5).

**Chưa kiểm chứng:** VoiceOver, IME thật (A-IME), bàn phím trên cửa sổ thật, bật reduced motion từ macOS, ảnh compact trong app.

**Lệnh:**
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 296 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/ci-local.log`)). Riêng `emza-desktop`: 106 pass, 1 ignored.
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T19-app-design-system/dev-desktop-check.log`)).
- Ảnh: 13 PNG + cây a11y, dark/light/HC × shell idle, chat đã trả lời, inspector mở, ⌘K mở (README (`docs/delivery/runs/M2/evidence/T19-app-design-system/README.md`)).

## M2-T20 — Làm mượt UI theo demo opencode (TL, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS (ci-local exit 0; `dev-desktop.sh --check` exit 0; 12 test `t20_*` mới). Review độc lập: **chưa có** (đề xuất Dev-6). Ảnh là `--snap` offscreen, không phải cửa sổ thật. Bảng 8 điểm và file: Evidence T20 (`docs/delivery/runs/M2/evidence/T20-ui-polish/README.md`).

| Điểm PO | Trạng thái | Test headless |
|---|---|---|
| 1. Bỏ layout hộp, panel bo inset, đèn trên sidebar, nút thu gọn sidebar | **Xong** | `t20_content_is_an_inset_rounded_panel_without_titlebar_band`, `t20_actions_breadcrumb_and_tabs_share_the_panel_header`, `t20_sidebar_collapses_to_the_rail_and_expands_back`, `window_controls_stay_clear_of_sidebar_top_and_panel_header` |
| 2. Cột chat ≤760 giữa, bubble user ≤560 | **Xong** | `t20_messages_and_composer_share_a_centred_reading_column` |
| 3. Composer 2 dòng, placeholder ngắn, gợi ý phím ở tooltip, Gửi emerald | **Xong** | `t20_composer_is_taller_with_short_placeholder_and_accent_send` + test T13 |
| 4. Sidebar ít meta | **Xong** | `t20_sidebar_has_no_section_labels_or_soon_tags`, `t20_thread_meta_rests_hidden_unless_selected_or_hovered` |
| 5. Tab phẳng cùng hàng | **Xong** | `t20_flat_tabs_keep_tablist_semantics_and_wrap_on_narrow_panels` |
| 6. Bot: bỏ "Hoàn tất", "Đã dùng N công cụ ›" | **Xong** | `t20_finished_reply_has_quiet_status_and_collapsible_tools` |
| 7. Status trong footer panel | **Xong** | `t20_status_bar_is_inside_the_content_panel` |
| 8. Token chữ/lưới, không hardcode | **Xong** | `t20_type_scale_reading_ui_caption`; token mới ghi audit mục 4 |

**Finding tự phát hiện từ ảnh (đã sửa):** T20-F01 (Major, đã đóng) `apps/desktop/src/shell/view.rs` `content()`: nền `main` vẽ đè viền trái/phải content panel (rõ ở HC). Sửa: panel `.padding(border_width)`, overlay inspector tính theo bề rộng thân panel. Assert mới đỏ khi bỏ bản sửa, xanh khi có.

**Assert UI cũ đã đổi:** `chat/tests.rs` (Completed không còn chữ, label giữ "Hoàn tất"), `chat/tests_composer.rs` s4_2 (viewport / `MIN_LINES`), `slice_tests.rs` s5_9 (mép phải theo `panel-body`), `shell/tests.rs` s1_1 + test đèn giao thông, `shell/tests_t19.rs` (header/sidebar/màu nền). Lý do ghi tại comment trong test và README evidence.

**Tự review (review-checklist):**
- Ranh giới: chỉ dùng rune-kit qua `emza_design_system::kit`; không thêm dependency; `check-architecture`, `check-graph`, `cargo-deny` exit 0.
- Không hardcode hex trong view đã đổi; số đo mới là token (`size::USER_BUBBLE`, `TAB_INDICATOR`, `CAPTION_ICON`, `PANEL_INSET`) hoặc hằng có tên và lý do (`MAC_LIGHT_H` 14 = đường kính đèn macOS).
- Hành vi giữ nguyên: T13 composer/IME (test T13 xanh), live_source (`--check` 3/3), Tab order (`t20_tab_order_and_shortcuts_survive_the_new_header`, `t19_tab_order_…`), ⌘K/⌘N/⌘⇧I, hover actions, safe_error.
- A11y: trạng thái Completed vẫn là element role status + live region, chỉ không vẽ chữ; tab disabled ra khỏi Tab order, có tooltip lý do; dòng tool là button có `expanded`.
- Pref mới `sidebar_collapsed` lưu cùng file prefs thiết bị, giá trị lạ rơi về mặc định (round-trip test).

**Rủi ro còn lại (Minor):**
- Chế độ rail (< 800): đèn giao thông đè lên góc trên trái viền panel.
- Focus ring ô tìm nằm ở input bên trong, không ở cả hộp viền.

**Chưa kiểm chứng:** vị trí đèn trên cửa sổ macOS thật, VoiceOver đọc trạng thái ẩn, IME thật, bàn phím trên cửa sổ thật.

**Lệnh:**
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS`, 310 pass / 0 fail / 1 ignored (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local.log`)). Riêng `emza-desktop`: 119 pass, 1 ignored.
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check.log`)).
- Ảnh: 9 PNG + cây a11y 1440x900 (dark/light/HC dark × chat, ⌘K, inspector), lệnh ở `snap-commands.log` (9/9 exit 0); ảnh ghép với `demo/opencode/session-top.png` và `session-light.png`.

## M2-T20-fix — Đèn giao thông bị che (TL, tự review, 2026-12-02; nối thêm, không sửa mục trên)

**Verdict:** gate tất định PASS. `ci-local` exit 0 (315 pass / 0 fail / 1 ignored). `dev-desktop.sh --check` exit 0 (3/3). Thêm 5 test mới (4 trong `shell/tests_lights.rs`, 1 trong `layout.rs`). Mỗi phần sửa đã kiểm ngược: gỡ ra thì có test đỏ. Review độc lập: **chưa có** (đề xuất Dev-6). Kiểm bằng số và `--snap` offscreen, **chưa** kiểm trên cửa sổ thật. Chi tiết: Evidence T20 › T20-fix (`docs/delivery/runs/M2/evidence/T20-ui-polish/README.md`).

**Nguyên nhân gốc:** rail cố định 48 pt nên panel bắt đầu ở x = 56, nằm trong dải đèn macOS (x 16–76). Mép và góc bo panel chạy dưới nút zoom. Rủi ro này đã ghi ở mục T20 phía trên ("rail: đèn đè góc panel") nhưng xếp Minor; test T20 chỉ kiểm nội dung header, còn `--chrome` của Rune chỉ đếm chữ/icon/nút.

| Yêu cầu PO | Trạng thái | Test / evidence |
|---|---|---|
| 1. Đèn nằm trên nền cửa sổ khi sidebar mở / thu gọn / hẹp (kể cả 420) / fullscreen | **Xong (số)** | `lights_sit_on_the_window_background_in_every_layout` (12 độ rộng × 2), `collapsed_rail_clears_the_traffic_lights`, `full_screen_keeps_the_rail_narrow_and_moves_below_the_reveal`; 6 snap `fix-lights-*` (`--chrome`: 0 overlapping) |
| 2. Vùng đèn và thanh trên kéo được cửa sổ, double-click zoom | **Xong (số)** | `titlebar_height_drags_and_double_clicks_in_every_layout` (Drag rồi DoubleClick ở 6 điểm × 4 layout; nút trên hàng vẫn nhận click) |
| 3. Test headless từng trạng thái | **Xong** | 4 test `tests_lights` + `layout::rail_widens_to_clear_the_window_controls` |
| 4. Giữ hành vi và test cũ | **Xong** | 120 test cũ của `emza-desktop` vẫn xanh. Không sửa assert nào; chỉ sửa comment sai trong `shell/tests.rs` |

**Quyết định (đảo ngược được, diff nhỏ):**
- Rail rộng `max(48, chrome_insets.leading)`, dùng số Rune báo thay vì hằng 78. Chọn nới rail thay vì đẩy panel xuống ở rail: vẫn giữ panel cao hết cửa sổ và đèn nằm trên nền rail. Với cửa sổ ≥ 1100, quy tắc dock inspector vẫn tính theo 48 vì 28 pt thêm không đổi kết quả; `layout.rs` có test cho điều này.
- Drawer (< 560): demo kit của Rune để đèn trong header của card khi sidebar đóng, nhưng PO yêu cầu đèn trên nền cửa sổ ở mọi trạng thái. Vì vậy hàng header ra khỏi panel, nằm trên nền cửa sổ; panel bắt đầu ngay dưới, chiều cao vùng chat không đổi.
- `titlebar-drag` trong suốt, ở z thấp nhất. Hit-test của Rune bỏ qua phần tử không có handler, nên vùng này nhận nhấn ở chỗ trống còn nút phía trên giữ click.

**Finding:**
- T20-FIX-F01 (Minor, mở). `apps/desktop/src/shell/layout.rs:91`: quy tắc dock inspector vẫn dùng `RAIL` (48), không dùng bề rộng rail thật. Hiện không đổi kết quả (đã có test), nhưng nếu sau này giảm `BP_INSPECTOR_DOCK` thì phải truyền `leading` vào `compute_with`.
- T20-FIX-F02 (Minor, mở, cần UX). Lệch `slice-1-screens.md` §2: trên macOS rail rộng 76, không phải 48; ở drawer, header nằm ngoài panel. Cần Design xác nhận hoặc cập nhật spec.

**Tự review (review-checklist):**
- Không hardcode hex/px mới trong view: dùng `size::PANEL_INSET`, `TITLEBAR_H`, `insets.*`.
- Không thêm dependency.
- `rune`/`rune-kit` chỉ dùng qua API công khai (`Chrome`, `ChromeInsets`, `TitlebarAction`, `Runtime::set_chrome_insets`, `take_titlebar_action`).
- Biến dev `EMZA_DEV_DRAWER` chỉ có trong `slice_playback.rs`, mà module đó chỉ build ở bản debug.

**Chưa kiểm chứng:**
- Đèn trên cửa sổ macOS thật (chủ dự án chạy lại `scripts/dev-desktop.sh`).
- Fullscreen thật (menu bar hiện ra).
- Double-click zoom và kéo cửa sổ thật.
- Windows/Linux (không có máy).

**Lệnh:**
- `cargo test -p emza-desktop --bin emza-desktop -- tests_lights`: 4/4 pass. Kiểm ngược 4 lần (gỡ một phần sửa mỗi lần), mỗi lần có test đỏ.
- `cargo clippy -p emza-desktop --all-targets -- -D warnings` sạch; `cargo fmt --check` sạch.
- `scripts/ci-local.sh`: exit 0 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/ci-local-fix.log`)).
- `scripts/dev-desktop.sh --check`: exit 0 (log (`docs/delivery/runs/M2/evidence/T20-ui-polish/dev-desktop-check-fix.log`)).
- 6 snap dark `--chrome`, 6/6 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T20-ui-polish/snap-commands.log`)).

## M2-T21 — Control polish lần 3 (TL, tự review, 2026-12-02; nối thêm, không sửa mục trên)

**Verdict:** gate tất định PASS. `ci-local` exit 0 (328 pass / 0 fail / 1 ignored). `dev-desktop.sh --check` exit 0 (3/3). Có 13 test headless mới (7 trong `apps/desktop/src/shell/tests_t21.rs`, 6 `t21_*` trong `crates/design-system/src/components/tests.rs`) và 1 assert UI cũ đổi có lý do. 10/10 điểm a–j **xong (headless + `--snap` offscreen)**, **chưa** kiểm trên cửa sổ thật. Review độc lập: **chưa có** (đề xuất Dev-6). Chi tiết: Evidence T21 (`docs/delivery/runs/M2/evidence/T21-control-polish/README.md`).

| Yêu cầu PO | Trạng thái | Test / evidence |
|---|---|---|
| a. Composer phẳng: fill nhạt, viền 1 px, radius 16, không shadow | **Xong** | `t21_composer_frame_is_a_flat_field_with_a_hairline`; ảnh ghép composer |
| b. Chip caption "Context: Unknown" | **Xong** | `t21_context_chip_is_one_caption_line_with_unknown` |
| c. Gửi disabled muted, emerald khi bật | **Xong** | `t21_send_is_muted_when_disabled_and_accent_only_when_enabled`; `chat/tests_t20.rs` (assert đổi) |
| d. Kẹp giấy 16, secondary, thẳng hàng | **Xong** | `t21_attach_glyph_is_16`, `t21_disabled_attach_is_secondary_ink_and_inert` |
| e. Footer có folder + caption 11/16 secondary | **Xong** | `t21_status_bar_has_folder_glyph_and_panel_padding` |
| f. Popover Cài đặt nổi, neo dưới nút | **Xong** | `t21_settings_is_a_raised_popover_under_the_settings_button`; ảnh ghép Cài đặt |
| g. Segmented cao 28, chữ 13 | **Xong** | `t21_segmented_is_28_tall_with_13pt_text_and_a_clear_selection` |
| h. Hàng "Tương phản cao" + switch phẳng | **Xong** | `t21_high_contrast_is_a_setting_row_with_a_flat_switch` |
| i. Tiêu đề caption; Giảm chuyển động chỉ đọc; bỏ câu thừa | **Xong** | `t21_settings_spacing_and_section_captions`, `t21_motion_is_a_read_only_row_and_no_filler` |
| j. Lưới 4 px (16 / 16 / 8) | **Xong** | `t21_settings_spacing_and_section_captions` |
| Thêm: ⌘K dùng cùng popover surface, tiêu đề nhóm caption | **Xong** | `t21_palette_uses_the_popover_surface_and_a_caption_title` |
| Thêm: inspector dock chỉ 1 đường viền | **Xong** | `t21_docked_inspector_has_a_single_edge` |

**Quyết định (đảo ngược được, diff nhỏ):**
- **Popover, segmented, switch là preset của kit**, không vẽ tay: `kit::popover::anchored` + `popover::raised`, `SegmentedControl::fit`, `Switch::flat`. Số đo đặt trong preset `kit::segmented` / `kit::switch` và token `size::POPOVER`, không đặt trong view.
- **Nhãn "Theo hệ thống" → "Tự động"** trong segmented: 3 cột bằng nhau trong 320 làm cắt chữ. "Tự động" khớp "Auto" của demo.
- **Knob switch trắng ở cả 2 theme:** palette kit để knob = màu chữ, nên ở light knob ra màu đen.
- **(d):**
  - Glyph Ghost dùng `text_secondary`, đồng bộ với `Icon`, chip, footer. Việc này đổi cả icon header và hover actions, đậm hơn một chút so với `icon_muted`.
  - Ghost disabled không dim. Chọn vậy thay vì chỉ sửa riêng nút Đính kèm, để mọi glyph Ghost cùng một màu.

**Finding:**
- **T21-F01 (Minor, mở; có từ trước, không phải T21 tạo).** `apps/desktop/src/shell/view.rs:602` và `:613`: `overlay_box` còn số px `420`, `32`, `200`, `64` (bề rộng tối đa palette, lề, bề rộng tối thiểu, top). Đề xuất: thêm token `size::PALETTE` và dùng `space::*`.
- **T21-F02 (Minor, mở, cần UX).** `crates/design-system/src/components/icon.rs`, Ghost disabled: nhìn bằng mắt giống Ghost đang bật. Trạng thái disabled chỉ thể hiện qua không hover, không focus, tooltip lý do và a11y `disabled`. Hiện chỉ áp cho nút Đính kèm. Cần Design xác nhận, hoặc chọn một mức ink riêng cho disabled.
- **T21-F03 (Info).** Popover dark: `surface_raised` gần màu nền cửa sổ; phần tách nền dựa vào viền mảnh + shadow. Cần xem trên compositor thật.
- Đã sửa trong lúc làm: test hover của (d) lúc đầu đo `fill`, vốn là fill gốc chứ không phải overlay, nên pass rỗng. Kiểm ngược bằng nút Ghost đang bật thấy test không đỏ. Đổi sang đo `ElementInfo::hover` thì kiểm ngược đỏ đúng (1.0 ≠ 0.0). Test này cũng bắt được lỗi thật: Ghost disabled dựng ở trạng thái rest vẫn có overlay hover. Đã sửa bằng `.hover(TRANSPARENT).press(TRANSPARENT)`.

**Tự review (review-checklist):**
- Không thêm hex/px mới trong view. Token và preset mới nằm trong `crates/design-system`, có ghi ở audit §4 "Bổ sung T21". Test `no_hex_color_literals_in_apps_desktop` vẫn xanh.
- Không thêm dependency. `rune`/`rune-kit` chỉ dùng qua API công khai (`popover`, `SegmentedMetrics`, `SwitchLook`, `El::hover/press/layer_opacity`, `ElementInfo::hover`).
- Hành vi giữ nguyên, test cũ vẫn xanh:
  - T13 IME, Enter/Shift+Enter, live_source, thứ tự Tab (Đính kèm vẫn `focusable(false)`).
  - ⌘K, ⌘N, ⌘⇧I, hover actions, safe_error, đèn giao thông (T20-fix).
- Biến dev `EMZA_DEV_SETTINGS` chỉ có trong `slice_playback.rs`, module chỉ build ở bản debug.

**Chưa kiểm chứng:**
- Cửa sổ macOS thật: chủ dự án chạy lại `scripts/dev-desktop.sh` và so với 2 ảnh đã gửi.
- Shadow và độ tương phản popover dark trên compositor thật.
- VoiceOver đọc hàng "Tương phản cao" là switch.
- Chưa có review độc lập.

**Lệnh:**
- `cargo test -p emza-design-system t21`: 6/6 pass. `cargo test -p emza-desktop --bin emza-desktop -- t21`: 7/7 pass.
- `scripts/ci-local.sh`: exit 0, mọi gate 0 (fmt, check, clippy, test, doctest, architecture, graph, cargo-deny) (log (`docs/delivery/runs/M2/evidence/T21-control-polish/ci-local.log`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T21-control-polish/dev-desktop-check.log`)).
- 12 snap @2x 1440x900 (dark/light/HC dark × chat, Cài đặt, ⌘K, inspector): 12/12 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T21-control-polish/snap-commands.log`)). 3 ảnh ghép trong `evidence/T21-control-polish/composites/`.

## M2-T22 — Cài đặt thành màn riêng theo mẫu Rune (TL, tự review, 2026-12-02; nối thêm, không sửa mục trên)

**Verdict:** gate tất định PASS. `ci-local` exit 0 (336 pass / 0 fail / 1 ignored). `dev-desktop.sh --check` exit 0 (3/3). Có 13 test headless mới (11 trong `apps/desktop/src/shell/tests_t22.rs`, 2 test theme trong `shell/prefs.rs`) và 3 file test cũ đổi có lý do. Yêu cầu 1–5 **xong (headless + `--snap` offscreen)**, **chưa** kiểm trên cửa sổ thật. Review độc lập: **chưa có** (đề xuất Dev-6). Chi tiết: Evidence T22 (`docs/delivery/runs/M2/evidence/T22-settings-screen/README.md`).

| Yêu cầu PO | Trạng thái | Test / evidence |
|---|---|---|
| 1. Màn riêng trong panel nội dung, không popover/dialog; mở bằng ⌘, / nút header / hàng sidebar / ⌘K; Esc hoặc back về thread cũ, giữ draft; hàng sidebar "Cài đặt" được chọn | **Xong** | `t22_settings_is_a_screen_in_the_content_panel_not_a_dialog`, `t22_every_entry_point_opens_the_same_screen`, `t22_escape_and_back_return_to_the_thread_with_the_draft_and_focus`, `t22_thread_new_thread_and_inspector_leave_settings`, `t22_sidebar_marks_settings_as_the_current_place` |
| 2. Chỉ setting thật; không secret hay đường dẫn; chưa biết thì "Unknown" | **Xong** | `t22_only_real_settings_and_unknown_is_shown` |
| 3. Theme lưu qua lần mở lại app, test round-trip | **Xong** | `theme_round_trips_and_falls_back_to_system`, `theme_survives_a_save_and_load_through_the_file`, `t22_theme_is_saved_and_read_back_after_a_restart` |
| 4. Tab order, focus ring, tên a11y, Esc đóng | **Xong (headless)** | `t22_tab_order_focus_ring_names_and_escape` (thứ tự in trong t22-tests.log (`docs/delivery/runs/M2/evidence/T22-settings-screen/t22-tests.log`)) |
| 5. Giữ hành vi cũ; không hex/px trong view; token ghi audit §4; mỗi thay đổi có test | **Xong** | Mọi test cũ xanh trong `ci-local`; `t22_layout_follows_the_rune_settings_demo`, `t22_controls_segmented_switch_and_motion`, `t22_minimum_width_fits_without_cut_text`; audit §4 "Bổ sung T22" |

**Quyết định (đảo ngược được, diff nhỏ):**
- **Route bằng cờ `settings_open` trong `State`**, không thêm router. Panel nội dung thay main + inspector bằng `settings::screen`; header đổi thành back + tiêu đề giữa. Pref inspector không đổi, nên thoát ra thì inspector về như cũ. Draft nằm trong state chat nên không mất.
- **Focus:** lúc mở, nhớ phần tử đang focus (bỏ qua mục `cmd-*` của palette) rồi `focus_when_shown(back)`; lúc đóng thì `return_focus`.
- **Theme là pref mới `theme=`** (`system|dark|light`), mặc định `system`. Giá trị lạ thì về `system`, không lỗi.
- **Cả panel dùng nền grouped** khi ở Cài đặt: header, trang và status bar cùng một nền xám như demo. Trước đó header light là dải trắng trên trang xám.
- **Thứ tự theme Tự động / Sáng / Tối** theo demo (Auto / Light / Dark).
- **Card, cột, hàng là token và preset trong design-system:** `kit::settings_card`, `Theme::grouped`, `Theme::setting_row_height`, `size::SETTINGS_COLUMN`/`SETTING_ROW`/`SETTING_ROW_COMPACT`, icon `CHEVRON_LEFT`. View không có hex/px mới.

**Finding:**
- **T22-F01 (Minor, mở).** `apps/desktop/src/shell/actions.rs` (`open_settings_tx`): mở Cài đặt từ ⌘K thì không có đích trả focus (lúc đó focus nằm ở mục palette nên bị lọc). Esc thoát ra thì app không đặt focus có chủ đích; điểm Tab tiếp theo trên cửa sổ thật chưa đo. Đề xuất: nhớ focus trước khi mở palette, hoặc rơi về composer của thread đang mở.
- **T22-F02 (Info).** `crates/design-system/src/lib.rs:205` `size::POPOVER` không còn nơi dùng sau khi bỏ popover Cài đặt. Giữ lại để T22 không đụng API công khai của design-system; xoá khi có popover khác hoặc ở lần dọn token.
- **T22-F03 (Info, giới hạn test).** Headless đưa phím vào qua `Runtime.on_key` (fallback); app thật dùng `App::on_key_capture(actions::on_key)`. Cùng hàm `actions::on_key`, nhưng đường capture trên cửa sổ thật chưa có test (hook capture của Rune là `pub(crate)`).
- **T21-F01 vẫn mở:** `overlay_box` còn số px (palette ⌘K). T22 không đụng.
- Đã sửa trong lúc làm:
  - Test nhãn hàng ban đầu gom cả chữ của segment → lọc theo con trực tiếp của card.
  - Test Tab hỏng vì key `segment0` trùng giữa hai segmented → nhận diện điểm dừng theo path.
  - Ảnh light lệch mẫu (header trắng) → fill panel = nền grouped; có assert trong `t22_layout_follows_the_rune_settings_demo`.

**Tự review (review-checklist):**
- Không thêm dependency. `rune`/`rune-kit` chỉ dùng qua API công khai: `Tx::focus_when_shown`, `return_focus`, `focused`, `SegmentedControl::help`, `Switch::flat`, `El::checked`/`press_on_return`.
- Không hex/px mới trong view. Token mới ghi ở `docs/ui/design-system-audit.md` §4 "Bổ sung T22"; `no_hex_color_literals_in_apps_desktop` xanh.
- Không hiện đường dẫn hay secret: hàng Runtime chỉ có 3 giá trị cố định ("Cục bộ", "Dữ liệu mô phỏng", "Unknown"), test có danh sách từ cấm (`/`, `.sock`, token…).
- Hành vi giữ nguyên, test cũ vẫn xanh: T13 IME, live_source, Tab chat, ⌘K/⌘N/⌘⇧I, hover actions, safe_error (T14-F01), đèn giao thông (T20-fix).
- Assert đổi (lý do ghi trong comment): `shell/tests.rs` s1_4 (thứ tự segment), `shell/tests_t19.rs` (Esc thay `close_overlays` đã bỏ), `shell/tests_t21.rs` (bỏ 5 test popover; kiểm f–j chuyển sang T22).

**Chưa kiểm chứng:**
- Cửa sổ macOS thật: chủ dự án chạy `scripts/dev-desktop.sh`, bấm ⌘, rồi so với ảnh ghép.
- Bàn phím thật (đường `on_key_capture`) và VoiceOver đọc hàng "Tương phản cao" là switch.
- Đổi theme hệ thống lúc đang chạy khi chọn "Tự động": chỉ test qua `--theme` của Rune và runtime headless.
- Chưa có review độc lập.

**Lệnh:**
- `cargo test -p emza-desktop --bin emza-desktop -- t22 prefs --nocapture`: 19/19 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/t22-tests.log`)).
- `scripts/ci-local.sh`: exit 0, mọi gate 0 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/ci-local.log`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T22-settings-screen/dev-desktop-check.log`)).
- 5 snap @2x (1440x900 dark/light/HC dark, 420x800 dark/light): 5/5 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T22-settings-screen/snap-commands.log`)). 2 ảnh ghép [T21 | T22 | demo] trong `evidence/T22-settings-screen/composites/`.
- **Blocker:** không.

## M2-T23 — Dialog sidebar theo preset kit Rune (TL, tự review, 2026-12-02; nối thêm, không sửa mục trên)

**Verdict:** gate tất định PASS.
- `ci-local` exit 0 (350 pass / 0 fail / 1 ignored); `dev-desktop.sh --check` exit 0 (3/3).
- 14 test headless mới: 13 trong `apps/desktop/src/shell/tests_t23.rs`, 1 unit test `clamp_title` trong `sidebar/state.rs`.
- 1 assert cũ đổi, có lý do (`slice_tests.rs` s2_3).
- Yêu cầu 1–5 **xong (headless + `--snap` offscreen)**, **chưa** kiểm trên cửa sổ thật.
- Đóng luôn T22-F01 và T21-F01.
- Review độc lập: **chưa có** (đề xuất Dev-6).
- Chi tiết: Evidence T23 (`docs/delivery/runs/M2/evidence/T23-dialog-polish/README.md`).

| Yêu cầu PO | Trạng thái | Test / evidence |
|---|---|---|
| 1. Mọi dialog tự vẽ thành `rune_kit::Dialog`: scrim, căn giữa, `.fit()`, ✕ có `close_label` tiếng Việt | **Xong** | `assert_kit_dialog` dùng trong 5 test (role, tên, scrim 1440x900, tâm lệch <1 pt, rộng ≤ `size::DIALOG`, ✕ "Đóng"); "Thao tác thread" thành kit `Menu` (ADR-T23-1) |
| 2. Title + mô tả secondary; input kit viền mảnh; hàng nút phải: Hủy ghost, primary emerald, tắt khi tên rỗng; archive destructive; lỗi caption danger dưới input | **Xong**, lệch chữ spec 2 điểm (F02, F03) | `t23_group_dialog_is_the_kit_dialog_with_a_disabled_primary`, `t23_archive_dialog_uses_the_destructive_preset`, `t23_title_field_limits_graphemes_and_shows_the_error_as_a_caption` |
| 3. Enter submit; Esc / click ngoài / ✕ đóng; focus vào input khi mở và trả về khi đóng; tạo group xong thì scroll + focus group mới; giữ IME, đèn, Settings, phím tắt | **Xong (headless)** | `t23_group_dialog_submits_with_enter_and_focuses_the_new_group`, `t23_every_way_out_closes_the_group_dialog_and_returns_focus`, `t23_rename_dialog_saves_with_enter_and_returns_to_the_row`, `t23_every_way_out_closes_the_rename_dialog_and_returns_to_the_row`, `t23_title_field_keeps_ime_composition`; test T13, T20-fix, T22 cũ vẫn xanh |
| 4. Audit overlay khác, chuyển sang preset kit, ghi lại đã sửa gì | **Xong** | Bảng "Audit overlay" trong evidence; `t23_right_click_opens_the_kit_context_menu`, `t23_menu_pin_and_rename`, `t23_palette_geometry_is_tokens` |
| 5. Không hex/px trong view; token mới ghi audit §4; test headless cho từng dialog | **Xong** | `no_hex_color_literals_in_apps_desktop` xanh; audit §4 "Bổ sung T23"; `t23_high_contrast_overlays_keep_an_edge` |
| T22-F01 (nếu nhỏ) | **Đã sửa** | `t23_leaving_settings_opened_from_the_palette_returns_to_the_composer` |

**Quyết định (đảo ngược được, diff nhỏ):**
- **ADR-T23-1: "Thao tác thread" là kit `Menu` ngữ cảnh tại con trỏ, không phải Dialog.**
  - Khớp `docs/ui/slice-1-screens.md` §S2 ("chuột phải: Pin/Unpin, Đổi tên, Archive (xác nhận)") và cách macOS làm.
  - Mục Lưu trữ có màu danger và vẫn qua dialog xác nhận.
  - Đảo ngược: đổi `actions_menu` sang `kit::dialog`, khoảng 30 dòng.
- **ADR-T23-2: ⌘K giữ dạng launcher không scrim** (như Spotlight, không phải dialog xác nhận). Chỉ đổi px sang token `size::PALETTE`, `space::LG`, `TITLEBAR_H + space::MD`.
- **ADR-T23-3: `kit::root` luôn bọc `shell-root`,** kể cả khi layer rỗng, để element path không đổi khi dialog mở hay đóng.
- **Preset dialog nằm trong design-system,** app không tự ghép: `kit::overlay`, `dialog`, `dialog_body`, `dialog_actions`, `primary`, `primary_button`, `dialog_button`. Nhờ vậy dialog sau dùng lại được.
  - `kit::primary` là nguồn chung cho nút Gửi (`IconButton` Primary) và nút primary của dialog. Nút Gửi trông như cũ, test T20/T21 vẫn xanh.
- **Trả focus dùng `El::focus_return(key)` của Rune** trên body dialog, thay cho việc tự nhớ origin trong state.
  - Group dialog trả về `new-group`; rename và archive trả về row thread.
  - Tạo group xong thì `scroll_into_view_in(LIST)` rồi `focus_when_shown(group)`.
- **`clamp_title` cắt theo grapheme** và bỏ qua khi IME đang soạn. Lỗi hiện dưới ô nhập với role `alert`, chữ caption màu danger, và đặt làm `description` của input.

**Finding:**
- **T23-F01 (Minor, mở).** Menu ngữ cảnh chỉ mở bằng chuột phải, chưa có phím. Hành vi cũ cũng vậy.
  - Rename có F2, nhưng Ghim và Lưu trữ chưa làm được bằng bàn phím.
  - Đề xuất: ⇧F10 hoặc phím Menu trên row, ở task sau.
- **T23-F02 (Info, lệch chữ spec).** Mô tả dialog dùng style mô tả của kit (UI 13/20), không phải caption 11 pt, vì kit không có tham số đổi font mô tả.
  - Màu đã map sang `text_secondary`.
  - Chuyển mô tả vào body thì được caption nhưng mất `description` a11y, nên không làm.
- **T23-F03 (Info, lệch chữ spec).** Title giữ mặc định của kit: 15/20 medium khi có mô tả, `ui_medium` khi không có. Đổi được bằng `DialogMetrics.title` nếu PO muốn.
- **T23-F04 (Info, nội dung).** "Lưu trữ" ở slice 1 gỡ thread khỏi danh sách và chưa khôi phục được. Mô tả dialog nói thật điều này; việc đổi tên gọi do PO quyết.
- **T23-F05 (Info).** Snap không có caret hay focus vì hook dev mở dialog trước frame đầu tiên. Focus đã có test headless kiểm. Điểm (120, 444) của `EMZA_DEV_DIALOG=menu` nằm trong hook debug, không phải view.
- **Đóng:**
  - T22-F01: `open_settings_tx` rơi về `COMPOSER_INPUT` khi mở từ mục `cmd-*` và đang có chat.
  - T21-F01: `overlay_box` không còn số px.
- **Đã sửa trong lúc làm:**
  - Test lấy nhầm `k.c.text_danger` (không tồn tại) → `k.c.danger.fg`.
  - Assert "menu không có scrim" sai: kit có lớp bắt click trong suốt → kiểm fill `TRANSPARENT` và kiểm click ngoài không lọt xuống row.
  - Tên group mới không phải text node → kiểm `label` của row group.
  - `ci-local` lần đầu lỗi `fmt` → `cargo fmt --all`, chạy lại PASS.

**Tự review (review-checklist):**
- Không thêm dependency. App chỉ dùng `rune-kit` qua `emza_design_system::kit` (thêm re-export `root`).
- API Rune dùng đều là API công khai: `Dialog::{fit,width,description,close_label,on_close}`, `Menu::{at,open,on_close_tx,label}`, `MenuItem::{danger,shortcut}`, `TextInput::{invalid,description,on_submit}`, `El::{focus_return,press_on_return,disabled}`, `Tx::{focus_when_shown,return_focus,scroll_into_view_in}`.
- Không hex/px mới trong view. Token và preset mới ghi ở audit §4 "Bổ sung T23"; `no_hex_color_literals_in_apps_desktop` xanh.
- Ranh giới: code dialog cũ (`dialog`, `dialog_panel`) đã xoá hẳn, không để code chết. `field()` vẫn dùng cho ô tìm thread.
- Hành vi giữ nguyên, test cũ xanh: T12 (S2), T13 IME, T19 palette, T20-fix đèn, T21, T22.
- Assert đổi (lý do ghi trong comment): `slice_tests.rs` s2_3. Kit `TextInput` đặt focus vào editor con `input` bên trong `rename-title`, nên test kiểm key `input` và path có segment `rename-title`.

**Chưa kiểm chứng:**
- Cửa sổ macOS thật: scrim, bóng, animation, click ngoài bằng trackpad, chuột phải bằng ctrl-click hoặc hai ngón.
- VoiceOver đọc dialog (tên, mô tả) và lỗi `alert`.
- IME thật (Telex) với cửa sổ chọn ký tự. Headless chỉ giả lập `Preedit` / `Commit`.
- Enter trên nút qua đường `on_key_capture` thật (giới hạn như T22-F03).
- Chưa có review độc lập.

**Lệnh:**
- `cargo test -p emza-desktop --bin emza-desktop -- t23 s2_ clamp_title --nocapture`: 23/23 pass, exit 0 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/t23-tests.log`)).
- `scripts/ci-local.sh`: exit 0, `CI-LOCAL: PASS` (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/ci-local.log`)).
- `scripts/dev-desktop.sh --check`: exit 0, 3/3 (log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/dev-desktop-check.log`)).
- 15 snap @2x 1440x900 (light, dark, HC dark × group, group-text, rename, archive, menu): 15/15 exit 0 (snap-commands.log (`docs/delivery/runs/M2/evidence/T23-dialog-polish/snap-commands.log`)).
- 2 ảnh ghép [owner | sau | kit demo] trong `evidence/T23-dialog-polish/composites/`.
- **Blocker:** không.

## M2-T24 — Rune kit là nền UI (TL, tự review, 2026-12-02; nối thêm, không sửa mục trên)

**Verdict:** gate tất định PASS. Yêu cầu 1–6 của PO đã xong. Chưa migrate màn nào, đúng phạm vi.
- `ci-local` exit 0 (357 pass / 0 fail / 1 ignored), có 2 gate mới. `dev-desktop.sh --check` exit 0 (3/3).
- Review độc lập: **chưa có**. Đề xuất DevOps review gate/guard, Security review phần feature.
- Chi tiết: Evidence T24 (`docs/delivery/runs/M2/evidence/T24-rune-kit-foundation/README.md`).

| Yêu cầu PO | Trạng thái | Evidence |
|---|---|---|
| 1. Lấy đủ kit, đề xuất feature, deny từng feature, giữ rev | **Xong** | ADR-0017 mục 5; `features/deny-*.log` exit 0 ×5; rev `71add23` không đổi |
| 2. ADR-0017, ranh giới, sửa chuẩn + review-checklist | **Xong** | ADR-0017 (A: lớp mỏng + `pub use rune_kit::*`); 4 file `docs/engineering/*` |
| 3. Catalog | **Xong** | `docs/ui/rune-kit-catalog.md`; kiểm ngẫu nhiên 10 tham chiếu `file:dòng` với source rev pin, khớp cả 10 |
| 4. Gap audit | **Xong** | `docs/ui/rune-kit-gap-audit.md` (38 dòng, rủi ro IME / đèn / `live_source` / `safe_error` / phím theo từng dòng) |
| 5. Kế hoạch T25+ | **Xong** | `plan.md`, `break-task.md` M2-T24…T31; ảnh ghép `composites/` |
| 6. Guard + test | **Xong** | `xtask/src/ui_kit.rs`, 7 test, self-test exit 1 |

**Quyết định (đảo ngược được):**
- Ranh giới A thay vì B (app gọi kit trực tiếp). Lý do: giữ một chỗ map theme, HC và nhãn a11y tiếng Việt. Rule `check-architecture` không đổi. Đảo ngược: bỏ glob re-export.
- Guard theo kiểu ratchet thay vì chặn tuyệt đối: 26 dòng hiện có nằm trong baseline để ci xanh ngay, mỗi lát phải hạ baseline của mình. Nếu chặn tuyệt đối thì T24 phải sửa luôn mọi màn, sai phạm vi.
- `hand-role` chỉ bắt role tương tác (13 role). Role cấu trúc (`heading`, `group`, `region`, `list`…) không bị bắt vì kit không thay được.

**Finding:**
- **T24-F01 (Minor, mở).** Guard grep theo dòng, nên không bắt component chỉ vẽ chữ hay khung (MessageBubble, Breadcrumb, StatusBar) và không hiểu macro hay builder tách nhiều dòng. Bù lại: gap audit liệt kê đủ, review-checklist có mục kit. Muốn chặt hơn thì cần guard theo AST (`syn`), chưa làm.
- **T24-F02 (Minor, mở).** `pub use rune_kit::*` làm API kit lộ nguyên ra app, nên lên rev có thể gãy ở nhiều chỗ. Đã chấp nhận trong ADR-0017: rev pin và lên rev phải có ADR.
- **T24-F03 (Info).** Kit có nhãn a11y cố định tiếng Anh (`"Notifications"`, `"Sidebar"`, `"Inspector"`), ghi là `GAP-07`. Cần đề xuất upstream, không vá source vendored.
- **T24-F04 (Info).** Mô hình phím của kit `Sidebar` (một Tab stop) khác S2-3. Design và BA-1 cần chốt trước T25.
- **Đã sửa trong lúc làm:**
  - Doc đầu `kit.rs` mô tả sai `Dialog`/`Toast`, đã viết lại theo source.
  - Hint của guard nhắc tới Sheet/Drawer mà kit không có, đã sửa.
  - Import tường minh `SegmentedMetrics`/`SwitchLook` bị glob che, đã bỏ.

## M2-A2 — Finding backend của run 1 (TL thay Dev-2, Dev-4, Dev-3, tự review, 2026-12-02; nối thêm, không sửa mục trên)

**Verdict:** gate tất định PASS (cùng lần chạy `ci-local` và `dev-desktop --check` với T25, xem bên dưới; A2 không có lần chạy riêng). Chưa có review độc lập. 12 mutation, mỗi cái đưa đúng một lỗi trở lại, đều làm test hồi quy đỏ (`evidence/A2-backend-findings/mutation.log`, chạy lại bằng `scripts/mutate.py`). TL làm thay: Dev-2 (`crates/protocol`), Dev-4 (`crates/client/**` gồm `examples/`, `crates/storage`, `scripts/e2e-slice.sh`), Dev-3 (chỉ comment doc trong `crates/application/src/ports.rs`).

| Finding | Trạng thái | Thay đổi | Test hồi quy (đỏ khi bỏ bản sửa) |
|---|---|---|---|
| T02-F01 (Major) | **FIXED** (chờ Dev-5 xác nhận) | `Event`, `Command`, `ThreadCommand`, `Reply` đọc `type` qua `strict_tag!`: sau khi serde đọc theo chỉ số, bọc thêm một lần đọc `type` thành `String`. JSON hợp lệ và tag lạ dạng chuỗi (`Unknown`) không đổi. Đã báo parent là FYI (quy tắc 3) | `emza-protocol` `tests/fixtures.rs::a_non_string_type_tag_is_rejected_by_every_tagged_wire_type` (14 giá trị tag × 5 kiểu), mutation `T02-F01` |
| T02-F02 | **PARTIAL** | `is_rfc3339_utc` kiểm lịch thật (tháng, ngày của tháng, năm nhuận, giờ, phút, giây ≤ 60); `EventEnvelope::validate()` (id rỗng, `seq` 0, thời gian sai) | `rfc3339_checks_the_calendar`, `validate_refuses_empty_ids_seq_zero_and_impossible_times`; client `invalid_envelopes_are_dropped_and_counted`. **Chỉ gọi ở client**: server dựng event từ code first-party, chưa gọi `validate()` ở transport; QA có thể không đồng ý |
| T03-F02 | **FIXED** | `append_run_event` trong một transaction IMMEDIATE: `seq` phải là `max+1` (đầu tiên là 1), run đã terminal thì từ chối. Mã mới `E_SEQ_GAP`, giữ `E_DUPLICATE_SEQ`, `E_INVALID_STATE`. Runtime ghi event terminal trước rồi mới ghi state, nên thứ tự đó vẫn hợp lệ | `emza-storage` `a_runs_log_is_gapless_and_starts_at_one`, `a_finished_run_takes_no_more_events` |
| T09-F01 | **FIXED** | `Client` chỉ giữ cursor cho run đã `subscribe` hoặc đã nhận `ack` của `start_run` của chính nó (đọc `ack` ngay trước event cùng poll). Event của run khác bị bỏ | `events_of_an_unsubscribed_run_are_ignored_and_make_no_cursor` (2 000 run lạ), `the_ack_of_run_start_starts_tracking_its_run` |
| T09-F02 | **FIXED** | `RunLost` là trạng thái cuối (`lost`): bỏ event cho tới khi UI `subscribe` lại; reconnect không resubscribe run đã mất | `a_lost_run_stays_lost_until_the_ui_subscribes_again` (1 `RunLost`, ≤ 4 subscribe, thay vì 7 và 25) |
| T09-F03 | **DECIDED, không sửa phần kết nối** | Thêm đường server báo mất run: lỗi `replay_unavailable` hoặc `invalid_request` trả lời `run.subscribe` thì `RunLost`. Kết nối **không bao giờ ra `lost`**: `slice-1-screens.md` §7 ghi "vô hạn lần", nên đây là đúng spec, không phải lỗi. QA có thể không đồng ý | `a_subscribe_the_server_refuses_ends_the_run_as_lost` (gồm 200 lần reconnect vẫn `Reconnecting`) |
| T09-F04 | **FIXED** | `subscribe(run, Some(s))` không hạ cursor; `observe` dùng `checked_add` (sau `u64::MAX` mọi thứ là trùng) | `subscribing_with_an_older_cursor_does_not_apply_events_twice`, `nothing_follows_u64_max` |
| T05-F01 | **BLOCKED-PARENT** | Cần `process_group(0)` (std) cộng `killpg` (`nix` feature `signal`, đã có ở workspace); chờ parent duyệt thêm dependency cho `crates/plugin-host` | chưa |
| T16b | **Xong** | `e2e-slice.sh` thêm 4 phần chạy trên daemon thật: interrupt giữa run (`slow`) ra `run.interrupted`; provider không hỗ trợ (`no_interrupt`) bị từ chối `interrupt_unsupported` rồi run xong; kill -9 daemon rồi khởi động lại cùng socket và DB mà client hồi phục (Disconnected → Reconnecting → Resumed, event liền, không trùng, phát lại từ DB là bản mở rộng của những gì client đã thấy); SIGTERM rồi khởi động lại thì run đã xong phát lại byte-giống. Hai chế độ mới trong example (`interrupt`, `watch-reconnect`, `replay`) | `scripts/e2e-slice.sh --real`: exit 0, 36 PASS, `leftover=0` (log (`docs/delivery/runs/M2/evidence/A2-backend-findings/e2e-real.log`)); `--self-check` exit 0, 4 phần được ghi SKIPPED, không giả PASS |

**Test cũ đổi setup (assert giữ nguyên):** 7 test trong `crates/client/tests/client.rs` (`normal_run_applies_in_order`, `duplicates_are_dropped`, `unknown_event_is_applied_and_keeps_cursor`, `gap_resubscribes_once…`, `persistent_gap_ends_as_run_lost`, `disconnect_backoff_then_resume…`, `poll_is_bounded_per_call`) gọi `subscribe(run)` trước khi nạp event, vì event của run chưa subscribe nay bị bỏ (T09-F01). `Client::interrupt` trả `Result<String, _>` (request id) thay vì `Result<(), _>`, để biết `error` nào là của nó; chỗ gọi trong desktop dùng `.is_ok()` nên không đổi.

**Giới hạn:** chưa kiểm với provider thật, Linux, tải song song. `--check` (desktop live ↔ daemon thật) exit 0, 3/3: bản `Client` chặt hơn vẫn nhận event qua `ack` của `start_run`.

## M2-T25 — Shell, sidebar, header sang kit Rune (TL thay Dev-7/Dev-8, tự review theo `review-checklist.md`, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `scripts/ci-local.sh` exit 0 (389 pass, 0 fail, 1 ignored; desktop 174 + 1 ignored), `scripts/dev-desktop.sh --check` exit 0 (3/3), `check-ui-kit` OK (baseline 26 → 13 dòng). Chưa có review độc lập (đề xuất Dev-6 UI, DevOps guard). **Chỉ kiểm headless và offscreen**: chưa nhìn cửa sổ macOS thật, trackpad, fullscreen thật, VoiceOver. Chi tiết: Evidence T25 (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/README.md`), POC: POC.md (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/POC.md`).

**Quyết định (đảo ngược được):**
- **Khung là `SplitView`** (POC 10 test): docked = `SplitView` + sidebar pane + inspector pane; rail = rail tự vẽ cạnh `SplitView` không sidebar (`GAP-12`); drawer < 560 = dải toolbar trên nền cửa sổ + drawer tự vẽ (`GAP-09`); inspector nổi < 1100 = tự vẽ (`GAP-09`). Rail không bị bỏ (quyết định parent 2026-12-02); ADR-0017 ghi ngoại lệ ở trạng thái **chờ TL duyệt**.
- **`PaneState` là nguồn sự thật** cho độ rộng và trạng thái mở/đóng của sidebar và inspector. Kit không có callback "thả tay", nên `State::sync_prefs` (gọi trong `poll`) chép vào `prefs` rồi lưu khi không còn grip nào đang giữ. Kéo cạnh sidebar xuống dưới nửa mức tối thiểu (100 pt) thì pane đóng (hành vi mới của kit, kiểu AppKit): ánh xạ sang rail; trong lúc kéo, view giữ bố cục cũ để grip không bị gỡ giữa chừng (kit sẽ huỷ cú kéo).
- **S2-3 theo kit** (parent 2026-12-02): danh sách là một Tab stop, vào ở hàng đang chọn; ↑/↓ di chuyển và **chọn** (`focus_follows`), Home/End về hai đầu, F2 đổi tên. Không thêm →/←. Hai điều kit không có mà quyết định "Enter/Space mở/đóng group" cần: (1) `SidebarHeader` của kit `focusable(false)`, chỉ chuột; nên group là `SidebarRow` (`listitem` bấm được), ↑/↓ đi qua không bật tắt (`tx.by_keys()`), Enter/Space bật tắt trong `on_key`; (2) kit chỉ cho hàng "hiện hành" (được chọn) giữ focus, mà group không bao giờ được chọn, nên `sidebar.cursor_group` đánh dấu group đang có con trỏ làm hàng hiện hành (`focus_selected`). ↑/↓ chọn thread nhưng **không** đóng drawer/Settings/palette (`select()` cũ đóng ngay ↓ đầu tiên); Enter, Space hoặc click mới mở hẳn.
- **T23-F01 (menu ngữ cảnh bằng phím): FIXED.** Rune core gọi `on_secondary_press` của phần tử đang focus khi bấm phím Menu hoặc Shift+F10, tại góc dưới-trái của phần tử; Esc đóng và trả focus về hàng. Không đặt phím riêng. `t25_menu_key_and_shift_f10_open_the_thread_menu_below_the_row` (cả hai phím, kiểm toạ độ menu và focus sau Esc; mutation đỏ). Hành động a11y `ShowContextMenu`: mọi hàng thread đều có (`t25_every_thread_row_offers_the_show_context_menu_action`); **chạy hành động đó chưa kiểm được** (Rune chỉ cho gọi trong test của chính Rune), VoiceOver BLOCKED-USER. **Bàn phím MacBook không có phím Menu; Shift+F10 phải bấm kèm fn** (fn+Shift+F10).
- Nút thu gọn là nút của kit (`sidebar-toggle`, `in_header`), nhãn tiếng Việt, không hiện phím (⇧⌘B chưa nối, sẽ là phím tắt mới). Lệnh nút rail ở `GAP-12` mở lại sidebar.
- Search là `TextInput` có kính lúp và nút xoá; Esc xoá chữ trước khi đóng gì khác (`actions::on_key` nhường Esc cho field khi có chữ), giới hạn 200 grapheme như ô tên. IME: `t25_search_takes_ime_input_and_filters_the_list` (preedit rồi commit Telex mô phỏng, Nhật). Vẫn là IME mô phỏng; A-IME-1…4 BLOCKED-USER.
- Meta của thread (ghim, số trả lời, dấu xong, thời gian) giữ hiện khi hover/chọn như T20 (đặt vào `SidebarRow::trailing`); dấu cần luôn thấy dùng slot status của kit (spinner, chấm cảnh báo, chấm chưa đọc).
- Tab "Chat/Tasks/…" là `SegmentedControl::as_tabs` (khoá `segment{i}` giữ); bỏ DS `TabBar`.

**Assert cũ đã đổi (liệt kê bằng `rg T25` trong test, lý do ghi ngay tại chỗ):**
| File | Test | Đổi gì, vì sao |
|---|---|---|
| `shell/tests.rs` | `s1_3_sidebar_resize…` | tay nắm `sidebar-resize` (button) → kit `sidebar-grip` (separator, Tab stop); đọc `PaneState` thay `prefs`, kiểm `sync_prefs` lưu sau cú kéo |
| `shell/tests_t19.rs` | `t19_sidebar_uses_kit_rows…` | role Thread mới/Tạo group `button` → `listitem` (role của kit, không gắn tay) |
| `shell/tests_t20.rs` | `t20_content_is_an_inset…` | nền sidebar: so `shell` của kit với `shell-root` (sidebar không còn tô nền riêng) |
| `shell/tests_t20.rs` | `t20_flat_tabs…` | tab bị khoá: kit làm mờ bằng màu chữ, không bằng opacity phần tử, nên kiểm tooltip lý do |
| `shell/tests_t20.rs` | `t20_sidebar_has_no_section_labels…` | role `listitem`; ô tìm là `thread-search` (kit `TextInput`) |
| `shell/tests_t20.rs` | `t20_sidebar_collapses_to_the_rail…` | nút `sidebar-collapse` → `sidebar-toggle` của kit, hàng `sidebar-top` → `sidebar-titlebar` |
| `shell/tests_t20.rs` | `t20_tab_order_and_shortcuts…` | **T25-F01**: nút thu gọn của kit là overlay cuối nên Tab tới nó sau cùng; assert còn "là Tab stop" |
| `shell/tests_t21.rs` | `t21_docked_inspector_has_a_single_edge` | inspector là pane kit bên cạnh thẻ: grip `inspector-grip` không vẽ gì, nội dung không viền riêng, viền duy nhất là của thẻ |
| `shell/tests_t22.rs` | `t22_settings_is_a_screen…`, `…minimum_width…` | tiêu đề là `title` của kit toolbar (không role heading), dải được đặt tên theo nó |
| `shell/tests_t22.rs` | `t22_layout_follows_the_rune_settings_demo` | thẻ là màu cửa sổ của kit; nền xám grouped chỉ phủ thân màn, toolbar và status bar nằm trên thẻ |
| `shell/tests_t22.rs` | helper `thread_row` | role `listitem` |
| `shell/tests_t23.rs` | 6 test dialog/menu | `tx.focus(hàng)` thành click (kit chỉ cho hàng hiện hành giữ focus); chuột phải trên hàng không chọn rồi Esc thì focus về hàng đang chọn; "Tạo group" xong focus về nút, không về group mới; tìm kiếm là `input` trong `thread-search` |
| `slice_tests.rs` | `s2_3_…` | viết lại theo mô hình phím của kit (vào ở hàng đang chọn, ↑/↓ chọn, Home/End, Enter/Space mở group, không →/←) |
| `slice_tests.rs` | `s2_5_…` | khoá cuộn `thread-list` → `sidebar-scroll` |
| 10 file | `tests*.rs`, `chat/tests.rs` | đổi tên khoá cơ học: `content-panel` → `main-pane`, `content-header` → `toolbar`, `thread-rows` → `sidebar-list`; đọc `r.state.inspector_open()` / `sidebar_collapsed()` thay `prefs.*` |
| `shell/tests_lights.rs` | | **Chỉ đổi khoá** (`content-panel`, `content-header`). Điều kiện rail, drawer, toạ độ đèn, kéo và double-click giữ nguyên (chúng dùng hằng `TITLEBAR_H`/`TRAFFIC_LIGHTS`). Điểm "bên phải panel" của test kéo vẫn pass nhờ phần tử `titlebar-drag` (GAP-13) |

**Finding mới (T25):**
- **T25-F01 (Minor).** Tab tới `sidebar-toggle` sau cùng, sau composer (kit dựng nó là overlay cuối). S1-5 muốn sidebar trước. Chờ TL/Design; đề xuất upstream: `tab_index` cho `SidebarToggle`.
- **T25-F02 (Minor).** Hệ quả của danh sách roving: chuột phải trên thread không chọn rồi Esc, hoặc đổi tên/lưu trữ từ menu, trả focus về thread đang chọn chứ không về hàng đã thao tác (bàn phím thì đúng). "Tạo group" xong không focus group mới. Chờ TL.
- **T25-F03 (Minor, chờ trả lời).** Dải toolbar của kit cố định 48 pt, `workspace.md` ghi header 44. `workspace.md` và `size::HEADER` **chưa sửa**; T25 xây theo phương án A. Nếu parent chọn B thì khung phải làm lại.
- **T25-F04 (Info).** Viền thẻ main trong HC còn 1 pt (kit vẽ cứng), Emza là 2 pt; màu HC giữ (7:1). Preset `kit::frame` chỉ map được màu và bán kính.
- **T25-F05 (Info).** Ô tìm hiện nút ✕ ngay cả khi rỗng (kit `clear_button`). Chưa tìm cách ẩn.
- **T25-F06 (Info).** `Cx::titlebar_inset` headless không theo `set_chrome_insets` (cửa sổ thật đặt cả hai cùng `leading`); shell đọc `chrome_insets().leading` nên test lights vẫn đi đường kit. POC row 1.
- **GAP-12, GAP-13** (chờ TL): rail; vùng kéo ở lề 8 pt quanh thẻ.
- TL làm thay: Dev-7 (`shell/**`), Dev-8 (`sidebar/state.rs`, `inspector/view.rs`, `slice_playback.rs`, `crates/design-system`: preset `kit::frame`, xoá `TabBar`).

**Chưa kiểm:** cửa sổ macOS thật (kéo, double-click zoom, fullscreen thật, lề 8 pt), trackpad, VoiceOver đọc `separator` có giá trị và hành động `ShowContextMenu`, IME thật trong ô tìm, chi phí frame của `SplitView` so với bản cũ (chỉ có thống kê của `--snap` trong `snap-commands.log`, 23 trên 24 snap không có frame nào vượt ngân sách 16,67 ms, 1 snap vượt 2/120 frame; máy dev, offscreen, debug build), `sync_prefs` chạy trong `poll` trên cửa sổ thật (headless có test; chưa kiểm rằng Rune gọi `poll` ngay sau khi thả chuột). `--chrome` (đường render thật): 6 snap, "0 overlapping elements" với vùng đèn ở 1440, 700, 420, sidebar mở và thu gọn.

## M2-T26 — Chat và composer sang kit Rune (TL thay Dev-7, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (395 pass / 0 fail / 1 ignored; desktop 180 + 1 ignored), `--check` exit 0 (3/3; lần đầu 2/3, xem dưới), `cargo deny check` exit 0 sau khi bật `markdown`. Chỉ kiểm headless/offscreen. **A-IME-1…4 BLOCKED-USER**: IME trong `TextArea::plain` mới có test mô phỏng. Chưa có review độc lập. Evidence T26 (`docs/delivery/runs/M2/evidence/T26-chat-composer/README.md`).

**Quyết định (đảo ngược được):**
- **Bật `markdown`** (kéo `syntax`) theo ADR-0017: `Cargo.lock` thêm `pulldown-cmark`, `rune-highlights`, `unicase`, `wasmparser`; build debug `-p emza-desktop` sau clean ba crate 6,0 s → 23,5 s. Chưa đo release; PO quyết nếu thấy chậm quá mức.
- **Link trong trả lời là chữ** (không `on_link`): Rune kit chỉ biến link thành Tab stop và mở khi có handler. Không tự mở gì; khi có chính sách mở ngoài thì thêm handler và Security review. `t26_links_in_a_reply_are_text_not_tab_stops`.
- Giữ DS `ComposerFrame` làm khung quanh `TextArea::plain` (gap audit #15 nói "bỏ plain, dùng khung của TextArea"; chưa làm vì khung hiện đúng T21 và guard không chặn nó); T31 quyết.
- IME: kit bọc đúng `rune::text_input`; các test A-IME hiện có (Telex, Nhật, preedit khi bot stream, Enter khi đang gõ) chạy nguyên trên `TextArea` và pass; thêm `t26_textarea_commits_vni_and_telex_and_enter_waits_for_the_commit`. Vẫn mô phỏng.

**Assert cũ đã đổi (lý do ghi tại chỗ, `rg T26`):**
| Test | Đổi gì, vì sao |
|---|---|
| `chat/tests.rs` `visible_text` | trả lời là Markdown nên chữ nằm trong khối con; phần tử không có chữ riêng được đọc bằng chữ của con theo thứ tự |
| `s3_1_…` | "Xin chào, ▍" → "Xin chào,▍": Markdown cắt khoảng trắng cuối đoạn; con trỏ cách chữ bằng khoảng layout |
| `s3_9_code_copies_and_wide_table_…` | khoá `copy-code-0-1` → `copy-code-0-0` (kit đánh số fence), bảng `table-0-2` → `b2`; tiêu đề bảng dài hơn để bảng thật sự tràn và cuộn (kit chia cột theo nội dung, 5 cột ngắn vừa 500 px) |
| `s3_9b_table_cells_…` | từ 200 ký tự trong ô: trước bẻ trong ô 144 px; nay giữ nguyên trong khối cuộn ngang (S3-9). Điều T16c-F01 bảo vệ (không chạy ra ngoài cửa sổ) được kiểm: ô không vượt cửa sổ 800 px và khối cuộn được |
| `s3_11_…` | nhãn a11y của `run-text-0` (một chữ) → chữ của các khối và con trỏ ▍ ẩn khỏi trình đọc |
| `tests_composer.rs` (8 chỗ), `tests_t22.rs`, `tests_t23.rs` | `presented_focus_key() == "composer-input"` → focus nằm trên editor `input` trong `composer-input` (helper `composer_focused`); viewport `…/composer/composer/scroll` → `…/composer-input/scroll`; nhãn và focus ring đọc ở editor |
| `t20_finished_reply_…` | dòng công cụ: gốc `run-tools-0` là `group`, nút trong nó mang tên và `expanded` |
| `t20_type_scale_…` | trả lời 14/22 → 14/22,4 (Markdown của kit dùng line-height 1,6); dòng công cụ 11/16 → 13/19,5 (chữ trigger của `Collapsible`, kit đặt) |
| design-system `t21_context_chip_…` | chip là một chữ "Context: Unknown" của `Badge`, cỡ caption, màu secondary, không có ⓘ (trước: hai đoạn chữ) |
| `tests_live_daemon.rs` | tìm "Context: Unknown" thay "Unknown" riêng. **Chỉ `--check` bắt được** (test bị `#[ignore]`) |

**Finding mới (T26):**
- **T26-F01 (Info).** Dòng công cụ và tiêu đề chip lớn hơn caption T20 (13/19,5 so 11/16) vì kit đặt cỡ chữ của `Collapsible` và `Badge`. Chờ Design xem.
- **T26-F02 (Info).** Chip context mất biểu tượng ⓘ (chỉ còn tooltip lý do).
- **T26-F03 (Info).** Bảng ngắn không còn rộng cố định 144 px mỗi cột; cuộn ngang chỉ khi nội dung thật sự rộng. Từ dài không có chỗ ngắt trong ô bảng cuộn ngang thay vì xuống dòng.
- **Đã đóng:** T14-F02, T14-F03, T14-F04 (test hồi quy `t14_f02_…`, `t14_f03_…`, `t14_f04_…`, mutation đỏ).

**Chưa kiểm:** IME thật trong `TextArea` (Telex, VNI, Hiragana; ô ứng viên), VoiceOver đọc khối Markdown, hiệu năng stream dài với `Markdown` (chỉ có `parse_cached` của kit; chưa đo), link khi có chính sách mở ngoài.


## M2-T27 — Inspector sang kit Rune (TL thay Dev-7/Dev-8, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (399 pass / 0 fail / 1 ignored), `--check` exit 0 (3/3), `kit-guard` `OK … 8 baseline hits in 7 entries`. Chỉ kiểm headless/offscreen; chưa có review độc lập. Evidence T27 (`docs/delivery/runs/M2/evidence/T27-inspector/README.md`).

**Quyết định (đảo ngược được):**
- Thanh tab là `SegmentedControl::as_tabs` (một Tab stop, ←/→ chọn, Home/End). Khoá tab đổi từ `inspector-overview|timeline|tools|raw` sang `inspector-tabs/segment0…3`, cùng thứ tự.
- Timeline và Raw giữ kit `Button` cho từng dòng: kit `List` là danh sách chọn có ô tìm, không hợp một log chỉ đọc (gap audit #26: "GAP: không"). Chi tiết tool là `Collapsible::ghost`.
- Overview dùng hai `Card` + `Divider` nhưng **không** dùng `Card::title`: khi không có icon, kit vẽ dấu "—" mờ, và vạch accent mặc định là `icon_base` (một thanh đen đậm ở light, lộ ra ở ảnh đầu tiên của T27). Tiêu đề là chữ thường phía trên `Card`; vạch accent là màu `border`. Không cần GAP: đây là hành vi kit, đã đủ dùng.
- Nhãn tab thứ 4 "Raw Events" → "Raw", tooltip "Raw Events": ở inspector 360 pt, `SegmentedControl` chia đều bốn đoạn và cắt thành "Raw Ev…". Chữ đầy đủ vẫn có trong tooltip. **Lệch wireframe `slice-1-screens.md` S5; chờ parent xác nhận.**
- T15-F03/F04/F05 sửa cùng lát (xem dưới), đều trong `inspector/state.rs`, không đổi wire.

**Assert cũ đã đổi (lý do ghi tại chỗ, `rg T27`):**
| Test | Đổi gì, vì sao |
|---|---|
| `slice_tests.rs` `s5_5_…`, `s5_6_…`, `s5_7_…`, `s5_8_…` | bấm tab qua `inspector-tabs/segment{i}` thay vì `inspector-overview\|timeline\|tools\|raw`: thanh tab là `SegmentedControl` của kit, khoá đoạn do kit đặt; thứ tự tab không đổi. Assert về nội dung (redact, bounded, Overview/Raw) giữ nguyên |
| design-system `disabled_tab_is_not_focusable` | bỏ cùng DS `InspectorTab`; tab disabled trong thanh kit được kiểm ở app (`t20_flat_tabs_keep_tablist_semantics_and_wrap_on_narrow_panels`, không đổi) |

**Test mới / mutation:** `t27_inspector_tabs_are_one_tab_stop_with_arrow_keys` (Tab vào đúng một lần, ←/→/Home/End đổi tab), `t27_inspector_says_dropped_events_and_does_not_invent_a_stream_time` (Timeline và Raw cùng nói đã bỏ event), `t15_f03_…`, `t15_f04_…`, `t15_f05_…` (state). 4 mutation đều đỏ: bỏ đếm event bị bỏ, bỏ cờ cắt, cho phép thời gian stream 0, tab không theo lựa chọn (mutation.log (`docs/delivery/runs/M2/evidence/T27-inspector/mutation.log`)). Test `t27_…` kiểm ghi chú event bị bỏ; quy tắc "một delta không có thời gian stream" do `t15_f05_…` giữ.

**Finding đã đóng:** T15-F03 (event cũ bị bỏ lặng lẽ), T15-F04 (trả lời trong inspector không giới hạn), phần "0.000 ms (observed)" của T15-F05.

**Finding mới (T27):**
- **T27-F01 (Info, cần xác nhận).** Nhãn tab "Raw" thay "Raw Events" (lý do trên). Nếu muốn giữ chữ đầy đủ thì nới inspector tối thiểu hoặc để tab cuộn; chưa làm.
- **T27-F02 (Info).** Số liệu Overview nằm trong `Card` với vạch trung tính, không còn khung tự vẽ; tiêu đề và `Card` cách nhau một khoảng của padding kit (10 pt), hơi rộng hơn T24. Chờ Design xem.
- **T27-F03 (Info).** Mở Inspector ở debug bằng `EMZA_DEV_INSPECTOR` giờ nhắm `Target::Chat(latest_attempt)`; ảnh T24 "hiện tại" thì hiện "Run không còn dữ liệu" nên ảnh ghép chỉ so cấu trúc.

**Chưa kiểm:** cửa sổ macOS thật, VoiceOver đọc `tablist` và `Collapsible`, tooltip "Raw Events" bằng chuột thật.


## Quyết định của session cha thay TL (2026-12-02; nối thêm, không sửa mục trên)

Nguồn: `side-session-notes/…/quyet-dinh-session-cha.md` (Lô 1–4). Người quyết là **session cha thay TL**; các mục (tạm) cần Design hoặc TL xem hình. Cột cuối là trạng thái ở checkout này lúc dừng ở điểm xanh.

| Mục | Quyết định và điều kiện | Trạng thái |
|---|---|---|
| T25-1 Header 48 pt | Phương án A (tạm, Design duyệt hình): sửa `size::HEADER`, `docs/ui/workspace.md`; `size::HEADER` dùng chung `shell/settings.rs`, nên chụp lại Settings dark/light/HC, `tests_t22` pass, ghi tác động sang T29; assert cố định 44/52/23 chỉ đổi kèm lý do; chụp `--chrome`; ghi "session cha quyết thay TL, Design duyệt hình" | **CHƯA LÀM.** `size::HEADER` vẫn 44; khung T25 đã dùng dải 48 của kit. T25 chuyển **ĐANG LÀM** |
| T25-2a ↑/↓ chọn thread | Chọn bằng phím (`tx.by_keys()`) không đóng/mở gì; dòng Cài đặt ra khỏi focus group hoặc chỉ mở bằng Enter/click; không sinh loạt request lên daemon (nối T16c mục 5) | Phần `by_keys` **đã làm** (`t25_arrows_in_the_drawer_select_without_closing_it_and_enter_closes_it`). **Chưa kiểm** số request lên daemon khi giữ ↓; dòng Cài đặt chưa rà |
| T25-2b Header group | Dựng bằng `SidebarRow` + `on_key` là cách lách: khai **GAP-14** (SidebarHeader không nhận focus bàn phím), dòng "chờ TL duyệt" trong ADR-0017, đề xuất upstream; không tự thêm `.role("button")`; VoiceOver đọc được mở/đóng, nếu không làm được thì báo parent; không →/← | **CHƯA** khai GAP-14 và dòng ADR; VoiceOver chưa kiểm |
| T25-3 Kéo dưới ngưỡng | Sidebar sang rail, inspector đóng, lưu prefs, mở lại về độ rộng cũ, vẫn chỉnh được bằng bàn phím, có test | Đã làm theo A trong T25 (`sync_prefs`, `is_resizing`); **chưa rà lại** điều kiện "mở lại về độ rộng cũ" |
| T25-4 Viền HC 1 pt | Tạm chấp nhận; màu 7:1; T20-F01 pass; ghi đề xuất upstream 2 pt | T20-F01 pass (ci-local xanh). Ghi ở T25-F04; đề xuất upstream **chưa thành mục riêng** |
| T25-5 ⇧⌘B | Không nối; tooltip không hiện phím; nhãn tiếng Việt | Đúng như đã làm |
| T25-6a/6b Dependency `nix` | Duyệt: `process_group(0)` + `killpg` cho `plugin-host` (T05-F01, test tiến trình cháu cho drop và timeout); feature `socket` ở mức workspace cho T08a (Linux `SO_PEERCRED` ghi NOT RUN); thêm cạnh `plugin-host → nix`, `transport → nix` vào allowlist `dependency-graph.md` cùng diff; evidence `check-architecture` và `cargo deny` exit 0; giữ `unsafe_code = forbid` | **CHƯA LÀM** (chuyển làn Backend) |
| T25-6c T02-F01 | Tag `type` phải là chuỗi cho mọi enum `serde(tag)` (`Event`, `Command`, các frame `control.rs`); test tag số cho từng enum; fixture không sửa | **Đã làm** (xem mục A2: `strict_tag!`, 14 giá trị tag × 5 kiểu) |
| T25 lô 2 · `titlebar-drag` (GAP-13) | Giữ | Giữ |
| T25 lô 2 · nút thu gọn trong Tab | Thử `hide_sidebar_toggle()` + `IconButton` kit trong luồng (titlebar sidebar, rail); `tests_lights.rs` pass; nếu không được thì S1-5 assert vị trí mới, T25-F01 mở, ghi đề xuất `tab_index` | **CHƯA LÀM** (T25-F01 vẫn mở) |
| T25 lô 2 · trả focus | Chuột phải hàng chưa chọn rồi Esc: chấp nhận; "Tạo group" phải focus header group mới (không chọn) và giữ test T23, kit không cho thì đổi assert kèm lý do | Đường chuột chấp nhận (T25-F02). **CHƯA** focus header group mới (hiện focus về nút) |
| T25 lô 2 · inspector dock, Settings nền xám | Tạm chấp nhận (T20-F01 pass; ⌘⇧I, trả focus, prefs giữ nguyên); T29 xem lại cùng `Page` | Đã ghi (T25-F04, mục Settings) |
| T27-F01 | Chọn (a), tạm, Design duyệt hình: nhãn "Raw", tooltip "Raw Events"; không nới độ rộng, không cuộn ngang; nếu kit cho tên truy cập riêng thì tên là "Raw Events" | Đã làm. Kit không có tên truy cập riêng cho đoạn: tên là "Raw", mô tả (tooltip) là "Raw Events" |
| T28 | Chọn (a), tạm, Design duyệt hình: kit `Dialog` căn giữa, chiều cao cố định bằng token `size::PALETTE_H` trong `crates/design-system`, ô lọc `TextInput` chỉ lọc client-side theo nhãn lệnh và tiêu đề thread, bỏ qua phím khi IME preedit (có test), đổi khoá `cmd-*` → `palette-option-*` được phép kèm lý do từng assert, focus trả về nơi mở; làm ở nhánh `m2/ui` sau baseline | **CHƯA LÀM, không có dòng code nào** (đã đọc API kit, ghi chú thiết kế ở `side-session-notes/…/t28-wip/`). `break-task.md` giữ TODO |
| T16c | Phương án A (wire `thread.history` + migration v2) kèm 3 điểm phải sửa: ngân sách frame 64 KiB có phân trang; khóa DB độc quyền trước khi quét `lost`; không chèn event giả; nên dùng bảng `message` (+ `message.run_id`) thay cột `run.user_text`; debounce đổi thread bằng phím; hợp đồng chốt 7 | **CHƯA LÀM** (chuyển làn Backend) |


## Làn UI — T25 hoàn tất sau lô 2 của parent (TL thay Dev-7/Dev-8, nhánh `m2/ui`, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, T25 **SUBMITTED**. `ci-local` exit 0 (401 pass / 0 fail / 1 ignored; desktop 187 + 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (8 dòng baseline, 14 gap). 27 snap exit 0, `--chrome` 6/6 "0 overlapping elements", đèn ở y = 25 (= `PANEL_INSET` + (48 − 14)/2). Chỉ kiểm headless/offscreen; chưa có Design xem hình, cửa sổ macOS thật, VoiceOver. Evidence T25 (`docs/delivery/runs/M2/evidence/T25-shell-sidebar/README.md`).

**Đã làm theo quyết định của session cha thay TL (đối chiếu bảng "Quyết định của session cha"):**
| Mục | Kết quả |
|---|---|
| Header 48 pt (lô 1 mục 1, lô 2 mục 7; tạm, Design duyệt hình) | `size::HEADER` 44 → 48 và `docs/ui/workspace.md`. Người dùng token: `Metrics.header_height` (Comfortable; Compact giữ 36), `breadcrumb.rs`, preset titlebar `kit.rs`, gallery. **Không assert nào cố định 44/52/23 phải đổi**: `tests_t22`, `tests_lights` và các test shell pass nguyên. Khung T25 vốn dùng dải 48 của kit, nên Settings (kit `Toolbar`) không đổi chiều cao; tác động sang T29 chỉ là token. Snap Settings dark/light/HC thêm vào `scripts/snap.sh`. Ghi: *session cha quyết thay TL; `workspace.md` là của Design, chờ Design duyệt hình* |
| Nút thu gọn vào luồng Tab (lô 2 mục 2) | **Thử, không được; quay về A.** `sidebar-titlebar` do `SplitView` dựng (`split.rs:435`) và không nhận phần tử con; nút kit là overlay cuối, không có `tab_index` (`split.rs:375-445`); core có `El::tab_index` nhưng cây El không sửa được sau `build`. Đặt `IconButton` vào hàng project của sidebar thì đổi vị trí khỏi hàng titlebar, và mất focus khi thu gọn (nút biến mất; phải tự chuyển focus sang rail). Test `t20_tab_order_and_shortcuts_survive_the_new_header` giờ khẳng định chính xác: nút là Tab stop **cuối**, sau `composer-slot` (trước đó chỉ "là Tab stop"). **T25-F01 vẫn mở cho Design.** Đề xuất upstream: `SidebarToggle::tab_index(i32)` (hoặc dựng nút trong thứ tự DOM của hàng titlebar) |
| "Tạo group" focus header group mới (lô 2 mục 3) | **Làm.** Group mới thành con trỏ của danh sách (`cursor_group`), focus trả về header đó, thread đang chọn không đổi. Khôi phục acceptance T23; `t23_group_dialog_submits_with_enter_and_focuses_the_new_group` khẳng định lại focus, `cursor_group` và `selected` (lúc T25 đã hạ xuống "focus về nút") |
| GAP-14 (lô 1 mục 2b) | Khai trong `kit-gaps` (14 gap), bảng ADR-0017 (**chờ TL duyệt**, kèm đề xuất upstream), marker `// kit-gap: GAP-14` ở hàng nhóm. Không đặt `.role("button")` bằng tay; mở/đóng đọc qua `.expanded(..)`. VoiceOver trên máy thật: BLOCKED-USER. GAP-13 giữ là lề quanh thẻ |
| Phím ↑/↓ không sinh request (lô 1 mục 2a) | Chỉ đo, theo yêu cầu. `t25_holding_down_in_the_sidebar_sends_nothing_to_the_daemon`: Desktop chạy live trên transport đếm; sau bootstrap có **1 frame** (`thread.list`), **30 lần ↓ gửi thêm 0 frame**. Lý do hôm nay đúng: `chat/live.rs` chỉ gửi khi bootstrap, `run.start`, interrupt, retry kết nối; đổi chọn thread là việc cục bộ (`Live::shows`). Debounce thuộc T16c (làn backend); khi T16c thêm history/replay khi chọn thread thì test này đỏ và phải debounce. Dòng "Cài đặt" nằm ngoài focus group của danh sách (Tab stop riêng `sidebar-settings`); mũi tên không mở Settings (`t25_arrows_in_the_drawer_…`) |

**Còn mở sau T25:** T25-F01 (Tab order của nút thu gọn, Design), T25-F02 phần chuột (chấp nhận), T25-F04 (viền HC 1 pt; đề xuất upstream 2 pt: `SplitView` nhận độ dày viền), T25-F05 (✕ trong ô tìm rỗng). T25-F03 **đóng**: parent chọn 48.

**Review độc lập (opus, chỉ đọc, trước commit):** FIX FIRST với hai điểm chặn và vài điểm phụ; đã xử lý hết.
- Chặn 1: từ ngữ điều phối ("parent", "session cha") trong code và tài liệu thiết kế (`tests_t25_requests.rs`, ADR-0017, `workspace.md`): đã đổi thành "quyết tạm 2026-12-02, chờ TL duyệt"; mục "Quyết định của session cha thay TL" trong file này giữ nguyên chữ theo yêu cầu ghi nhận.
- Chặn 2: guard `thread-*` của test đo request khớp cả `thread-search`, `thread-tabs`… nên rỗng nghĩa; nay đếm `Entry::Thread` trong state.
- **Lỗi thật tìm ra:** danh sách dài (ảo hoá) thì header group mới ở cuối chưa được dựng, `return_focus` rơi về nút "Tạo group". Thêm `focus_when_shown`; test mới `t23_a_new_group_in_a_long_list_still_takes_focus` (80 thread) đỏ trước, xanh sau.
- Phụ đã làm: `size::HEADER = kit::shell::TOOLBAR_HEIGHT` (hết lệch số), bỏ biến `clock` chết, ghi rõ trong test đo request rằng T16c thay số 0 bằng hợp đồng debounce của mình, sửa chữ cũ ("not Emza's 44", `design-system-audit.md`), GAP-14 vào danh sách đề xuất upstream của gap audit.
- Phụ chưa làm (ghi nhận): gõ tìm kiếm ngay sau khi tạo group thì `cursor_group` vẫn trỏ vào group rỗng bị lọc, Tab vào danh sách rơi về kết quả đầu (Info, T25-F07); test thứ tự Tab chỉ đúng khi bắt đầu không có focus và chu kỳ ≤ 40 lần Tab.

**Assert đổi trong lần này (lý do ở test):** `tests_t20` (Tab order của nút thu gọn: chặt hơn), `tests_t23` (focus sau "Tạo group": khôi phục focus group mới, thêm `cursor_group` và `selected`). Không assert nào bị hạ.


## Làn UI — M2-T28 Palette ⌘K sang kit Rune (TL thay Dev-8, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (417 pass / 0 fail / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (baseline 8 → 4 dòng, 14 gap). 8 mutation đỏ. Chỉ kiểm headless/offscreen; chưa có Design xem hình, IME thật, VoiceOver. Evidence T28 (`docs/delivery/runs/M2/evidence/T28-palette/README.md`).

**Quyết định (theo "Quyết định của session cha thay TL", Lô 4 mục 2, tạm, chờ Design duyệt hình):**
- Kit `Dialog` căn giữa theo mặc định kit; bề mặt và elevation của kit; chiều cao thân là token `size::PALETTE_H` (không px trong view); ô lọc `TextInput` chỉ lọc phía client theo nhãn lệnh và tiêu đề thread; focus trả về nơi mở khi Esc/✕/bấm ngoài.
- Không có tiêu đề nhóm trong `PopupList`: mục "Chuyển thread" bỏ; thread phân biệt bằng icon và ghi chú "Đang mở". Lệch so với palette T21 (finding T28-F02).
- `PopupList` không nhận focus; bàn phím đọc từ ô lọc như `Combobox` của kit (vòng ↑/↓, Home/End chỉ khi rỗng và không Shift, Enter bỏ qua key-repeat). **Lệch so với `NavPolicy::search_list` của kit** (không public): không có PageUp/PageDown, Ctrl+N/P; chặn thêm Alt/Logo; hàng sáng giữ theo id (như `Combobox::active_index`), không theo chỉ số. `NavPolicy` của kit không public nên tự viết; **bỏ qua mọi phím khi IME đang preedit**.
- Kit mở dialog ở nút ✕ (Tab stop đầu), nên `open_palette_tx` focus ô lọc rõ ràng, như dialog của sidebar làm với ô tên. Đường mở không có `Tx` (hook dev, test `apply`) để focus ở ✕.
- Mỗi lệnh đóng palette trong cùng handler với việc dời focus của nó; một focus mà handler đã xin thắng việc dialog trả focus về nơi mở (kit chỉ trả khi không ai xin). `open_settings_tx` đọc `palette_open` trước nên được gọi khi palette còn mở. (Thứ tự `palette_open = false` và `tx.focus*` trong cùng handler không quan trọng: cả hai áp lúc commit.)

**Assert cũ đã đổi (lý do ghi tại chỗ, `rg T28`):**
| Test | Đổi gì, vì sao |
|---|---|
| `tests.rs` `palette_and_settings_open_and_escape_closes` | `cmd-switch-thread` → `palette-list-option-switch-thread`: hàng là khoá của `PopupList` (`{list}-option-{id}`), kit tự sinh |
| `tests_t19` `t19_palette_switches_thread_and_cmd_n_creates` | cùng đổi khoá cho 4 hàng và cú bấm `cmd-thread-2` |
| `tests_t21` `t21_palette_uses_the_popover_surface_and_a_caption_title` → đổi tên `t21_palette_uses_the_kit_dialog_surface` | giữ ý định "bề mặt lấy từ kit": nay là bề mặt dialog của kit (`layer_01`, cùng bán kính với dialog của sidebar), `role dialog`; bỏ tiêu đề nhóm "Chuyển thread" (kit không có), thay bằng kiểm hàng thread có ghi chú "Đang mở" màu `text_weak` |
| `tests_t22` `t22_every_entry_point_opens_the_same_screen` | `cmd-settings` → `palette-list-option-settings` |
| `tests_t23` `t23_palette_geometry_is_tokens` | giữ "hình học lấy từ token": rộng `size::PALETTE` (hoặc 16 pt mỗi bên khi hẹp), căn giữa ngang; vị trí dọc là **căn giữa của kit** (trước: `TITLEBAR_H + MD`), thân cao `size::PALETTE_H`; khoá đo là `palette-dialog` |
| `tests_t23` `t23_leaving_settings_opened_from_the_palette_returns_to_the_composer` | `cmd-settings` → `palette-list-option-settings`; assert focus về composer giữ nguyên |

**Test mới (`tests_t28.rs`, 15, và 1 test đơn vị `threads_in_order_…` ở `sidebar/state.rs`):** mở ra ô lọc có focus, lệnh rồi thread, đặt lại khi mở (bộ lọc **và** hàng sáng); lọc qua NFC/NFD, mọi từ, danh sách rỗng; ↑/↓ vòng, Home/End, Enter chạy hàng sáng; Enter và bấm chuột vào thread; Home/End thuộc ô lọc khi có chữ; **phím khi IME preedit không chạm danh sách**; hàng không chạy được bị bỏ qua và không chọn được; panel không đổi kích thước khi lọc; "Tìm thread…" đưa focus vào ô tìm (và mở drawer ở cửa sổ hẹp); Esc/✕/bấm ngoài đóng và trả focus; **phím hiển thị khớp `actions::map_key`** (⌘N, ⌘,) và bảng phím phủ đúng các lệnh có phím tắt; lọc **tìm được cả thread mà sidebar đang ẩn** (nhóm thu gọn, ô tìm của sidebar); **hàng sáng giữ nguyên khi danh sách đổi bên dưới** (thread mới chèn lên); "Tìm thread…" **mở lại sidebar đã thu gọn thành rail** ở cửa sổ rộng; 9 hàng (3 lệnh + 6 thread) vừa thân không cuộn, và cửa sổ thấp không tràn.

**Finding mới (T28):**
- **T28-F01 (Info, chờ Design).** Palette căn giữa dọc theo kit, không còn sát trên.
- **T28-F02 (Info, chờ Design).** Bỏ tiêu đề nhóm "Chuyển thread" (kit `PopupList` không có); lệnh và thread chung một danh sách.
- **T28-F03 (Info).** Chưa tô sáng ký tự khớp (`PopupItem::label_with` làm được); chưa tìm toàn văn (non-goal).
- **T28-F04 (Info).** Test Enter-trong-IME và ↑/↓-trong-IME là mô phỏng (`Ime::Preedit`); bộ gõ thật (Telex, VNI, Hiragana, ô ứng viên) chưa kiểm.

**Chưa kiểm:** IME thật trong ô lọc, VoiceOver đọc `option` và `Keybind`, hiệu năng khi sidebar có rất nhiều thread (danh sách bị cắt ở 20 khi lọc, 6 khi rỗng), cửa sổ macOS thật.

**Review độc lập (opus, chỉ đọc, trước commit):** FIX FIRST; đã sửa các lỗi thật:
- **B1** (chức năng): lọc đọc `sidebar.entries`, nên không thấy thread của nhóm đang thu gọn hay bị ô tìm của sidebar loại. Thêm `Sidebar::threads_in_order()`; test `t28_filter_finds_threads_the_sidebar_hides`, mutation `hidden-threads` đỏ.
- **B2**: hàng sáng lưu theo chỉ số, danh sách đổi (thread mới) thì Enter mở nhầm hàng. Lưu theo id; test `t28_the_highlight_stays_on_its_row_…`.
- **B3**: hai assert không thể đỏ (đặt lại hàng sáng; `SHORTCUTS.len() == 2`). Viết lại: đặt lại hàng sáng với bộ lọc rỗng; bảng phím phủ đúng các lệnh có phím tắt (so với `items()` và một `match` toàn phần trên `Shortcut`).
- **N1** (có từ trước): "Tìm thread…" không làm gì khi sidebar đã thu gọn thành rail ở cửa sổ rộng. Nay mở lại sidebar như nút rail; test `t28_tìm_thread_opens_a_sidebar_folded_to_the_rail`, mutation `expand-folded-sidebar` đỏ.
- **N5**: `PopupList::max_height` mặc định 240 cắt hàng thứ 9; thêm token `size::PALETTE_LIST`, `PALETTE_H` 336 pt, thân `.shrink().min_h(0.0)` (cửa sổ thấp không tràn); test `t28_a_full_list_fits_the_body_…`.
- **N3**: test cửa sổ hẹp nay kiểm cả focus vào ô tìm của drawer. Đổi nhãn ô lọc thành "Lọc lệnh và thread" (khác tên dialog). Hàng `Keybind` đọc thêm một nhóm ("⌘ N") cho trình đọc màn hình: giữ, ghi nhận.
- **N4**: sửa lý do trong comment `run()` và ở trên (thứ tự trong cùng handler không quan trọng).

**Finding bổ sung (T28):**
- **T28-F05 (Info, có từ trước).** Chọn thread hoặc "Thread mới" từ palette đang mở trên màn Cài đặt: chỗ dialog trả focus nằm trong Settings, mà lệnh đóng Settings, nên focus không về đâu. Palette cũ cũng vậy.
- **T28-F06 (Info, đề xuất upstream).** Ô lọc không nối với hàng sáng bằng `active_descendant` nên VoiceOver có thể không đọc hàng khi bấm ↑/↓; `Combobox` của kit cũng không có. Đề xuất: `PopupList`/`TextInput` hỗ trợ `active_descendant`. Cần kiểm trên máy thật.
- **T28-F07 (Info).** Hàng `Keybind` được trình đọc màn hình đọc thêm một nhóm.


## Làn UI — M2-T29 Settings sang kit Rune (TL thay Dev-8, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (419 pass / 0 fail / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (baseline 4 → 3 dòng, 14 gap). 5 mutation đỏ. Chỉ kiểm headless/offscreen; chưa có Design xem hình, VoiceOver. Evidence T29 (`docs/delivery/runs/M2/evidence/T29-settings/README.md`).

**Quyết định (đảo ngược được):**
- Dòng "Tương phản cao" là kit `Switch` làm cả dòng; preset `kit::switch_row` đổi nhãn của kit (nhỏ, mờ) thành chữ UI 13 pt, mực chính, như nhãn các dòng khác. Role `switch`, trạng thái, tên truy cập và Space do kit; Return thêm bằng `press_on_return` (hành vi T22). Không dùng `description` (kit vẽ nó ngay cạnh nút gạt, không dưới nhãn).
- `Page`/`grouped`/`settings_card` đã là kit: không đổi. Header là kit `Toolbar` (T25); `tests_lights.rs` pass nguyên (đèn chừa theo `titlebar_inset`).

**Assert cũ đã đổi (lý do ghi tại chỗ, `rg T29`):**
| Test | Đổi gì, vì sao |
|---|---|
| `tests_t22` `t22_controls_segmented_switch_and_motion` | khoá `settings-contrast-switch` (nút gạt tự dựng) không còn: `settings-contrast` là gốc `Switch` của kit, nút gạt vẽ là `control` bên trong, núm là `thumb`. Giữ ý định: một Tab stop (track không focus được), núm trắng, track tắt có viền, bấm track bật, bấm nhãn tắt, Space bật |

**Test mới:** `t29_the_high_contrast_row_is_a_kit_switch_that_reads_like_the_other_rows` (Return bật/tắt; cao đúng một dòng thẻ; nhãn cùng cỡ, màu, mép trái với dòng khác; track kết thúc đúng mép phải của control các dòng khác). 5 mutation đỏ (mutation.log (`docs/delivery/runs/M2/evidence/T29-settings/mutation.log`)): bỏ `press_on_return`, bỏ `justify_between`, bỏ màu chữ nhãn, đảo logic bật/tắt, bỏ núm HC.

**Tác động chéo (đã ghi ở T25):** `size::HEADER` 48 pt không đổi chiều cao Settings (Toolbar của kit vốn 48).

**Finding mới (T29):**
- **T29-F01 (Info).** Nhãn của `Switch` bị ghi đè bằng `k.ty.small` và `k.c.text_faint` trong preset (kit không có tham số kiểu nhãn); nếu rev kit sau đổi cách vẽ nhãn thì preset cần xem lại. Đề xuất upstream: `Switch::label_style(..)`.

**Chưa kiểm:** VoiceOver đọc dòng (tên, vai trò switch, trạng thái), cửa sổ macOS thật.

**Review độc lập (opus, chỉ đọc, trước commit):** FIX FIRST với một lỗi test và vài điểm phụ; đã xử lý:
- Assert "một Tab stop" thành vô nghĩa sau khi `control` là phần tử `el()` của kit (không bao giờ focus được): nay kiểm **mọi** phần tử trong `settings-contrast` đều không focus được.
- **Khe hở có từ T21, sửa luôn:** ở HC tối núm trắng trên track accent sáng chỉ khoảng 1,8:1 (dưới 3:1 cho thành phần không phải chữ, trái lời hứa 7:1 của HC), viền track tắt yếu (20% mực). `kit::switch` ở HC nay dùng núm `accent_fg` (mực của accent, ≥ 7:1 trên accent, test khẳng định) và viền tắt là `theme.border` với độ dày HC. Test `t29_high_contrast_switch_knob_and_off_outline_read_against_the_track` (design-system); mutation `hc-knob` đỏ. Ảnh HC chụp lại.
- Gap audit hàng 31–32: cột File cũ và ".description(..)" đã sửa; ghi kết quả rà `Page`.

**Finding bổ sung (T29):**
- **T29-F02 (đã đóng).** Núm switch ở HC (xem trên); cả dòng Settings và mọi nơi dùng `kit::switch`.
- **T29-F03 (Info).** Khi có focus bàn phím vẽ hai vòng (vòng dòng `focus_ring` và vòng của track kit): giống dòng cũ, cùng màu focus của theme; chỉ khác thẩm mỹ.
- **T29-F04 (Info).** Nhãn của `Switch` có dòng cao 16 pt (kit ép) so với 20 pt của dòng khác; hộp nhãn căn giữa nên đọc như nhau. Nhãn không `truncate` (chuỗi ngắn cố định).


## Làn UI — M2-T30 Banner, status bar, toast sang kit Rune (TL thay Dev-7, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (434 pass / 0 fail / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK (baseline 3 → 2 dòng, 14 gap). 8 mutation đỏ. Chỉ kiểm headless/offscreen; chưa có Design xem hình, VoiceOver (live region banner/toast), reduced motion trên máy thật. Evidence T30 (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/README.md`).

**Quyết định (đảo ngược được; đã báo trước cho TL về mount `ToastRegion` vào `layer`):**
- Banner kết nối = kit `Card::accent(màu trạng thái)` + icon Lucide + chữ + kit `Button` trên một dòng; vẫn `role=status`, live region lịch sự (`GAP-04`: kit không có banner dính đầu panel). Đổi nhìn: không còn nền/viền tô màu trạng thái; cao ~48 pt thay vì 32 pt; nút kit cỡ Large (giữ vùng chạm 28 pt của nút cũ; cỡ Small chỉ 20 pt).
- Status bar: chữ kết nối là kit `Badge` (Subtle) sau chấm màu; nhóm ẩn khỏi trình đọc, nhãn của thanh đọc cả câu; không biết thì "Chưa rõ", không giả "Đã kết nối" (`GAP-11` giữ: kit không có status bar).
- Toast "Đã sao chép": kit `Toast` + `ToastRegion` trong `layer`; vùng đổi tên "Thông báo" (`GAP-07`). **Ghim góc trên phải dưới toolbar** (chỗ mặc định của kit, dưới phải, đè nút Gửi của composer). Chỉ báo thành công **sau khi clipboard trả lời** (`Tx::copy_then`); bị từ chối thì "Không sao chép được". Tự tắt sau 2,5 s (không có ✕, không có nút nào); lần sao chép thứ hai thay toast và đếm lại.

**Assert cũ đã đổi:** không có assert nào bị hạ. Thêm assert (chặt hơn) vào `chat/tests.rs` (`s3_9_…`, `t19_bot_hover_…`) và `slice_tests.rs` (`s5_5_…`): sau khi bấm sao chép có toast (sau một frame, vì chờ clipboard trả lời). `components/tests.rs` (design-system): thêm `a_long_unbroken_provider_name_stays_inside_the_banner`; `banner_is_status_role_with_text_and_action` và các khoá `banner`, `banner-action` giữ nguyên.

**Test mới (`tests_t30.rs`, 11; cộng 1 test chat và 3 test design-system):** banner là Card có vạch đúng màu trạng thái (danger, warning, success) và nút kit nằm trên dòng của nó (gồm "Chi tiết" cạnh "Thử lại"); banner xuống dòng ở 420 pt mà không ra khỏi panel; status bar có chữ trong Badge và "Chưa rõ" không bao giờ là "Đã kết nối"; toast tự gọi tên ("Thông báo"), tự tắt, không có nút nào; lần hai đếm lại; không lặp lại thứ vừa chép; hiện/tắt với reduced motion bật và tắt; không cướp focus, không bẫy phím; báo đúng điều clipboard nói (kể cả từ chối); đúng chỗ (góc trên phải, ngoài composer). 8 mutation đỏ (mutation.log (`docs/delivery/runs/M2/evidence/T30-banner-status-toast/mutation.log`)); `wrap_anywhere` so với `wrap` là mutation tương đương (có `min_w(0)` thì tên dài vẫn tự ngắt).

**Review độc lập (opus, chỉ đọc, trước commit):** FIX FIRST; đã xử lý:
- Báo "đã sao chép" trước khi biết clipboard có nhận: nay `copy_then` (`t30_a_copy_reports_what_the_clipboard_said`, mutation `copy-lies` đỏ).
- Toast đè nút Gửi: ghim góc trên phải (`t30_the_toast_sits_top_right_clear_of_the_composer`).
- "Chi tiết" mất ở banner "Runtime chưa chạy" khi đang mất kết nối: truyền qua cả hai nhánh; vùng chạm 20 → 28 pt (Large); chữ banner `a11y_hidden` (nhãn gốc đã đọc câu) và `wrap_anywhere`; test "không cướp focus" nay kiểm focus trước/sau; biến thể Restored, "Chưa rõ" không kèm "Đã kết nối", chữ xuống dòng ở 420 pt; clippy `obfuscated_if_else` sửa; docs gap audit (bảng tổng quan đếm lại sau T25–T30, hàng 35).
- Ghi nhận, chưa làm: toast vẽ đè scrim của modal tối đa 2,5 s.

**Điều kiện của TL cho T30 (Lô 6, đến sau commit `2df25f8`; áp ở commit sửa tiếp):**
- Banner: chữ không còn số lần thử ("Đang thử lại…"), nên nhiều lần thử liên tiếp chỉ ra một thông báo của vùng live (`consecutive_retries_do_not_change_the_text`; mutation `attempt-in-text` đỏ). **Assert cũ đổi:** `slice_tests` s6 (`"lần 1"` → `"Đang thử lại"`, kèm kiểm không còn "lần 1") và test design-system `reconnecting_shows_attempt_and_retry_now` → `reconnecting_says_it_is_retrying_and_offers_retry_now` (chữ không còn số lần thử, vì live region đọc mỗi khi chữ đổi và kết nối thử vô hạn, spec §7). Vạch accent đạt 3:1 (chuẩn) và 7:1 (HC) trên nền cửa sổ và nền thẻ ở cả bốn bảng màu (`t30_banner_state_colours_read_on_the_panel`). Banner hiện/ẩn không lấy focus composer và chat đang ở đáy vẫn ở đáy (`chat/tests.rs` `t30_a_banner_coming_and_going_…`: Disconnected, Reconnecting, Disconnected, Connected).
- Toast: **bỏ nút ✕** (không `closable`, không `on_close`; test `nothing inside the toast can be pressed or focused`; mutation `toast-close` đỏ), nên finding T30-F04 (✕ tiếng Anh) hết hiệu lực. Nội dung chỉ là "Đã sao chép", không lặp lại thứ vừa chép (`t30_the_toast_never_shows_what_was_copied`). Chỉ hiện khi clipboard nhận (đã làm ở commit đầu). Vùng toast chỉ rộng bằng toast, bấm quanh nó vẫn tới nút bên dưới và không có toast thì không có vùng (`t30_the_region_does_not_block_what_is_around_the_toast`). Giữ: nhãn region "Thông báo", không `.role` tay, hẹn giờ theo đồng hồ app, reduced motion (hiện/tắt), một dòng trong `layer`.

**Finding mới (T30):**
- **T30-F01 (Info, chờ Design).** Banner cao hơn, không còn nền tô màu, chỉ vạch accent + icon + chữ; ở HC vạch vẫn thấy nhưng mất viền màu của bản cũ.
- **T30-F02 (Info).** Status bar có pill (Badge) quanh chữ kết nối.
- **T30-F03 (Info, chờ Design).** Toast ở góc trên phải (lệch chỗ mặc định của kit để khỏi che nút Gửi).
- ~~T30-F04~~ (hết hiệu lực: toast không còn ✕).

**Chưa kiểm:** VoiceOver đọc live region banner/toast (một lần, không cướp focus), reduced motion trên máy thật (headless chỉ kiểm hiện/tắt; slide không quan sát được), cửa sổ macOS thật.


## Làn UI — M2-T31 Dọn design-system, `kit-baseline` rỗng (TL thay Dev-7, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**; **chờ Design/owner xem ảnh ghép T25–T30 và chấp nhận** (tiêu chí của `break-task.md`). `ci-local` exit 0 (432 pass / 0 fail / 1 ignored), `--check` exit 0 (3/3), `check-ui-kit` OK: **0 dòng baseline** (26 → 13 → 10 → 8 → 4 → 3 → 2 → 0), 14 gap. Chỉ kiểm headless/offscreen. Evidence T31 (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/README.md`).

**Quyết định (theo "T31 xoá DS `ThreadRow`" của session cha thay TL; đảo ngược được):**
- Xoá DS `ThreadRow` và `StreamText`. Dữ liệu hàng sidebar (`ThreadRow`, `RunStatus`, `aria_label`) chuyển sang `apps/desktop/src/sidebar/row.rs` (nơi duy nhất dùng; design-system không nên giữ dữ liệu của app); `RunStatus::glyph()` bỏ vì chỉ view cũ dùng.
- `AttachmentChip` giữ (`GAP-06`, chưa app nào dùng) nhưng nút ✕ là `IconButton` của design-system, bỏ `role("button")` tự dựng. Có thể xoá nếu owner không cần.
- Giữ các component có `GAP-NN` hoặc là khung của Emza (`MessageBubble`, `ConnectionBanner`, `UnknownValue`, `Breadcrumb`, `StatusBar`, `Avatar`, `ComposerFrame`, `RunFooter`).
- Guard: khối `kit-baseline` rỗng giờ hợp lệ (trước: rỗng bị đọc là thiếu khối), thiếu hẳn khối vẫn lỗi.
- Gallery: bỏ ThreadRow/StreamText, thêm mục "Presets (switch row, toast)".

**Assert cũ đã đổi (lý do ghi tại chỗ):** bốn test design-system của component đã xoá: hai bị bỏ cùng component (`thread_row_has_a11y_label_…`, `stream_text_shows_cursor_…`; phần phủ nay ở `sidebar/row.rs::aria_label_names_title_status_unread`, `slice_tests::s2_4_…`, `t26_streaming_markdown_…`), hai giữ ý định trên đối tượng khác (`dark_and_light_paint_differently_…` đo trên vạch banner; `compact_density_makes_rows_shorter` đo `metrics()`, hàng thật do `tests_t19` kiểm).

**Test mới:** `xtask` `an_empty_baseline_block_is_valid_and_a_missing_one_is_not`. Không mutation riêng (không có hành vi mới).

**Review độc lập (opus, chỉ đọc, trước commit):** FIX FIRST với một lỗi chặn; đã xử lý:
- **Lỗi bản release (chặn):** import `ThreadRow`/`RunStatus` mới gộp nằm dưới `#[cfg(debug_assertions)]` nên `cargo build --release -p emza-desktop` không biên dịch (`ThreadRow` dùng không điều kiện). `ci-local` chỉ dựng bản debug nên không bắt được. Đã bỏ cfg; `cargo check -p emza-desktop --release` exit 0 (log (`docs/delivery/runs/M2/evidence/T31-ds-cleanup/release-check.log`)). **Đề xuất cho TL/làn nền:** thêm `cargo check --release` vào `scripts/ci-local.sh` (không thuộc làn UI nên chưa sửa).
- Chữ cũ: doc của `MessageBubble` nhắc `StreamText`, hàng 15 gap audit ghi "chờ T31": đã sửa. Ghi lại test bị xoá `stream_text::cursor_only_while_streaming` và nói rõ vùng live của trả lời chưa từng được assert; chỉ test tên truy cập hàng sidebar trong app (`slice_tests`); test nút ✕ của chip nay kiểm role button và nhãn; test guard có thêm kiểm một hit thật vẫn `NEW` với baseline rỗng; ghi rằng khối `kit-gaps` rỗng cũng được nhận (fail closed).

**Finding mới (T31):**
- **T31-F01 (Info).** `AttachmentChip` chưa được dùng; giữ cho slice đính kèm.
- **T31-F02 (Info).** Gallery chưa có ảnh "hiện tại" (T24 không chụp gallery); chỉ có ảnh sau.

**Chưa kiểm:** Design/owner xem ảnh ghép và chấp nhận; duyệt GAP-12/13/14.


## Làn UI — acceptance T13/T14/T15 chạy được headless và finding T20/T21 (TL thay Dev-7/Dev-8, tự review, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS. **Không việc nào nâng T13/T14/T15 lên DONE**: bảng từng ca (xong, PASS headless, chưa làm, BLOCKED) ở evidence (`docs/delivery/runs/M2/evidence/T13-acceptance/README.md`). `ci-local` exit 0 (446 pass / 0 fail / 1 ignored), `--check` exit 0 (3/3), `cargo check --release` exit 0, 11 mutation đỏ. Chỉ headless/offscreen.

**Làm mới (không chỉ test):**
- **"Dừng rồi gửi"** (S4 "Running", T13): Enter khi đang chạy và có nháp hỏi bằng kit `Dialog` (Huỷ là tiêu điểm đầu; Esc/✕/bấm ngoài huỷ). Xác nhận thì dừng trước (`run.interrupt`), gửi đúng văn bản đã xác nhận sau khi run kết thúc bình thường; mọi trường hợp không an toàn không gửi, nháp ở lại và composer nói lý do (xem README). Đã chạy trên fixture, trên mock daemon (`run.interrupt` đi trước, `run.start` chỉ sau `run.interrupted`) và đường phím modal. Không hàng đợi, không steer (slice 1, Q1).
- **NFC khi gửi** (A-IME-4): chuỗi gửi là NFC; khi `fail` khôi phục nháp thì khôi phục bản NFC (khác chữ gõ ở tầng mã hoá, không khác khi nhìn).
- **T20-FIX-F01 FIXED:** luật dock inspector dùng bề rộng rail thật (`rail_width(leading)`), `compute_with` nhận `leading`.

**Review độc lập (opus, chỉ đọc, trước commit):** FIX FIRST, ba lỗi chặn đã sửa:
- Xác nhận khi run đã hết lặng lẽ không làm gì và hộp thoại vẫn nói "đang chạy": nay câu hỏi tự đóng khi hết ý nghĩa, và xác nhận lúc run đã hết gửi ngay. Ảnh đầu chụp quá muộn (run đã dừng); đã chụp lại.
- Esc và phím tắt (⌘K, ⌘N, ⌘,, ⌘⇧I) xuyên xuống shell khi hộp thoại mở (ví dụ Esc đóng inspector, hộp thoại vẫn mở): nay là modal thật trong `actions::on_key`; hộp thoại chỉ vẽ khi chat đang hiển thị và bị huỷ khi chuyển thread.
- Gửi sau khi xác nhận bị bỏ lặng lẽ khi đang gõ IME hoặc mất kết nối: nay chờ khi đang gõ, từ chối có lý do khi mất kết nối.
- Cộng: văn bản đã xác nhận được nhớ (bản nháp bị sửa thì không gửi), lời hứa gắn với run (có run mới thì bỏ), run lỗi/mất không tự gửi; test mô phỏng timeout dừng, ✕ và bấm ngoài, nháp/IME/mất kết nối khi gửi; mô tả test đúng sự thật ("kịch bản `Interrupted` kết thúc ở 600 ms dù có yêu cầu dừng hay không"; S3-7 mất kết nối giữa lúc đang stream; S4-4 chỉ chứng minh nháp không bị xoá khi đổi chọn).

**Đề xuất (chưa sửa, cần UX; theo "propose only"):**
- **T20-FIX-F02 (rail 76 hay 48, header ở drawer).** Hiện trạng: trên macOS rail rộng `max(48, vùng đèn)` = 76 pt, ở drawer header là dải toolbar của kit nằm trên nền cửa sổ phía trên thẻ; `slice-1-screens.md` §2 ghi rail 48 và header trong panel. Phương án: (a) **cập nhật spec**: "rail 48 pt, rộng đến hết vùng đèn (76 pt) nơi đèn đè lên; ở drawer header là dải toolbar trên thẻ" [khuyến nghị: khớp code, `tests_lights.rs` và yêu cầu T20-fix của owner]; (b) kéo rail về 48 và dời đèn: trái ý owner. Cần Design xác nhận (a).
- **T21-F02 (Ghost disabled nhìn như bật).** Chỉ áp cho nút Đính kèm. Phương án: (a) **làm mờ** nút Ghost disabled bằng mức mờ 50% mà hàng sidebar disabled đang dùng (`DISABLED_OPACITY`, cũng là `disabled_dim` của kit), thay đổi nhỏ trong `IconButton` [khuyến nghị]; (b) token mực disabled riêng trong theme (cần ghi miễn trừ tương phản); (c) giữ, chỉ tooltip lý do. Cần Design xác nhận.

**Chưa kiểm:** IME thật trong ô soạn khi hộp thoại mở/đóng, VoiceOver đọc hộp thoại, daemon thật (chỉ mock).

## Làn backend (M2 run 1, 2026-12-02) — tự review, chưa có review độc lập của người

Quyết định của session cha (`quyet-dinh-session-cha.md`, Lô 1 mục 6 và mục T16c) đã áp dụng. Chưa có mục nào DONE: chỉ SUBMITTED kèm evidence; QA (Dev-5/Dev-6) chạy sau.

| Finding / yêu cầu | Trạng thái | Cách giải quyết | Evidence |
|---|---|---|---|
| T05-F01 host không kill tiến trình cháu | **SUBMITTED** | `Command::process_group(0)`; `Process::drop` gửi `SIGKILL` cho cả group (`nix::killpg`) trước `wait`. Cả đường drop và timeout (timeout đi qua `fail` → bỏ `process` → drop). Giới hạn: cháu tự `setsid` thì thoát khỏi group; chưa có sandbox OS (P08), không tuyên bố | `descendants.rs` (2 test, đỏ khi bỏ `killpg`: `mutation-plugin-host.log`) |
| T08a kiểm uid peer | **SUBMITTED** (Linux NOT RUN) | `LOCAL_PEERCRED` (macOS/BSD) hoặc `SO_PEERCRED` (Linux) qua `nix::sys::socket::getsockopt`; fail-closed; đóng không trả lời; uid được phép = chủ của file socket vừa tạo (= euid của daemon; không cần `geteuid`/feature `user`) hoặc `Server::with_peer_uid` cho test | `uds.rs::a_peer_of_another_uid_…` + mutation |
| T02-F02 `validate()` ở transport | **SUBMITTED** | `pump` kiểm `EventEnvelope::validate()` trước khi gửi; sai thì lỗi `internal` (không lặp lại frame hỏng), bỏ subscription, kết nối giữ nguyên | `an_event_that_fails_validation_is_never_sent` + mutation |
| T03-F01 DB 0644 | **SUBMITTED** | `SqliteStore::open` tạo file `0600` (wal/shm theo), thư mục mới `0700`, siết file lỏng, từ chối symlink/thư mục; thư mục đã có không đụng | `private_files::*` + mutation |
| T09-F03 server báo mất run | **SUBMITTED** | Pump trả `error replay_unavailable` cho run kết thúc không có event cuối; client giữ request id của subscribe sau ack nên lỗi đến muộn vẫn thành `RunLost`; reconnect không resubscribe run đã xong | `a_lost_run_replays_…`, client `a_refusal_that_arrives_after_…`, e2e `[restart]` |
| T16c mục 1 ngân sách frame | **SUBMITTED** | Transport dựng frame thật, bỏ run cuối tới khi ≤ 64 KiB; test 30 run × 40 KiB ra ≥ 15 trang, mọi frame ≤ 64 KiB, nối trang đủ và đúng thứ tự | `history_pages_follow_the_frame_budget_…` + mutation |
| T16c mục 2 khóa trước khi quét | **SUBMITTED** | `<db>.lock` bằng `File::try_lock` (std), giữ suốt đời `Wiring` (trường cuối); daemon thứ hai thoát 75 và không bind socket; quét sau khi giữ khóa | `only_one_holder…`, wiring `a_second_daemon…`, `apps/server/tests/db_lock.rs` (2 process thật), mutation |
| T16c mục 3 không giả event | **SUBMITTED** | Quét chỉ đặt `run.state` (suy từ event cuối); `lost` chỉ ở `state` của summary và error reply; test xác nhận log không đổi và không có event cuối nào được thêm; e2e `kill -9` kiểm `grep` không có `run.completed/failed/interrupted` | `the_start_up_scan_…`, e2e |
| T16c mục 4 `message.run_id` | **SUBMITTED** | Migration v2 (xem Hợp đồng 7 mục 8). Lý do không FK: SQLite cấm `DROP COLUMN` trên cột nằm trong FK, mà down phải chạy được | `history.rs` (cài mới, nâng v1, rollback, atomic, EXPLAIN, backup, scan), `migrations::tests` |
| T16c mục 5 debounce | **SUBMITTED** (cơ chế; live còn một thread) | `Live::history_step` chờ lựa chọn đứng yên 250 ms, `tx.wake_at` đúng hạn; 40 lần đổi trong 0,64 s → 0 request, dừng thì 1 | `holding_an_arrow_key_…`, `counts.log` |
| T16c mục 6 hợp đồng/fixture/test | **SUBMITTED** | Hợp đồng chốt 7 ở break-task; 5 fixture + 5 test (round trip, client cũ/server cũ, trạng thái lạ); log không lộ text | protocol `thread_history::*`, `history_text_never_reaches_the_daemon_log` |

### Phát hiện trong lúc làm (ngoài danh sách)
- **Socket nhận về macOS kế thừa `O_NONBLOCK`** của listener; với buffer 8 KiB, `write_all` một frame lớn (trang history, event 64 KiB) lỗi `WouldBlock` giữa chừng và kết nối rớt. Sửa: `set_nonblocking(false)` trong `Conn::run` (test trang 40 KiB đỏ trước khi sửa). Ảnh hưởng mọi frame lớn, không chỉ history.
- **Review subagent opus** (12 điểm, xem `evidence/T16c/design.md` mục 9): 3 điểm làm run kẹt hoặc sai trạng thái (lỗi đến sau ack bị bỏ; replay chạm cơ chế đóng băng của `Run::apply`; reconnect sau restart không giải quyết hết run) đã đổi thiết kế trước khi viết code.

### Chưa làm / rủi ro còn lại
- **Run cũ chưa replay** (ngoài 3 run mới nhất của trang đầu) hiện câu hỏi + trạng thái cuối nhưng **chưa có dòng "nội dung chưa tải"**: bong bóng trả lời trống, dễ đọc thành "bot không nói gì". Cần thay đổi hiển thị trong `chat/view.rs`, ngoài ngoại lệ Lô 5. Nội dung tải khi người dùng cuộn lên đỉnh. Chờ làn UI/Design.
- Kiểm tay trên cửa sổ macOS thật (đóng/mở app, VoiceOver) và A-IME vẫn BLOCKED-USER.
- Daemon cũ (không có `thread.history`) với UI mới: chạy được, không có lịch sử (test `an_error_or_silence_…`).
- Run của phiên cũ do retry có `user_text` nên lịch sử hiện câu hỏi hai lần (lúc live hiện một lần).

### Ngoại lệ ranh giới file đã dùng (Lô 5, session cha duyệt; "TL làm thay Dev-7")
- `apps/desktop/src/chat/view.rs`: đúng hai chỗ trên container `chat-rows`: `.virtual_rows_version(chat.rows_epoch)` (giữ `virtual_rows_append_only`) và `.on_visible_rows(..)` (khi hàng đầu hiện ra và `Chat::wants_older()` thì đặt `request_older`). Không neo cuộn thủ công, không nút "tải thêm". Rune tự giữ hàng đang xem khi chèn đầu: test `runs_inserted_in_front_keep_the_rows_on_screen_where_they_are` xác nhận hàng trên cùng không dịch (<2 px) và không có cảnh báo append-only. Test thêm: một request mỗi lần tải, không còn trang thì không hỏi, lịch sử ngắn nạp tới khi đầy màn hình rồi dừng, đang ở đáy thì giữ ở đáy.
- Các chỗ khác ngoài danh sách của làn backend, đã sửa tối thiểu (làn UI nên biết khi merge): `chat/tests_composer.rs` (một arm `ThreadCommand::History` trong `thread_request`, bắt buộc để biên dịch), `chat/mod.rs` (`mod tests_t16c;`), `safe_error.rs` (3 mã `run_lost`, `failed`, `unknown_state`), `chat/state.rs`: hàm sẵn có bị sửa là `Run::new`, `Run::apply` (thân `MessageDelta` chuyển sang `push_text`, thêm nhánh replay), `Run::apply_envelope`, `Run::can_retry`, `Chat::live`, `Chat::poll` (watchdog), `Chat::next_id` (lấy `max+1`), `Chat::retry` (dùng `next_id`).

### Rủi ro khi triển khai/merge
- **Daemon dev cũ trên DB mặc định**: bản cũ không giữ `<db>.lock`. Chạy daemon mới trên cùng file khi bản cũ còn sống thì daemon mới lấy khóa, đánh dấu run đang chạy của bản cũ là `lost` và nâng DB lên v2 (bản cũ sẽ từ chối mở lại: `E_SCHEMA_NEWER`). Chủ máy phải **tắt daemon cũ trước**. Rollback: `migrate_down_to(1)` mất liên kết run↔message.
- **T16b đổi kỳ vọng**: `e2e-slice.sh` mục `[restart]` trước đây chấp nhận "run kẹt, client Resumed"; nay phải báo `lost` (`--expect lost`) và `thread.history` khớp. Báo Dev-4/QA. Dòng tiêu đề của mục vẫn ghi "no loss" cho phần event (đúng: không event nào mất).
- `Cargo.lock`: chỉ cạnh `nix` của `emza-plugin-host`, `emza-transport` và `memoffset` của `nix`; `Cargo.toml` chỉ dòng `nix`. Khi merge với `m2/ui`: giữ cả hai thay đổi, tạo lại lock offline, chạy lại `cargo deny check` và `cargo xtask check-architecture`.
- Provider chạy trong process group riêng: nếu daemon bị `SIGKILL` (không qua `Drop`), group con chỉ chết khi stdin đóng (EOF); `SIGTERM` thì `scripts/daemon-sigterm-check.sh` xác nhận provider được dọn (exit 0, log trong `evidence/T16c-backend/`).

## Tích hợp lần 2 và dòng "Nội dung trả lời chưa tải" (Lô 7) — TL thay TL, 2026-12-02; tự review kèm advisor, chưa có review độc lập của người

**Kết luận:** SUBMITTED. Gate xanh và đột biến 9/9 đỏ. Chưa xem bằng mắt. Evidence: integration-2 (`docs/delivery/runs/M2/evidence/integration-2/README.md`).

### Phát hiện khi review (đã sửa trước commit)
- **INT2-F01, High** (advisor phát hiện): event đến sau khi watchdog replay bỏ cuộc bị bỏ qua.
  - Lý do: `Run::apply` bỏ event của run đã ở trạng thái cuối khi không còn `replay`.
  - Cursor của client vẫn tiến theo các event đó, và `subscribe` không bao giờ lùi cursor (T09-F04).
  - Hậu quả: bấm "Tải nội dung" lần sau chỉ xin phần sau cursor, nên chữ không bao giờ hiện và nút cứ hiện lại mãi. Tình huống thật: daemon hay đường truyền chậm hơn 10 s.
  - **Sửa:** watchdog đánh dấu replay là "treo" (`Replay::stalled`) thay vì xoá. Event muộn vẫn vào nội dung, event cuối xoá dòng "chưa tải", bấm lại thì tiếp từ cursor.
  - **Test:** `lo7_events_that_arrive_after_the_watchdog_still_fill_the_reply`, `lo7_pressing_again_after_a_stall_resumes_from_what_already_arrived`, `lo7_a_late_log_without_text_still_ends_the_note`. Đột biến "bỏ hẳn replay khi treo" (hành vi cũ) cho đỏ.
- **INT2-F02, Medium:** `target/` dùng chung qua symlink giữa hai worktree làm cargo dùng nhầm artifact (lỗi "missing field `parent_id`" giả). Đã tách `target/`; gate chạy lại toàn bộ.
- **INT2-F03, Low:** doc comment của `REPLAY_WATCHDOG` ghi "không tiến triển", nhưng code đo từ lúc subscribe. Đã sửa comment; giữ nguyên hành vi T16c.

### Còn mở
- **Run treo đã có một phần chữ:** không có nút tải phần còn lại. Phần đó chỉ về khi daemon gửi muộn hoặc khi nối lại. Đề nghị sau M2: đo watchdog từ event cuối thay vì từ lúc subscribe (cần TL quyết).
- **Chưa xem bằng mắt:** chưa có ảnh `--snap`, chưa kiểm VoiceOver cho dòng và nút mới.
- **Ngoài phạm vi, đi tiếp:** thread 2 cấp pha 2.

## Làn UI — Lô 12 group feed (T32, TL, tự review + review độc lập, nhánh `m2/feed`, 2026-12-02; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**, chưa push, chưa gộp. `ci-local` exit 0 (687 pass, 0 fail, 3 ignored, cargo-deny SKIPPED theo `EMZA_CI_DENY=0`), `dev-desktop.sh --check` exit 0 (3/3, daemon hợp đồng 10, gồm thread con), `e2e-slice.sh --real` exit 0, `cargo check --release` exit 0, `check-ui-kit` 0 dòng baseline, 52/52 mutation đỏ, 14 snap offscreen. Chỉ kiểm headless/offscreen và daemon mock-provider; chưa có cửa sổ macOS thật, VoiceOver, A-IME. Evidence (`docs/delivery/runs/M2/evidence/group-feed-ui/README.md`), thiết kế (`docs/delivery/runs/M2/evidence/group-feed-ui/design.md`).

**Quyết định (theo hợp đồng Lô 12 của session cha):**
- Sidebar là danh sách group; feed của group là màn hình chính; thread thay màn hình khi mở; không `Tree`, không gập, GAP-15/16 bỏ. `Workspace` (`workspace/state.rs`) thay `Sidebar`.
- Chat xen thẻ thread con theo giờ tạo (`chat/rows.rs`); thẻ cũ hơn run cũ nhất chờ tới khi không còn trang history cũ hơn (`runs_may_come_before`).
- Mỗi submit tạo có `ticket`; câu trả lời trễ chỉ thêm thứ nó tạo (design.md 5b).
- Esc → quay lại chạy ở bắt phím toàn cửa sổ, nhường khi IME đang soạn, overlay, Settings, inspector, ô tìm có chữ.
- Debounce chọn thread của T16c bỏ: mở thread là hành động rõ; ↑/↓ trên sidebar chỉ dời con trỏ.

**Finding từ review sau cutover (advisor, trước khi báo xong) và cách xử lý:**
| # | Mức | Vấn đề | Xử lý |
|---|---|---|---|
| 1 | Chặn | Esc → quay lại ở bắt phím toàn cửa sổ chạy trước control đang focus; test headless không thấy vì `on_key` chỉ là fallback | Nhường khi `composing()`; test gọi `actions::on_key` trực tiếp như app (`window_key`), `esc_during_an_ime_composition_does_not_leave_the_thread`, mutation `L12/esc-ime` |
| 2 | Chặn | Thẻ con không bao giờ hiện ở thread chưa nạp history (tạo từ composer, history bị từ chối, hết giờ) | `Chat::mark_history_loaded()` ở ba chỗ; `tests_feed::a_thread_made_by_the_composer_…`, `child_cards_show_when_the_history_is_refused_…`; mutation `L12/composed-thread-history`, `refused-history-cards` |
| 3 | Chặn | Cổng thứ tự dùng `older_available` (gồm run đã liệt kê chưa tải nội dung) nên giữ thẻ lại vô cớ | Cờ riêng `more_pages` (chỉ `next_before`); `tests_t16c::lo12_unloaded_replies_do_not_hide_…`, `…waits_for_an_older_page_and_then_takes_its_place`; mutation `interleave-unloaded` |
| 4 | Chặn | Thẻ con trong chat không tới được bằng bàn phím | `card::view_in_thread` (Tab, Enter/Space), khoá hàng `row-card-*` tách khỏi khoá thẻ; test `child_cards_among_the_messages_are_reachable…`; mutation `child-card-tab-stop` |
| 5 | Chặn | Bước breadcrumb tới thread cha chồng ngăn xếp (chỉ nhánh Feed cắt) | `go_to` nhánh Thread cắt tới khung của cha; `a_breadcrumb_step_trims_…`; mutation `crumb-trims` |
| 6 | Chặn | Khôi phục cuộn chưa có test chấp nhận | Test cuộn feed (nút, Esc, ⌘) và transcript (root → con → quay lại), đo vị trí thẻ (±30 điểm) |
| 7 | Chặn | Ack trễ, timeout, gửi trùng của pha 2 chưa có test | Phiếu `ticket` (đóng nhầm dialog mới, xoá nháp mới, đổi màn hình, `creating` kẹt, run cho tin đã báo lỗi); 17 test `chat::tests_feed` + 24 `tests_state`; 8 mutation `late-*`, `timeout-frees-dialog`, `no-duplicate-submit` |
| 8 | Nên | Test cũ s2_4/5/6 phủ yêu cầu còn sống; O(n²) mỗi khung ở sidebar | Chuyển sang group; id hàng và hàng "current" tính một lần mỗi khung (`Rc`) |
| 9 | Nên | Placeholder "Trả lời…", `safe_error` `unsupported`, mục "Đã lấy", danh sách test bỏ | Xong, ở README |
| 10 | Nên | Test daemon cũ phải dùng câu trả lời thật của dây | `invalid_request` "unknown command type" và `thread.list` thiếu `list_kind`; client tự suy ra `unsupported`; mutation `L12/group-from-old-daemon` |
| 11 | Nên | `mutate.py` còn entry của sidebar cũ | Chuyển/bỏ; 28 entry `L12/*` |

**Lỗi tìm thấy khi chạy với daemon thật:** kịch bản `slow` của `--check`: Enter lúc run đã chạy giờ mở câu hỏi "Dừng rồi gửi" (daemon đã báo hỗ trợ dừng vì run bắt đầu từ composer của feed, rồi mở thẻ); test huỷ câu hỏi bằng Esc trước khi bấm Dừng. Không phải lỗi app.

**Finding mới (Lô 12):**
- **L12-F01 (Info).** Dấu chưa đọc không lưu qua phiên (`seen_at` = `last_activity_at` của lần `group.list` đầu).
- **L12-F02 (Info).** Trần 20 trang thẻ con bị cắt im lặng; chưa báo trên màn hình.
- **L12-F03 (Info).** Composer trễ vẫn bắt đầu run cho tin đã báo "chưa trả lời" (thread đã thật sự được tạo). Người dùng đã gửi lại trong lúc đó sẽ có hai thread cùng tiêu đề. Chọn vậy vì tin thật sự đã gửi; đổi nếu owner muốn "huỷ" thay vì "hoàn tất".
- **L12-F04 (Info).** Vị trí cuộn sau quay lại lệch vài điểm do hàng ảo đo lại khi dựng lại.
- **L12-F06 (Info).** `group.list`/`thread.list` không có timeout riêng: daemon im lặng mà link còn thì "Đang tải" kéo dài tới khi link rớt.
- **L12-F05 (Info, kit).** Thẻ của feed là một điểm Tab (danh sách) + `active_descendant`; cần kiểm bằng VoiceOver thật xem có đọc thẻ đang sáng khi bấm ↑/↓ (cùng ghi chú T28-F06).

**Review độc lập (opus, chỉ đọc, trên `8586f27..HEAD`):** 9 lỗi thật, đã sửa 8, 1 ghi nhận. Chi tiết và test/mutation từng mục ở [README evidence (`docs/delivery/runs/M2/evidence/group-feed-ui/README.md`). Nặng nhất: (1) ack giải mã xong trước khi link rớt bị `notices` bỏ cùng các request còn chờ (mất `thread.create`/`run.start`/tin composer); (2) nạp lại trang con mới nhất chèn lên đầu, phá thứ tự hàng; (3) run gửi trong phiên không có giờ nên thẻ con tạo sau lại đứng trước nó. Còn lại: khe `request` dùng chung, trang cũ thiếu `threads`, danh sách lỗi không hỏi lại và nạp lại bị từ chối giấu thẻ cũ, ⌘N thay dialog đang mở, bước breadcrumb mất vị trí cuộn. **Chưa sửa (L12-F06):** request danh sách không có timeout riêng.

**Chưa kiểm:** cửa sổ macOS thật (cuộn, đèn giao thông với thanh quay lại), VoiceOver, IME thật trong composer của feed và ô tìm, daemon thật với > 50 thread hay > 100 group (chỉ phủ bằng `Mock`), `thread.list` trang cũ trên daemon thật từ desktop.

## Làn UI — Lô 13 chỉnh giao diện (T33, TL, tự review, nhánh `m2/polish`, 2026-12-03; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (703 pass, cargo-deny SKIPPED), `--check` 3/3, e2e `--real`, release check, `check-ui-kit` 0 dòng, 17/17 mutation đỏ, review độc lập opus (6 lỗi thật đã sửa, README mục "Review độc lập"). Chỉ xem ảnh offscreen ở 1x và 2x; chưa xem trên màn 1x thật. Evidence (`docs/delivery/runs/M2/evidence/ui-polish/README.md`).

**Quyết định:**
- **Đảo T21/T23 ("muted, not a dimmed accent"):** nút chính tắt là accent nhạt (alpha 0,38), "Hủy" là `ButtonVariant::Neutral`. Lý do: cạnh "Hủy" chữ đen đậm, ô xám trông yếu hơn nút phụ. Ghi ở `docs/ui/design-system-audit.md`. `Theme::muted_control` bị xoá.
- Tên dự án hiển thị "Emza" (đề xuất của tôi, chờ owner duyệt cùng bảng chuỗi); footer không còn nói gì ở bên trái.
- `Hủy` giữ nhãn; không đổi câu lỗi có chữ "runtime".

**Finding mới (Lô 13):**
- **L13-F01 (Info).** Rune không cho biết vòng `focus_ring_for` có vẽ hay không: test kiểm điều kiện đi trước (`focus_visible` của danh sách) và ảnh `feed-keyboard-*`. Mutation `L13/ring-after-click` bắt logic trả focus; đổi `focus_ring_for` sang `outline` thì không test nào đỏ.
- **L13-F02 (Info).** Khung soạn của feed ở theme sáng vẫn nền `layer_01` hơi xanh (chỉ nền dialog được sửa).
- **L13-F04 (đã sửa).** Màu viền overlay bị `Kit::ring` tô lại thành 10 % đen (cả vòng HC của T23): `kit::overlay` đặt `ring = None`; xác nhận bằng cây phần tử đã chụp.
- **L13-F03 (Info).** Test `--check` với daemon thật còn kiểm nhãn tên dự án cũ; đã đổi sang "Emza". (Lỗi của test, không của app.)


## Làn UI — Lô 15 giao diện "native" (T34, TL, tự review + review độc lập, nhánh `m2/shell-native`, 2026-12-03; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (718 pass, cargo deny thật), `--check` 3/3, e2e `--real`, release check, `check-ui-kit` 0 dòng, 21/21 mutation đỏ, review độc lập opus (1 lỗi thật, 4 rủi ro, đã sửa, bảng dưới). Chỉ xem ảnh offscreen ở 1x và 2x và ghép cạnh ảnh demo; chưa xem trên cửa sổ macOS thật. Evidence (`docs/delivery/runs/M2/evidence/shell-native/README.md`).

**Quyết định:**
- **"Tìm" mở palette ⌘K, không còn ô lọc trong sidebar.** Palette vốn đã liệt kê và lọc mọi group; giữ hai chỗ tìm là thừa. Xoá `Workspace::search`, `visible_indices/visible_groups`, `focus_search`, lệnh palette "Tìm group…" và Esc-xoá-ô-tìm. Giới hạn 200 ký tự của ô tìm cũ chuyển sang ô lọc của palette (`title::clamp`). Ở cửa sổ hẹp, hàng "Tìm" trong drawer đóng drawer rồi mở palette.
- **Màu huy hiệu theo id, năm màu thật sự khác nhau, chữ cái là màu chữ của theme.** Bản đầu dùng `success` làm màu thứ năm, mà trong theme này `success` chính là `accent_text` (reviewer L15-F01), và chữ cùng sắc với ô nền chỉ đạt 4,1–4,4:1. Nay năm màu = bốn sắc + trung tính (không `danger`: huy hiệu đỏ giống lỗi), ô nền ở 30 %, chữ `theme.text` ≥ 4,5:1 trên mọi ô, mọi nền, sáng/tối/HC.
- **Breadcrumb dự án đầu tiên chưa là nút** (một dự án tới Lô 14.2). Mọi bước co được và cắt bằng "…".
- **Nhãn ngày theo ngày tạo, giờ bên phải theo hoạt động cuối** (không có thì ngày tạo). "Hôm qua" theo lịch của người đọc, không theo 24 giờ: thread tạo 23:50 hôm qua hiện "20 phút trước" dưới nhãn "Hôm qua" lúc 00:10 (nhất quán, ghi nhận). Giờ tương đối dựng lại khi phút đồng hồ đổi, chỉ khi một màn có giờ đang hiện.
- **Nhãn ngày là một hàng ảo riêng** (không nằm trong hàng thread) để hàng thread giữ chiều cao khi trang cũ chèn lên đầu (L15-F03).
- **"(observed)" → "(đo được)" ở mọi nơi (kể cả Inspector); chip "Context: Unknown" → "Ngữ cảnh: chưa rõ".** Luật Unknown giữ: chữ, không số, không "—". **Chưa nhất quán, chờ owner:** footer run và Inspector còn viết "Unknown" (từ `UnknownValue::UNKNOWN_TEXT`); chỉ dòng ngữ cảnh của composer là "chưa rõ".
- Bỏ thanh tab Chat/Tasks/Changes/Artifacts/Members (4/5 là mục giả); `header::TABS`, `tabs()`, `TABS_INLINE_MIN` bị xoá.

**Finding (review độc lập opus, chỉ đọc, trên `b228848..HEAD`):** không có lỗi làm hỏng hành vi; 1 lỗi thật, 4 rủi ro, vài test yếu. Đã xử lý:

| # | Mức | Vấn đề | Xử lý / test / mutation |
|---|---|---|---|
| 1 | Lỗi | Năm màu huy hiệu chỉ là bốn (`success` = `accent_text`); test đổi tên huy hiệu qua vacuously | Màu thứ năm trung tính; test so màu thật, năm màu khác nhau trong 4 theme · `a_keyed_tint_follows_the_key_not_the_name`, `a_group_badge_keeps_its_tint_when_the_group_is_renamed` (so màu nền ô) · `L15/avatar-ink-repeats`, `L15/avatar-tint-from-name`, `L15/badge-keyed-by-title` |
| 2 | Rủi ro | Test tương phản chỉ so mực với `window`/`sidebar`; chữ nằm trên ô 16 % của chính màu đó (4,1–4,4:1 ở `accent_text`/`info`) | Chữ là `theme.text` trên ô 30 %; test pha màu sRGB trên 4 nền × sáng/tối/HC · `every_tint_reads_on_the_layers_and_the_letter_reads_on_its_tile` · `L15/avatar-letter-in-ink` |
| 3 | Rủi ro | Nhãn ngày nằm trong hàng thread: chèn trang cũ làm hàng đang đọc nhảy 12–24 pt | Nhãn ngày là hàng riêng, padding cố định · `an_older_page_in_front_leaves_the_row_in_view_where_it_is` (cùng ngày và khác ngày; lần đầu đỏ 12 pt, đúng như reviewer đoán) · `L15/heading-on-every-row` |
| 4 | Rủi ro | Breadcrumb không co: cửa sổ 420 pt với tên dài đẩy bước cuối ra x = 1135 | Mọi bước `shrink` + cắt "…" (`label_with` cho nút) · `t20_a_long_breadcrumb_is_cut_before_it_reaches_the_header_actions` (lần đầu đỏ, tái hiện đúng) |
| 5 | Truy cập | "đang trả lời" mất `role("status")` | Trả lại · `a_feed_row_is_one_line_…` kiểm `role == "status"` |
| 6 | Nhỏ | Giờ hiện bên phải không nằm trong tên truy cập (label-in-name) | `name()` có "hoạt động {giờ}" · cùng test |
| 7–8 | Test yếu | `dim()` so tổng RGB, kiểm sáng; kiểm huy hiệu breadcrumb bằng `||` | Bằng chính xác `text_secondary` ở cả hai theme; huy hiệu kiểm ô nền và chữ nằm trên ô · `lo15_bot_reply_…`, `t19_thread_header_is_one_breadcrumb_…` · `L15/tools-line-bright` |
| 9 | Nhỏ | `tick_times` dựng lại mọi màn mỗi phút, lệch với phút thật | Theo phút đồng hồ, chỉ khi màn có giờ hiện, wake đúng đầu phút · `the_times_on_screen_move_on_each_minute_without_any_other_change` · `L15/times-never-tick` |
| 10 | Nhỏ | `time.rs`: dấu thời gian tương lai (đồng hồ lệch) đọc "vừa xong" nhưng nhãn ngày là ngày mai; `TimeZone::system()` gọi nhiều lần mỗi hàng | **Ghi nhận, không sửa** (chỉ khi đồng hồ lệch; jiff cache múi giờ hệ thống) |
| 11 | Dọn | Giới hạn 200 ký tự của ô tìm bị bỏ; `FOOTER_OUTDENT` chép số của kit; chữ cũ "view tabs", "Context: Unknown" trong doc | Giới hạn chuyển sang ô lọc palette (`t28_the_filter_is_limited_to_the_title_limit`); đọc padding từ `ButtonMetrics::kit`; sửa doc. "⌘K" cố định ở hàng "Tìm" như nút header (ghi nhận) |

Reviewer xác nhận ổn: xoá trạng thái tìm (không còn dùng sót), Esc/IME, Tab đi qua Tìm → Group mới → danh sách, sidebar thu thành rail không có hàng "Tìm" (nút ⌘K còn), logic ngày của jiff 1.0.3 (dấu của `until`, "hôm qua" theo lịch dưới 24 giờ, múi giờ người đọc), thứ tự feed (`created_ms DESC` nên nhóm nhãn theo ngày tạo nhất quán), lề âm `ml(-10)` không bị cắt, "Ngữ cảnh: chưa rõ" không có số.

**Chưa kiểm:** cửa sổ macOS thật (chữ 1x, cuộn, đèn giao thông với thanh quay lại), VoiceOver (tên của hàng group, hàng thread, dòng liên kết thread con, "đang trả lời"), A-IME trong ô lọc của palette, Esc đóng palette sau khi mở từ drawer (reviewer chưa chắc ❓).

## Làn UI — Lô 14.2 bộ chuyển dự án (T35, TL, tự review + review độc lập, nhánh `m2/shell-native`, 2026-12-03; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (798 pass, cargo deny thật), `--check` 3/3 (pha dự án trên daemon thật), e2e `--real`, release check, `check-ui-kit` 0 dòng, 20/20 mutation đỏ, review độc lập opus (4 lỗi thật, 2 rủi ro, bảng dưới). Chưa xem trên cửa sổ macOS thật. Evidence (`docs/delivery/runs/M2/evidence/project-ui/README.md`).

**Quyết định:**
- **Bộ chuyển chỉ hiện khi daemon đã liệt kê project** (ADR-0024 mục 11: `create_group_in` trên daemon cũ thật sự tạo group không dự án). Mọi gọi `*_in` đi qua `Live::listed_project`, chỉ trả project khi `has_projects()`. Từ chối `project.list` kiểu `unsupported` (kể cả daemon bị hạ cấp giữa chừng) quên hết project và liệt kê group như trước; từ chối khác sau một lần liệt kê thành công giữ bộ chuyển.
- **Group của dự án vừa rời được giữ** (`group_cache`) và hiện ngay khi quay lại trong lúc daemon liệt kê lại; mọi câu trả lời gắn với dự án nó được hỏi (`Pending::Groups { project }`, `Pending::CreateGroup { project }`), câu trả lời cho dự án đã rời bị bỏ hoặc vào bộ nhớ của dự án đó, không vào sidebar đang hiện.
- **Đổi dự án luôn qua một chỗ** (`Workspace::switch_to`): kể cả khi danh sách mới không còn dự án đang mở hay daemon không còn project.
- **Phím tắt toàn cục cho menu: không thêm.** Kit không có mẫu phím tắt cho trigger của `Menu`; menu mở bằng Enter/Space trên nút.
- **Chọn dự án trong drawer giữ drawer mở** (việc tiếp theo là chọn group); sidebar thu về rail không có bộ chuyển.
- **fixture không ghi đè dự án đã lưu** (`current_prefs` chỉ lấy dự án đang mở khi có daemon).

**Finding (review độc lập opus, chỉ đọc, trên `d05ef8b..5ab9502`):** 4 lỗi thật, 2 rủi ro, vài nit và test yếu. Đã xử lý ở `ac7316f` (L142-F02, do tôi tự tìm trước khi có báo cáo) và `bfa0db3`:

| # | Mức | Vấn đề | Xử lý / test / mutation |
|---|---|---|---|
| L142-F01 | Lỗi | `group.list` của dự án vừa rời, đọc cùng poll với cú chọn (câu trả lời đọc trước khi `bootstrap` thấy cờ), `set_groups` vào sidebar dự án mới và mở feed của dự án cũ dưới breadcrumb dự án mới | `groups_page` và nhánh từ chối so `project` với dự án đang liệt kê, bỏ khi khác · `groups_still_being_listed_for_a_project_left_…` (ack đã chờ sẵn trước poll; test cũ ack một request đã trả lời nên không bắt được) · `L142/late-groups-into-the-next-project` |
| L142-F02 | Lỗi | `group.create` trả lời muộn (dialog đã đóng, đã chuyển dự án) vào sidebar dự án khác, cộng sai `group_count` | `Pending::CreateGroup { project }` + `add_group_to` (vào bộ nhớ của dự án đó) · `a_late_group_answer_goes_to_its_own_project` · `L142/late-group-into-the-screen` |
| L142-F03 | Lỗi | `project.create` không bao giờ hết hạn (hạn chỉ phủ `CreateGroup`/`CreateThread`): daemon im thì dialog "Đang tạo…" mãi | Thêm vào nhánh hết hạn · `a_project_that_is_never_answered_times_out_like_a_group` · `L142/project-create-never-times-out` |
| L142-F04 | Lỗi | Esc, ⌘ đi vào cửa sổ trước menu (`on_key_capture` chạy trước phím của phần tử): đóng inspector/Settings hay lùi thread thay vì đóng menu; ⌘, và ⌘K không đóng menu | Menu là một `overlay` của `actions::on_key`; `open_settings`, `open_palette`, `new_thread` và nút drawer đóng menu · `escape_belongs_to_the_open_menu_…`, `the_palette_settings_and_a_new_thread_close_the_project_menu` · `L142/menu-is-not-an-overlay` |
| L142-F05 | Rủi ro | Luật daemon cũ (ADR mục 11) vẫn vỡ được: sau khi `project.list` bị từ chối `ws.project` còn nguyên, nên `*_in` vẫn được gọi (daemon hạ cấp: tạo group không dự án); từ chối thoáng qua ẩn bộ chuyển | `listed_project` chỉ trả project khi `has_projects()`; `forget_projects` khi `unsupported`; từ chối khác giữ bộ chuyển · `a_daemon_downgraded_under_the_user_…`, `a_transient_refusal_of_project_list_keeps_the_switcher` · `L142/in-calls-without-a-listed-project` |
| L142-F06 | Rủi ro | `set_projects` đổi dự án mà không dọn màn hình (groups, route, back): feed của dự án cũ ở lại dưới tên dự án mới | `switch_to` dùng chung với `select_project` · `a_relist_without_the_project_on_screen_clears_the_screen_like_a_switch` · `L142/relist-keeps-the-old-screen` |
| nit | | `cursor_retried` dùng chung và không reset khi listing bị bỏ giữa chừng | Reset khi rớt link và khi chuyển dự án |
| nit | | chạy fixture (debug, không daemon) ghi `last_project=p-mau` đè dự án thật của người dùng | `current_prefs` chỉ lấy dự án đang mở khi có daemon · `a_run_without_a_daemon_does_not_overwrite_the_saved_project` · `L142/fixture-overwrites-the-saved-project` |
| nit | | chú thích cũ "until projects exist (M3)"; `group_count` không đồng bộ sau khi liệt kê | Sửa chú thích; `set_groups` cập nhật số đếm (`the_group_count_of_the_menu_is_what_was_listed`) |
| nit | | `menuitemcheckbox` thay cho radio | **Ghi nhận, kit gap** (kit không có hàng radio) |
| nit | | cờ menu mở còn lại sau khi đổi cỡ cửa sổ sang rail (menu bật lên khi mở drawer) | Nút drawer đóng menu; **ghi nhận** phần đổi cỡ giữa lúc menu mở (hiếm) |
| test yếu | | test "câu trả lời muộn" ack một request đã trả lời; test Esc không có inspector/Settings/thread; test con trỏ cũ không kiểm "một lần" và kết quả | Viết lại: ack chờ sẵn trước poll; Esc trên cả ba màn; "một lần" kiểm bằng lần từ chối thứ hai |

Reviewer xác nhận ổn: `bootstrap` chạy mỗi poll và cờ `project_switched` được lấy trước các return sớm; rớt link đặt lại `projects_asked` và `groups_asked`, resume và "Thử lại" liệt kê project trước rồi group; `sync_prefs` so trước khi ghi (không lặp); id của prefs kiểm đúng; `last_project` kiểm với danh sách; câu trả lời `project.create` muộn chỉ thêm project; id fixture không bao giờ tới daemon; nút dựng một lần mỗi frame, docked và drawer loại trừ nhau; nút phơi `expanded`/`has-popup`/`controls`, hàng có trạng thái chọn và mô tả "N group"; chat được đậu và đích inspector đặt lại khi `route = None`; nháp của feed giữ theo id group; `seen_at` còn sau `group_cache`.

**Chưa kiểm:** cửa sổ macOS thật; VoiceOver (nút, menu, trạng thái chọn qua `menuitemcheckbox`); nhiều trang project/group trên daemon thật (chỉ `Mock`); đổi tên project (`project.rename` mới có kiểu, chưa có UI).

## Làn UI — Lô 14.3 đổi tên dự án (T36, TL, tự review, nhánh `m2/shell-native`, 2026-12-03; nối thêm)

**Verdict:** gate tất định PASS, trạng thái **SUBMITTED**. `ci-local` exit 0 (804 pass, cargo deny thật), `--check` 3/3, e2e `--real`, release check, `check-ui-kit` 0 dòng, 7/7 mutation đỏ. Không chạy review độc lập riêng cho lô này (phần thêm nhỏ, dùng lại dialog và đường `Pending`/`ticket` đã qua hai lượt review ở Lô 14.2); tôi tự rà các điểm mà lượt review của 14.2 đã bắt: câu trả lời muộn (đổi tên áp cho dù dialog đã đóng: việc daemon làm là thật), hết hạn (đã thêm), rớt link (đã thêm), từ chối có câu riêng. [Evidence (`docs/delivery/runs/M2/evidence/rename-ui/README.md`).

**Quyết định:** daemon chưa phục vụ `project.rename` (trả `unsupported`), nên UI hiện câu "Runtime chưa hỗ trợ đổi tên dự án. Hãy cập nhật runtime." trong dialog thay vì im lặng; đường thành công chỉ được thử bằng `Mock` cho tới khi làn backend có lệnh. "Dự án này không còn nữa" (`invalid project`) liệt kê lại danh sách dự án. Tên giữ nguyên đóng dialog mà không gửi.

**Chưa kiểm:** đường thành công trên daemon thật; VoiceOver đọc mục menu mới.

## Làn UI — Lô 16.1 nút "Thread mới" và composer (T37, TL, tự review, nhánh `m2/composer-polish`, 2026-12-03; nối thêm)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED**. ci-local PASS (819 test, 0 fail, `cargo deny` thật), `--check` PASS 3/3 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lô 16 bắt 8/8. Chỉ xem ảnh offscreen ở 1x và 2x, ghép cạnh ảnh demo; chưa xem trên màn 1x thật. Không chạy review độc lập riêng (lô thị giác nhỏ, không có logic bất đồng bộ; rủi ro nằm ở kiểu dáng và cấu trúc, đã có test từng điểm và mutation). Evidence (`docs/delivery/runs/M2/evidence/composer-polish/README.md`).

**Quyết định:**
- **Đảo một phần quyết định Lô 13:** nút Gửi dạng icon lúc tắt là ô trung tính mờ với mũi tên mờ (như `session-bottom.png`), không còn là accent nhạt (Lô 13 đặt accent nhạt vì ô xám trông yếu hơn "Hủy" trong dialog; ở composer không có "Hủy" bên cạnh, owner muốn như demo). Nút chính dạng chữ của dialog giữ accent nhạt.
- **"Thread con" đổi cùng kiểu** với "Thread mới" (owner chỉ nêu "Thread mới"): cùng một thanh hành động, để hai nút "thêm" không khác nhau.
- **Khoá của composer feed đổi:** `feed-composer-toolbar` và `feed-composer-send` thành `composer-toolbar` và `composer-send` (một builder, cùng khoá); không test nào dùng khoá cũ.
- "Ngữ cảnh: chưa rõ" vẫn ở composer của thread, kể cả thread chưa có run (chỉ feed không có): nơi có run, theo yêu cầu.
- Padding toolbar đo theo demo (22 pt từ mép trên tới tâm placeholder, 17 pt từ tâm nút tới mép dưới) đã khớp, không đổi.

**Chưa kiểm:** màn 1x thật của owner; VoiceOver (nút "Thread mới", Đính kèm disabled); hover và ring bằng mắt (chỉ test headless: `hover > 0`, `focusable`).

## Làn UI — Lô 19 theme OpenCode làm nền (T38, spike, TL, tự review, nhánh `m2/composer-polish`, 2026-12-03; nối thêm)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED** (spike chờ session cha duyệt ảnh). ci-local PASS (827 test, 0 fail, `cargo deny` thật), `--check` PASS 3/3 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lô 19 bắt 9/9. Không chạy review độc lập riêng: thay đổi là thay nguồn token (một dependency cùng repo và rev với `rune-kit`), logic mới chỉ là ánh xạ màu và chọn fallback, có test cho từng điểm và mutation. Evidence (`docs/delivery/runs/M2/evidence/opencode-theme/README.md`), [ADR-0026](../../../adr/ADR-0026-opencode-theme-as-ui-base.md).

**Test ghim màu đổi, và lý do** (bảng đầy đủ ở README của evidence): test tint huy hiệu (tint chuẩn là token của theme, 6 màu; HC giữ bảng dẫn xuất, 5 màu); `layers_are_distinct` (theme sáng có `bg_deep` = `layer_01` = `#fafafa`); các test palette đổi `DARK`/`LIGHT` thành `palette()`. Không xoá test nào; mọi test về kích thước, khoá, cấu trúc của Lô 13 đến 16.1 vẫn xanh không đổi.

**Quyết định:**
- **Accent xanh dương** thay emerald (theme quyết), `success` thành token riêng để chấm "Đã kết nối" vẫn xanh lá.
- **AA không bị bỏ vì kiểu dáng:** màu chữ của theme dưới 4.5:1 trên một lớp (cảnh báo và thành công ở nền sáng) được thay bằng màu Emza cũ cho token đó; có test.
- **Chữ huy hiệu của theme** dưới 4.5:1 ở 4 trong 12 cặp (thấp nhất 3,04:1); huy hiệu là trang trí nên test ghim 3,0:1. Cần session cha và owner biết.
- **High contrast không đổi** (theme không có biến thể này).

**Chưa kiểm:** màn 1x thật; VoiceOver; thời gian khung (kit chuẩn không cache theo thread nữa); kích thước binary; chưa kiểm linker có bỏ icon app/provider của crate theme.

## Làn UI — Lô 20 màn thread kiểu Slack (T39, TL, tự review, nhánh `m2/composer-polish`, 2026-12-03; nối thêm)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED**. ci-local PASS (829 test, 0 fail, `cargo deny` thật), `--check` PASS 3/3 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lô 20 bắt 6/6. Không chạy review độc lập riêng: thay đổi là bố cục của một component và một dòng chat, có test từng điểm và mutation. Evidence (`docs/delivery/runs/M2/evidence/slack-thread/README.md`).

**Quyết định:**
- **Đảo quyết định Lô 15 "bỏ avatar của bot":** owner yêu cầu trực tiếp kiểu thread Slack/MausBot, nên cả tin người dùng và tin bot có avatar, tên và giờ; không còn bong bóng căn phải.
- **"Bạn"** là tên cố định của người dùng (app chưa có tên người dùng thật); avatar có màu theo tên.
- **"cái thread hiển thị"** được hiểu là màn thread (nội dung chat), không phải feed. Feed giữ nguyên.
- **Inspector** dùng chung `MessageBubble` nên tin "Bot mô phỏng" trong inspector đổi theo (hàng có avatar); chưa xem ảnh inspector riêng.

**Test đổi, và lý do:** xem README của evidence (ba test; không xoá test nào). `size::USER_BUBBLE` bỏ vì không còn dùng.

**Chưa kiểm:** màn thật; VoiceOver đọc hàng tin; nội dung giàu (markdown, khối code, nhiều lượt) vì kịch bản `demo` chưa gộp vào nhánh; ảnh inspector.

## Làn UI — Lô 17.1 huy hiệu, header, feed (T40, T41, T42, TL, tự review, nhánh `m2/composer-polish`, 2026-12-03; nối thêm)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED**. ci-local PASS (885 test, 0 fail, `cargo deny` thật), `--check` PASS 3/3 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lô 17.1 bắt 13/14 (mutant sống sót còn lại là `headings-not-reread`: phần băm tiêu đề giữ cho neo cuộn, runtime headless không chứng minh được cần; xem README của evidence). Không chạy review độc lập riêng: thay đổi thị giác và bố cục, có test từng điểm và mutation. Evidence (`docs/delivery/runs/M2/evidence/demo-parity/README.md`).

**Số đo tương phản (chữ trắng trên tile huy hiệu, WCAG):** tối 7,52 đến 12,50:1 (xanh lá 7,52, cyan 7,81, hồng 7,89, cam 8,73, xanh 8,87, đỏ 10,26, tím 12,50). Sáng: đỏ 4,77, xanh 6,27, tím 6,48 dùng token `avatar-bg` của theme; cyan (3,47), xanh lá (2,84), cam (2,95) và hồng (3,77) của theme không đạt nên dùng bậc 900 cùng thang: cyan 6,03, xanh lá 5,52, cam 4,91, hồng 6,03. Cả 14 màu ≥ 4.5:1, nên **không cần ngoại lệ 3:1** mà session cha cho phép.

**Màu nền của huy hiệu: demo dùng `v2-avatar-bg-*`, không phải `avatar-text-*`** (session cha đề nghị `avatar-text-*` ở nhắn sau commit `5bc7c22`; tôi đo lại ảnh demo trước khi đổi). Lấy mẫu `session-light.png`: hồng `#e4429e`, đỏ `#d92e3c`, cyan `#0096b8`; `session-top.png` và `home.png` (tối): hồng `#8c2d61`, đỏ `#7a1f23`, cyan `#005a6e`, xanh `#263fa9`, cam `#723d22`. Các giá trị này khớp **từng điểm ảnh** với `v2-avatar-bg-*` của theme (sáng và tối), còn `avatar-text-*` là `#cd1d8d` (hồng), `#0894b3` (cyan), `#ed5f00` (cam), `#8445bc` (tím) ở sáng: không xuất hiện trong ảnh; và `avatar-text-*` không có đỏ và xanh dương, trong khi demo có hàng H đỏ và A xanh. Chữ trắng trên từng phương án (WCAG):

| Hue | Demo (`v2-avatar-bg`) sáng | `avatar-text-*` sáng | Đang dùng (bg, hoặc bậc 900) sáng | Demo tối | `avatar-text-*` tối |
|---|---|---|---|---|---|
| hồng | 3,77 | 5,05 | 6,03 | 7,89 | 3,59 |
| đỏ | 4,77 | (không có) | 4,77 | 10,26 | (không có) |
| cyan | 3,47 | 3,56 | 6,03 | 7,81 | 2,80 |
| xanh dương | 6,27 | (không có) | 6,27 | 8,87 | (không có) |
| cam | 2,95 | 3,37 | 4,91 | 8,73 | 2,51 |
| tím | 6,48 | 5,90 | 6,48 | 12,50 | 4,32 |
| xanh lá (mint) | 2,84 | 5,01 | 5,52 | 7,52 | 1,30 |

`avatar-text-*` làm nền với chữ trắng ở nền tối không đạt 3:1 ở 3 hue (cyan 2,80, cam 2,51, mint 1,30) và khác ảnh demo tối. Vì vậy code giữ `v2-avatar-bg-*` (đúng màu demo) và chỉ thay bằng bậc 900 ở bốn hue sáng không đạt 4.5:1; nếu cần khớp demo đến từng điểm ảnh ở nền sáng thì dùng thẳng `v2-avatar-bg-*` (cyan 3,47, hồng 3,77, cam 2,95, xanh lá 2,84: hai màu cuối dưới 3:1 với chữ 12 pt đậm).

**Quyết định:**
- **Sửa chỉ đạo "lấy từ token `avatar-*`":** theme có bộ `v2-avatar-*` mà demo dùng (nền đặc, viền, chữ trắng); các giá trị trong ảnh demo khớp token tối từng điểm ảnh. ADR-0026 mục 6 đã sửa.
- **Rail thu gọn có nút tìm** (`rail-find`) để ⌘K không mất lối vào khi header bỏ nút; ngoài yêu cầu.
- **"Thread mới" ở thanh cố định** (đã được session cha chấp nhận), không ở hàng nhãn đầu.
- **Hàng feed cách nhau 40 pt:** đo ảnh demo ~41 pt, nên giữ 32 + 4 + 4 thay vì 32 pt cách hàng.
- **Giờ tính từ thời điểm** ("1 ngày" là 24 giờ, nên thread tạo 23:50 hôm qua, xem lúc 00:10, nằm dưới "Hôm qua" mà ghi "20 phút"); nhãn nhóm theo ngày địa phương.
- **Số token ở header:** chỉ tổng của các run đã tải và đều `Observed`; không "$".

**Test ghim đổi, và lý do:** các test đã bấm nút ⌘K và Cài đặt trên header chuyển sang hàng sidebar hoặc phím tắt (T19, T20, T22, T28, T30, lights); test thứ tự Tab của Settings (Inspector trước các điều khiển, hai hàng sidebar vẫn là Tab stop); test hàng thread chuyển từ nhãn từng ngày sang nhãn từng nhóm; test thời gian "trước" đổi sang kiểu ngắn. Không xoá test nào.

**Chưa kiểm:** màn thật; VoiceOver; focus ring của hàng 32 pt (vòng nằm ngoài thân hàng 4 pt: 2 pt dày và 2 pt cách; hai hàng cách nhau 8 pt nên vòng chạm mép hàng kế mà không đè lên; chưa chụp ảnh `feed-keyboard` cho Lô 17); nút rail mới.

## Làn UI — Lô 18.1 tệp đính kèm thành thẻ hai dòng xếp ngang (T48, TL, tự review, nhánh `m2/ui-attachment-cards`, 2026-12-03; nối thêm)

**Verdict:** gate tất định xanh trên commit merge `23120a6` (đã gộp `m2/integration` `c93febb`, Lô 22), trạng thái **SUBMITTED**. ci-local PASS (1032 test, 0 fail, `cargo deny` thật), `--check` PASS 4/4 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit (63 file), mutation LAC 33/33 và L18 36/36 đỏ. Không chạy review độc lập riêng: chỉ đổi cách vẽ (nhận, tải, gửi không đổi); mỗi phần của thẻ có test từng điểm và mutation LAC. Evidence (`docs/delivery/runs/M2/evidence/attachment-cards/README.md`).

**Điều tra và quyết định chính** (đầy đủ ở [ADR-0025](../../../adr/ADR-0025-attachments.md) mục 32 đến 35):
- **Cảnh báo provider rời thẻ:** `AttachmentState::Warning` bị bỏ; `Attach::provider_may_not_read` quyết dòng một lần mỗi composer (có tệp đã lưu, provider chưa nói).
- **Lỗi tôi tự gây, ảnh bắt được (advisor chỉ ra, đo bằng pixel):** thẻ vẽ bằng `theme.surface` (lớp đầu của kit, `#fafafa` ở sáng) nên xám trên composer trắng, trong khi mẫu vẽ trắng trên trắng, ngăn bằng viền; test cũ khẳng định `fill == surface` nên chỉ phản chiếu mã. Sửa: `Theme::field`; test khẳng định trắng của panel ở sáng và không phải `surface`.
- **Lỗi tôi tự gây và test bắt được:** lần đầu thẻ chỉ nằm trong cột khi có dòng cảnh báo. Khi dòng xuất hiện, hàng thẻ đổi cha, Rune cho bản cũ thoát và bản mới vào: `elements()` liệt kê hai `chip-remove` mỗi thẻ (test đếm 10 thay vì 5) và thẻ nhấp nháy. Sửa: thẻ luôn nằm trong cùng một cột (`attach-chips-block`), dòng cảnh báo chỉ là con thêm.
- **Vị trí đo bằng `target`, không phải `rect`:** composer trượt khi thêm một dòng, các con theo sau vài khung; `rect` ở giữa chừng làm hai test vị trí đỏ giả. Test dùng `target`.
- **Viền ở chế độ tối (khác mẫu, có chủ ý):** mẫu chỉ có giao diện sáng. `border_weak` ở tối là `#282828` trên nền composer `#242424`, snap thấy thẻ mất ranh giới; `Theme::card_edge` dùng `border` ở tối và tương phản cao, sáng giữ `border_weak` đúng mẫu. Vẫn một màu cho mọi trạng thái. Nếu owner muốn đúng chữ `border_weak` ở tối, đổi một dòng ở `theme.rs` (test đổi theo).
- **`surface-inset-base`:** kit không có trường cho nó, đọc theo tên từ theme OpenCode (`opencode::inset`); tương phản cao không có theme nên dùng `elevated`.
- **Nút ✕ 24:** `IconButton::compact` (`ControlSize::Regular`: 24 pt, glyph 16; mẫu vẽ glyph 14). Các nút khác giữ 28.
- **Lý do lỗi viết hoa chữ đầu** ("Không tìm thấy tệp") vì giờ là dòng 2 của thẻ; "Quá lớn (hơn 20 MB)" của tệp lớn lên sau `metadata` thành "Quá 20 MB" (không còn biết cỡ thật).
- **Cạm bẫy của máy:** hai worktree dùng chung `CARGO_TARGET_DIR` đặt cùng tên artifact cho crate workspace; cargo coi bản của worktree kia là mới nếu mtime nguồn cũ hơn, nên một binary "sau" lần đầu có UI cũ ở design-system và code mới ở desktop (thẻ vẫn "Lỗi:" một dòng). Chụp ảnh và chạy gate chỉ sau `touch` mọi `.rs` của worktree.
- **Test ghim đổi, và lý do:** `a_stored_chip_says_the_provider_…` (hai test) chuyển sang dòng dưới thẻ; chuỗi "Quá lớn (300 B > 100 B)" và "Lỗi: quá lớn" của test chat và attach; `chip_status_words_are_readable_text_in_every_state` viết lại cho thẻ (giữ tên của Lô 18: nay đo 4.5:1 trên nền thẻ và nền panel); test `--check` đọc dòng cảnh báo thay vì nhãn thẻ; mutant `L18/sent-chip-frame-has-a-remove` đổi neo (`frame` thành `card`). Không xoá test nào.

**Chưa kiểm:** tooltip khi rê chuột (dựng bởi AppKit trên macOS, chỉ kiểm chuỗi `help`), VoiceOver đọc thẻ và dòng cảnh báo, màn thật; hình dạng ở chế độ tương phản cao bằng mắt (chỉ test số); gộp `m2/integration` đã làm (merge `23120a6`: xung đột chỉ ở `break-task.md` và `mutate.py`, giữ cả hai bên) và gate chạy trên commit merge

## Làn UI — Lô 21.1 nút copy của khối code ở góc trên phải (T46, TL, tự review, nhánh `m2/ui-copy-corner`, 2026-12-03)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED**. ci-local PASS (968 test, `cargo deny` thật), `--check` PASS 3/3 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation LCC 7/7 (mutant thứ tám là tương đương, bỏ khỏi danh sách và ghi lý do).

**Điều tra và quyết định:**
- Khung của khối do kit đặt key riêng (`b<n>`), nên key tự đặt cho khung bị ghi đè; test tìm khung là ông của nút. Key nút (`copy-code-<run>-<index>`) không đổi.
- Nhóm rê là chính khung của khối chứ không phải bong bóng của tin (bong bóng đã là một nhóm rê cho hàng nút của tin): test khẳng định rê lên chữ khác trong tin không làm nút hiện.
- Lớp nền bọc nút (chứ không tô nền thẳng lên nút) để nút ghost của kit giữ nền hover và nền nhấn của nó.
- **Mutant tương đương:** `hover_group_pointer` thay `hover_group` không đổi gì quan sát được, vì lớp nền mang `group_opacity` luôn hiện khi có focus bên trong nó (kit), không cần nhóm cha sáng vì focus. Test focus vẫn khẳng định hành vi.
- Khoảng trống còn lại dưới khối (khoảng 23) là khoảng cách giữa các khối của kit; khung cao đúng bằng thẻ (có test).

**Chưa kiểm:** màn thật; VoiceOver; độ tương phản bằng mắt (có test 3:1 cho biểu tượng).

## Làn UI — Lô 22 bỏ thread con khỏi giao diện, hàng Leader ở đầu mọi thread (T47, TL, tự review, nhánh `m2/ui-no-child-threads`, 2026-12-03)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED**. ci-local PASS (966 test, `cargo deny` thật), `--check` PASS 3/3 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation L22 17/17 và L21 (chạy lại trên mã mới) 19/19.

**Điều tra và quyết định:**
- **Daemon thật bắt được một bài thử cũ:** bài thử `--check` tạo thread con bằng nút "Thread con" (đỏ cả ba kịch bản lần đầu). Sửa thành tạo bằng một client khác trên cùng socket, đúng ngữ nghĩa ADR-0027 (giao diện không tạo, client nào cũng tạo được qua wire); UI mở lại phải liệt kê và vẽ liên kết của nó.
- **`Request::Thread` không còn `parent`:** giao diện không bao giờ đặt nó, nên giữ trường đó chỉ để chạy một nhánh không tới được (cùng `OLD_DAEMON_CHILD`); client vẫn nhận `Some(parent)`.
- **Hai fixture của màn owner:** `owner_screen()` theo mẫu mới (group theo ngày, thread trống, không thread con); `owner_screen_with_children()` giữ màn Lô 21 cho các test liên kết thread con và hook ảnh. Các mutant của Lô 21 cho liên kết thread con chạy lại nguyên trên mã mới (19/19).
- **Một chỗ cho tên bot:** `chat/bot.rs` + `MessageBubble::avatar`; một test quét mã nguồn UI tìm chuỗi "Leader" ngoài `bot.rs` (chỉ xét chuỗi trong dấu nháy, không xét định danh như `Row::Leader`).
- **Test được viết lại, không xóa:** `t14_s3_10_…` (từ "cấm chữ Leader" thành "đúng một hàng Leader"); ba test hộp thoại `t23_*` (ngày chuyển từ thread sang group); test thread tạo từ composer của feed (đổi thành "thread con do client khác tạo vẫn hiện"); test chỉ còn nghĩa khi UI tạo thread con (đường "daemon cũ làm thread gốc thay thread con") bị bỏ cùng mã của nó.

**Khác đặc tả, có chủ ý:** mực phần sau của hàng Leader là `std_text` như dòng sự kiện (không phải `text-base` của mẫu, dưới 4.5:1); hàng Leader chỉ có khi không còn run cũ có thể tới (cùng điều kiện với dòng sự kiện).

**Chưa kiểm:** màn thật; VoiceOver đọc hàng Leader và thứ tự Tab sau khi bỏ nút; bàn phím thật trong hộp thoại "Group mới".

## Làn UI — Lô 21 khuôn màn thread theo mẫu owner duyệt (T44, TL, tự review, nhánh `m2/composer-polish`, 2026-12-03; nối thêm)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED**. ci-local PASS (963 test, 0 fail, `cargo deny` thật), `--check` PASS 3/3 trên daemon thật, e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lô 21 bắt 21/21. Không chạy review độc lập riêng: thay đổi bố cục có test từng điểm và mutation. Evidence (`docs/delivery/runs/M2/evidence/thread-form/README.md`).

**Chỗ khác mẫu, có chủ ý** (theo yêu cầu ghi vào đây):
- **Feed và thread khác bề rộng:** thread 640 (theo mẫu), feed vẫn 760 vì mẫu không vẽ feed; chờ owner xem feed rồi quyết.
- **Thanh trên cao 48, mẫu 44:** hằng số `TOOLBAR_HEIGHT` của kit; không vá kit. **Bo góc panel 12, mẫu 10:** kit tự đặt.
- **`text-weak` của mẫu (`#8f8f8f`) không dùng:** trên trắng chỉ 3,3:1, dưới 4.5:1 mà test chữ yêu cầu; dòng phụ, dòng mở đầu và chip phụ dùng `std_text` `#6f6f6f` (4,9:1), "GROUP" dùng `text_secondary` `#5c5c5c`.
- **Dòng số đo:** "token: Unknown" khi không đo được: giữ chữ "Unknown" nguyên văn theo S3 §8 (session cha nhắc "Chưa rõ"; "Chưa rõ" vẫn là chữ của chip ngữ cảnh). Chuỗi cũ ("tokens: …", "12.4s") đã được Inspector, `slice_tests`, test của design-system và test chat dùng: đổi đồng bộ; Inspector cũng hiện cách viết mới vì dùng chung `RunFooter`.
- **Esc:** không cần guard riêng: ô nhập của kit nhận Esc khi có focus nên không rời thread và nháp còn nguyên; thử thêm guard rồi bỏ vì mutant cho thấy không có tác dụng. Rời thread bằng Esc khi focus ở chỗ khác vẫn giữ nháp (live park chat của thread cũ). Có test.
- **Thread con là liên kết phẳng kiểu Slack, mỗi cái một dòng** (owner chọn bỏ viền và xếp dọc): không viền, không nền, 26 cao, màu liên kết = token `text-interactive-base` của theme (thêm `Theme::link`/`Palette::link`, có test ≥ 4.5:1 trên bốn lớp: 6,3:1 sáng, 9,1:1 tối); phần phụ "chưa có tin" hoặc "N trả lời · cuối HH:MM" dùng `std_text` (mẫu dùng `text-weak` 3,3:1). **Còn khác Slack:** chưa có avatar người trả lời (thẻ thread con không có danh sách ai đã trả lời, không bịa); "Xem thread ›" giữ chỗ lúc nghỉ (opacity 0) nên nền hover rộng bằng cả dòng. Hàng của feed (`N reply`) không dùng component này nên không đổi.
- **Dòng mở đầu chỉ khi lịch sử đủ:** `Row::Opening` đứng đầu khi không còn run cũ có thể tới, để không khẳng định thread bắt đầu ở run cũ nhất mới nạp.
- **Sidebar mặc định 256** (panel bắt đầu ở 256 như mẫu); thêm hàng "GROUP" là hàng `SidebarHeader` đầu danh sách ảo.
- **Dòng sự kiện và giờ:** theo múi giờ hệ thống của máy.

**Test ghim đổi, và lý do:** các test chat, shell và workspace từng gắn với nút quay lại (`nav-back`), `crumb-here`, cột 760, chuỗi số đo cũ, chip nền `surface`, "2 reply", thanh "Thread con" riêng; test thứ tự `Row` (thêm `Opening` và gom `Cards`); test danh sách trống cao hơn 200. Không xoá test nào.

**Chưa kiểm:** màn thật; VoiceOver; hover/focus bằng mắt; đính kèm (Lô 18).

## Làn UI — Lô 18 đính kèm trong composer của thread và của feed (T45, TL, tự review, nhánh `m2/composer-polish`, 2026-12-03; nối thêm)

**Verdict:** gate tất định xanh, trạng thái **SUBMITTED**. ci-local PASS (1010 test, 0 fail, `cargo deny` thật), `--check` PASS 4/4 trên daemon thật (có kịch bản đính kèm), e2e `--real` PASS, release check, `check-ui-kit` 0 baseline hit, mutation Lô 18 36/36 (các lần chạy trước có 4 sống sót, ba nhờ đó có test mạnh hơn và một là mã chết đã bỏ; lần chạy đủ trên mã cuối còn một, `progress-not-redrawn`, đã có test riêng). Không chạy review độc lập riêng: mutation và kịch bản `--check` trên daemon thật là bằng chứng tất định.

**Điều tra và quyết định chính** (đầy đủ ở [ADR-0025](../../../adr/ADR-0025-attachments.md) mục 22 đến 31):
- **Bẫy daemon cũ có hai lớp chắn:** `Attach::send_ready` đòi daemon đã nói `Limits` và `Live::dispatch` từ chối `run.start` mang id khi chưa nói; test ép một `Outgoing::Start` có id vào chat khi daemon báo `Unsupported` và kiểm không có `run.start` nào đi, tin và tệp về ô soạn.
- **Một upload có một chủ:** danh sách của composer; `Live` lái mọi composer (đang hiện, đã rời, feed) và đưa mọi reply cho `accept` trước `reply`. Mutant bỏ bước đó, hay bỏ chat đã rời / feed khỏi vòng lái, đều làm test đỏ.
- **Lỗi tôi tự gây và `--check` bắt được:** kẹp giấy thành điểm Tab làm focus của nút Dừng (biến mất khi run xong) rơi vào kẹp giấy, Enter mở hộp thoại thay vì gửi; kịch bản `slow` đỏ ở lần chạy đầu. Sửa: `Dừng` trả focus về ô nhập ngay lúc bấm, và mỗi poll khi Dừng đang giữ focus mà run không còn dừng được (đường thứ hai do advisor chỉ ra: run tự kết thúc lúc Dừng có focus bằng Tab, tái hiện được bằng test rồi mới sửa); mỗi đường có test và mutant riêng.
- **Tốc độ tải:** `Live` poll mỗi 33 ms, mà client gửi một cửa sổ khúc mỗi poll nên 20 MiB sẽ mất gấp đôi con số đo ở 60 Hz; đổi thành poll mỗi khung (`wake_after(ZERO)`) khi có tệp đang đọc hay tải và báo "đã đổi" để phần trăm chạy. Chưa đo trên cửa sổ thật: cả hai harness (test headless và `--check`) tự gọi poll nên không thấy nhịp thật.
- **Lock đang đỏ không do lô này:** `cargo deny check advisories` báo `pin-project-lite 0.2.18` bị yank trên lock chưa đổi (`HEAD` trước lô); nâng lên 0.2.19 ở commit riêng `fbd0991`, một gói, không gói nào khác đổi. Session cha nên biết vì mọi nhánh khác sẽ gặp.
- **Phụ thuộc `rfd 0.17.2`:** cần cho hộp thoại chọn nhiều tệp (`Tx::open_files` trả lỗi ở bản không có tính năng `native-file-dialog`). Chỉ bật ở `apps/desktop`, lock chỉ thêm đúng một gói, `cargo deny` xanh, không phải phụ thuộc trực tiếp nên allowlist không đổi.

**Chỗ khác ghi chú hợp đồng, có chủ ý:**
- **Nút "Đính kèm" tắt kèm lý do thay vì giấu** khi daemon cũ (theo session cha).
- **"Thử lại" một tin có tệp đưa chữ và tệp về ô soạn, không gửi ngay** (một đường gửi, Gửi chờ mọi chip). Chỉ vào ô trống; có ô nhập hay chip thì báo.
- **Chip trong tin đã gửi không có cảnh báo provider**; cảnh báo ở composer, nơi người dùng còn quyết được.
- **Tiến độ là chữ "Đang tải N%"**, không thanh.
- **Tối đa 32 chip một composer**; thả nhiều hơn thì từ chối cả lần thả (không cắt ngầm).
- **Chat bị bỏ khi còn upload:** upload mồ côi trên daemon tự dọn sau mười phút (ADR-0025 mục 14); chưa có chỗ nào của app bỏ chat đã đỗ.
- **Test ghim đổi, và lý do:** hai test chuỗi lệnh thread (thêm `attachment.limits` đứng đầu), một test nói "Chưa có trong bản này" trên kẹp giấy (giờ là lý do của câu trả lời), `Harness::thread_request` bỏ qua lưu lượng đính kèm.

**Chưa kiểm:** hộp thoại chọn tệp thật của macOS (test dùng câu trả lời giả của Rune), kéo thả thật từ Finder, dán ảnh chụp thật từ clipboard hệ điều hành, VoiceOver, Linux.
