# M1 — Review

QA-2 review độc lập M1-T03 và M1-T04 ngày 2026-12-01 trên macOS 27.0 arm64, Rust 1.99.1. Acceptance lấy từ [checklist M0](../M0/test-checklist.md#L125), trạng thái toàn đợt theo [checklist M1](test-checklist.md). Hai crate được build và chạy từ bản sao tạm với lockfile gốc, dữ liệu giả và kết nối nội bộ trên một máy. M1-07 là dependency theo [break-task](break-task.md). Lượt review này đánh giá P10 và P14. Các lượt tiếp theo được ghi theo từng POC.

## P10

**Verdict PASS, scope local.** Acceptance replay đạt trên UDS và mTLS loopback. Re-review xác nhận P10-F01 đã đóng. **P10.remote BLOCKED-USER** tới M5. [Evidence gốc P10](../../../poc/results/P10.md)

| Tiêu chí M0 | Kết quả review |
|---|---|
| Đóng UI giữa job, daemon tiếp tục | PASS trên hai binding. Job giả 60 tick × 500 ms. UI #1 nhận cursor 5 rồi bị SIGKILL. Side effect tăng từ 5 lên 9 trong lúc UI đã đóng. |
| Mở lại, replay đầy đủ, không mất hoặc trùng event | PASS trên hai binding với cursor hợp lệ. UI #2 chạy `after=5`, nhận đúng `6..61`. Ghép hai lượt thành đúng `1..61`, gồm 60 tick và 1 event done. File side effect có 60 dòng duy nhất trên mỗi binding. Suite xác nhận đúng 1 job, thêm 14 lần reconnect mỗi binding với đủ 101 event, 0 duplicate và 0 gap. |
| Remote qua 2 Mac Mini | BLOCKED-USER tới M5, dependency `USER-hardware-p11`. Loopback xác minh cơ chế IPC. Độ trễ, mất gói và partition trên mạng thật chưa kiểm. |

| Lệnh thực chạy ở lượt review đầu trong bản sao `poc/P10-daemon-ipc` | Exit | Kết quả |
|---|---:|---|
| `cargo build --locked --offline --bins --example qa_pki` | 0 | Build hai binary của POC và helper tạm gọi `tls::gen_pki` / `write_pki` để tạo cert giả. |
| `target/debug/p10-daemon <dir>`; `target/debug/p10-ui <dir> <uds\|mtls> 0 qa-job 60 500`; `target/debug/p10-ui <dir> <uds\|mtls> 5 - 0 0` | UI #1: SIGKILL (−9 theo Python), UI #2: 0 | Harness Python ngoài Cargo chạy hai bộ process, kill UI #1 ngay sau `EV 5` và chờ thêm 4 dòng side effect rồi mở UI #2. Harness chủ động dừng daemon khi xong. |
| `python3 -` (đọc/ghi JSON-lines trên UDS sau `hello`, lấy `status`, gửi `subscribe` với `after=-1` và `after=1000` trên hai kết nối riêng) | 0 | Exit của harness xác nhận các phản hồi quan sát được. `latest=61`; `-1` → `error/bad_frame` (PASS); `1000` → `caught_up(cursor=1000)`, chờ thêm 1 giây vẫn không có frame (FAIL). |
| `cargo test --locked --offline -- --nocapture` | 0 | 12 passed, 0 failed. |
| `cargo fmt --all -- --check` | 0 | PASS. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |

- **P10-F01 · Major · Owner Dev-1 · ĐÃ ĐÓNG qua re-review độc lập.** [`read_after`](../../../../poc/P10-daemon-ipc/src/server.rs#L135) kiểm `after > latest` trước khi xét gap. Khi `latest=61`, `after=61` nhận `CaughtUp`, còn `after=62`, `1000` và `u64::MAX` đều nhận `FutureCursor` kèm `latest` và epoch trên UDS lẫn mTLS. Client ghi nhận lỗi và không nhận event từ stream đó. Sau restart, raw client giữ cursor 11 nhận `FutureCursor(11, latest=0, epoch mới)`. Client có epoch cũ nhận `epoch_changed`. [Regression cursor](../../../../poc/P10-daemon-ipc/tests/p10.rs#L603)

| Lệnh re-review 2026-12-01 trên bản sao tạm `poc/P10-daemon-ipc` | Exit | Kết quả |
|---|---:|---|
| `cargo test --locked --offline -- --nocapture` | 0 | 14 passed, 0 failed. Hai binding vẫn replay `6..61` sau SIGKILL UI ở cursor 5, đủ 61 event và 60 side effect mỗi binding. |
| `cargo fmt --all -- --check` | 0 | PASS. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |

- **Phần chưa kiểm · Owner TL (ADR-0004), Dev-1 + DevOps (P11.remote).** Evidence chạy trên JSON-lines, mTLS loopback với PKI giả và UI client mô phỏng. Tonic/gRPC, mạng thật và phục hồi job sau khi daemon chết cần evidence riêng.

## P14

**Verdict PARTIAL.** Bốn tiêu chí chức năng M0 và kiểm tra chuỗi secret giả đều PASS. Gate format của crate FAIL. P14 là non-critical, follow-up thuộc Dev-4. [Evidence gốc P14](../../../poc/results/P14.md)

| Tiêu chí M0 | Kết quả review |
|---|---|
| Migration N→N+1 giữ row count và checksum | PASS. Suite xác nhận count 300 và SHA-256 của 6 cột giữ nguyên sau 1→2 và 2→1. Chạy lại migration lên là no-op. Ca lỗi ở câu SQL thứ hai rollback cột vừa thêm, `user_version` giữ 1. |
| Backup → restore khớp checksum | PASS. Demo restore mở được trên file mới. Count và SHA-256 khớp DB nguồn ở cả 5 bảng (`docs=80`, `vaults=2`, `secret_refs=1`, `events=0`, `state=0`). `integrity_check=ok`, FTS integrity đạt, `user_version=2`. Suite còn xác nhận restore tìm được dòng chỉ có trong WAL qua FTS. |
| FTS sai scope trả rỗng | PASS qua `p14::search` trên DB đã restore. `marker-vB` từ vA → 0, từ vB → 40. `proj-vA-p1` từ vA/p0 → 0, từ vA/p1 → 20. Từ khóa chung `roadmap` từ vA/p0 → 20. |
| Kill giữa transaction, giữ event commit, không event ma | PASS. Sau SIGKILL tại transaction số 6, DB mở lại giữ event và state 1..5, vắng số 6. Qua 25 vòng SIGKILL bổ sung, event luôn khớp state, không mất event đã ack, dãy liên tục, tổng cuối 485 event. |
| Secret giả trong artefact (kiểm bổ sung) | PASS. 0 khớp ở DB, WAL, SHM, log, backup và DB restore. Đối chứng dương khớp tại keystore giả, mode 0600. |

| Lệnh thực chạy trong bản sao `poc/P14-vault-sqlite` | Exit | Kết quả |
|---|---:|---|
| `cargo run --locked --offline -- demo demo` | 0 | Tạo fixture, DB gốc, log, backup và keystore giả. |
| `grep -qaF -- "$marker" <file>`, mỗi file một lượt | 1 × 6, 0 × 1 | `$marker` lấy từ hằng `FAKE_SECRET`. Quét `p14.db`, `p14.db-wal`, `p14.db-shm`, `p14.log`, `backup.db` trước khi mở DB và quét `restored.db` sau restore. Đối chứng `keystore/ref-1` exit 0. Lượt đầu của harness mở DB trước grep, khiến WAL/SHM biến mất khi đóng DB. Lượt ghi nhận ở đây quét hai file này ngay sau demo. |
| `cargo run --locked --offline --example qa_restore_scope -- demo` | 0 | Helper tạm copy `backup.db` thành `restored.db`, kiểm count/checksum và integrity bằng hàm của crate, rồi gọi trực tiếp `search` với các scope ở bảng trên. SHA-256 bảng `docs`: `aadfae20f8dd11d9624b111820cb008405f8f0ad2fc30beafac607c65012bf93`. |
| `cargo test --locked --offline -- --nocapture` | 0 | 6 passed, 0 failed. |
| `cargo fmt --all -- --check` | 1 | Diff ở `src/lib.rs`, `src/main.rs` và `tests/p14.rs`. |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |

- **P14-F01 · Minor · Owner Dev-4.** [`src/lib.rs`](../../../../poc/P14-vault-sqlite/src/lib.rs#L1) và hai file trên chưa theo rustfmt ở toolchain pin. Chạy `cargo fmt --all` rồi chạy lại gate format và test.
- **Phần chưa kiểm · Owner Dev-4 (vault ACL M2), Dev-3 (P13), TL (ADR-0005/0010).** [`search`](../../../../poc/P14-vault-sqlite/src/lib.rs#L167) áp dụng scope đã truyền vào. T08 còn cần evidence cấp scope từ danh tính đã xác thực và chặn plugin truy cập DB trực tiếp. Chưa kiểm Keychain thật, mất điện, SQLCipher, sqlx hoặc backup mã hóa. Quét secret xác minh chuỗi byte nguyên của fixture.

## P09

**Verdict PASS (phạm vi headless, macOS arm64, UDS cục bộ).** Cả 5 tiêu chí M0 đối chiếu được với evidence và tự chạy lại ngoài `cargo test`. P09 là non-critical nên không chặn gate M1. Phần htop, GUI/IME và Linux/Windows chưa kiểm, ghi ở cuối mục. Dev-5 (QA) review độc lập ngày 2026-12-01 trên bản sao tạm `/tmp/p09qa` với `Cargo.lock` gốc, `--offline`. [Evidence gốc P09](../../../poc/results/P09.md)

| Tiêu chí M0 | Kết quả review |
|---|---|
| Multi-tab PTY chạy TUI không vỡ layout | PASS theo test `vim_and_less_tabs_render_and_scroll_independently` (chạy lại, ok). Tự chạy không bao quát Vim/less, chỉ tin test. htop BLOCKED (thiếu binary), không tính. |
| Unicode CJK, emoji, tổ hợp dấu | PASS (test ok). Ca phá thêm bên dưới: emoji ZWJ, cờ, `e`+U+0301 đi qua PTY còn nguyên byte. Chưa kiểm độ rộng ô cho ZWJ. |
| Resize đổi kích thước tiến trình con | PASS. Tự chạy: resize 40×120 → probe in `WINCH 40 120`, snapshot 40×120. Resize 0 hàng và 61×161 bị `invalid_size`. |
| Ctrl+C chỉ ngắt đúng process group | PASS. Tự chạy: hai tab có foreground PGID 49636 và 49637, mỗi PGID bằng PID con. Gửi `0x03` vào tab đích → `exited=true`, `exit_signal="Interrupt: 2"`. Tab kia vẫn sống, không có `INT probe`. |
| Tranh lease, chỉ 1 ghi, bên thua nhận thông báo rõ | PASS. Tự chạy: client B nhận `lease_busy` ("Another client holds the input lease."). |

**Ca phá tự chạy (harness Python qua UDS, ngoài Cargo):**

| Ca | Kết quả thực tế | Đạt |
|---|---|---|
| Client chưa có lease gửi `input` và `resize` với token đoán `lease=1` | `lease_required` cả hai, chuỗi `hax` không xuất hiện trong PTY | ✅ |
| Client B dùng token của A để `input` và `release` | `lease_required`, lease của A vẫn dùng được sau đó | ✅ |
| Token của A đưa vào tab khác | `lease_required` | ✅ |
| Gửi `e`+U+0301, ZWJ 👨‍👩‍👧, cờ 🇻🇳, 日本 (39 byte) | `written 39`, probe in lại `INPUT é 👨‍👩‍👧 🇻🇳 日本`. ZWJ và dấu tổ hợp giữ nguyên | ✅ |
| Input 257 byte, input rỗng | `invalid_input` | ✅ |
| Byte UTF-8 sai (`0xFF 0xFE`) | `written 3`, tab vẫn sống. PTY truyền byte thô, không kiểm UTF-8 | ✅ (xem F02) |
| SIGTERM daemon | exit 0, không còn tiến trình `emza-p09` | ✅ |

| Lệnh (trong `/tmp/p09qa`, bản sao của `poc/P09-pty`) | Exit | Kết quả |
|---|---:|---|
| `cargo build --locked --offline --bins` | 0 | Build sạch |
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS |
| `cargo test --locked --offline` | 0 | 5 passed, 0 failed, 0,54 giây |
| `python3 -I /tmp/p09qa_h.py` (mở tab probe và interrupt, hai client, các ca phá ở trên) | 0 | Toàn bộ ca đạt như bảng trên |

- **P09-F01 · Minor · Owner Dev-2.** `Snapshot` không yêu cầu lease: client B (không có lease) đọc được màn hình tab của A. Phù hợp fixture vì daemon kiểm UID peer, nhưng T17 và M2 cần quyết định quyền quan sát riêng với quyền ghi, nhất là khi có nhiều thành viên hoặc remote. Ghi rõ trong ADR hoặc thêm quyền `observe`. Evidence P09.md hiện nói lease chỉ chặn ghi.
- **P09-F02 · Minor · Owner Dev-2.** Input được truyền thô, kể cả UTF-8 sai và chuỗi điều khiển. Đúng với PTY, nhưng cần ghi vào tài liệu giao thức là client có thể gửi escape tùy ý vào tab mình giữ lease. Thêm ca test UTF-8 sai và ZWJ vào `tests/p09.rs` để khóa hành vi.
- **P09-F03 · Minor · Owner Dev-2.** `docs/poc/results/P09.md` ghi "Dev-5 chưa xác minh độc lập" và checklist M1 hiện `P09 NOT RUN`. Sau review này cần PO cập nhật dòng P09 trong `test-checklist.md` và `STATUS.md` (owner PO). Tôi không sửa các file đó theo phân vùng.

## P02

**Verdict PARTIAL (phần không-account).** Cả 2 ca bắt buộc đã tự chạy lại được, độc lập, khớp với `docs/poc/results/P02.md` (Dev-1): ca (a) metadata không cần tài khoản PASS, ca (b) thao tác cần tài khoản khi chưa đăng nhập PASS (lỗi auth rõ ràng, không crash/hang). Ca (c) `P02.real` vẫn BLOCKED-USER (`USER-accounts-spend`, tới M3), không chạy, không giả định — đúng chính sách PO. P02 là critical; theo gate M0 (`test-checklist.md` hàng P02), phần không-account PASS đã đủ đóng ca (a)+(b); P02.real tính là "đã có kết quả ghi lại" (BLOCKED-USER + mitigation = mock PROVISIONAL), không chặn M1. Verdict tổng ghi **PARTIAL** thay vì PASS vì ca phá mới phát hiện egress mạng chưa kiểm soát trong lúc chưa đăng nhập (P02-F01 dưới đây), chưa có trong acceptance gốc. QA-1 review độc lập ngày 2026-12-01, bản gốc `poc/P02-claude-code` (không sao chép, vì không có thay đổi mã trong lúc review), binary pin `~/.local/share/claude/versions/2.1.322`, cô lập bằng `env -i` + `HOME`/`CLAUDE_CONFIG_DIR` tạm riêng (`/tmp/hanp02-8SRO9f`, khác thư mục tạm của Dev-1). [Evidence gốc P02](../../../poc/results/P02.md)

| Tiêu chí checklist P02 | Kết quả review |
|---|---|
| Ca (a) metadata không cần tài khoản | PASS. Tự chạy `--version` (exit 0, `2.1.322 (Claude Code)`), `auth status` (exit 1, JSON `loggedIn:false`, `authMethod:"none"`, không crash/hang — exit 1 ở đây là trạng thái, không phải lỗi, khớp cách Dev-1 diễn giải). |
| Ca (b) thao tác cần tài khoản, chưa đăng nhập | PASS. Tự chạy `-p hello --output-format stream-json --verbose`: `system/init` (`apiKeySource:"none"`) → `result` `is_error:true`, `terminal_reason:"api_error"`, `result:"Not logged in · Please run /login"`, `total_cost_usd:0`, exit 1. `--resume <id lạ>`: stderr `No conversation found with session ID: ...`, exit 1. `/compact` không có hội thoại: no-op, `is_error:false`, exit 0 — đúng như Dev-1 ghi, xác nhận lại đây **không phải** ca auth (không chứng minh được hành vi "cần account" cho compact). |
| Ca (c) `P02.real` | BLOCKED-USER, không chạy — đúng phạm vi được giao. |
| Cô lập Keychain/config | Xác nhận lại độc lập: thư mục cô lập của tôi (`/tmp/hanp02-8SRO9f`, khác hẳn thư mục của Dev-1) vẫn trả `loggedIn:false` dù máy dev có phiên Claude Code thật đang chạy (chính phiên đang review này) — nhất quán với kết luận "không đọc login thật khi đặt `CLAUDE_CONFIG_DIR`" của Dev-1. Không đọc được bằng chứng Keychain-access-log thật (cùng giới hạn Dev-1 đã ghi ở "Chưa kiểm chứng"). |
| Adapter + test (`cargo test`/`fmt`/`clippy`) | Khớp 100%: `cargo test` exit 0, 9 passed 0 failed (1.72s); `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `grep -rE "sk-ant\|Bearer\|user" recorded/ logs/ src/ tests/` exit 1 (0 dòng khớp, không có secret ngoài redact). |

**Ca phá tự chạy (ngoài checklist gốc):**

| Ca | Kết quả thực tế | Đạt |
|---|---|---|
| `LANG=vi_VN.UTF-8 LC_ALL=vi_VN.UTF-8` khi gọi `-p hello --output-format json` chưa đăng nhập | Locale không cài trên máy — `perl` tự rơi về `C`, không đổi được locale thật qua đường này. **Không kết luận được** adapter có mong manh với locale khác hay không; đây là giới hạn môi trường, không phải bằng chứng "an toàn" (xem finding F02 dưới). | — (inconclusive) |
| Theo dõi socket (`lsof -p <pid> -a -i`) trong lúc chạy ca (b) `-p hello --output-format json` chưa đăng nhập, env cô lập `env -i` không có `ANTHROPIC_*`/proxy | **3 kết nối TCP outbound qua HTTPS** tới cùng 1 IP ngoài (`160.79.104.10:https`, 2× ESTABLISHED + 1× SYN_SENT) xuất hiện trong lúc tiến trình chạy, dù lệnh thất bại vì chưa đăng nhập và `total_cost_usd:0`. Không xác định được nội dung payload (không có công cụ bắt gói trong phạm vi quyền hiện tại) — chỉ xác nhận **có** egress mạng, chưa rõ mục đích (candidate: telemetry/policy-limits endpoint, theo đúng nghi vấn Dev-1 đã nêu ở "Chưa kiểm chứng"). | ❌ (xem P02-F01) |

| Lệnh tự chạy (bản gốc `poc/P02-claude-code`, không sao chép) | Exit | Kết quả |
|---|---:|---|
| `env -i PATH=/usr/bin:/bin HOME=<tmp>/home CLAUDE_CONFIG_DIR=<tmp>/cfg TMPDIR=<tmp> perl -e 'alarm 60; exec @ARGV' ~/.local/share/claude/versions/2.1.322 --version` | 0 | `2.1.322 (Claude Code)` |
| ... `auth status` | 1 | `{"loggedIn": false, "authMethod": "none", ...}` |
| ... `-p hello --output-format stream-json --verbose` | 1 | `system/init` → `result` lỗi auth, `total_cost_usd:0` |
| ... `-p again --resume 00000000-0000-4000-8000-000000000000 --output-format json` | 1 | stderr `No conversation found with session ID: ...` |
| ... `-p /compact --output-format json` | 0 | no-op, `is_error:false` |
| ... `LANG=vi_VN.UTF-8 LC_ALL=vi_VN.UTF-8 ... -p hello --output-format json` | 1 | Cùng thông điệp "Not logged in"; locale không áp dụng được (xem bảng ca phá) |
| `lsof -p <pid> -a -i` × 5 lần, mỗi 0.3s, trong lúc chạy `-p hello --output-format json` chưa đăng nhập | — | 3 dòng TCP IPv4 HTTPS tới `160.79.104.10` (xem bảng ca phá) |
| `cd poc/P02-claude-code && cargo test` | 0 | 9 passed, 0 failed, 1.72s |
| `cargo clippy --all-targets -- -D warnings` | 0 | PASS |
| `cargo fmt --check` | 0 | PASS |
| `grep -rE "sk-ant\|Bearer\|user" recorded/ logs/ src/ tests/` | 1 | 0 dòng khớp |

- **P02-F01 · Major · Owner Security + Dev-1 (ghi nhận vào P02.md).** Claude Code CLI 2.1.322 mở ≥3 kết nối TCP outbound (HTTPS, tới cùng 1 IP ngoài) trong lúc chạy ở trạng thái **chưa đăng nhập**, env cô lập hoàn toàn (`env -i`, không `ANTHROPIC_*`, không proxy). Đây là egress mạng ngoài ý định của test case "không cần tài khoản/chưa đăng nhập" — chưa rõ nội dung (không bắt được payload trong phạm vi review này), nhưng xác nhận **có thật**, không phải suy đoán. Liên quan trực tiếp tới P08 (OS sandbox/gateway — "domain ngoài whitelist: bị deny") và ADR-0013 ("no unauthorized cost", strict fail-closed): nếu P08 chặn egress theo whitelist domain, cần xác nhận IP/domain này có nằm trong whitelist cho phép của provider hay không, và liệu lời gọi có side effect (đọc quota, ghi log phía provider) ngay cả khi local coi là "lỗi auth". Đề xuất: (1) Security bắt gói hoặc dùng proxy MITM nội bộ để xác định domain + nội dung request; (2) cập nhật `docs/poc/results/P02.md` mục "Chưa kiểm chứng" (dòng đã có nghi vấn này) thành finding chính thức sau khi xác định được; (3) P08 whitelist phải liệt kê rõ domain này nếu được chấp nhận là cần thiết (telemetry/policy check), hoặc P05 (quota/billing) phải tính nó vào "đọc quota" nếu đúng là lời gọi đó.
- **P02-F02 · Minor · Owner Dev-1.** Ca phá đổi `LANG`/`LC_ALL` sang `vi_VN.UTF-8` không chạy được vì locale chưa cài trên máy dev (perl rơi về `C`) — không kết luận được gì về độ mong manh của so khớp chuỗi `"Not logged in"` theo locale CLI (rủi ro đã tự Dev-1 nêu ở mục 1 "Phát hiện cho thiết kế adapter"). Cần cài ít nhất 1 locale khác (vd `vi_VN.UTF-8` qua `locale-gen` nếu có quyền, hoặc test trên máy/container có sẵn) để đóng câu hỏi này trước khi tuyên bố adapter ổn định qua các bản CLI/locale khác nhau.
- **Phần chưa kiểm (không đổi so với P02.md, xác nhận lại) · Owner Dev-1, chờ `USER-accounts-spend` cho phần account thật.** Stream thật có tool_use/delta, resume thành công giữ context, compact giảm token thật, `--fork-session`, interrupt trên phiên thật, hành vi hết quota, bản CLI `stable`/`latest` khác — đều cần `P02.real`, chưa chạy, đúng phạm vi BLOCKED-USER.

**Chưa kiểm · Owner Dev-2, TL:** htop và TUI ngoài Vim/less; độ rộng ô của emoji ZWJ trong lưới `vt100` (tôi chỉ xác nhận byte đi vòng PTY, không xác nhận ô); widget terminal Rune, IME, resize từ cửa sổ GUI; Ctrl+C ở raw mode và đổi foreground group; Linux/Windows; tải dài và restart daemon; tích hợp với daemon P10. Tôi không tự chạy lại ca Vim/less ngoài test của Dev-2.

## P13

**Verdict PASS cho 5/5 tiêu chí M0, trong phạm vi WASM local.** QA-2 chạy độc lập M1-T06 ngày 2026-12-01 trên macOS 27.0 arm64, Rust 1.99.1 và Wasmi 2.0.4. Lệnh dùng bản sao tạm với lockfile gốc và fixture giả. Dependency M1-T02/P08 và M1-T00 theo break-task. Kết quả này là evidence cho phương án WASM trong ADR-0008. [Checklist M0](../M0/test-checklist.md#L142) · [Evidence gốc P13](../../../poc/results/P13.md)

| Tiêu chí M0 | Kết quả review |
|---|---|
| Cài package local, đăng ký đúng tool/resource/scope | PASS. `org.fixture.reader` đăng ký đúng `(7, 11, vault-a)`. Cài xong nhưng chưa cấp grant trả `-1` và audit `Deny`. Cấp grant cho bản cài đó trả `101` và audit `Allow`. |
| Gọi ngoài scope bị chặn | PASS. Tool 8, resource 22 và vault-b đều trả `-1` và audit `Deny` khi thiếu khai báo tương ứng dù có grant và dữ liệu trong catalog. Ca QA bổ sung mở rộng manifest sang vault-b nhưng chỉ cấp grant vault-a, xác nhận `Deny` tại vault-b. Cấp grant vault-b cho đối chứng trả `404`. Thu hồi grant trên cùng request trả lại `-1` và audit `Deny`. Vault-a vẫn trả `101`. |
| Settings đổi theo `apply_mode` | PASS. Mặc định `(10,20)`. Sau update, request đang mở thấy `(15,20)`, request mới thấy `(15,35)`. Key và slot lạ cùng giá trị vượt range bị từ chối. |
| Cô lập lỗi guest | PASS. Guest trap `UnreachableCodeReached` được ghi vào audit, request cũ và mới của cùng bản cài nhận `Quarantined`. Guest lành trả `101` trước và sau trap trong cùng process. Ca hết fuel trả `OutOfFuel` và quarantine. |
| Guest không truy cập DB trực tiếp | PASS trong cấu hình WASM này. Fixture xin import `path_open` hoặc `sqlite_open` đều nhận `ForbiddenImport` ở bước cài, trước khi tạo guest instance. Host query SQLite đối chứng vẫn trả `73` trước và sau. Code chỉ link hai hàm SDK `read_tool` và `read_setting`. Gateway nhận ID và lấy scope từ request do host tạo. [Allowlist](../../../../poc/P13-plugin/src/lib.rs#L105) · [Linker](../../../../poc/P13-plugin/src/lib.rs#L211) · [Gateway](../../../../poc/P13-plugin/src/lib.rs#L249) |

| Lệnh thực chạy trong bản sao `poc/P13-plugin` | Exit | Kết quả |
|---|---:|---|
| `cargo test --workspace --locked --offline -- --nocapture` | 0 | 6 passed, 0 failed. Có log `Deny`, log trap/quarantine và log chặn import DB. |
| `cargo test --locked --offline --test qa_p13_scope -- --nocapture` | 0 | 1 passed. Test tạm giữ nguyên `reader/guest.wat`, thêm khai báo `(7, 11, vault-b)` vào manifest, đặt catalog `vault-a=101, vault-b=404`, rồi kiểm lần lượt cấp/thu hồi grant như bảng trên. |
| `cargo fmt --all -- --check` | 0 | PASS trên source gốc. |
| `cargo check --workspace --all-targets --locked --offline` | 0 | PASS trên source gốc. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | PASS trên source gốc. |
| `cargo tree --locked --offline -e normal --prefix none` và `rg -in 'sqlite\|wasi' -` trên output | 0 và 1 | Tree thành công, không khớp SQLite/WASI trong tên dependency runtime. SQLite chỉ có ở dev-dependency. |
| `python3 -I -c "$script" docs/architecture/dependency-graph.md` từ root, với `$script` là block check-graph §3 | 0 | Graph khai báo PASS. P13 có cạnh bắt buộc từ M1 và nằm ở đợt 2 theo graph. |

- **P13-F01 · Follow-up · Owner Dev-3, phối hợp Dev-4.** Gateway P13 dùng catalog giả, còn P14 cho thấy FTS `MATCH` thô trả 60 dòng của vault khác. Trước khi bật gateway vault thật cho plugin, cần kiểm tích hợp từ danh tính đã xác thực đến scope ACL và xác nhận plugin chỉ nhận dữ liệu qua API có scope, với cả ca sai vault/project lẫn kiểm tra không có quyền mở file DB hoặc lấy handle SQLite. [Gateway fixture](../../../../poc/P13-plugin/src/lib.rs#L49) · [Evidence P14](../../../poc/results/P14.md)
- **P13-F02 · Follow-up · Owner Dev-3.** Audit nằm trong bộ nhớ theo lần gọi. `invoke` xóa audit trước đó, nên host phải thu bản ghi trước lần invoke kế tiếp để giữ lịch sử deny và trap. Audit bền và quarantine qua restart chưa được chứng minh. [Đường ghi audit](../../../../poc/P13-plugin/src/lib.rs#L305)
- **Chưa kiểm trong lượt review này · Owner TL (ADR-0008).** Runtime process/native và sandbox OS, WIT/component model, Linux và release build của P13. Kiểm tra graph khai báo xác nhận cấu trúc phụ thuộc. Kết luận cuối M1 vẫn theo các gate còn lại.

## P11

**Verdict PASS, scope local.** Hai implementation độc lập chạy control plane và hai node process trên một máy macOS 27.0 arm64 với Rust 1.99.1, fixture giả và cert tạo trong lúc chạy. **P11.remote BLOCKED-USER** tới M5, chờ `USER-hardware-p11`. Loopback là evidence local và là mô phỏng PROVISIONAL cho remote. Lượt review M1-T09 của QA-2, 2026-12-01, theo dependency M1-T02 và M1-T03. [Checklist M0](../M0/test-checklist.md#L130) · [Evidence gốc P11](../../../poc/results/P11.md)

| Tiêu chí | Bản Dev-1 | Harness DevOps |
|---|---|---|
| Enrollment bằng token ngắn hạn | PASS. Hai node chính online và đã gửi ≥2 heartbeat. Token sai, hết hạn và dùng lại đều làm process enroll exit `78`. Cuối test có 3 enroll hợp lệ, gồm node fixture dùng để kiểm token một lần, và 3 lần bị từ chối. | PASS. Hai node available, `enroll_ok=2`, `enroll_rejected=3`. Ca biên trả lần lượt `token_invalid`, `token_expired`, `token_used`. |
| Scheduler theo capability | PASS. GPU → node-b, Claude → node-a, TPU không có node, lặp job ID trả `created=false`. Log mỗi job đúng một dòng ở node được giao. Hai job Mac được chia cho hai node. | PASS. GPU → node1, TPU không có node, job Mac chia cả hai node. 3 job hoàn tất, 3 dòng side effect. Job phát khi node2 đã chết được giao cho node1. |
| Heartbeat đều và mất node | PASS. Heartbeat 100 ms, ngưỡng thử 700 ms. SIGKILL node-b → unavailable sau 709 ms, node-a vẫn online, job đang chạy hiện orphaned và job GPU mới bị từ chối. | PASS. Heartbeat 400 ms, ngưỡng thử 2.000 ms, sweep 100 ms. 5 lần SIGKILL node2 được phát hiện sau 1.884, 2.013, 2.030, 1.937 và 2.012 ms. Node2 available lại sau restart mỗi vòng. |
| Quota cộng dồn theo account | PASS trên fixture một account dùng hai node. `acct-1=30+12=42`, giữ nguyên qua heartbeat lặp. | PASS trên fixture một account dùng hai node. `acctA=42` qua heartbeat lặp, lên 50 khi node2 đổi 12→20. |
| TC-T06-01 · mTLS không cert hoặc CA lạ | PASS. TLS alert `CertificateRequired` và `DecryptError`. Counter tầng ứng dụng không tăng. | PASS. TLS alert `CertificateRequired` và `UnknownCA`. `app_requests=0` cho hai probe. |
| TC-T06-01 · revoke | PASS. Kết nối đang mở nhận `Error{revoked}` ở heartbeat kế tiếp. Cert bị thu hồi bị từ chối ở handshake mới. Node-b exit `77`, không nhận job, enroll lại cùng ID exit `78`. Control plane ghi revoke `1796112398523116000 ns`, first reject `1796112398523233000 ns`, chênh 0,12 ms. | PASS. `last_accepted=1796112415666 ms` ≤ `revoke=1796112415787 ms`, request kế tiếp bị từ chối tại `1796112416069 ms` (+282 ms, trong nhịp heartbeat 400 ms). Node bị loại khỏi scheduler và quota. Kết nối mới bằng cert đã revoke bị chặn trước frame đầu tiên, sau bước TLS. Điểm đo chênh với bản Dev-1 vì harness chờ heartbeat kế tiếp. |
| Remote hai Mac Mini, MacBook ngắt kết nối và partition thật | BLOCKED-USER. | BLOCKED-USER. |

| Lệnh thực chạy trên bản sao tạm của `poc/P11-multinode` | Exit | Kết quả |
|---|---:|---|
| Bản Dev-1 · `cargo test --locked --offline -- --nocapture` | 0 | 4 passed, 0 failed. Tự chạy cả SIGKILL, revoke và token sai/hết hạn/dùng lại. |
| Bản Dev-1 · `cargo fmt --all -- --check` | 0 | PASS. |
| Bản Dev-1 · `cargo clippy --all-targets --locked --offline -- -D warnings` | 0 | PASS. |
| Harness DevOps · `CARGO_NET_OFFLINE=true ./scripts/run-local.sh` | 0 | 41 dòng bắt đầu bằng `PASS`, 0 dòng `FAIL`. Tính thêm dòng tổng kết `RESULT PASS (local, PROVISIONAL)` thì có 42 dòng chứa `PASS`. Log do script sinh trong bản sao tạm. |

- **P11-F01 · Minor · Owner DevOps.** Harness in 5 dòng PASS không điều kiện do dùng `check … "True"`. Dòng kiểm assignment ngay sau đó thực sự xác nhận job tránh node chết. Cửa sổ detect 1.500–2.300 ms chỉ được in ra, chưa ảnh hưởng exit code. Bỏ check vô điều kiện, kiểm trực tiếp trạng thái unavailable và gắn cửa sổ đo vào exit code nếu dùng làm gate. [Harness liveness](../../../../poc/P11-multinode/scripts/run-local.sh#L75)
- **P11-F02 · Follow-up trước production · Owner Dev-1, phối hợp DevOps.** Token bản Dev-1 chỉ dành cho test và key node được sinh ở control plane. Cần token ngẫu nhiên mật mã và khóa riêng sinh tại node. Quota hiện xác minh số học trên fixture, còn ràng buộc account theo quyền, độ tin cậy usage và tính liên tục qua restart cần kiểm riêng. [Sinh token](../../../../poc/P11-multinode/src/cp.rs#L63) · [Usage qua heartbeat](../../../../poc/P11-multinode/src/cp.rs#L171)
- **Phần chưa kiểm · Owner Dev-1 + DevOps (P11.remote), TL (ADR).** Partition và đồng hồ giữa hai máy, hardening production và phục hồi job orphaned thuộc scope riêng. Bằng chứng local giữ các nhánh remote của ADR-0003/0004/0006/0007 ở trạng thái chờ xác minh.

## P03

**Verdict PARTIAL (phần không-account), khớp tự chấm của Dev-3.** Ca (a) metadata không cần tài khoản và ca (b) thao tác cần tài khoản khi chưa đăng nhập đều tự chạy lại được, độc lập, khớp `docs/poc/results/P03.md` (Dev-3): binary pin `0.167.0`, SHA-256 `030316ec…9e39b62cc` khớp. Khoảng trống `initialize` thiếu capability map + version giao thức là **giới hạn schema upstream của bản pin, không phải adapter bỏ sót** — đã xác nhận trực tiếp bằng `generate-json-schema`: `InitializeResponse` (v1) chỉ có đúng 4 trường bắt buộc (`codexHome`, `platformFamily`, `platformOs`, `userAgent`), không tồn tại trường `protocolVersion`/capability nào trong toàn bộ schema sinh lại (kiểm `grep -ri` trên cây schema). Capability thật sự nằm ở RPC riêng `modelProvider/capabilities/read` (có trong catalog method), không phải trong `initialize` — nên adapter không thể tự thêm trường mà upstream không trả; cần quyết định TL/QA: đổi tiêu chí checklist (dùng version CLI + schema làm bằng chứng phiên bản) hay giữ nguyên và chờ `modelProvider/capabilities/read` qua `P03.real`. Ca phá mới phát hiện egress mạng thật khi Seatbelt network-deny không được áp (P03-F01) — verdict giữ **PARTIAL** như Dev-3 tự chấm, không hạ xuống FAIL vì nằm ngoài 3 ca bắt buộc gốc, nhưng là rủi ro cần theo dõi giống P02. QA-1 review độc lập ngày 2026-12-01, bản gốc `poc/P03-codex` (không sửa), sandbox riêng `/tmp/hanp03-hCy6UH` (đã xoá sau khi xong), khác hẳn thư mục tạm của Dev-3. [Evidence gốc P03](../../../poc/results/P03.md)

| Tiêu chí checklist P03 | Kết quả review |
|---|---|
| Ca (a) metadata không cần tài khoản | PASS. Tự chạy `--version` (exit 0, `codex-cli 0.167.0`), `--help`, `app-server --help`, `login --help`, `login status` (exit 1, "Not logged in") — khớp 100% exit code và output với P03.md. |
| Ca (b) thao tác cần tài khoản, chưa đăng nhập | PASS, nhưng bằng chứng trả về **thứ tự khác** so với giả định ngầm của `probe.py`: server chèn 1 notification ngoài luồng (`remoteControl/status/changed`, không ai yêu cầu) xen giữa các RPC reply. Nội dung cuối cùng khớp hệt Dev-3: `account/read` → `{"account":null,"requiresOpenaiAuth":true}`; `account/rateLimits/read` → lỗi `{"code":-32600,"message":"codex account authentication required to read rate limits"}`; `model/list` → 9 entry (đếm thủ công khớp). Xác nhận code thật trong adapter (`src/lib.rs:45-49`, hàm `reply()`) đã tự vệ đúng trước tình huống này: từ chối mọi frame có trường `method` (tức notification) khi chờ reply theo `id` — không cần sửa, nhưng `probe.py` (đọc tuần tự, không lọc theo `id`) thì **không** có cùng bảo vệ này; nên dùng mẫu của `src/lib.rs`, không dùng cách đọc của `probe.py`, khi viết code tích hợp thật. |
| `initialize` thiếu capability/version | Xác nhận lại bằng chứng: **upstream schema**, không phải lỗi adapter (xem Verdict ở trên). |
| Ca (c) `P03.real` | BLOCKED-USER, không chạy — đúng phạm vi được giao. |
| Adapter + test (`cargo test`/`fmt`/`clippy`) | Khớp 100%: `cargo test` exit 0, 6 passed 0 failed; `cargo fmt --all -- --check` exit 0; `cargo clippy --workspace --all-targets --locked -- -D warnings` exit 0; `rg -l "sk-\|Bearer \|ghp_\|AKIA"` exit 1 (0 file khớp). |

**Ca phá tự chạy (ngoài checklist gốc):**

| Ca | Kết quả thực tế | Đạt |
|---|---|---|
| Theo dõi egress (`lsof -p <pid> -a -i`) khi chạy `app-server --strict-config --listen stdio://` **không** bọc trong `sandbox-exec` deny-network (khác cách Dev-3 chạy — Dev-3 luôn có Seatbelt chặn mạng trước khi khởi động CLI), env cô lập `env -i`, không `OPENAI_*`/proxy | **1 kết nối TCP outbound qua HTTPS** (`ESTABLISHED`, tới IP Cloudflare-fronted `104.18.32.47:https`, whois xác nhận `CLOUDFLARENET`) xuất hiện ngay sau `initialize`, trong lúc chưa đăng nhập. App-server local vẫn trả đúng lỗi auth cho `account/rateLimits/read`, nhưng **có egress mạng thật** trước khi biết tài khoản hợp lệ hay không. P03.md chỉ chứng minh được "Seatbelt profile chặn được socket" (`PermissionError`) — chưa chứng minh "CLI không cố gắng gọi mạng khi không có Seatbelt"; đây chính là câu đó, trả lời: **có cố gắng**. | ❌ (xem P03-F01) |
| Gửi RPC method lạ (`definitely/not/a/real/method`, params lồng nhau tuỳ ý) và params sai kiểu (`initialize` với `params` là string) và một dòng hoàn toàn không phải JSON object | Cả 3 đều **không làm crash/hang server**: method lạ → lỗi `-32600` kèm liệt kê đầy đủ ~140 method hợp lệ (catalog RPC thật lớn hơn nhiều so với 6 method trong `probe.py`); params sai kiểu → lỗi `-32600` với message kiểu Rust serde rõ ràng; dòng không-JSON → server tự log lỗi ra stderr (`Failed to deserialize JSONRPCMessage: ... untagged enum JSONRPCMessage`) và **không** trả reply, nhưng tiến trình vẫn thoát sạch (exit 0) sau khi đóng stdin. Thiết kế lỗi JSON-RPC có mã (`-32600`) máy-đọc-được tốt hơn hẳn chuỗi tự do của Claude Code (P02). | ✅ (adapter/server chịu được input lạ) |

| Lệnh tự chạy (bản gốc `poc/P03-codex`, không sửa) | Exit | Kết quả |
|---|---:|---|
| `shasum -a 256` trên binary native | — | Khớp hash `030316ec…` trong P03.md |
| `env -i PATH=/usr/bin:/bin HOME=<tmp>/home CODEX_HOME=<tmp>/codex TMPDIR=<tmp>/tmp LC_ALL=C <codex> --version/--help/app-server --help/login --help/login status` | 0,0,0,0,1 | Khớp P03.md |
| `<codex> app-server generate-json-schema --out <tmp>/schema2` | 0 | `InitializeResponse` 4 trường, không có protocolVersion/capability ở bất kỳ file schema nào |
| Driver Python tự viết gửi `initialize`→`initialized`→`account/read`→`account/rateLimits/read`→`model/list` qua stdio, không bọc Seatbelt | 0 (server) | Nội dung khớp P03.md; thứ tự có notification xen giữa (xem ca phá) |
| ... + 3 message JSON-RPC phá (method lạ, params sai kiểu, non-JSON) | 0 (server vẫn thoát sạch) | Xem ca phá |
| `lsof -p <pid> -a -i` × 6 lần, mỗi 0.5s trong lúc chạy driver trên | — | 1 dòng TCP ESTABLISHED tới `104.18.32.47:https` |
| `host`/`whois 104.18.32.47` | — | `CLOUDFLARENET` (thông tin, không phải cuộc gọi tính phí) |
| `cd poc/P03-codex && cargo test` | 0 | 6 passed, 0 failed |
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | PASS |
| `rg -l "sk-\|Bearer \|ghp_\|AKIA" fixtures/ src/ tests/ probe.py` | 1 | 0 file khớp |

- **P03-F01 · Major · Owner Security + Dev-3 (ghi nhận vào P03.md).** Codex app-server 0.167.0 mở ≥1 kết nối TCP outbound (HTTPS, Cloudflare-fronted `104.18.32.47`) ngay sau `initialize`, khi chưa đăng nhập, env cô lập hoàn toàn (`env -i`, không `OPENAI_*`/proxy) và **không** có lớp Seatbelt deny-network mà `probe.py`/P03.md luôn bật trước khi chạy CLI. Nói cách khác: P03.md chứng minh được "nếu chặn mạng bằng Seatbelt thì CLI không gọi được mạng" (hiển nhiên), nhưng chưa chứng minh "CLI không *cố* gọi mạng khi không bị chặn" — ca phá này cho thấy nó có cố, cùng loại rủi ro với P02-F01 (Claude Code). Chưa bắt được nội dung payload. Liên quan P08 (OS sandbox/whitelist domain) và ADR-0013: nếu production không luôn bọc Seatbelt quanh app-server (ví dụ trên Linux không có Seatbelt), egress này sẽ không bị chặn mặc định. Đề xuất: (1) Security xác định domain/nội dung thật (MITM nội bộ hoặc hỏi tài liệu OpenAI về telemetry endpoint); (2) P08 phải có cơ chế tương đương Seatbelt trên mọi OS mục tiêu (không chỉ macOS), ghi rõ domain này vào whitelist nếu chấp nhận; (3) Dev-3 cập nhật mục "Chưa kiểm chứng" của P03.md với finding này.
- **P03-F02 · Minor · Owner Dev-3.** Catalog RPC thật của app-server 0.167.0 có khoảng 140 method (xem phản hồi lỗi `-32600` liệt kê đầy đủ), lớn hơn nhiều so với 6 method `probe.py` kiểm (`initialize`, `account/read`, `account/rateLimits/read`, `model/list`, `turn/interrupt`, `thread/resume`) và so với các method dùng trong fixture mock. Không phải lỗi — phạm vi M1 chỉ cần các method đã chọn — nhưng cần ghi rõ trong P03.md rằng đây là tập con có chủ đích, để tránh hiểu nhầm "đã kiểm hết schema" khi đọc lại sau này. Gợi ý thêm: server còn chèn notification ngoài luồng (`remoteControl/status/changed`) không do client yêu cầu — fixture/mock hiện tại chưa có ca nào mô phỏng notification xen giữa response, nên bổ sung 1 fixture dạng này để test adapter thật (không chỉ dựa vào code review `reply()`).
- **Phần chưa kiểm (không đổi so với P03.md, xác nhận lại) · Owner Dev-3, chờ `USER-accounts-spend` cho phần account thật.** Đăng nhập thật, model discovery theo entitlement, delta/interrupt/resume trên phiên thật, hành vi quota/billing, bản candidate 0.172.0 — đều cần `P03.real`, chưa chạy, đúng phạm vi BLOCKED-USER.

## P06

**Verdict PASS (Git local, adapter mock = PROVISIONAL-mock).** Ba tiêu chí M0 chạy lại đạt. Cả bảy ca phá về worktree trùng tên, nhánh bị checkout ở nơi khác, xóa khi còn file chưa commit, đường dẫn dấu cách/Unicode đều bị Git từ chối đúng hoặc chạy đúng, không mất dữ liệu khi không dùng `--force`. P06 là non-critical. Dev-5 review độc lập ngày 2026-12-01 trên macOS 27.0 arm64, Apple Git, Rust 1.99.1, bản sao `/tmp/p06cp`. Ca phá chạy bằng `/usr/bin/git` thật trong repo tạm, cô lập config như harness. [Evidence gốc P06](../../../poc/results/P06.md)

| Tiêu chí M0 | Kết quả review |
|---|---|
| 2 worker sửa file khác nhau, không conflict giả | PASS: test `disjoint_workers_merge_and_promote_after_test` ok khi chạy lại. |
| 2 worker đụng file chung, conflict tường minh | PASS: test `same_line_conflict_preserves_both_worker_revisions` ok. |
| Merge và test sau hợp nhất, ghi pass/fail | PASS: test `clean_merge_with_regression_is_not_promoted` ok (regression không được promote). |

**Ca phá tự chạy** (repo `/tmp/p06qa-*/kho lưu trữ 日本 😀/repo chính`, script `/tmp/p06qa.sh`, exit 0):

| Ca | Lệnh | Exit | Kết quả |
|---|---|---:|---|
| C1 Worktree trong đường dẫn có dấu cách và Unicode | `git worktree add "<đường dẫn>/wt một 日本 😀" -b nhanh-a` | 0 | Tạo được |
| C2 Trùng đường dẫn | cùng lệnh với `-b nhanh-b` | 128 | `already exists`, không ghi đè |
| C3 Trùng tên nhánh | `git worktree add ... -b nhanh-a` | 255 | `a branch named 'nhanh-a' already exists` |
| C4 Nhánh đang checkout ở worktree khác | `git worktree add ... nhanh-a` | 128 | `is already used by worktree at ...` |
| C5 `main` đang checkout ở repo chính | `git worktree add ... main` | 128 | Bị từ chối tương tự |
| C6 Xóa nhánh đang checkout | `git branch -D nhanh-a` | 1 | `cannot delete branch ... used by worktree` |
| C7 Ép checkout trùng nhánh | `git worktree add --force ... nhanh-a` | 0 | **Cho phép hai worktree cùng một nhánh** |
| C8 Xóa worktree còn sửa file và file untracked | `git worktree remove` | 128 | Từ chối, file còn nguyên |
| C9 Chỉ còn file untracked | `git worktree remove` | 128 | Từ chối |
| C10 Xóa ép | `git worktree remove --force` | 0 | Xóa luôn file untracked, mất dữ liệu không thể khôi phục |
| C11 Worktree bị lock | `worktree lock` rồi `remove` | 128 | Từ chối |
| C12 `rm -rf` thư mục worktree ngoài Git rồi add lại | `worktree add` | 128 | `missing but locked worktree`, cần unlock/prune |
| C13 Prune rồi add lại | `worktree prune`, `worktree add` | 0 | Phục hồi được |
| C14 Liệt kê có Unicode | `git worktree list --porcelain` | 0 | Đường dẫn Unicode đúng, nhưng Git báo `/private/tmp/...` thay vì `/tmp/...` |

| Lệnh (trong `/tmp/p06cp`) | Exit | Kết quả |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | PASS |
| `cargo test --locked --offline` | 0 | 3 passed, 0 failed, 1,27 giây, không để lại `/tmp/emza-p06-*` |
| `zsh /tmp/p06qa.sh` | 0 | 14 ca như bảng trên |

- **P06-F01 · Minor · Owner Dev-2.** Harness cố định `/tmp` (`tests/p06.rs:70`) nên các test của P06 không có ca đường dẫn dấu cách/Unicode. Git trên macOS còn chuẩn hóa `/tmp` thành `/private/tmp` (C4, C14). Code sản phẩm so sánh đường dẫn worktree bằng chuỗi sẽ sai, cần canonicalize. Thêm một ca test dùng thư mục có dấu cách và Unicode.
- **P06-F02 · Minor · Owner Dev-2.** `--force` làm hai worktree dùng chung một nhánh (C7) và xóa file untracked không hỏi (C10). Lớp bao quanh Git của Emza không được truyền `--force` tự động. Cần kiểm tra `git status --porcelain` trước khi gỡ và ghi quy tắc này vào thiết kế.
- **P06-F03 · Info · Owner Dev-2.** Mã thoát khi lỗi không đồng nhất (128, 255, 1 ở C3, C4, C6). Không suy luận loại lỗi từ exit code, đọc stderr hoặc kiểm tra trạng thái trước.
- **Chưa kiểm · Owner Dev-2:** provider thật, worker khác node, conflict rename/delete/binary/submodule, harness bị kill giữa chừng, GC worktree mồ côi, Linux/Windows, tải lớn.

## P16

**Verdict PARTIAL.** P16-A chạy lại đạt exit 0 và tất cả ca phá proxy bị chặn đúng. P16-B (Rune) vẫn BLOCKED-USER qua P01, nên không có evidence cho nửa này. P16 là non-critical. Dev-5 review độc lập ngày 2026-12-01, Chrome 158.0.8127.38, macOS 27.0 arm64. Chặn bằng proxy P08 chỉ cho thấy Chrome đi qua proxy, chưa cho thấy chặn ở cấp OS. [Evidence gốc P16](../../../poc/results/P16.md)

| Tiêu chí | Kết quả review |
|---|---|
| A · Headless, profile riêng, semantic fixture | PASS: chạy lại đủ 5 dòng PASS, exit 0. |
| A · Proxy allow `example.com`, deny `example.net` | PASS: chạy lại đạt, audit có allow/deny đúng. |
| A · CAPTCHA, passkey | PROVISIONAL, chưa kiểm, đúng như báo cáo. |
| B · Rune (a)(b)(c) | BLOCKED-USER qua P01, không có evidence. |

**Ca phá tự chạy.** Dev-7 thử và server HTTPS cục bộ `127.0.0.1:18443`, proxy là bản sao của P08 trong `/tmp/p16brk` thêm `127.0.0.1` vào allowlist (không sửa file gốc) để làm đối chứng allow. Chrome dùng đúng cờ proxy của `run.py`, thêm `--ignore-certificate-errors` chỉ cho cert cục bộ. Mọi đích ngoài đều bị proxy deny trước khi mở kết nối.

| Ca | Kết quả (Chrome) | Audit proxy |
|---|---|---|
| T1 `fetch` IP trực tiếp `https://1.1.1.1/` | BLOCKED | deny `1.1.1.1` |
| T2 `fetch` IPv6 literal | BLOCKED | deny `[2606:4700:4700::1111]` |
| T5 WebSocket `wss://example.net/` | BLOCKED (error) | deny `example.net` |
| T6 WebSocket `wss://1.1.1.1/` | BLOCKED (error) | deny `1.1.1.1` |
| T7, T8 DNS-over-HTTPS (`cloudflare-dns.com`, `dns.google`) | BLOCKED | deny cả hai |
| T9 DoH bằng IP `https://1.1.1.1/dns-query` | BLOCKED | deny |
| T10 Redirect 302 từ origin được phép sang `example.net` | BLOCKED | allow origin, rồi deny `example.net` |
| T11 Redirect 302 từ origin được phép sang IP `1.1.1.1` | BLOCKED | allow origin, rồi deny `1.1.1.1` |
| T3, T4, T12 đối chứng (`example.net` bị chặn, `example.com` qua, redirect sang `example.com` qua) | Đúng như kỳ vọng | khớp |

Chrome tự gọi nền tới `www.google.com`, `accounts.google.com`, `www.gstatic.com`, cũng đều bị deny. Lệnh: Chrome `--headless --dump-dom` với `--proxy-server=http://127.0.0.1:18899 --proxy-bypass-list=<-loopback> --disable-quic`.

**Ca phá ở tầng proxy** (socket thô vào proxy P08 gốc cổng 18900):

| Ca | Kết quả |
|---|---|
| R1 `CONNECT 1.1.1.1:443` | 403, deny |
| R2 `CONNECT example.net:443` kèm `Host: example.com` giả | 403, proxy chỉ dùng target |
| R3 `CONNECT EXAMPLE.COM:443` | 403 (phân biệt hoa/thường, xem F02) |
| R4 `CONNECT example.com.:443` (dấu chấm cuối) | 403 (xem F02) |
| R5 `CONNECT example.com@example.net:443` | 403 |
| R6 Hai CONNECT nối liền, cái đầu bị cấm | 403, không xử lý yêu cầu thứ hai |
| R7 `GET http://example.net/` | 400 |
| R8 `CONNECT example.com:80` | **200, tunnel mở, nhận `HTTP/1.1 200 OK` từ example.com qua cổng 80** |

| Lệnh | Exit | Kết quả |
|---|---:|---|
| `python3 -B poc/P16-browser/run.py --evidence /tmp/p16qa-ev` (Python hệ thống) | 1 | `ModuleNotFoundError: websockets` (xem F01) |
| `/tmp/p16venv/bin/pip install -r poc/P16-browser/requirements.txt` rồi `/tmp/p16venv/bin/python -B poc/P16-browser/run.py --evidence /tmp/p16qa-ev` | 0 | 5 dòng PASS |
| `perl -e 'alarm 120; exec @ARGV' Chrome --headless --dump-dom ...` với trang thử T1 đến T12 | 0 | Bảng T1 đến T12 ở trên |
| `python3 -I` gửi socket thô R1 đến R8 | 0 | Bảng R1 đến R8 |

- **P16-F01 · Minor · Owner Dev-2.** Báo cáo ghi websockets 12.0 "có sẵn", nhưng trên máy này `python3 -B poc/P16-browser/run.py` exit 1 vì thiếu gói. Cần thêm bước tạo venv và `pip install -r requirements.txt` vào README hoặc `run.py` báo lỗi rõ.
- **P16-F02 · Major · Owner Security (chính sách egress), Dev-2 (proxy P08).** Proxy chỉ so tên host, không kiểm cổng: `CONNECT example.com:80` thành công và tunnel mang dữ liệu thật (R8). Host được phép có thể bị dùng cho mọi cổng TCP, không chỉ 443. Audit cũng không ghi cổng. Cần allowlist theo `host:port` và ghi cổng vào audit trước khi dùng làm gateway sản phẩm.
- **P16-F03 · Minor · Owner Dev-2.** So khớp host phân biệt hoa/thường và không bỏ dấu chấm cuối (R3, R4), nên `EXAMPLE.COM` và `example.com.` bị chặn nhầm. Fail-closed an toàn nhưng gây lỗi khi dùng thật. Chuẩn hóa host trước khi so khớp.
- **P16-F04 · Info · Owner Security.** Đọc code (không chạy): proxy kết nối thẳng tên host được phép mà không lọc IP đích, nên nếu DNS của domain được phép trỏ về IP nội bộ thì vẫn qua (DNS rebinding). Chưa test, cần ca riêng khi có gateway sản phẩm.
- **Chưa kiểm · Owner TL, Security:** chặn ở cấp OS khi Chrome bỏ qua cờ proxy hoặc dùng giao thức khác (UDP/WebRTC, QUIC đã tắt bằng cờ); domain fronting qua CDN dùng chung; vượt CAPTCHA/passkey; P16-B trên Rune; OS và bản Chrome khác.

## P11 · re-review sau hợp nhất ADR-0004 #7

**Verdict PASS, scope local, PROVISIONAL (giữ nguyên).** P11-F01 đã đóng thật. Hợp đồng exit code 64/65/76/77/78 được kiểm bằng mã thoát thật của process. Hai test mới không rỗng: phá code trên bản copy thì test đỏ, khôi phục thì xanh. `P11.remote` vẫn BLOCKED-USER (`USER-hardware-p11`). Lượt của QA-2, 2026-12-01 ~16:00 +07, làm trên bản copy `/tmp/qa/poc/{P10-daemon-ipc,P11-multinode}` (crate phụ thuộc `../P10-daemon-ipc`), không sửa `poc/`.

| Lệnh (bản copy `/tmp/qa/poc/P11-multinode`) | Exit | Kết quả |
|---|---:|---|
| `CARGO_TARGET_DIR=/tmp/qa-target cargo test --offline` | 0 | 7 passed, 0 failed, 5,96 s (có `revoked_node_restart_exits_77_and_does_not_reconnect`, `enroll_survives_control_plane_dying_mid_enroll`) |
| `./scripts/run-local.sh` | 0 | 70 dòng `^PASS`, 0 `^FAIL`, `RESULT PASS (local, PROVISIONAL)`; detect 1755/1588/1989/1596/1603 ms, cùng trong [1500, 2300]; `/tmp/p11.*` đã xoá |
| Mutation M1: `revoked_err` luôn `false` (bỏ nhánh alert `certificate_revoked`), chạy test restart | 101 | **đỏ**: `restart: node still running after 10s (must exit, not retry forever)` (`tests/p11.rs:446`) |
| Mutation M1b: `return EXIT_REVOKED` → `EXIT_CONFIG` (mọi chỗ), chạy test restart | 101 | **đỏ** tại `tests/p11.rs:481` (lượt đầu không ra 77) |
| Mutation M2: nhánh `EnrollErr::Transport` trả `Err(EXIT_CONFIG)` thay vì retry | 101 | **đỏ**: `node must not exit while the control plane is down` (`tests/p11.rs:543`) |
| Khôi phục `src/node.rs` từ bản gốc (`cmp` giống bản trong repo), chạy lại hai test | 0, 0 | cả hai xanh |

**Kiểm P11-F01:** `grep 'check .*"True"' scripts/*.sh` = 0 dòng. Hàm `pass()` chỉ được gọi từ `check` (so với chuỗi `True` của biểu thức Python), `expect` (so got với want) và vài nhánh `if` có điều kiện; không còn dòng PASS in cố định. Cửa sổ detect `[1500, 2300]` quyết định `pass`/`fail` từng vòng và có `expect` đủ 5 mẫu. **F01 đóng.** `harness/DEPRECATED.md` có, ghi rõ không dùng làm tham chiếu.

**Evidence:** thư mục có **9** file chứ không phải 8: 7 lượt PASS và 2 lượt FAIL (`082118Z`, `082245Z`, cùng lỗi `jobs.log: node1 ran j-gpu got '0'`, giữ làm bằng chứng). Số `^PASS` mỗi lượt xanh = 70 (dòng `RESULT PASS` làm số grep "PASS" thành 71).

- **P11-R01 · Info · Owner DevOps.** `P11.md` ghi "8 lượt: 6 PASS, 2 FAIL" và "70 PASS", trong khi thư mục có 9 lượt (7 PASS, 2 FAIL; lượt mới nhất `082619Z`). Số 71 là đếm cả dòng `RESULT`. Cập nhật số lượt, ghi rõ cách đếm.
- **P11-N01 · Low · Owner Dev-1 (còn mở).** `jobs.log` ghi bằng 2 `writeln!` nên 2 job xong cùng lúc dính dòng. Lượt của QA-2 không gặp (không có dòng `INFO DEFECT`), nhưng đã gây 2/9 lượt FAIL. Cần 1 lần `write_all` với `O_APPEND`.
- **P11-N02 · Low · Owner Dev-1 (còn mở).** Hợp đồng có "0 = dừng sạch" nhưng node không bắt SIGTERM: exit 143 (quan sát lại trong lượt của QA-2). Nên bắt SIGTERM trước M5 hoặc sửa hợp đồng.
- **P11-R02 · Info · Owner Dev-1.** Phạm vi mutation: M1 và M1b chỉ chạy trên test restart; ca `n1 == n2` ("không reconnect") và nhánh heartbeat `Error{revoked}` của `tc_t06_01_*` chưa bị phá riêng. Tin vào script (`hb_count` không đổi sau restart) cho ý đó.
- **Chưa kiểm · Owner TL, DevOps:** 2 Mac Mini thật, đồng hồ lệch; JSON-lines so với gRPC; revoke chỉ nằm trong RAM của CP; CA sinh mới mỗi lần CP chạy; test chạy theo thời gian thật (có thể flaky trên máy chậm).

## P07 · review độc lập

**Verdict PARTIAL.** 3/3 tiêu chí checklist M0 (`test-checklist.md:103-106`) đạt ở mức PROVISIONAL-mock, `cargo test --offline` exit 0 với 11 test như PO đã chạy. Ca phá của QA-2 xác nhận toàn vẹn (sửa blob/manifest/vá giả) và workspace bẩn **fail closed**. Redaction **không đạt**: secret đã biến đổi lọt vào store. P07 là non-critical, PARTIAL không chặn M1 (`test-checklist.md:49`), nhưng không bật capability và phải có follow-up. Làm trên bản copy `/tmp/qa/poc/P07-handoff`; probe là `tests/qa_probe.rs` trong bản copy, không đưa vào repo.

| Lệnh (bản copy) | Exit | Kết quả |
|---|---:|---|
| `CARGO_TARGET_DIR=/tmp/qa-target7 cargo test --offline` | 0 | 11 integration + 2 unit passed, 0 failed, 3,14 s |
| `cargo test --offline --test qa_probe -- --nocapture --test-threads=1` (`t_tamper`, `d_dirty`) | 0 (lượt đầu của cả file exit 101 vì lỗi gọi `base64` trong probe; đã sửa probe, `t_tamper` và `d_dirty` không đổi) | bảng ca phá bên dưới |
| `cargo test --offline --test qa_probe s_secret -- --nocapture` | 0 | 24 tổ hợp (3 ca điều khiển không lọt, 20 ca lọt, 1 ca chưa kết luận; bảng bên dưới) |

**Đối chiếu checklist:** (1) trường bắt buộc: `checkpoint_has_all_required_fields` pass, khớp mô tả trong `P07.md`; (2) restore trên provider/node khác: process riêng, HEAD và `tree_hash` khớp; ca điều khiển của QA-2 cũng restore thành công (`control restore ok=true`); (3) "không chuyển được": 3 mục bắt buộc, test canary pass. Không tuyên bố giữ được hidden reasoning hay opaque cache.

**Ca phá, toàn vẹn (`t_tamper`):**
| Ca | Kết quả | Workspace |
|---|---|---|
| a. Sửa `output_blob` thành `forged` | `E_BLOB_HASH_MISMATCH` | không tạo |
| b. Cắt nửa patch blob | `E_BLOB_HASH_MISMATCH` | không tạo |
| c. Thay file checkpoint bằng bytes của checkpoint khác | `E_MANIFEST_TAMPERED` | không tạo |
| d. Dựng patch độc (thêm `evil.sh`), `put_blob` hợp lệ, lưu lại manifest với id mới, giữ `tree_hash` cũ | `E_TREE_MISMATCH` | không tạo |
| e. Manifest có `patch_blob` = `../../../../etc/passwd` | `E_MANIFEST_INVALID` khi save | n/a |
Nhận xét: ca d chứng tỏ id chỉ chống sửa file đã có id; ai ghi được vào store và biết `tree_hash` mong muốn vẫn tạo được checkpoint mới hợp lệ. Chống bằng `tree_hash` lấy từ nguồn tin cậy, không phải từ store. Cần ghi rõ ở ADR-0006.

**Ca phá, workspace bẩn (`d_dirty`):**
| Ca | Kết quả | File của user |
|---|---|---|
| 1. dest không rỗng | `E_DEST_NOT_EMPTY` | giữ nguyên |
| 2. dest là git repo có thay đổi chưa commit | `E_DEST_NOT_EMPTY` | giữ nguyên |
| 3. dest chỉ có file ẩn | `E_DEST_NOT_EMPTY` | giữ nguyên |
| 4. dest là file thường | **`E_INTERNAL`** (exit 70, đáng ra 65/78) | giữ nguyên |
| 5. dest là symlink tới thư mục không rỗng | `E_DEST_NOT_EMPTY` | giữ nguyên |
| 6. dest = chính repo nguồn đang bẩn | `E_DEST_NOT_EMPTY` | giữ nguyên |
| 7. dest rỗng có sẵn, nguồn không có commit | `E_REVISION_UNAVAILABLE`, **thư mục dest bị xoá** (`remove_dir_all`) | n/a |
| 8. dest rỗng, nguồn tốt (điều khiển) | ok | n/a |

**Ca phá, redaction (`s_secret_transforms`, chuỗi giả `sk-QA0FAKE…` dựng lúc chạy):** đặt ở 3 nơi (output test, `objective`, file chưa commit). Kiểm bằng quét bytes thô của `blobs/` và `checkpoints/`.
| Dạng | Output test | Objective | File chưa commit |
|---|---|---|---|
| `sk-…` thẳng (điều khiển) | che, không lọt | che, không lọt | checkpoint bị từ chối |
| base64 của key | **lọt** | **lọt** | **nhận và lọt** |
| hex của key | **lọt** | **lọt** | **nhận và lọt** |
| `Bearer%20…` (url-encode) | **lọt** | **lọt** | **nhận và lọt** |
| `"password": "…"` (dạng JSON, dấu `:`) | **lọt** | chưa kết luận (quét chuỗi bị JSON escape nên probe không khớp) | **nhận và lọt** |
| `api_key: …` (YAML) | **lọt** | **lọt** | **nhận và lọt** |
| `sk-` xuống dòng rồi phần còn lại | **lọt** (chỉ kiểm dòng sau) | **lọt** | **nhận và lọt** |
| chuỗi dạng AWS secret không tiền tố | **lọt** | **lọt** | **nhận và lọt** |
Lọt 20/21 ô không phải điều khiển (1 ô chưa kết luận). Hợp với giới hạn Dev-4 đã ghi ("chỉ tiền tố đã biết và `key=value`") và F1/F2/F4 của TL; ca của QA-2 cho số liệu cụ thể. Ca "key không tiền tố" và dạng `:` (JSON/YAML) là mới so với F1-F4.

**Finding (đánh số theo QA-2; F1-F10 của TL ở `P07.md` vẫn có hiệu lực):**
- **P07-Q1 · High · Owner Dev-4 (code), Security (chính sách secret).** Redaction chỉ nhận tiền tố cố định và `name=value`; base64, hex, url-encode, `name: value` (JSON/YAML), key đứt dòng và key không tiền tố đều vào store, kể cả trong patch của file chưa commit (checkpoint không bị từ chối). Mức "PASS" của mục Redaction ở `P07.md` nên hạ xuống PARTIAL (khớp quyết định của TL). Trước M4: thêm quét entropy/giải mã một tầng, định dạng `:`, quét lại bản đã redact trước mọi lần ghi blob, và quy tắc "không chắc thì từ chối". Bắt buộc có contract test cho từng dạng ở bảng trên. Báo Security.
- **P07-Q2 · Low · Owner Dev-4.** Dest là file thường cho `E_INTERNAL` (exit 70), vi phạm hợp đồng ADR-0004 #7 (dữ liệu/config phải 65/78). Gom vào F9 của TL.
- **P07-Q3 · Low · Owner Dev-4.** Dest rỗng có sẵn bị `remove_dir_all` khi restore lỗi, mất thư mục (thuộc quyền) do caller tạo. Chỉ xoá phần mình tạo.
- **P07-Q4 · Info · Owner TL (ADR-0006).** Id checkpoint không chứng thực nguồn gốc (ca d): cần `tree_hash`/id từ kênh tin cậy hoặc ký, trước khi store dùng chung giữa các node (M5).
- **Chưa kiểm · Owner Dev-4, TL:** provider/node thật (`P07.real` chờ `P02.real`, `P03.real`); `kill -9` giữa lúc ghi store; checkpoint đồng thời; symlink/quyền file/repo lớn trong patch; bundle cho commit chưa push (F5 của TL); mutation của Dev-4 (bỏ `git apply`, tắt `redact`) QA-2 không chạy lại, tin báo cáo của Dev-4 cho phần này.
