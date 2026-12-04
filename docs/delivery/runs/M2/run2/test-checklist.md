# M2 — Test checklist (run 2: phần exit gate còn thiếu)

Trạng thái: **toàn bộ NOT RUN** (kế hoạch chờ owner duyệt; chưa có code). File này liệt kê ca kiểm theo acceptance trong [break-task.md](break-task.md) và tiêu chí G0–G10 trong [plan.md](plan.md) mục 9.

- Trạng thái hợp lệ: NOT RUN / PASS / PARTIAL / FAIL / BLOCKED / BLOCKED-USER / PROVISIONAL. Không điền PASS khi thiếu lệnh + exit code.
- **Loại ca:** `A` = acceptance (đường thường); `P` = ca phá (restart giữa chừng, DB hỏng, quyền sai, hàng đợi đầy, đầu vào độc hại).
- **Chặn:** mục A (gate tất định), mọi ca `P` của task bảo mật, mục Bảo mật. **Không chặn:** cột "QA sau" (ADR-0016 #3).
- Số trong ngoặc như `(64)` là ngưỡng PROVISIONAL, đặt trong cấu hình có test, chưa phải cam kết.
- Ca chậm (kill -9 thật, nhiều vòng restart) chạy sau `EMZA_GATE_SLOW=1` ở điểm chấm gate, không nằm trong `ci-local` mặc định.
- Test không hardcode số migration: dùng `SCHEMA_VERSION` và số tương đối.

## A. Gate tất định (`scripts/ci-local.sh`, chạy lại ở mỗi task)
| Gate | Lệnh | Kỳ vọng | Trạng thái | Evidence |
|---|---|---|---|---|
| fmt, check, clippy, test, doctest | như [run 1](../test-checklist.md) mục A | 0 | NOT RUN | |
| check-architecture + self-test | `cargo xtask check-architecture` / `--inject supervisor:storage` | 0 / 1 | NOT RUN (R2-12) | |
| kit-guard, check-graph | như run 1 | 0 | NOT RUN | |
| cargo-deny | `cargo deny check` (cần mạng RustSec) | 0 | NOT RUN: có crate mới (R2-41). `SKIPPED` nếu offline, không ghi PASS | |
| CI parity | `scripts/check-ci-parity.sh` | 0 | NOT RUN (R2-50) | |
| Exit gate | `EMZA_GATE_SLOW=1 scripts/exit-gate-m2.sh` | 0 | NOT RUN (R2-60) | |
| secret-scan | `scripts/secret-scan.sh` | 0 | NOT RUN | |
| Trailer | `git log --format='%(trailers:key=Co-Authored-By)' <base>..HEAD` | rỗng | NOT RUN | |

## B. Nền — migration và audit (R2-01, R2-02)
| ID | Task | Loại | Ca kiểm → kỳ vọng | Lệnh / test | Trạng thái | QA sau |
|---|---|---|---|---|---|---|
| MIG-01 | R2-01 | A | DB mới → `user_version = SCHEMA_VERSION`; mở lại → cùng version | `cargo test -p emza-storage` | NOT RUN | Dev-5 |
| MIG-02 | R2-01 | A | Từ bản liền trước lên mỗi bước N (v1→v2→…→vN) → dữ liệu cũ còn, bảng mới rỗng | như trên | NOT RUN | Dev-5 |
| MIG-03 | R2-01 | A | Từ v1 nâng thẳng tới vN trong một lần mở | như trên | NOT RUN | Dev-5 |
| MIG-04 | R2-01 | A | Rollback từng bước (dev/test); bước có dữ liệu thì cảnh báo mất dữ liệu được ghi trong test | như trên | NOT RUN | Dev-5 |
| MIG-05 | R2-01 | P | DB do bản **mới hơn** tạo → bị từ chối, file không bị sửa (băm trước/sau) | `database_from_a_newer_build_is_refused_untouched` (mở rộng cho vN) | NOT RUN | Dev-5 |
| MIG-06 | R2-01 | P | Tiến trình bị kill giữa giao dịch migration → mở lại: `user_version` cũ, schema cũ, nâng lại được | test kill tiến trình con giữa `execute_batch` | NOT RUN | Dev-5 |
| MIG-07 | R2-01 | P | File DB hỏng (cắt cụt, ghi rác, header sai) → từ chối bằng lỗi an toàn (không đường dẫn/SQL), **không xóa**, file còn nguyên | test DB hỏng | NOT RUN | Dev-5, Security |
| MIG-08 | R2-01 | P | DB đầy (`PRAGMA max_page_count` nhỏ) khi ghi → `E_STORAGE` **retryable riêng** (không còn không-retry như `SQLITE_FULL` hiện nay), không ghi nửa chừng; daemon không thành wedge vì đĩa đầy | `disk_full_is_retryable` | NOT RUN | Dev-5 |
| MIG-09 | R2-01 | P | Quyền sai: file DB 0644 hoặc thư mục 0755 → daemon từ chối (đã có ở `private_db_path`); storage mở trực tiếp cũng bị chặn sau T03-F01 | `cargo test -p emza-server` + storage | NOT RUN (T03-F01 thuộc làn backend) | Security |
| MIG-10 | R2-01 | A | Bản sao DB trước migration (Online Backup API) tạo được và mở được khi bước migration có dữ liệu | test sao lưu | NOT RUN | Dev-5 |
| MIG-11 | R2-01 | P | `schema_step` lệch tên bước (DB dev đã chạy v5=settings, mảng hiện v5=package) → từ chối `E_SCHEMA_MISMATCH`, không áp bước nào, file không đổi | `schema_step_mismatch_is_refused` | NOT RUN | Dev-5, Security |
| MIG-12 | R2-01 | A | `schema_step` điền tên cho v1, v2 khi nâng lên v3; DB mới tạo có đủ dòng | test | NOT RUN | Dev-5 |
| AUD-01 | R2-02 | A | `append` rồi `list_page` theo scope → đúng thứ tự `(at_ms,id)`, đủ trường | `cargo test -p emza-storage` | NOT RUN | Dev-5 |
| AUD-02 | R2-02 | P | `UPDATE`/`DELETE` trên `audit_event` → abort bằng trigger (test ở tầng SQL) | `audit_rejects_update_and_delete` | NOT RUN | Security |
| AUD-03 | R2-02 | P | `list_page` không truyền scope hoặc scope trống → lỗi; hai scope không thấy dòng của nhau | `audit_list_requires_scope_and_caps_page` | NOT RUN | Security |
| AUD-04 | R2-02 | P | Payload > 16 KiB hoặc chứa mẫu secret → từ chối, không ghi | `audit_payload_over_limit_refused` | NOT RUN | Security |
| AUD-05 | R2-02 | P | Dev-7 vượt trần → bị cắt đúng trần, có con trỏ trang kế | như AUD-03 | NOT RUN | Dev-5 |

## B2. Điều kiện vào và trần truy vấn (R2-00, R2-03)
| ID | Task | Loại | Ca kiểm → kỳ vọng | Lệnh / test | Trạng thái | QA sau |
|---|---|---|---|---|---|---|
| ENT-01 | R2-00 | A | Có câu trả lời ghi lại cho Q1–Q4, Q14; commit điểm bắt đầu; `ci-local` exit 0 trên cây đã merge; T16c đã merge và số migration kế tiếp được xác nhận | biên bản + log | NOT RUN | PO |
| BND-01 | R2-03 | P | Quét mã nguồn `crates/storage`: không còn `LIMIT -1` hay truy vấn đọc không `LIMIT` | test quét | NOT RUN | Dev-5 |
| BND-02 | R2-03 | P | `list_threads`/`list_messages`/`replay_run_events` với dữ liệu vượt trần → trang có trần + con trỏ, không đọc hết | `list_calls_are_capped` | NOT RUN | Dev-5 |
| BND-03 | R2-03 | P | Subscribe vào run đã kết thúc với `since_seq = last` → giao nốt event rồi gỡ sub; không còn poll 10 ms mãi | `finished_run_subscription_is_dropped` | NOT RUN | Dev-5 |
| BND-04 | R2-03 | P | Vượt trần sub mỗi kết nối → lỗi rõ, kết nối khác không ảnh hưởng | `subs_per_connection_are_capped` | NOT RUN | Dev-5 |
| BND-05 | R2-03 | P | `queue_full` lúc `pump` → client được báo, sub không bị hủy im lặng | `pump_overflow_is_reported` | NOT RUN | Dev-5 |
| BND-06 | R2-03 | P | `list_local_threads(None)` không dùng được từ đường client điều khiển hoặc có trần | test | NOT RUN | Security |

## C. Supervisor (R2-10…R2-13, M2-05)
| ID | Task | Loại | Ca kiểm → kỳ vọng | Lệnh / test | Trạng thái | QA sau |
|---|---|---|---|---|---|---|
| HLT-01 | R2-10 | A | `system.health` round-trip fixture; trường lạ vẫn decode; reply ≤ 1 KiB | `cargo test -p emza-protocol` | NOT RUN | Dev-5 |
| HLT-02 | R2-10 | P | Reply không chứa đường dẫn DB, env, text run (quét canary) | test quét | NOT RUN | Security |
| HLT-03 | R2-10 | P | `Backend::health` không có cài đặt mặc định (không biên dịch được nếu thiếu); `MemoryBackend` cài tường minh; health vẫn trả lời khi 64 kết nối thường đã đầy (slot/socket riêng) | `cargo test -p emza-transport` | NOT RUN | Dev-5 |
| HLT-04 | R2-11 | A | Health trả lời khi worker bận; `last_tick_age_ms` tăng khi worker bị chặn | `health_answers_while_worker_is_busy` | NOT RUN | Dev-5 |
| HLT-05 | R2-11 | P | Lỗi storage không retry khi ghi (vd DB hỏng/khóa) → `admitting=false` rồi daemon **thoát 70**; log chỉ có mã lỗi | `storage_wedge_exits_70_after_reporting_it` | NOT RUN | Dev-5 |
| HLT-06 | R2-11 | P | Sau `admission_error`, `run.start` bị từ chối rõ ràng, **không** thành `Queued` mãi (hồi quy của lỗ hiện có) | `start_is_refused_after_admission_error` | NOT RUN | Dev-5 |
| HLT-07 | R2-11 | A | Migration dài: socket đã bind, health `phase=starting`, `ready` sau đó; SIGTERM → `draining` rồi exit 0 | test wiring | NOT RUN | Dev-5 |
| HLT-08 | R2-10 | P | Lệnh `system.health` sai dạng bị `validate()` từ chối ở server (T02-F02) | `cargo test -p emza-transport` | NOT RUN | Dev-5 |
| HLT-09 | R2-11 | P | Provider crash: run fail (`provider_failed`), daemon **không** thoát; health `provider=down`; run kế tiếp vẫn nhận được rồi fail rõ, không `Queued` mãi | `provider_crash_fails_run_without_exiting` | NOT RUN | Dev-5 |
| HLT-10 | R2-11 | P | Provider gửi sai một event (`invalid_provider_event`) → run fail, daemon **không** thoát và không đặt `admission_error` | `invalid_provider_event_fails_run_without_exiting` | NOT RUN | Dev-5 |
| HLT-11 | R2-11 | P | DB do bản mới hơn tạo / DB hỏng khi khởi động → thoát **78**, file không bị sửa/xóa; quyền sai → thoát **73** | `schema_newer_exits_78` | NOT RUN | Security |
| SUP-01 | R2-13 | A | Daemon thoát 0 → supervisor không restart, thoát 0 | `scripts/supervisor-check.sh`, `cargo test -p emza-supervisor` | NOT RUN | Dev-5 |
| SUP-02 | R2-13 | P | Mã 64 / 69 / 78 (gồm DB mới hơn/hỏng theo ADR-0019) → không restart, báo lỗi rõ ràng; không vòng lặp crash tất định | như trên | NOT RUN | Dev-5 |
| SUP-03 | R2-13 | P | Mã 73 do **quyền sai** (thư mục DB 0755, socket không tạo được) → không restart, không vòng lặp | như trên | NOT RUN | Security |
| SUP-04 | R2-13 | P | Mã 75: daemon thứ hai trên cùng socket/DB → không restart, **không giết** daemon thứ nhất; run đang sống của daemon thứ nhất không đổi | như trên (phụ thuộc T16c) | NOT RUN | Dev-5 |
| SUP-05 | R2-13 | P | Mã 70 (wedge) → restart có backoff + jitter; run dở thành `lost`; client resume đúng cursor | như trên | NOT RUN | Dev-5 |
| SUP-06 | R2-13 | P | **kill -9 giữa chừng** ở từng pha run (`queued`, `streaming`, `tool_running`, `interrupting`, lúc đang ghi event) → daemon lên lại; không mất/trùng event; trạng thái cuối đúng; replay byte-giống | `EMZA_GATE_SLOW=1` | NOT RUN | Dev-5 |
| SUP-07 | R2-13 | P | Mã 101 (panic giả bằng helper) và chết do tín hiệu → restart, đếm crash | như trên | NOT RUN | Dev-5 |
| SUP-08 | R2-13 | P | Crash loop: N crash trong cửa sổ → `crash_loop`, supervisor dừng với mã khác 0; đếm số lần spawn bị chặn (không busy-loop) | như trên | NOT RUN | Dev-5 |
| SUP-09 | R2-13 | P | Daemon bị `SIGSTOP` (treo): K lần health hỏng (K × khoảng poll > 35 s) → SIGTERM → hết hạn → SIGKILL **nhóm daemon** → restart; với mock, provider con không mồ côi | như trên | NOT RUN | Security |
| SUP-09b | R2-13 | P | Provider có **tiến trình cháu** (`sleep 300`) và daemon bị SIGKILL: ghi nhận cháu còn sống hay không. Vì T05-F01 đặt provider vào nhóm riêng nên `killpg` nhóm daemon không chạm tới; kết quả dự kiến **PARTIAL**, **mục mang sang gate M3** (cần owner chấp nhận, Q7), không được ghi PASS bằng mock thoát nhờ stdin EOF; không chặn PASS có điều kiện của M2 nếu đã ghi nhận như vậy | như trên | NOT RUN (dự kiến PARTIAL, mang sang M3) | Security |
| SUP-10 | R2-13 | P | `starting` kéo dài trong hạn riêng → **không** bị restart nhầm; quá hạn `starting` → xử lý như treo; health còn trả lời khi 64 kết nối thường đầy | như trên | NOT RUN | Dev-5 |
| SUP-11 | R2-13 | A | SIGTERM tới supervisor → daemon dừng sạch (exit 0), socket được dọn, supervisor thoát 0 | như trên | NOT RUN | Dev-5 |
| SUP-12 | R2-13 | P | Supervisor bị kill -9 → daemon mồ côi còn chạy (ghi nhận hành vi); supervisor mới gặp mã 75, chỉ báo, không giết | như trên | NOT RUN | Security |
| SUP-13 | R2-13 | P | Log supervisor/daemon không chứa env, đường dẫn người dùng, text run; secret canary không xuất hiện | quét log | NOT RUN | Security |
| SUP-14 | R2-13 | P | Tiến trình khác trùng tên binary không bị kill (canary cùng tên); kill chỉ nhắm nhóm do chính supervisor tạo | như trên | NOT RUN | Security |
| SUP-15 | R2-12 | P | Cấu hình sai (đường dẫn daemon không tồn tại, không thực thi) → lỗi rõ, không spawn lặp | `cargo test -p emza-supervisor` | NOT RUN | Dev-5 |
| SUP-16 | R2-13 | P | Đĩa đầy → daemon báo `degraded`, supervisor **không** restart (restart không giúp), không vòng lặp | như trên | NOT RUN | Dev-5 |
| SUP-17 | R2-13 | P | Provider `down` kéo dài (không phải crash daemon) → supervisor restart sau hạn; provider hỏng tất định → breaker `crash_loop` dừng và báo | như trên | NOT RUN | Dev-5 |

## D. Settings (R2-20…R2-22, M2-06)
| ID | Task | Loại | Ca kiểm → kỳ vọng | Lệnh / test | Trạng thái | QA sau |
|---|---|---|---|---|---|---|
| SET-01 | R2-20 | A | Chuỗi ưu tiên `Defaults<User<Vault<Project<TeamInstance<Membership<Thread<Task/Run` cho `merge=override` | `override_order_matches_adr_0011` (vét cạn 2^8 tập scope) | NOT RUN | Dev-5 |
| SET-02 | R2-20 | A | Team và Membership xung đột → Membership thắng | như trên | NOT RUN | Dev-5 |
| SET-03 | R2-20 | A | `intersect`: kết quả không bao giờ rộng hơn bất kỳ scope nào đã đặt | `intersect_is_never_wider_than_any_scope` | NOT RUN | Security |
| SET-04 | R2-20 | A | `union_deny` là hợp của các danh sách deny | test resolver | NOT RUN | Dev-5 |
| SET-05 | R2-20 | A | Scope cao `locked` → scope thấp không override, **có hiệu lực ở lần đọc kế tiếp**; inspector nêu nguồn, lý do, cách reset | `lock_always_wins` | NOT RUN | Dev-5 |
| SET-06 | R2-20 | P | Khai báo `sensitivity=security\|spend` với `merge=override` bị từ chối lúc đăng ký | test khai báo | NOT RUN | Security |
| SET-07 | R2-20 | P | Key `sensitivity=secret` nhận giá trị → từ chối; chỉ nhận ref | `secret_key_rejects_values` | NOT RUN | Security |
| SET-08 | R2-20 | P | Key sai namespace, sai kiểu, ngoài range, quá dài → từ chối với lỗi an toàn | test validation | NOT RUN | Dev-5 |
| SET-09 | R2-20 | A | Chiều Device chỉ áp cho key `scope=device`, không tham gia chuỗi | test resolver | NOT RUN | Dev-5 |
| SET-10 | R2-21 | P | `set` với `expected_version` cũ → `E_STALE_VERSION`, giá trị không đổi | `cargo test -p emza-storage` | NOT RUN | Dev-5 |
| SET-11 | R2-21 | P | Hai scope cùng key không thấy dữ liệu của nhau; gọi không có scope bị từ chối | test scope | NOT RUN | Security |
| SET-12 | R2-21 | P | `audit_event` có before/after đã redact; canary secret không xuất hiện trong DB hay log | quét | NOT RUN | Security |
| SET-13 | R2-21 | P | Kill tiến trình giữa giao dịch `set` → giá trị cũ còn nguyên, không có dòng audit mồ côi | test kill | NOT RUN | Dev-5 |
| SET-14 | R2-22 | A | Wire round-trip fixture; trường lạ vẫn decode | `cargo test -p emza-protocol` | NOT RUN | Dev-5 |
| SET-15 | R2-22 | P | `set` mở rộng quyền/chi tiêu ở **bất kỳ** scope nào (`approval` chưa thực thi) → từ chối + audit deny; actor trong tham số bị bỏ qua, dùng actor của kết nối | `cargo test -p emza-settings` | NOT RUN | Security |
| SET-16 | R2-22 | A | `next_request`: request đang mở giữ snapshot khi giá trị đổi; request mới thấy giá trị mới; `instant` thấy ngay (cùng khuôn P13) | test service | NOT RUN | Dev-5 |
| SET-17 | R2-22 | P | `apply_mode` chưa hỗ trợ (`session_restart`, `app_restart`, `approval`) → lưu được nhưng báo `not_applied`, không giả hiệu lực | test service | NOT RUN | Dev-5 |
| SET-18 | R2-22 | P | Hộp thư lệnh đầy → `queue_full` retryable; list vượt trần bị cắt/từ chối | test wiring | NOT RUN | Dev-5 |
| SET-19 | R2-21 | A | Rollback: ghi lại giá trị `before` đọc từ `audit_event` → giá trị cũ khôi phục, version tăng, có dòng audit mới | `cargo test -p emza-storage` | NOT RUN | Dev-5 |

## E. Vault ACL (R2-30…R2-33, M2-07) — Security duyệt
| ID | Task | Loại | Ca kiểm → kỳ vọng | Lệnh / test | Trạng thái | QA sau |
|---|---|---|---|---|---|---|
| VAU-01 | R2-31 | A | Không có grant → từ chối mọi hành động (default deny) | `default_deny_without_grant` | NOT RUN | Security |
| VAU-02 | R2-31 | A | Deny thắng allow khi cùng đối tượng | `deny_beats_allow` | NOT RUN | Security |
| VAU-03 | R2-31 | P | Thu hồi grant giữa hai hành động → hành động kế bị từ chối (không cache) | `revoke_applies_to_next_action` | NOT RUN | Security |
| VAU-04 | R2-31 | P | Lớp chính sách chưa triển khai (bot/node/tool) → từ chối, không mặc định cho phép | `unknown_layer_fails_closed` | NOT RUN | Security |
| VAU-05 | R2-31 | P | `update` với `version` cũ → xung đột, không ghi đè | `stale_version_update_is_conflict` | NOT RUN | Dev-5 |
| VAU-06 | R2-31 | P | `Principal` do composition root dựng: tài liệu + test ghi rõ, API gateway không nhận actor từ chuỗi tự do trong tham số hành động; (không ép được ở mức kiểu, nối uid của peer thuộc M6-04) | test API | NOT RUN | Security |
| VAU-07 | R2-32 | P | Ghi `vault_doc` trỏ `project_id` của vault khác → bị chặn bởi khóa ngoại kép | `fts_rejects_cross_vault_reference` | NOT RUN | Security |
| VAU-08 | R2-32 | P | `thread_id` mà không có `project_id` → CHECK từ chối | test schema | NOT RUN | Dev-5 |
| VAU-09 | R2-32 | A | Tìm kiếm từ scope vault A không trả dòng vault B; từ khóa chung chỉ ra dòng của A | `fts_scope_no_cross_vault_leak` | NOT RUN | Security |
| VAU-10 | R2-32 | P | Truy vấn có cú pháp FTS5 (`vault_id:vB`, `OR`, `NEAR`, `*`, dấu nháy, `"`, `-`, `^`) → bị escape, không ra dòng vault khác (7 ca của P14 + ca mới) | `fts_query_is_escaped` | NOT RUN | Security |
| VAU-11 | R2-32 | P | Truy vấn dài vượt trần / kết quả vượt trần → từ chối hoặc cắt; phân trang `(created_ms,id)` ổn định | test | NOT RUN | Dev-5 |
| VAU-12 | R2-32 | A | Mỗi allow/deny ghi `audit_event` không chứa nội dung tài liệu | test | NOT RUN | Security |
| SEC-V-01 | R2-33 | P | Gateway: `read` tài liệu vault B bằng principal chỉ có quyền vault A → deny | `cargo test -p emza-tests-harness --test vault_security` | NOT RUN | Security |
| SEC-V-02 | R2-33 | P | Gateway: `list` / `search` / `update` chéo vault, chéo project, chéo thread → deny hoặc rỗng | như trên | NOT RUN | Security |
| SEC-V-03 | R2-33 | P | Tiến trình mock (plugin) không được *cấp* đường dẫn/handle DB (env/argv không chứa). Đọc trực tiếp file DB từ tiến trình cùng uid **không** chặn được khi chưa có sandbox: ghi **Unknown / rủi ro còn lại**, không đánh PASS | như trên | NOT RUN | Security |
| SEC-V-04 | R2-33 | P | xtask `check-architecture`: `plugin-host`/`packages/*` → `storage`/`vault` bị từ chối (`--inject providers-mock:storage`, `plugin-host:vault` exit 1) | `cargo xtask check-architecture --inject …` | NOT RUN | Security |
| SEC-V-05 | R2-33 | P | Log daemon/gateway không chứa nội dung tài liệu hay từ khóa tìm kiếm | quét log | NOT RUN | Security |
| SEC-V-06 | R2-33 | P | Gateway chỉ nhận `Principal` từ composition root; ca thử gọi với principal không có grant → deny. (Giả mạo qua wire: N/A vì vault không ra wire ở M2; ca tương ứng của settings/package ở SET-15, PKG-21) | test | NOT RUN | Security |
| SEC-V-07 | R2-33 | P | Hai kết nối đồng thời update cùng tài liệu → một thắng, một xung đột | test | NOT RUN | Dev-5 |
| SEC-V-08 | R2-33 | P | DB hỏng/đầy khi ghi tài liệu → lỗi an toàn, FTS và bảng gốc không lệch nhau | test | NOT RUN | Dev-5 |
| SEC-V-09 | R2-33 | A | Tiếng Việt có dấu: ghi nhận hành vi tìm kiếm (có/không khớp không dấu), **không** tuyên bố hỗ trợ | test ghi nhận | NOT RUN | Security |
| SEC-V-10 | R2-33 | P | Xóa/ẩn quyền xem vault không làm rò tồn tại (lỗi `not_found` như nhau cho "không tồn tại" và "không được xem") | test | NOT RUN | Security |
| SEC-V-11 | R2-33 | P | Audit không bị sửa/xóa bởi gateway (không có đường ghi ngoài `append`) | test | NOT RUN | Security |
| SEC-V-12 | R2-33 | P | Snippet/xếp hạng FTS không làm lộ nội dung ngoài quyền | test | NOT RUN | Security |

## F. Package registry (R2-40…R2-45, M2-08)
| ID | Task | Loại | Ca kiểm → kỳ vọng | Lệnh / test | Trạng thái | QA sau |
|---|---|---|---|---|---|---|
| PKG-01 | R2-41 | A | Manifest hợp lệ → parse đủ trường | `cargo test -p emza-plugin-host` | NOT RUN | Dev-5 |
| PKG-02 | R2-41 | P | TOML hỏng, thiếu trường, id/SemVer/khoảng sdk sai, `channels` rỗng → lỗi có mã ổn định | `manifest_empty_channels_refused` và các ca khác | NOT RUN | Dev-5 |
| PKG-03 | R2-41 | P | `type` lạ → `type_unsupported` | `manifest_unknown_type_is_unsupported` | NOT RUN | Dev-5 |
| PKG-04 | R2-41 | P | `entrypoint` tuyệt đối, chứa `..`, rỗng → từ chối | `manifest_rejects_path_escape` | NOT RUN | Security |
| PKG-05 | R2-41 | P | Manifest > 64 KiB → từ chối | `manifest_size_capped` | NOT RUN | Security |
| PKG-06 | R2-41 | A | Khóa lạ → bỏ qua kèm cảnh báo trong kết quả | test | NOT RUN | Dev-5 |
| PKG-07 | R2-42 | P | Chuyển trạng thái không hợp lệ (vd `quarantined → enabled` không qua duyệt) → từ chối | test máy trạng thái | NOT RUN | Dev-5 |
| PKG-08 | R2-42 | P | `version` cũ khi cập nhật trạng thái → `E_STALE_VERSION`; mọi truy vấn có scope | `cargo test -p emza-storage` | NOT RUN | Dev-5 |
| PKG-09 | R2-43 | A | Cài từ thư mục local → có trong registry, **chưa** bật | `cargo test -p emza-plugin-host` | NOT RUN | Dev-5 |
| PKG-10 | R2-43 | P | Thư mục chứa symlink thoát gốc / FIFO / thiết bị → từ chối, không để lại gì | test | NOT RUN | Security |
| PKG-11 | R2-43 | P | File bị sửa sau khi stage (TOCTOU) → hash không khớp, không chạy | test | NOT RUN | Security |
| PKG-12 | R2-43 | P | **Install bị ngắt** (kill giữa staging và rename) → không có gói nhìn thấy/bật được; staging dở được dọn khi khởi động | `install_interrupted_leaves_nothing_visible` | NOT RUN | Dev-5 |
| PKG-13 | R2-43 | P | Quá nhiều file / file quá lớn / lồng quá sâu → từ chối (size bomb) | test | NOT RUN | Security |
| PKG-14 | R2-43 | P | `enable` khi chưa có grant của người dùng → từ chối | test | NOT RUN | Security |
| PKG-15 | R2-43 | P | Cập nhật làm **tăng** capability → `pending_approval`, không tự bật; gói không thể tự duyệt | `update_with_new_capability_needs_approval` | NOT RUN | Security |
| PKG-16 | R2-43 | A | Gỡ gói: chỉ xóa thư mục + dòng của gói (settings giữ: xem PKG-24) | `cargo test -p emza-plugin-host` | NOT RUN | Dev-5 |
| PKG-17 | R2-43 | P | N lần lỗi liên tiếp → `quarantined`, không tự bật lại; bộ đếm lỗi **bền qua restart daemon** | `crash_loop_quarantines_package` | NOT RUN | Dev-5 |
| PKG-18 | R2-44 | A | Daemon chọn provider theo id gói; dev/test chạy như cũ; `scripts/e2e-slice.sh --real` vẫn PASS toàn bộ | lệnh + số PASS ghi lại | NOT RUN | Dev-5 |
| PKG-19 | R2-44 | P | Gói chưa `enabled` / `quarantined` / sai kênh / kênh stable với gói `dev,test` → daemon thoát 78 có lý do, không chạy | `cargo test -p emza-server` | NOT RUN | Security |
| PKG-20 | R2-44 | P | G10: quét `apps/server`, `crates/plugin-host`: không còn so chuỗi `"mock"`/tên provider hardcode ngoài fixture/test | test quét | NOT RUN | Security |
| PKG-21 | R2-44 | P | Wire `package.install{path}` với đường dẫn không đọc được / ngoài quyền → lỗi an toàn (không lộ đường dẫn thật); peer khác uid bị từ chối (sau T08a) | test | NOT RUN | Security |
| PKG-22 | R2-44 | P | Hộp thư lệnh đầy khi cài → `queue_full` retryable, không cài nửa chừng | test | NOT RUN | Dev-5 |
| PKG-23 | R2-44 | A | Khai báo `settings` của gói được chuyển sang registry settings ở composition root | `package_settings_registered_at_composition_root` | NOT RUN | Dev-5 |
| PKG-24 | R2-44 | A | Gỡ gói giữ settings của namespace, đánh dấu mồ côi | `uninstall_keeps_user_settings` | NOT RUN | Dev-5 |
| PKG-25 | R2-44 | P | Kênh `stable`: đường env hiện có (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) vẫn chạy provider không phải mock; gói chỉ cho `dev,test` và `package.install` bị từ chối trên stable; publisher `emza` không cài được qua wire | `cargo test -p emza-server` | NOT RUN | Security |
| SEC-P-01 | R2-45 | P | `entrypoint` path traversal / symlink: không bao giờ chạy tệp ngoài thư mục gói | `cargo test -p emza-tests-harness --test package_security` | NOT RUN | Security |
| SEC-P-02 | R2-45 | P | Sửa file gói trên đĩa sau khi cài → lần chạy kế từ chối (hash) | như trên | NOT RUN | Security |
| SEC-P-03 | R2-45 | P | Provider gửi `ProviderEvent`/frame bất kỳ → **không** đổi được trạng thái registry, grant hay settings | như trên | NOT RUN | Security |
| SEC-P-04 | R2-45 | P | Env của provider vẫn là allowlist cố định (không có DB path, token) | như trên | NOT RUN | Security |
| SEC-P-05 | R2-45 | P | Provider không được *cấp* đường dẫn/handle DB qua env/argv/hello. Đọc trực tiếp từ tiến trình cùng uid chưa chặn được khi chưa có sandbox: **Unknown / rủi ro còn lại**, không PASS | như trên | NOT RUN | Security |
| SEC-P-06 | R2-45 | P | Manifest cố khai báo `settings` ngoài namespace của gói → từ chối | như trên | NOT RUN | Security |
| SEC-P-07 | R2-45 | P | Hai gói cùng id khác publisher / id gần giống: ghi nhận hành vi (typosquat là M10-01, không tuyên bố) | như trên | NOT RUN | Security |
| SEC-P-08 | R2-45 | P | Gỡ gói đang chạy → tiến trình provider bị dừng và reap, không mồ côi | như trên | NOT RUN | Security |
| SEC-P-09 | R2-45 | P | Cài đồng thời hai gói cùng id → một thắng, một lỗi | như trên | NOT RUN | Dev-5 |
| SEC-P-10 | R2-45 | P | `audit_event` ghi đủ install/enable/disable/update/uninstall/approve (actor, scope, kết quả) và không chứa secret | như trên | NOT RUN | Security |
| SEC-P-11 | R2-45 | P | Đĩa đầy trong lúc stage → lỗi retryable, không để lại thư mục dở | như trên | NOT RUN | Dev-5 |
| SEC-P-12 | R2-45 | P | Manifest lồng/độ sâu bất thường, file TOML rất lớn số khóa → không tốn bộ nhớ không giới hạn | như trên | NOT RUN | Security |

## G. CI (R2-50…R2-53, M2-01b)
| ID | Task | Loại | Ca kiểm → kỳ vọng | Lệnh / test | Trạng thái | QA sau |
|---|---|---|---|---|---|---|
| CI-01 | R2-50 | A | Mỗi gate của `ci-local.sh` có dòng tương ứng trong workflow; xóa một dòng → script fail; YAML parse được offline (nếu không có công cụ thì ghi Unknown) | `scripts/check-ci-parity.sh` | NOT RUN | DevOps |
| CI-02 | R2-50 | P | Workflow không có secret, không `pull_request_target`, `permissions: contents: read`, action ghim SHA đầy đủ | quét tự động | NOT RUN | Security |
| CI-03 | R2-53 | A | Merge chạy `ci-local`; log lưu kèm hash commit merge | log | NOT RUN | DevOps |
| CI-04 | R2-53 | P | `ci-local` fail (ép bằng biến môi trường) → merge bị chặn; merge fast-forward và merge-có-xung-đột-rồi-`git commit` không lọt (cấu hình `merge.ff=false` + kiểm ở `pre-push`); `--no-verify` bị ghi nhận | log | NOT RUN | DevOps |
| CI-05 | R2-51 | A | Package không phụ thuộc Rune: `cargo check/test` trong container Linux → kết quả từng package | log | NOT RUN (cần cho phép tải image) | Dev-5 |
| CI-06 | R2-51 | P | Điểm khác macOS/Linux (uid peer, `flock`, `process_group`) → mỗi điểm có kết quả hoặc ghi Unknown | log | NOT RUN | Dev-5 |
| CI-07 | R2-52 | P | Job `macos-ui` và `linux-headless` chạy xanh trên commit sạch; commit chèn lỗi bị chặn merge trên remote | log do owner cung cấp | **BLOCKED-USER** | DevOps |

## H. Exit gate (R2-60, R2-61)
Mỗi dòng G dưới đây được đánh dấu PASS chỉ khi **toàn bộ** ca liên kết PASS với evidence. File test của harness nằm ở `tests/{recovery,contract,security,queue}/`; Cargo không tự nhận thư mục con nên `tests/Cargo.toml` phải khai báo `[[test]] name path` cho từng target (`vault_security`, `package_security`, …).
| Gate | Ca tự động (harness) | Ca phá bắt buộc | Evidence | Trạng thái |
|---|---|---|---|---|
| G1 Restart | `tests/recovery/restart_*` (daemon kill -9 ở 5 pha, SIGTERM, wedge 70, hết hạn health), SUP-05/06/09/09b/17, HLT-09, REC-01, T05-F01 | Restart giữa lúc ghi event; DB hỏng sau crash; quyền sai (SUP-03); hàng đợi đầy khi restart; **REC-01: run `lost` khi client resume không chờ mãi** (T16c chỉ đổi `run.state`, còn `pump` chỉ gỡ sub khi gặp event kết thúc: cần xác nhận với làn backend); provider có cháu = PARTIAL, mang sang gate M3 (SUP-09b) | log + exit code + `leftover=0` | NOT RUN |
| G2 Replay | `tests/contract/replay_*`: `since_seq` loại trừ, gapless từ 1, tương lai bị từ chối, trang ≤ 256, replay byte-giống sau mỗi vòng restart | Event hỏng trong DB → lỗi `replay_unavailable` (không panic), cursor quá lớn, trang vượt trần | như trên | NOT RUN |
| G3 Migration | MIG-01…MIG-10 trên chuỗi v1→vN | Ngắt giữa bước (MIG-06), DB hỏng (MIG-07), đĩa đầy (MIG-08), DB mới hơn (MIG-05) | như trên | NOT RUN |
| G4 Runtime độc lập UI | `tests/contract/ui_independence`: đóng client giữa run → run tiếp tục và hoàn tất; `cargo tree -p emza-server` không có `rune`/`emza-desktop`/`emza-design-system`; xtask F5 | Client bị kill -9 giữa run; kết nối tràn 64 | như trên | NOT RUN |
| G5 Query có scope và có trần | `tests/security/scope_inventory`: mỗi phương thức repository/gateway (thread, message, run, event, audit, settings, vault, package) có ca hai-scope không lẫn và có trần (BND-01…06); `MATCH` chỉ xuất hiện ở storage (quét mã nguồn) | Gọi không scope; scope giả; cross-vault/thread/project; `list_local_threads(None)`; `record_run_state`/`append_run_event` khóa theo run | như trên | NOT RUN (hiện **một phần**) |
| G6 Hàng đợi có giới hạn | Q-01…Q-15 dưới đây | Tràn mỗi hàng đợi | như trên | NOT RUN |
| G7 Tính năng run 2 | SUP-*, SET-*, VAU-*, SEC-V-*, PKG-*, SEC-P-* | xem từng mục | như trên | NOT RUN |
| G8 Gate kỹ thuật | `ci-local` exit 0; crate không còn skeleton rỗng (`tests/src_placeholder.txt` được xử lý); CI ngoài máy | — | log | NOT RUN · CI ngoài máy **BLOCKED-USER** |
| G9 Bảo mật | Duyệt của Security (R2-30, R2-33, R2-45); `secret-scan` exit 0; quét log | Không finding Major mở chạm tính năng | review.md | NOT RUN |
| G10 Không hardcode | PKG-20 + quét `apps/server`/`crates/*` | — | log | NOT RUN |
| G0 Điều kiện vào/đóng (**chưa đạt thì M2 BLOCKED**, không PASS có điều kiện) | M1 đóng; ADR-0004/0005/0008/0010/0011/0014/0015 accepted; ADR-0016 xem lại; task run 1 DONE hoặc BLOCKED có lý do | — | biên bản của PO/owner | NOT RUN (ngoài quyền run 2) |

### Q — kiểm kê hàng đợi (đầu vào G6)
| ID | Hàng đợi | Trần | Ca tràn → kỳ vọng | Có sẵn? | Trạng thái |
|---|---|---|---|---|---|
| Q-01 | Kết nối UDS | 64 | Kết nối thứ 65 nhận frame lỗi `internal` retryable rồi bị đóng; kết nối đang có không bị ảnh hưởng (hành vi đã đọc ở `server.rs:149-152`, chưa có ca chạm trần) | một phần (`many_idle_clients_do_not_block_a_new_one`) | NOT RUN |
| Q-02 | Frame JSON-lines | 64 KiB | Quá cỡ → lỗi + đóng; đúng 64 KiB nhận; flood không xuống dòng bị cắt | có | NOT RUN (chạy lại trong harness) |
| Q-03 | Ghi tới client chậm | 5 s | Client không đọc → lỗi ghi và đóng kết nối (đã đọc ở `server.rs:218, 257-258`); daemon không treo, run không dừng | chưa thấy ca | NOT RUN |
| Q-04 | Hộp thư lệnh worker | 64 | Lệnh thứ 65 → `queue_full` retryable; quá 10 s → `timeout` "kết quả có thể chưa rõ" | chưa thấy | NOT RUN |
| Q-05 | Hàng đợi run | 32 | Run thứ 33 → `queue_full` trước khi ghi DB; FIFO | có | NOT RUN (chạy lại) |
| Q-06 | stdout provider | 64 dòng · 64 KiB/dòng | Provider ngập → run thất bại + reap | có | NOT RUN (chạy lại) |
| Q-07 | Lệnh gửi provider | 1 · 64 KiB | Quá cỡ/provider không đọc → `invalid_input`/reap | có | NOT RUN (chạy lại) |
| Q-08 | Trang replay | 256 | Yêu cầu limit lớn hơn → cắt đúng trần | một phần | NOT RUN |
| Q-09 | Danh sách thread | 256 | Group lớn hơn → `invalid_request` "chọn group nhỏ hơn" (đã đọc ở `worker.rs:136-141`) | chưa thấy ca | NOT RUN |
| Q-10 | Settings/vault/package/audit list | cấu hình (PROVISIONAL) | Vượt trần → cắt hoặc từ chối, có con trỏ trang | mới | NOT RUN |
| Q-11 | Staging gói (file/độ sâu/kích thước) | cấu hình | Vượt trần → từ chối, không để lại dở | mới | NOT RUN |
| Q-12 | Hàng đợi restart supervisor | 1 + breaker | Vượt ngưỡng crash → `crash_loop`, không spawn thêm | mới | NOT RUN |
| Q-13 | Phần còn lại phát hiện khi triển khai | — | Thêm dòng khi gặp; không để hàng đợi nào ngoài bảng | — | NOT RUN |
| Q-14 | `subs` mỗi kết nối | trần mới (PROVISIONAL) | Vượt trần → lỗi rõ; sub run đã kết thúc bị gỡ; `queue_full` lúc `pump` báo client | không (hiện không trần) | NOT RUN |
| Q-15 | Truy vấn đọc `list_threads`/`replay_run_events`/`list_messages` | trần mới | Không `LIMIT -1`; trang + con trỏ | không (hiện không trần) | NOT RUN |

## I. Bảo mật tổng hợp (chặn)
| Mục | Kiểm | Trạng thái |
|---|---|---|
| Secret | `scripts/secret-scan.sh` exit 0; canary secret không xuất hiện trong DB, audit, log, health | NOT RUN |
| Quyền file | DB 0600 trong thư mục 0700 (đã có); thư mục staging gói 0700; socket 0600 | NOT RUN |
| Egress | Run 2 không mở mạng, không chạy CLI thật (ngoại trừ `cargo deny` fetch RustSec và `cargo fetch` có chủ đích) | NOT RUN |
| Principal | Không nhận actor từ tham số caller; chỉ từ kết nối đã xác thực (cần T08a) | NOT RUN |
| Không hardcode | G10 | NOT RUN |
| Finding Major mở chạm tính năng | Không còn (ADR-0016 #4) | NOT RUN |
