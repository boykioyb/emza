# M2 — Platform foundation, run 2: phần exit gate còn thiếu — plan

**Kết luận:** run 2 lấp 5 mục run 1 để ngoài (M2-05, M2-06, M2-07, M2-08, M2-01b) và chấm exit gate M2 bằng một bộ harness. Đề xuất 27 task, 5 chuỗi chạy song song (supervisor, settings, vault, registry, CI) và hai task chấm gate ở cuối. Run 2 chỉ làm phần kỹ thuật của exit gate; G0 (M1 đóng, 7 ADR accepted) nằm ngoài quyền run 2 và hiện **chưa đạt**, nên cho tới khi owner đóng G0, M2 ở trạng thái **BLOCKED** dù mọi task run 2 xong. Khi G0 đạt, kết quả tốt nhất là **PASS có điều kiện** (bước tạo remote và runner CI là BLOCKED-USER). Vault ACL cần Security duyệt trước khi viết code. Bản này đã qua một lượt review độc lập (xem `review.md` mục 2).

Trạng thái: **APPROVED (owner 2026-12-03, "hoàn thiện m2 + m3"), chạy theo [ADR-0028](../../../../adr/ADR-0028-features-first-then-tests.md): code trước, test dồn về cuối.** Sổ cấp số migration ở mục 6.2 đã cũ (v3 đến v5 đã dùng); số đúng ở ADR-0028 mục 7. Q2 đến Q15 lấy mặc định ở mục 12.
Owner: PO, TL: TL. Lập: 2026-12-02, trên baseline `d99be2c` (nhánh `m2/run1-baseline`).
Cơ sở: [ADR-0016](../../../../adr/ADR-0016-delivery-priority-exception-ui-slice.md), mục "Việc còn lại của M2" §4–5 trong [plan run 1](../plan.md), `docs/delivery/milestones.md` (M2), `docs/delivery/backlog.md` (M2-01b, M2-05…08), file quyết định của session cha (Lô 3 và mục T16c).

## 1. Mục tiêu
Sau run 2, daemon `emza-server` chạy dưới một supervisor, có settings, vault, package registry thật và một bộ test chấm exit gate, **không cần UI** và **không cần provider thật**:

```
emza-supervisor ──spawn/health/restart──► emza-server (daemon)
   (client + protocol)                      ├─ settings (crates/settings, pure) ─ SettingsRepository ─┐
                                            ├─ vault   (crates/vault, ACL + gateway) ─ VaultRepository ┤ storage (SQLite)
                                            ├─ plugin-host: package registry (emza.toml, lifecycle) ───┘   migration v3…v7
                                            └─ runtime + plugin-host ── stdio SDK ──► provider package (mock, đăng ký qua registry)
tests/ (emza-tests-harness): recovery · contract · security · queue-bounds  ──► chấm G1…G10
```

Run 2 **không** thay lát cắt UI của run 1. Làn UI (`m2/ui`) và làn backend (T16c, T05-F01, T08a, T02-F02, T03-F01) chạy riêng; run 2 chỉ bắt đầu những task đụng vùng chung sau khi làn backend merge (mục 6).

## 2. Phạm vi, non-goals, constraint
**Trong:**
- M2-05: `apps/supervisor`, hợp đồng health, chính sách restart theo mã thoát.
- M2-06: `crates/settings` (registry + resolver thuần theo ADR-0011), lưu trữ, lệnh wire.
- M2-07: `crates/vault` (mô hình scope + ACL + gateway trong tiến trình), lưu trữ có FTS5 theo scope. Chưa mở ra wire.
- M2-08: manifest `emza.toml` v1, registry (cài từ thư mục local, bật/tắt/gỡ, grant, pin), daemon chọn provider qua registry.
- M2-01b: workflow CI viết sẵn nhưng chưa bật, khả thi Linux headless, gate tạm ở máy local.
- Chấm exit gate: harness recovery/contract/security/queue-bounds, bảng chấm G0…G10.
- Phần nền dùng chung: ADR quy ước schema, `schema_step`, bảng `audit_event` append-only, đặt trần cho truy vấn và subscription chưa có trần.

**Non-goals:**
- Không viết code trong lượt lập kế hoạch này; không sửa file ngoài `docs/delivery/runs/M2/run2/` và một dòng trỏ trong `plan.md` của run 1.
- Không UI cho settings/health/package (làn UI; run 2 chỉ chốt hợp đồng dữ liệu). Không `apps/cli` (câu hỏi Q9).
- Không tạo remote, tài khoản, runner hay dịch vụ nào (BLOCKED-USER, mục 5.6).
- Không provider thật, không account (M3). Không mở mạng, không chạy CLI thật.
- Không MCP gateway, không bot/team/membership, "assigned" của package (M4/M6). Không vault qua wire cho bot (M6-04).
- Không chữ ký gói và marketplace (M10-01), không import archive (zip slip chưa có bề mặt), không launchd plist/đóng gói (M8), không self-update (M11-03).
- Không mã hóa DB at-rest (ADR-0010 mặc định A), không PostgreSQL, không sync, không backup đầy đủ (M7-05).
- Không tuyên bố sandbox, quota, hard cap hay resume. Điều chưa kiểm ghi `Unknown` (mục 13).

**Constraint:**
- `CLAUDE.md`: không hardcode provider/model/role/skill/integration; plugin không truy cập DB; không credential thật trong fixture/log; unknown phải hiện rõ.
- ADR-0014/0015: modular monolith, `domain` thuần, `application` chỉ phụ thuộc `domain`, capability crate không phụ thuộc nhau (F1–F11 của `dependency-graph.md`); `apps/supervisor` chỉ được phụ thuộc `client protocol telemetry`.
- ADR-0016 #4: finding Major bảo mật chạm tính năng thì tính năng đó tắt. #5: crate nào tới exit M2 chưa có task lấp đầy thì xóa.
- Gate chặn mỗi task: `scripts/ci-local.sh` exit 0 cộng test cho acceptance riêng. Mọi task mở mạng/chạy lệnh/đụng credential phải qua Security.
- Migration của run 2 bắt đầu từ **v3** (T16c của làn backend lấy v2, mục 6.2).
- Commit theo danh tính git của repo, không trailer `Co-Authored-By`, không "Generated with".

## 3. Điểm xuất phát (đã đọc code ở baseline, chưa chạy lại)
| Hạng mục | Hiện trạng ở `d99be2c` | Nguồn |
|---|---|---|
| Daemon | Một thread `emza-daemon` sở hữu SQLite và **một** provider spawn lúc khởi động; hàng đợi lệnh 64, hàng đợi run 32. Không có respawn provider. | `apps/server/src/wiring.rs`, `wiring/worker.rs` |
| Trạng thái hỏng của daemon | **Provider crash không đặt `admission_error`:** `PluginHost::next` trả `Failed`, `RunService::stage_failure` trả `Ok`, và lần `send` kế tiếp cũng lỗi `exited` được `stage_failure` nuốt; kết quả là daemon vẫn nhận run, mọi run fail ngay, không ai respawn provider. `admission_error` chỉ được đặt khi `advance()` trả `Err` không retry hoặc 3 lần liên tiếp: `invalid_provider_event` (provider gửi sai một event), lỗi storage, lỗi bất biến. Khi nó được đặt, vòng worker thôi gọi `advance` và `run.interrupt` bị từ chối, nhưng `Wiring::start` **không kiểm** nên `run.start` vẫn được nhận và nằm ở `Queued` mãi. Daemon vẫn sống, socket vẫn nhận kết nối. | `crates/runtime/src/service.rs:268-280, 355-392, 465-471`, `crates/plugin-host/src/lib.rs:190, 222-226`, `apps/server/src/wiring/worker.rs:52-67`, `wiring.rs:216-232` |
| Mã thoát daemon | 0 / 64 / 69 / 70 / 73 / 75 / 78 (README). **Mã 70 hiện mang nhiều nghĩa:** `backend()` trả 70 cho mọi lỗi lúc khởi tạo khác `provider_failed`, gồm không mở được DB, `E_SCHEMA_NEWER`, DB hỏng, thiếu bước migration; accept loop lỗi cũng là 70. ADR-0004 (đề xuất 2) xếp "state cục bộ hỏng" vào 78 (không restart) và 70 là "invariant vỡ" (restart). Bảng mã thoát của node mới **proposed**, chưa áp cho daemon. T16c có thể thêm mã mới cho "khóa DB bị giữ". | `apps/server/src/main.rs`, `wiring/worker.rs:285-297`, ADR-0004 |
| Khôi phục khi khởi động | Chưa có quét run dở dang → `lost` (T16c). Chưa có khóa DB độc quyền (T16c). DB được mở và migrate **trước** `bind` (`main.rs:76` so với `:83`): trong lúc migration chưa có socket nào để trả health. | `main.rs`, session cha mục T16c #2 |
| Migration | `PRAGMA user_version` số nguyên, `migrate_to` cần bước liên tiếp, v1 = `grp thread message run run_event`; có test cài mới, rollback về 0, DB mới hơn bị từ chối. | `crates/storage/src/migrations.rs`, `tests/store.rs` |
| Lệch chuẩn | `persistence.md` quy định SQLx, tên migration theo timestamp, bảng số nhiều, `created_at` + `version`. v1 thực tế: rusqlite, `user_version`, bảng số ít, `created_ms`, không có `version`. | so `persistence.md` với `migrations.rs` |
| Vault/project | Schema chưa có `vault_id` hay `project`; `grp`/`thread` chưa thuộc vault nào. | `migrations.rs` |
| Truy vấn và đăng ký | `list_threads` và `replay_run_events` truyền `LIMIT -1`; `list_messages` không có `LIMIT`; `list_local_threads(None)` liệt kê mọi group; `record_run_state`/`append_run_event` chỉ khóa theo run, không theo thread; `subs` của mỗi kết nối không có trần, subscribe vào run đã kết thúc với `since_seq = last` thì không bao giờ bị gỡ và bị poll mỗi 10 ms, `queue_full` lúc `pump` hủy sub. Trái `persistence.md` ("No unbounded SELECT") ở những chỗ này. | `crates/storage/src/lib.rs`, `crates/application/src/ports.rs:88-94`, `crates/transport/src/server.rs:223-410` |
| Provider | Cấu hình bằng env (`EMZA_PROVIDER`, `EMZA_PROVIDER_PROGRAM`, `EMZA_PROVIDER_ARGS`); "mock chỉ ở dev/test" kiểm bằng so chuỗi `provider == "mock"`. Chưa có manifest. | `wiring.rs:35-130` |
| Plugin-host | Spawn với env allowlist, hello + kiểm version SDK, kill + wait khi drop; chỉ kill pid, không kill nhóm tiến trình (T05-F01). | `crates/plugin-host/src/lib.rs` |
| Transport | UDS, socket 0600 trong thư mục 0700, frame 64 KiB, tối đa 64 kết nối. Chưa kiểm uid của peer (T08a "Chưa đạt"). | `crates/transport/src/server.rs` |
| Settings / vault / package | Chưa có crate `settings`, `vault`, `security`; chưa có `apps/supervisor`, `apps/cli`. | `Cargo.toml` |
| POC dùng lại | P13 (manifest `emza.toml`, settings `apply_mode`, grant theo cài đặt, quarantine: PASS); P14 (vault/FTS5 theo scope, backup: PASS); P11 (mã thoát node, `PartialEq`: proposed). Theo ADR-0015 #3 chỉ chép có chọn lọc, không import. | `docs/poc/results/{P13,P14}.md` |
| CI | `scripts/ci-local.sh` (macOS, offline mặc định), hook `pre-push`. Không có `.github/`, không có remote. | `scripts/`, `git remote -v` rỗng |

## 4. Nguyên tắc chọn phương án
1. Mỗi task chạy trên đường đã có test của run 1 (UDS, SQLite, plugin-host stdio); không thêm giao thức mới khi một lệnh additive đủ.
2. Bề mặt tấn công nhỏ nhất đủ chấm gate: vault chỉ ở trong tiến trình, không mở lệnh wire; registry chỉ cài từ thư mục local.
3. Một đường khôi phục duy nhất (khởi động lại daemon + quét `lost` + replay), thay vì hai đường (respawn provider trong tiến trình + khởi động lại).
4. Mọi con số ngưỡng (backoff, số lần crash, kích thước trang) là PROVISIONAL, đặt trong config có test, chưa phải cam kết.
5. Chuẩn nào lệch code thật thì chốt bằng ADR, không chọn ngầm (mục 5.0).

## 5. Phương án và trade-off từng mục

### 5.0 Nền dùng chung (R2-01, R2-02)
**Quy ước schema** (ADR-0018 cũng chốt: bảng `schema_step` để kiểm tên bước migration, một kết nối ghi duy nhất cho mọi port mới, ánh xạ `SQLITE_FULL`; ADR-0019 là hợp đồng mã thoát/vòng đời daemon ở R2-10; ADR-0020 vault; ADR-0021 registry).
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Giữ rusqlite + `user_version` + bảng số ít + `*_ms`; ADR ghi ngoại lệ so với `persistence.md`; bảng có thể sửa thêm cột `version` (CAS) | Khớp code v1 và T16c; không viết lại storage; migration 1 file/bước | Lệch chuẩn đã ghi; PostgreSQL adapter (ADR-0005 `.remote`) phải map lại tên |
| B | Làm theo `persistence.md` cho bảng mới (số nhiều, `created_at`) | Đúng chuẩn | Hai kiểu tên trong một DB; query lẫn lộn |
| C | Migrate v1 sang chuẩn trước | Đồng nhất | Phá migration đã phát hành, đụng làn backend |

**Đề xuất: A**, kèm ADR-0018 (số đề xuất, kiểm số trống khi tạo). Cột `version` bắt buộc cho aggregate có thể sửa (setting, vault_doc, package state). Test không hardcode số migration, đọc `SCHEMA_VERSION`.

**Bảng audit.** `security.md` và `vault-learning.md` yêu cầu "ACL … audit", settings cần "audit/rollback", registry cần ghi cấp quyền. M4-03a mới là gate chống tự duyệt. Đề xuất kéo bảng `audit_event` tối thiểu (append-only bằng trigger `RAISE(ABORT)` trên UPDATE/DELETE) lên migration v3 để ba mục dùng chung, thay vì ba bảng log riêng. Trigger SQLite chỉ là rào chắn mức tiến trình, **không** chống được kẻ giữ handle DB (đã bị F7 chặn); M4-03a vẫn phải kiểm bằng TC-T09-01a. Nếu owner không muốn kéo lên (Q11), bỏ R2-02 và settings lưu giá trị cũ trong bảng của chính nó.

### 5.1 M2-05 — Supervisor
**Hai việc tách bạch:** (a) daemon tự báo trạng thái và thoát đúng lúc; (b) tiến trình ngoài giữ vòng đời.

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Chỉ dùng launchd/systemd (`KeepAlive`, `Restart=`) | Không code thêm | launchd chỉ phân biệt thoát 0 với khác 0 (ADR-0004, `man launchd.plist` macOS 27.0); không đếm crash-loop; không health; không dùng được trên dev; trạng thái hỏng không bị phát hiện |
| B | `apps/supervisor` (crate `emza-supervisor`, đã có trong graph) làm tiến trình cha của daemon; launchd/systemd (M8) chỉ giữ supervisor sống | Áp bảng mã thoát, backoff, breaker; health qua `emza-client`; test tất định được | Thêm một binary; cha chết thì con mồ côi (cơ chế ở dưới) |
| C | Daemon tự giám sát chính nó (watchdog thread) | Một process | Treo toàn process không tự thấy; vi phạm "supervisor owns restart/update" (`system.md`) |

**Đề xuất: B**, kèm các việc trong daemon (R2-10, R2-11):
- **Health không đi qua inbox.** Lệnh `system.health` (additive) đọc atomics do vòng worker cập nhật mỗi lượt: `phase`, `admitting`, `provider: up|down|unknown`, `queue_depth/capacity`, `last_tick_age_ms`, `schema_version`, `uptime_ms`. Nếu đi qua hộp thư lệnh (CALL_TIMEOUT 10 s) thì không phân biệt được "bận" với "treo". Không trả đường dẫn, env hay nội dung run. `Backend::health` **không có cài đặt mặc định**: mọi backend (kể cả `MemoryBackend`) phải cài tường minh, vì một mặc định `starting` sẽ khiến supervisor giết một backend khỏe.
- **Ngưỡng "treo" có sàn.** Worker có thể bị chặn hợp lệ tới 30 s trong `send` của plugin-host (idle/write timeout) cộng `busy_timeout` 5 s của SQLite, nên K × khoảng poll phải lớn hơn khoảng 35 s (PROVISIONAL, đo lại). Health dùng chung socket với giới hạn 64 kết nối: một client cùng uid chiếm đủ 64 kết nối sẽ khiến supervisor tưởng daemon treo. R2-10 phải chọn: chừa sẵn một slot cho health, hoặc socket health riêng (ADR-0019).
- **Định nghĩa trạng thái hỏng cho đúng cơ chế đã đọc ở mục 3:**
  - *Lỗi do provider* (crash, timeout, `invalid_provider_event`, auth, quota) thì **fail run, không thoát daemon**; daemon đếm lỗi liên tiếp, và khi provider đã chết thì health báo `provider=down` (cần accessor `is_alive` ở `PluginHost` và một phương thức trên port provider, nên R2-11 phải mở rộng sang `crates/runtime`, `crates/plugin-host`, `crates/application/src/provider.rs`; thuộc vùng làn backend, nên làm sau `BE`).
  - *Lỗi storage/bất biến* (`admission_error` do lỗi không phải của provider) thì flush, ghi log (chỉ mã), `phase=draining`, thoát **70**.
  - `provider=down` kéo dài quá một hạn thì supervisor restart daemon (cùng đường khôi phục: khởi động lại + quét `lost` + replay); nếu provider hỏng tất định thì breaker `crash_loop` dừng và báo, đúng ý. Cũng sửa lỗ `Wiring::start` không kiểm `admission_error`. Respawn provider trong tiến trình hoãn tới M3 (Q8).
- **Thứ tự khởi động.** Hiện DB được mở và migrate trước `bind`. Muốn trả `phase=starting` lúc migration dài, R2-11 đổi thứ tự: khóa DB (T16c) → `bind` → health `starting` → migrate + spawn provider → `ready`. Việc này chạm đúng vùng T16c #2 (khóa DB, thứ tự khởi động) nên phối hợp với làn backend; nếu không đổi, supervisor phải chịu "connection refused" trong hạn `starting` riêng và bỏ ca health ở pha migration.
- **Hợp đồng mã thoát bằng ADR-0019** (số đề xuất): tách mã khởi tạo storage khỏi 70. Đề xuất: lỗi không mở được DB do quyền/đường dẫn → 73; DB mới hơn, DB hỏng, thiếu bước migration → 78 (không restart, vì restart không sửa được); 70 chỉ cho bất biến vỡ, accept loop lỗi, wedge; đĩa đầy (`SQLITE_FULL`) hiện thành `E_STORAGE` không retry nên cũng thành wedge và vòng restart: R2-01 ánh xạ thành lỗi retryable riêng và supervisor không restart vì đĩa đầy (restart không giúp). Mã 75 trong `sysexits.h` là `EX_TEMPFAIL`; bảng dùng nó cho "instance khác đang chạy, không restart" nên ADR-0019 ghi rõ lệch so với ADR-0004.

**Chính sách restart theo mã thoát (đề xuất, TL chốt qua ADR-0019, Q7):**
| Mã | Nguồn sinh ra | Supervisor |
|---|---|---|
| 0 | Dừng sạch (SIGTERM/INT/HUP) | Không restart |
| 64, 69, 78 | Sai tham số, thiếu HOME, config sai; sau ADR-0019: DB mới hơn/hỏng/thiếu bước migration | Không restart, báo lỗi |
| 73 | Không tạo/mở được socket hoặc DB riêng tư (quyền, đường dẫn) | Không restart, báo lỗi |
| 75 | Daemon khác đang chạy (và mã "khóa DB bị giữ" nếu T16c dùng mã riêng) | Không restart, không giết; báo "instance khác" |
| 70, 101, chết do tín hiệu (SIGKILL/SIGSEGV/SIGABRT) | Bất biến vỡ, accept loop lỗi, wedge storage, panic, crash | Restart có backoff + jitter; đếm crash-loop; vượt ngưỡng thì dừng ở `crash_loop` |
| Health quá hạn K lần (sàn > 35 s) hoặc `provider=down` quá hạn | Treo / provider chết | SIGTERM, chờ có hạn, SIGKILL nhóm tiến trình, restart như crash |
| Đĩa đầy | `E_STORAGE` retryable riêng | Không restart; báo `degraded` |

**Dọn tiến trình con và daemon mồ côi (chưa có cơ chế đã kiểm chứng, đây là điểm mở):**
- Cách sửa T05-F01 đã chốt ở run 1 (`review.md`) là đặt provider vào **nhóm tiến trình riêng** (`process_group(0)`). Hệ quả: `killpg` nhắm nhóm của daemon **không** chạm tới provider hay tiến trình cháu của nó khi daemon bị SIGKILL. Với mock, provider thoát khi stdin EOF nên ca "không mồ côi" sẽ PASS dù không chứng minh được gì cho provider thật ở M3.
- Hướng đề xuất (ADR-0019, Q7): (1) supervisor → daemon: ống "lifeline" kế thừa tạo bằng `std::io::pipe` (ổn định từ Rust 1.87.0, trả `(PipeReader, PipeWriter)`, không cần crate mới, chạy cả macOS và Linux): supervisor giữ đầu ghi, daemon (mã của ta) có một thread chặn đọc đầu đọc và dừng sạch khi EOF; ứng viên thay thế chỉ macOS là kqueue qua feature `event` của `nix` 0.28.0 (feature tồn tại; **chưa đọc API**, và sẽ phải thêm feature vào pin `nix`). macOS không có `PDEATHSIG`. **Cả hai chưa kiểm hành vi thật**; (2) daemon → provider: daemon tự `killpg` nhóm provider khi dừng (T05-F01); (3) daemon bị SIGKILL cùng provider thật có cháu: **chưa có cách đã kiểm**, ghi PARTIAL/Unknown và để M3 giải (cần định danh nhóm + thời điểm khởi tạo trước khi kill, không kill theo pid cũ).
- Supervisor chỉ kill `Child` do chính nó giữ (`Command::process_group(0)`, ổn định từ Rust 1.64) bằng `killpg` của `nix` 0.28.0 (feature `signal` đã bật, kéo theo `process`). Không nhận nuôi daemon đang chạy từ trước (non-goal): gặp mã 75 chỉ báo.

**Phụ thuộc làn backend:** T16c cung cấp khóa DB độc quyền (flock nhả khi tiến trình chết; std `File::try_lock` ổn định từ Rust 1.89, workspace dùng 1.99.1) và quét `lost`. Supervisor dựa vào cả hai, nên chỉ bắt đầu sau khi T16c merge. Mã thoát khi khóa bị giữ là Unknown cho tới khi T16c chốt. **Cần xác nhận với làn backend:** quét `lost` chỉ đổi `run.state` (T16c #3, không chèn event kết thúc) trong khi `pump` của transport chỉ gỡ sub khi gặp event kết thúc (`server.rs:399-404`): client resume một run `lost` có chờ mãi không? Cần ca test ở T16c hoặc R2-60.

### 5.2 M2-06 — Settings schema
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Registry bằng kiểu Rust (`SettingDecl`) trong `crates/settings`, resolver hàm thuần; giá trị lưu `setting_value` qua port | Đúng ADR-0011 #6; test được không I/O; plugin khai báo bằng manifest, không code | Phải tự viết kiểm kiểu/range |
| B | JSON Schema (crate `jsonschema` 0.64.1) | Plugin/UI dùng chuẩn | Thêm dependency lớn; không biểu diễn `merge`/`apply_mode`/`sensitivity` sẵn; vẫn phải tự viết resolver |
| C | Cấu hình phẳng env/TOML, chưa có registry | Nhanh | Không đạt `plugins-settings.md`, không có effective inspector |

**Đề xuất: A.** Khai báo key: `key` (namespace `<publisher>.<name>.<key>`, ADR-0015 #2), kiểu và ràng buộc (bool, int có range, string có độ dài, enum), `default`, `scopes` cho phép, `owner`, `apply_mode`, `sync`, `sensitivity`, `merge = override | intersect | union_deny`, `lockable`. Resolver trả `{giá trị, scope nguồn, locked, lý do, cách reset}` cho effective inspector. CI chặn key `sensitivity = security|spend` mà khai báo `merge = override` (ADR-0011 hệ quả). Chuỗi ưu tiên `Defaults < User < Vault < Project < TeamInstance < Membership < Thread < Task/Run`, Device là chiều riêng.
- **Property test** cho resolver: miền nhỏ (8 scope × 3 kiểu merge) nên dùng **liệt kê vét cạn** cộng PRNG có seed cố định, không cần thêm crate `proptest`. Chỉ khi cần tập tùy ý cho allowlist thì xin `proptest` 1.12.0 làm dev-dependency (Q12).
- **`apply_mode` trong M2** chỉ thật sự thực thi `instant`, `next_request`, `next_run` (runtime hiện có). `session_restart`, `app_restart`, `approval` được khai báo và lưu nhưng đánh dấu "chưa thực thi" (không giả).
- **Mở rộng quyền ở bất kỳ scope nào cần người duyệt** (ADR-0011 #5). Vì `apply_mode=approval` chưa thực thi trong M2, mọi `set` làm giá trị `intersect`/spend rộng hơn giá trị hiện hành bị **từ chối**, không chỉ ở scope thấp.
- **Secret không lưu.** Key `sensitivity = secret` chỉ nhận tham chiếu, giá trị bị từ chối (`security.md`: secret chỉ theo ref).
- Scope M2 chỉ có thể thật ở User/Thread (đã có `thread`); Vault/Project/Team/Membership/Task nhận và resolve nhưng nguồn dữ liệu thật tới ở M3/M4: ghi rõ trong ADR, test dùng fixture.

### 5.3 M2-07 — Vault ACL (cần Security duyệt)
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **Mô hình ACL thuần + bảng vault mới**, chưa gắn `vault_id` vào `grp`/`thread` | Không đụng `ThreadRepository` và mọi query v1 (vùng làn backend); đủ chấm "scoped queries" cho vault; gắn lại ở M3 khi có `project` | Chưa có liên kết thread↔vault: ADR phải ghi là tạm |
| B | Gắn lại toàn bộ: thêm `vault_id`/`project_id` vào `grp`/`thread`, đổi mọi query | Mô hình đầy đủ ngay | Migration expand đụng toàn bộ storage và wire, trùng làn backend/UI; đòi `project` chưa tồn tại (M3-04) |
| C | Chỉ ghi tài liệu ACL, chưa code | Rẻ | Không đạt "vault ACL" ở exit gate |

**Đề xuất: A**, kèm ADR-0020 và duyệt của Security trước khi viết code (Q5).
- **Phạm vi scope:** `vault_id` bắt buộc; `project_id` và `thread_id` tùy chọn với ràng buộc `thread_id` chỉ khi có `project_id`; khóa ngoại kép để tài liệu không tham chiếu chéo vault (`persistence.md`).
- **ACL:** mặc định từ chối; hành động `read | search | list | create | update | grant`; hiệu lực = giao các lớp có mặt (M2 chỉ có lớp vault→project→thread và grant theo principal; các lớp bot/node/tool ghi "chưa triển khai, từ chối khi chưa biết" để không thể mở rộng quyền); thu hồi có hiệu lực ở hành động kế tiếp (đọc lại grant mỗi lần, không cache); `update` dùng `version` optimistic.
- **Principal M2:** kiểu `Principal` đặt ở `application` (hoặc `domain`) để settings, plugin-host, audit và vault dùng chung, vì đặt trong `crates/vault` thì các capability khác không dùng được (F3). Vault không mở wire nên không có "kết nối" để lấy principal: ràng buộc là **chỉ composition root dựng `Principal`** (người dùng cục bộ, hoặc principal kỹ thuật cho test), ghi trong tài liệu và bằng test; không thể ép ở mức kiểu. Nối với uid của peer (T08a) thuộc lúc vault ra wire (M6-04); các lệnh wire của settings/package (R2-22, R2-44) thì lấy actor từ kết nối, bỏ qua actor trong tham số (`protocol-events.md`). Bot/membership tới ở M4.
- **FTS5:** chỉ `crates/storage` được phát câu `MATCH` (finding P14, ADR-0005). Gateway ghép ngoài: escape từng token thành chuỗi trích dẫn, lọc scope bằng JOIN `rowid` chứ không bằng cột trong biểu thức `MATCH`. Dùng lại 7 truy vấn tấn công cú pháp FTS5 của P14 làm ca bắt buộc. Tokenizer tiếng Việt có dấu: Unknown (P14 chưa thử).
- **Không mở wire.** `vault.*` qua wire/MCP là M6-04. Bề mặt chỉ là API trong tiến trình + test; giảm bề mặt tấn công và tránh đụng `crates/protocol`.
- **Ranh giới thật sự:** ACL không chặn được tiến trình giữ handle DB đã mở. Provider dạng process chạy cùng uid với daemon và file DB 0600 thuộc chính uid đó, nên quyền file **không** chặn được việc đọc trực tiếp nếu đoán được đường dẫn (env allowlist không có `HOME`, nhưng đường dẫn mặc định `~/.emza/emza.sqlite` đoán được). P13 PASS dựa trên WASM, không áp cho process; ADR-0008 #1 yêu cầu process plugin + OS sandbox, mà sandbox còn Unknown (P08). Cách ly vault vì vậy dựa vào gateway + không *cấp* handle/đường dẫn DB cho plugin (ADR-0008 #3, xtask F7); phần "đọc trực tiếp không chặn được khi chưa có sandbox" là rủi ro còn lại ghi rõ trong ADR-0020, không tuyên bố cách ly mạnh hơn.

### 5.4 M2-08 — Package registry (đầy đủ)
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Registry trong `plugin-host` (manifest + vòng đời), trạng thái lưu qua port `PackageRegistry` (adapter ở storage); chỉ cài từ thư mục local | Đúng ADR-0015 #4/#13 và F7 (plugin-host không phụ thuộc storage); P13 đã chứng minh mô hình | `plugin-host` lớn thêm; manifest parse nằm host-side |
| B | Crate `registry` mới | Tách rõ | Vi phạm "không crate rỗng"; thêm node/cạnh graph |
| C | Registry cấu hình phẳng (danh sách đường dẫn trong config) | Rất rẻ | Không có hash, grant, vòng đời, pin: không đạt M6-05 mở rộng |

**Đề xuất: A.**
- **Manifest `emza.toml` v1:** `id` dạng `<publisher>/<name>` (kebab-case), `version` SemVer, `sdk` (khoảng tương thích), `type`, `channels` (kênh được phép; thay cho so chuỗi `"mock"` đang hardcode), `entrypoint` (đường dẫn tương đối, cấm `..`, đường dẫn tuyệt đối, symlink thoát gốc), `capabilities`, `settings` (schema khai báo, namespace theo `id`), `files` + SHA-256, trường `signature` được phân tích nhưng **không kiểm** (M10-01).
- **Settings do gói khai báo:** `plugin-host` chỉ parse khối `settings` của manifest thành struct riêng; chuyển thành khai báo của `crates/settings` và đăng ký vào registry settings do **composition root** (`apps/server`) làm, vì capability crate không được phụ thuộc nhau (F3, ADR-0015 #9).
- **Loại gói M2:** chỉ `provider` chạy được; các loại declarative khác parse xong thì từ chối với mã `type_unsupported` (không giả hỗ trợ).
- **Vòng đời:** `install` (stage vào thư mục băm nội dung, kiểm hash, đổi tên nguyên tử) → `enable/disable` → `uninstall`. "Installed ≠ authorized": cài xong chưa chạy; cần grant capability do người dùng cấp. Cập nhật làm tăng capability thì chuyển `pending_approval`, không tự bật. "Assigned" (gán cho bot/project) là M4, ngoài run 2.
- **Quarantine:** provider lỗi liên tiếp quá ngưỡng thì gói sang `quarantined`, không tự bật lại.
- **Gỡ không xóa dữ liệu người dùng im lặng:** settings của namespace gói được giữ, đánh dấu mồ côi (`plugin-conventions.md`).
- **Daemon chọn provider qua registry (đường chuyển tiếp):** kênh `dev`/`test` chọn provider theo id gói; kênh `stable` **giữ đường env hiện có** (`EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM`) cho tới khi có chữ ký/sandbox (M3/M10), nếu không stable không còn provider nào chạy được (mọi gói M2 đều không ký, mặc định Q6 từ chối trên stable). Cổng "mock chỉ ở dev/test" của ADR-0015 #7 là **cổng build/profile và không được nới**: `channels` của manifest chỉ là điều kiện thứ hai (AND), không thay cổng đó, vì manifest là dữ liệu chưa ký. Publisher `emza` được giữ riêng: chỉ nạp từ thư mục built-in do binary xác định, không cài được qua wire. Đăng ký mock: hash binary do cargo build đổi mỗi lần build nên gói first-party được **seed lúc build/khởi chạy dev** (xtask hoặc script ghi manifest + hash cho thư mục built-in), không qua `package.install`; việc này nằm trong phạm vi R2-44 cùng các script đang đặt `EMZA_PROVIDER=mock`/`EMZA_MOCK_*` (`scripts/e2e-slice.sh`, `dev-desktop.sh`, `daemon-sigterm-check.sh`) và `plugin-host/src/env.rs` (`EMZA_MOCK_SCENARIO` nằm trong allowlist env production). Ánh xạ id gói ↔ `hello.provider` (hiện so với chuỗi cấu hình, `wiring.rs:112`) phải được định nghĩa trong ADR-0021. Việc này đổi `apps/server/src/wiring.rs` (vùng làn backend) nên làm sau khi làn backend merge. Quyết định chuyển tiếp thuộc owner (Q15).
- **Gói process là mã tin cậy ngang người dùng cho tới khi có sandbox** (ADR-0008 #1, P08 Unknown): cài qua wire `package.install` chạm luật "plugin không truy cập DB" và ADR-0016 #4. Ở M2 chỉ cho cài trên kênh `dev`/`test` (hoặc chỉ publisher first-party); `stable` từ chối. Security duyệt (Q6).
- **Cài qua wire:** `package.list | install{path} | enable | disable | uninstall`. Authority là cùng uid của peer; đường dẫn do client chọn chỉ hợp lệ trong mô hình local một người dùng. Mô hình remote (mTLS) phải xét lại ở M5: ghi vào ADR-0021.
- **Chữ ký:** chỉ hash toàn vẹn ở M2 (đúng `security.md`: "signatures integrity not trust"). Gói không chữ ký được phép cài local trên kênh nào là Q6 (Security).

### 5.5 Dependency ngoài mới
Đã tra crates.io API ngày 2026-12-02. Không crate nào được thêm trong lượt lập kế hoạch này. Tất cả phải thêm dòng `allow <crate>: <ai được dùng>` vào khối `deps external` của `dependency-graph.md` (xtask chỉ chặn theo dòng khai báo; crate không có dòng thì không bị chặn, nên ghi dòng `allow` để giữ ranh giới) và qua `cargo deny check` (license MIT/Apache đều trong allowlist `deny.toml`).
| Crate | Dùng cho | Version đề xuất | License · MSRV | Hiện trạng | Dòng `deps external` cần thêm |
|---|---|---|---|---|---|
| `toml` | Parse `emza.toml` | **0.9.8** (đã dùng ở P13, có sẵn trong cache `~/.cargo/registry` của máy dev). Mới nhất 1.2.3+spec-1.1.0 (MIT OR Apache-2.0, MSRV 1.85, 2026-11-25) cần tải mạng | MIT OR Apache-2.0 | Chưa trong `Cargo.lock` sản phẩm (chỉ có `toml_datetime` 1.1.3 và `toml_edit` kéo theo); `toml` 0.9.8 kéo `toml_datetime` 0.7.x nên sẽ có hai version (cargo-deny `multiple-versions = warn`, không chặn) | `allow toml: plugin-host` |
| `semver` | Khoảng tương thích SDK, SemVer gói | 1.0.28 | MIT OR Apache-2.0 · 1.68 | **Đã trong `Cargo.lock`** (transitive); thêm làm dependency trực tiếp | `allow semver: plugin-host settings` |
| `sha2` | SHA-256 toàn vẹn gói | 0.11.3 | MIT OR Apache-2.0 · 1.88 | Có trong cache registry, chưa trong `Cargo.lock` sản phẩm; kéo `digest`, `cpufeatures`, `cfg-if` và các crate RustCrypto phụ thuộc của `digest` (danh sách đầy đủ và license từng crate chưa kiểm: Unknown, `cargo deny` quyết) | `allow sha2: plugin-host` |
| `nix` | `killpg`/signal cho supervisor | 0.28.0 (pin sẵn; mới nhất 0.32.0, **không bump**) | MIT · 1.69 | Đã pin, feature `signal` (kéo `process`). Hiện **chưa có** dòng `allow nix` dù server đã dùng nix; xtask coi mỗi dòng `allow` là phép giao (mọi node dùng crate mà không có trong danh sách đều lỗi), nên chỉ được có **một dòng gộp** do integrator giữ: `allow nix: server transport plugin-host supervisor` (làn backend thêm `plugin-host`, `transport` cho T05-F01/T08a; R2-12 chỉ thêm `supervisor`) |
| `proptest` (tùy chọn) | Property test | 1.12.0, dev-dependency | MIT OR Apache-2.0 · 1.88 | Không cần nếu liệt kê vét cạn (5.2) | `allow proptest: settings` |
Các crate chỉ nhắc, **không** dùng: `ed25519-dalek` 3.0.0 (ký gói, hoãn M10-01); `jsonschema` 0.64.1 (5.2 phương án B); `fs2`/`fd-lock` (std `File::try_lock` đủ).
**Offline:** `ci-local.sh` mặc định offline. `toml` 1.x hay `proptest` cần một lần `CARGO_NET_OFFLINE=false cargo fetch` để cập nhật `Cargo.lock` và vendor cache; bản 0.9.8 + `semver` + `sha2` có sẵn trong cache nên **dự kiến** không cần mạng (chưa chạy thử: Unknown).

### 5.6 M2-01b — CI chạy ngoài máy local
Repo chưa có remote; chi phí CI chưa được cấp phép. Run 2 **lập phương án và viết sẵn file**, mọi bước tạo remote, runner, branch protection là **BLOCKED-USER**.
| # | Phương án | Chi phí (tra `docs.github.com`, 2026-12-02) | Ưu | Nhược |
|---|---|---|---|---|
| A | GitHub Actions, runner do GitHub cấp | Miễn phí cho repo public; repo private dùng hạn mức theo gói (ví dụ Free $12/tháng, Team $18). Đơn giá macOS 3–4 core $0.062/phút, Linux 2 core $0.006/phút (khoảng 10 lần, tính từ bảng giá) | Không phải bảo trì máy; gate "fail chặn merge" bằng branch protection | Cần remote GitHub (chưa có); chi phí macOS; nhãn runner macOS arm64 là **Unknown** (trang giá không liệt kê) |
| B | GitHub Actions + runner tự host trên Mac mini | Miễn phí, không trừ hạn mức | Chạy trên phần cứng thật, có Keychain/GUI session | Chạy mã PR trên máy sở hữu: rủi ro bảo mật; owner phải cấp máy và quyền; cần Security duyệt |
| C | Chỉ gate local bắt buộc (hook + biên bản) | 0 | Làm được ngay, không cần quyền | Không chặn được merge ở nơi khác; không phải CI độc lập; không đạt nguyên văn M2-01b |
| D | Nền tảng CI khác (GitLab…) | Unknown | | Remote host chưa chọn (Q3) |

**Đề xuất:** viết workflow cho A (không bật), làm C ngay như cầu nối, và để owner chọn A hay B (Q3). Workflow gồm: job `macos-ui` chạy đúng chuỗi `scripts/ci-local.sh` trên macOS; job `linux-headless` chạy fmt/check/clippy/test/architecture/deny cho các package không phụ thuộc Rune (`--exclude emza-desktop --exclude emza-design-system`; **Unknown** có build được không, do thư viện hệ thống của Rune/winit/wgpu và vì T08a/uid-peer dùng API khác nhau giữa macOS và Linux); `cargo deny` cần mạng tới RustSec; cache theo `Cargo.lock`.
**Khả thi Linux kiểm ở máy local, không tốn phí:** máy dev có `/usr/local/bin/docker` và `/usr/local/bin/orb` (chỉ thấy file thực thi, chưa kiểm daemon chạy; giấy phép OrbStack cho dùng thương mại là **Unknown**, hỏi owner trước khi dùng). **Tải image container là egress mạng và tải mã từ nguồn ngoài: cần owner cho phép và Security duyệt (ADR-0016 #4), không tự làm.** Task R2-51 chạy `cargo check/test` trong container Linux để biến Unknown thành kết quả.
**Gate tạm (C):** hook `pre-merge-commit` + `pre-push` hiện có (`scripts/git-hooks/pre-push`), cộng quy ước integrator lưu log `ci-local` vào `evidence/` kèm hash commit merge. Giới hạn đã biết: `pre-merge-commit` không chạy với merge fast-forward và không chạy khi merge có xung đột rồi `git commit`; dùng `merge.ff=false` và kiểm thêm ở `pre-push` lên nhánh chung. Ghi rõ đây không thay thế CI độc lập.

### 5.7 Chấm exit gate
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Bộ harness tự động trong `tests/` + bảng chấm tay ở review | Tái lập được; chạy trong `ci-local`; failure injection thật (kill -9, DB hỏng) | Tốn công; một số ca chậm |
| B | Chỉ liệt kê test rời đã có (T03, T07, T08b) | Rẻ | Run 1 đã ghi "chưa ai chấm gate": không có ca phá chéo, không phủ toàn bộ truy vấn và hàng đợi |

**Đề xuất: A.** Harness gồm bốn thư mục theo `repository-layout.md`: `tests/recovery/`, `tests/contract/`, `tests/security/`, `tests/queue/`. Ca chậm (kill -9 thật, nhiều vòng restart) nằm sau cờ env, không vào `ci-local` mặc định nhưng chạy ở điểm chấm gate và ghi log. Vùng `tests/` thuộc run 2; không sửa file test của làn backend.

## 6. Đồ thị phụ thuộc

### 6.1 Giữa các task (xem `break-task.md` để biết chi tiết)
```mermaid
flowchart TD
  OWN[R2-00 owner duyệt + điều kiện vào] --> ADR18[R2-01 ADR quy ước schema + schema_step]
  OWN --> H10
  OWN --> Q5
  OWN --> ADR21
  OWN --> ST20
  OWN --> C53[R2-53 gate tạm local]
  BE --> M41
  BE --> C51
  BE --> V31
  C51 --> C52
  BE[(làn backend merge:<br/>T16c v2, lock DB, quét lost,<br/>T05-F01, T08a, T02-F02, T03-F01)] --> ADR18
  BE --> H10[R2-10 hợp đồng health]
  ADR18 --> AUD[R2-02 audit_event]
  ADR18 --> B03[R2-03 trần truy vấn + subs]
  B03 --> G60

  H10 --> W11[R2-11 daemon: health + wedge thoát]
  W11 --> S12[R2-12 apps/supervisor]
  S12 --> S13[R2-13 test chấm supervisor]

  ADR11[ADR-0011 accepted] --> ST20[R2-20 crates/settings thuần]
  ST20 --> ST21[R2-21 settings + port]
  AUD --> ST21
  ST21 --> ST22[R2-22 settings wire + daemon]

  Q5[R2-30 ADR vault + Security duyệt] --> V31[R2-31 crates/vault thuần]
  V31 --> V32[R2-32 vault + FTS5 + port]
  AUD --> V32
  V32 --> V33[R2-33 test bảo mật vault]

  ADR21[R2-40 ADR registry + manifest] --> M41[R2-41 manifest parse/validate]
  M41 --> M42[R2-42 package + port]
  AUD --> M42
  M42 --> M43[R2-43 vòng đời + staging]
  M43 --> M44[R2-44 daemon chọn provider qua registry + wire]
  W11 --> M44
  ST22 --> M44
  M44 --> M45[R2-45 test bảo mật registry]

  C53 --> G61
  C50[R2-50 workflow] --> C51[R2-51 Linux headless]
  C50 --> C52[R2-52 remote/runner BLOCKED-USER]

  S13 --> G60[R2-60 harness exit gate]
  ST22 --> G60
  V33 --> G60
  M45 --> G60
  C51 --> G60
  G60 --> G61[R2-61 chấm gate + đóng ADR-0016]
  C52 -. điều kiện của PASS không điều kiện .-> G61
```
Đường găng: làn backend merge → R2-01 → R2-02 → (R2-21, R2-42, R2-32 theo thứ tự merge thực tế, **tuần tự** vì cùng một mảng `MIGRATIONS`) → R2-60 → R2-61. Cạnh tuần tự giữa ba task mang migration không vẽ cố định vì thứ tự do integrator chọn lúc merge (mục 6.2). Chuỗi supervisor và CI không đi qua migration nên chạy song song.

### 6.2 Sổ cấp số migration
Hàm `migrate_to` yêu cầu bước liên tiếp (`find(version == cur + 1)`), mọi bước nằm trong một mảng `MIGRATIONS`, và `migrate()` chỉ so `user_version` (số nguyên), không biết bước đó là bước nào. Số dưới đây là **thứ tự đề xuất, số thật cấp lúc merge** theo thứ tự thực tế:
| Số | Task | Nội dung | Ghi chú |
|---|---|---|---|
| v1 | run 1 (T03) | `grp thread message run run_event` | Đã phát hành |
| v2 | **làn backend (T16c)** | `message.run_id TEXT NULL` + index; `create_run` và `append_message(User)` cùng giao dịch | Chờ merge. Nếu T16c đổi thiết kế, run 2 chỉ cần biết số kế tiếp |
| v3 | R2-01 | `schema_step(version, name, applied_ms)` + điền tên cho v1, v2 | Từ đây `migrate()` kiểm tên bước đã áp: lệch thì từ chối |
| v4 | R2-02 | `audit_event` + trigger append-only | |
| v5 | R2-21 | `setting_value` (scope_kind, scope_id, key, value_json, version, locked, updated_ms) | |
| v6 | R2-42 | `package`, `package_version`, `package_grant`, `package_pin` | |
| v7 | R2-32 | `vault`, `vault_doc`, `vault_acl`, bảng FTS5 `vault_doc_fts` | Cuối cùng vì vault chờ Security duyệt, nên không chặn registry (thứ tự cắt ở mục 11) |
Quy tắc: (1) task mang migration chỉ merge sau task giữ số liền trước; **số cấp lúc merge**, integrator không đánh lại số sau khi đã có DB dev/e2e chạy bước đó; nếu buộc đánh lại thì xóa DB dev (kiểm tên bước bằng `schema_step` sẽ báo `E_SCHEMA_MISMATCH` thay vì áp sai im lặng); (2) test dùng `SCHEMA_VERSION` và số tương đối, không literal; (3) mỗi bước có đủ ca của `persistence.md`: cài mới, nâng từ bản liền trước, nâng từ v1, rollback, DB mới hơn bị từ chối, **bước bị ngắt giữa chừng** (giao dịch rollback, `user_version` không đổi); (4) `down` chỉ dùng cho dev/test, vì bước `down` của bảng có dữ liệu thì mất dữ liệu (`persistence.md`: không hứa down khi mất dữ liệu): khôi phục thật bằng bản sao DB trước migration (Q10); (5) mảng `MIGRATIONS` tách mỗi bước một module khi merge lần đầu (việc của R2-01) để giảm xung đột thêm dòng; (6) **ADR-0018 chốt một kết nối ghi duy nhất:** `SettingsRepository`, `VaultRepository`, `PackageRegistry`, `AuditLog` dùng chung `SqliteStore` do worker giữ (single authoritative writer, `persistence.md`), không mở kết nối riêng; giao dịch settings + audit nằm trong cùng `SqliteStore`.

### 6.3 Phụ thuộc vào làn backend và làn UI
| Từ làn khác | Run 2 cần | Task bị chặn | Nếu chưa xong |
|---|---|---|---|
| Backend T16c | v2 + `thread.history` ("Hợp đồng chốt 7") trong `crates/protocol`, `transport/wire.rs`, `wiring` | R2-10, R2-22, R2-44 (mọi thay đổi protocol và `wiring.rs`) | Chỉ làm phần không đụng vùng chung: R2-20, R2-31, R2-41, R2-50, ADR |
| Backend T16c | Khóa DB độc quyền + mã thoát; quét `lost` lúc khởi động | R2-11, R2-12, R2-13, G1 | Supervisor không có cơ sở để restart an toàn |
| Backend T05-F01 | Kill nhóm tiến trình provider (`nix` feature) | R2-12 (dùng chung `nix`), G1 (provider crash không để mồ côi) | Ghi vào gate là PARTIAL |
| Backend T08a | Kiểm uid của peer | R2-44 (authority cài gói qua wire), R2-22 (actor của lệnh wire) | Không có lệnh wire nào được mở; vault không phụ thuộc T08a vì không ra wire (chuyển sang M6-04) |
| Backend T02-F02/T03-F01 | `validate()` ở server; quyền file DB ở storage | R2-10 (lệnh mới phải được validate), R2-60 | |
| UI | Không | — | Run 2 không đụng `apps/desktop`, `crates/design-system`, `crates/client` ngoài thêm hàm gọi `system.health` nếu cần (báo làn UI) |
**Quy tắc hợp đồng wire:** lệnh mới (`system.health`, `settings.*`, `package.*`) là additive, mỗi nhóm một module riêng (`protocol/src/{health,settings,package}.rs`) kèm fixture + test round-trip trong `crates/protocol/tests/fixtures`; chỉ thêm sau khi làn backend merge để tránh xung đột với `thread.history`.
**Merge:** quyết định của owner (Lô 3). Thứ tự đề xuất: backend → run 2 (theo mục 6.1) → UI, hoặc UI và backend trước, run 2 sau; `Cargo.toml`/`Cargo.lock` gộp giữ cả hai thay đổi, tạo lại lockfile offline, chạy lại `cargo deny check` và `cargo xtask check-architecture`.

## 7. Rủi ro, failure mode, security
| # | Rủi ro / failure mode | Ảnh hưởng | Giảm thiểu | Task |
|---|---|---|---|---|
| R1 | Supervisor restart vòng lặp (crash loop) | Đốt CPU, che lỗi gốc, log tràn | Backoff + jitter có trần, breaker `crash_loop`, mã không-restart (bảng 5.1) | R2-12, R2-13 |
| R2 | Health báo "sống" khi worker treo, hoặc báo "chết" khi worker bận hợp lệ | Supervisor không restart, hoặc giết daemon khỏe | Health dựa vào `last_tick_age_ms` của vòng worker, không đi qua inbox; ngưỡng treo có sàn > 35 s (worker có thể bị chặn tới 30 s trong `send` cộng 5 s `busy_timeout`); slot/socket riêng cho health để client chiếm 64 kết nối không gây giết nhầm | R2-10, R2-11 |
| R3 | Health "chết" lúc migration dài | Restart giữa migration | Đổi thứ tự khởi động (bind trước, `starting`), hoặc supervisor chịu "connection refused" trong hạn `starting` riêng; migration trong giao dịch nên restart không hỏng DB (có test ngắt) | R2-11, R2-13 |
| R4 | Hai daemon mở cùng DB | Quét `lost` giết run đang sống của daemon kia | Khóa độc quyền của T16c; supervisor gặp mã 75 không restart | R2-12 |
| R5 | Supervisor chết, daemon mồ côi; daemon bị SIGKILL, provider thật + tiến trình cháu mồ côi | Chạy không ai giám sát; tiến trình rác | Ống lifeline hoặc kqueue cho supervisor→daemon (chưa kiểm); provider thật có cháu: PARTIAL/Unknown, giải ở M3 cùng T05-F01 (mục 5.1) | R2-12, R2-13 |
| R6 | Kill nhầm tiến trình (pid tái sử dụng) | Hỏng tiến trình khác | Chỉ `killpg` nhóm do chính supervisor tạo và còn giữ `Child`; không kill theo tên/pid lưu file | R2-12 |
| R7 | Cross-vault leak qua FTS5 | Lộ dữ liệu vault khác (T08, High) | Chỉ storage phát `MATCH`; token được escape; lọc scope bằng JOIN; 7 truy vấn tấn công của P14 + ca mới | R2-32, R2-33 |
| R8 | ACL cache giữ quyền đã thu hồi | Hành động trái phép sau revoke | Đọc grant mỗi hành động; test thu hồi giữa chừng | R2-31, R2-33 |
| R9 | Kẻ giữ handle DB bỏ qua ACL | Vault vô hiệu | Plugin không có handle (F7 + env allowlist + test), ghi giới hạn vào ADR; sandbox Unknown (P08) | R2-33 |
| R10 | Plugin độc hại qua manifest: `entrypoint` `../`, symlink, hash sai, hash không khớp sau stage (TOCTOU) | Chạy mã ngoài gói | Chuẩn hóa đường dẫn, từ chối symlink thoát gốc, hash sau khi copy vào thư mục băm nội dung, chạy từ thư mục đã băm | R2-41, R2-43, R2-45 |
| R11 | Cập nhật gói tự nâng quyền | Leo quyền (T02) | `pending_approval`; không tự bật; approver là người dùng, không phải gói | R2-43, R2-45 |
| R12 | Ghi settings làm lộ secret vào audit/log | Rò credential | `sensitivity = secret` chỉ nhận ref; `before/after` của audit qua redaction | R2-20, R2-21 |
| R13 | Migration hỏng giữa chừng, DB hỏng, đĩa đầy | Mất dữ liệu, vòng restart | Mỗi bước một giao dịch; test ngắt giữa bước; DB hỏng/mới hơn từ chối bằng mã không restart, **không tự xóa**; đĩa đầy ánh xạ thành lỗi retryable riêng, không thành wedge (hiện `SQLITE_FULL` → `E_STORAGE` không retry) | R2-01, R2-11, R2-60 |
| R14 | Số migration lệch giữa các DB dev/e2e đã chạy | Bước bị bỏ qua hoặc áp sai không báo (storage chỉ so số nguyên) | Bảng `schema_step(version, name, applied_ms)` ở R2-01: lệch tên thì từ chối (`E_SCHEMA_MISMATCH`); cấp số lúc merge; đã đánh lại số thì xóa DB dev | R2-01 |
| R15 | Rune/winit không build trên Linux | Job Linux đỏ | Loại hai package UI khỏi job; kiểm local trước (R2-51); ghi Unknown tới khi có kết quả | R2-51 |
| R16 | CI remote làm lộ secret/chi phí vượt | Rò credential, tốn tiền | Không secret trong CI cho PR; runner tự host chỉ cho PR tin cậy; chưa bật gì khi owner chưa cấp | R2-52 |
| R17 | Làm lại do T16c đổi thiết kế (v2, lock, mã thoát) | Mất công | Task phụ thuộc chỉ bắt đầu sau khi T16c merge | mục 6.3 |
| R18 | Hardcode provider trở lại qua registry | Vi phạm CLAUDE.md | Test quét: không còn chuỗi `"mock"` trong `apps/server`/`plugin-host` ngoài fixture; kênh lấy từ manifest | R2-44 |
| R20 | Hai nguồn đếm lỗi: quarantine của registry và breaker của supervisor | Breaker dừng trước khi quarantine kịp, hoặc đếm bị mất khi daemon restart | Bộ đếm lỗi provider cho quarantine lưu bền (cột trong `package_version`/audit), supervisor chỉ đếm crash daemon | R2-43, R2-12 |
| R21 | Hook merge bị vượt (fast-forward, merge có xung đột rồi `git commit`) | Gate tạm không chặn | `merge.ff=false` hoặc kiểm thêm ở `pre-push` lên nhánh chung; ghi giới hạn vào README | R2-53 |
| R19 | Test `kill -9` làm tiến trình mồ côi trên máy dev | Đĩa/CPU | Harness luôn dọn (như `e2e-slice.sh`), kiểm `leftover=0` | R2-60 |
**Security checklist (Security):** (a) vault ACL: ADR-0020 trước code; (b) hash/permission-expansion của registry; (c) supervisor chỉ kill nhóm của chính nó; (d) không có lệnh wire nào nhận đường dẫn hay principal từ caller ngoài đúng mô hình đã ghi; (e) redaction cho `audit_event`/health/log; (f) `cargo deny`, `secret-scan.sh` xanh. Finding Major mở về secret/egress/sandbox/credential/plugin↔DB/phân quyền thì tính năng chạm vào phải tắt (ADR-0016 #4).

## 8. Quy trình mỗi task (giữ như run 1)
- Gate chặn: `scripts/ci-local.sh` exit 0 (cargo-deny cần mạng: `EMZA_CI_DENY=0` chỉ khi offline và phải ghi `SKIPPED`, không ghi PASS), cộng test cho acceptance của chính task, cộng ca phá trong `test-checklist.md`.
- Mỗi task chỉ sửa crate/module ghi ở cột "Phạm vi file"; chỗ khác báo owner trước.
- Evidence: lệnh + exit code + tên test + file thay đổi, ghi vào `test-checklist.md` run 2 và `STATUS.md`; `review.md` có dòng review độc lập (Dev-5 cho backend, Security cho bảo mật, DevOps cho CI) trong vòng 1 ngày.
- Task thay đổi wire/schema/ranh giới cập nhật `dependency-graph.md` (chỉ thêm cạnh của mình) và ADR trong cùng diff.

## 9. Exit gate M2 — chấm theo tiêu chí
Nguồn: `milestones.md` (M2: "Restart/replay/migration tests pass; UI-independent runtime; scoped queries and bounded queues"), "Engineering gates" (M2), `dependency-graph.md` §2.4–2.5 (`M2: M1 ADR-0004 ADR-0005 ADR-0008 ADR-0010 ADR-0011 ADR-0014 ADR-0015`), ADR-0016 (#1 exit gate giữ nguyên, #5, hạn xem lại tại exit M2). Trạng thái "Có" = đã có test/evidence ở run 1; chưa ai chấm gate.
| ID | Tiêu chí | Evidence cần có | Hiện trạng | Task |
|---|---|---|---|---|
| G0a | M1 đóng: mỗi POC P01–P16 có kết quả ghi lại; critical theo quy tắc F10 | Biên bản đóng M1 do PO ký (ngoài run 2) | M1 IN PROGRESS (`milestones.md`) | Ngoài run 2, điều kiện vào |
| G0b | ADR-0004/0005/0008/0010/0011/0014/0015 **accepted** bằng evidence 1 máy (mock không đóng ADR) | Từng ADR: status accepted + evidence tham chiếu; ADR-0010 có câu trả lời "DB at-rest" (mặc định A) | Cả 7 đang **proposed** | R2-00, R2-61 (cập nhật) |
| G0c | ADR-0016 xem lại và đóng hoặc gia hạn | Mục "Xem lại" trong ADR-0016, quyết định owner | Hạn xem lại là exit M2 | R2-61 |
| G0d | Task run 1 đều DONE hoặc BLOCKED có lý do; ngoại lệ BLOCKED-USER (A-IME, VoiceOver) ghi rõ | Bảng trạng thái ở `break-task.md` run 1 | Phần lớn SUBMITTED | Ngoài run 2 |
| G1 | **Restart:** daemon bị kill -9/SIGTERM/hết hạn health → supervisor đưa daemon lên; run dở thành `lost` đúng; client resume không mất/trùng event; provider crash không làm sập daemon; không để mồ côi **với provider chạy được trong M2 (mock, không có tiến trình cháu)**; ca "provider thật có tiến trình cháu, daemon bị SIGKILL" là **mục mang sang gate M3** (ghi rõ, cần owner chấp nhận ở Q7), không phải điều kiện PASS của M2 | `tests/recovery/`: kịch bản kill ở từng pha (queued, streaming, tool_running, interrupting, đang ghi), supervisor test R2-13; log + exit code + `leftover=0` | Có rời: `e2e-slice.sh --real` 36 PASS (A2); chưa có supervisor, chưa có `lost` (T16c), T05-F01 chưa xong | R2-11…R2-13, R2-60 |
| G2 | **Replay:** replay `since_seq` loại trừ, gapless từ 1, tương lai bị từ chối, trang ≤ giới hạn, replay byte-giống sau restart | `store.rs` (`restart_replays_every_event_and_since_seq_is_exclusive`, `a_runs_log_is_gapless_and_starts_at_one`), `uds.rs` (`subscribe_with_cursor_*`), cộng ca thêm: replay sau mỗi vòng restart của supervisor, replay khi DB có event hỏng | Có phần lớn (T03, T08a, A2) | R2-60 |
| G3 | **Migration:** cài mới, nâng từ từng phiên bản trước và từ v1, rollback (dev), DB mới hơn bị từ chối, bước bị ngắt giữa chừng rollback sạch, DB hỏng bị từ chối không xóa | Bộ test migration chạy qua mọi bước v1→vN; ca ngắt (kill tiến trình giữa giao dịch); ca DB truncate/garbage | Có v1: `new_and_reopened…`, `migration_rolls_back…`, `database_from_a_newer_build_is_refused_untouched`. Chưa có chuỗi nhiều bước, chưa có ca ngắt/DB hỏng | R2-02, R2-21, R2-32, R2-42, R2-60 |
| G4 | **Runtime độc lập UI:** server không phụ thuộc UI; run tiếp tục khi UI/client chết; daemon chạy không cần cửa sổ | `cargo tree -p emza-server` không có `rune`/`emza-desktop`/`emza-design-system`; xtask F5 xanh; e2e đóng client giữa run; supervisor chạy daemon không UI | Có: xtask F5, T07 (`orders_and_persists_events_without_any_subscriber`), T08b/A2 | R2-60 (script kiểm cây phụ thuộc) |
| G5 | **Query có scope và có trần:** mọi truy vấn của repository/gateway nhận scope bắt buộc và có ca hai-scope không lẫn; không truy vấn nào không giới hạn (`LIMIT -1`, không `LIMIT`); FTS thô chỉ ở storage; plugin không *được cấp* đường tới DB (đọc trực tiếp không chặn được khi chưa có sandbox: **Unknown**, rủi ro còn lại ghi ở ADR-0020/0021) | Bảng kiểm kê phương thức → ca kiểm; ca cross-vault, cross-thread, cross-project; ca plugin (env allowlist, xtask F7); quét mã nguồn không còn truy vấn không trần | **Một phần:** `queries_never_cross_group_or_thread_scope` (T03), F7 xtask. Còn thiếu: `list_threads`/`replay_run_events`/`list_messages` không trần, `list_local_threads(None)`, `record_run_state`/`append_run_event` khóa theo run (không theo thread) | R2-32, R2-33, R2-60 |
| G6 | **Hàng đợi có giới hạn:** mọi hàng đợi/bộ đệm có trần và hành vi khi đầy được test | Bảng kiểm kê (mục 10) mỗi dòng một ca tràn: lỗi rõ, không mất im lặng, không phình bộ nhớ | Có rời: `rejects_queue_overflow_before_writing…`, `oversized_frame…`, `unterminated_flood…`, `many_idle_clients…` | R2-60 |
| G7 | **Supervisor, settings, vault ACL, registry** hiện diện và đạt acceptance riêng | Test từng task (xem `test-checklist.md`) | Chưa có | R2-12, R2-20…22, R2-31…33, R2-41…45 |
| G8 | **Engineering gate M2** (`milestones.md`): workspace skeleton đúng phạm vi, CI fmt/check/clippy/test/architecture/security chạy, migration và fake adapter | `ci-local.sh` exit 0 (kèm cargo-deny, kit-guard, check-graph + self-test); fake adapter có đủ cho từng port mới (engineering gate M2); crate nào chưa có task lấp đầy thì xóa (`tests/src_placeholder.txt` cần xử lý, ADR-0016 #5); CI ngoài máy: **BLOCKED-USER** | `ci-local` exit 0 (399 test, baseline); CI ngoài máy chưa có | R2-50…R2-53, R2-60 |
| G9 | **Bảo mật:** không finding Major mở chạm tính năng; vault ACL được Security duyệt; không secret trong log/audit/fixture | Review của Security (R2-30, R2-33, R2-45), `secret-scan.sh` exit 0, quét log redaction | T05-F01 Minor ở M2 (Major ở M3); vault chưa có | R2-30, R2-33, R2-45 |
| G10 | **Không hardcode provider/model/role/integration** | Test quét chuỗi + chọn provider qua registry | `provider == "mock"` đang hardcode | R2-44 |

**Quy tắc phán quyết:** PASS = G0…G10 đủ evidence. **G0 chưa đạt → BLOCKED** (M1 chưa đóng hoặc ADR chưa accepted: `ADR-0016` #1, `milestones.md` M2 "Depends on: M1", `dependency-graph.md` §2.4), không có chuyện "PASS có điều kiện" khi G0 hở. **PASS có điều kiện** = G0 đạt, chỉ còn mục BLOCKED-USER ghi rõ (CI ngoài máy, A-IME/VoiceOver của run 1) hoặc mục **mang sang gate M3** đã được owner chấp nhận bằng văn bản (hiện chỉ có SUP-09b: provider thật có tiến trình cháu), mỗi mục có mitigation và milestone đích. PARTIAL không được đổi thành PASS. FAIL/BLOCKED nếu một mục bảo mật (G9) hay gate tất định (G8 phần local) chưa đạt. Không mục nào được tự đánh PASS khi thiếu bằng chứng (`CLAUDE.md`). `PASS` của G0 không thuộc quyền run 2.

## 10. Kiểm kê hàng đợi và bộ đệm (đầu vào của G6)
Số liệu đọc từ code ở baseline; cột "Hành vi khi đầy" ghi `cần xác nhận` ở chỗ chưa đọc ra.
| Hàng đợi | Trần | Hành vi khi đầy | Test hiện có |
|---|---|---|---|
| Kết nối UDS đồng thời | 64 (`MAX_CONNECTIONS`) | Kết nối thứ 65 nhận frame lỗi `internal` retryable rồi bị đóng (`server.rs:149-152, 184-190`) | `many_idle_clients_do_not_block_a_new_one` (chưa có ca chạm trần) |
| Frame JSON-lines | 64 KiB | đóng kết nối, lỗi `frame_too_large` | `oversized_frame…`, `frame_of_exactly_64_kib…`, `unterminated_flood…` |
| Ghi tới client chậm | `WRITE_TIMEOUT` 5 s | Quá hạn thì lỗi ghi và đóng kết nối (`server.rs:218, 257-258`) | chưa thấy |
| Hộp thư lệnh của worker | 64 (`INBOX_SIZE`) | `queue_full` retryable; quá 10 s `timeout` ("kết quả có thể chưa rõ") | chưa thấy ca tràn trực tiếp |
| Hàng đợi run (gồm run đang chạy) | 32 | `queue_full` trước khi ghi DB | `rejects_queue_overflow_before_writing_and_dispatches_fifo` |
| Dòng stdout của provider | 64 dòng, 64 KiB/dòng | run thất bại, tiến trình bị reap | `oversized_stdout_frame_fails_active_run_and_reaps_child` |
| Lệnh gửi tới provider | kênh 1 phần tử, 64 KiB | `invalid_input` / reap khi quá hạn ghi | `oversized_encoded_command…`, `provider_that_never_reads_stdin…` |
| Trang replay | 256 | phân trang | `subscribe_with_cursor_*` |
| Danh sách thread | 256 | `invalid_request` "chọn group nhỏ hơn" (`worker.rs:136-141`) | chưa thấy ca |
| Văn bản run | 48 KiB sau escape; DB body 1 MiB, payload 64 KiB, title 512 B | `invalid_request` | `start_limit_counts_json_escaped_bytes_and_says_why`, `invalid_input_and_unknown_parents_are_refused` |
| Subscription mỗi kết nối (`subs`) | **không có trần** (`server.rs:223, 329, 372`); sub của run đã kết thúc với `since_seq = last` không bao giờ bị gỡ và bị poll mỗi 10 ms; `queue_full` lúc `pump` hủy sub | thiếu trần và dọn | chưa thấy |
| `list_threads`, `replay_run_events` (trait), `list_messages` | **không trần** (`LIMIT -1` / không `LIMIT`) | trái `persistence.md`; `thread.history` của T16c có thể dựa trên đường này | chưa thấy |
| **Mới ở run 2** | | | |
| Hàng đợi restart của supervisor | 1 (một daemon) + breaker | `crash_loop`, dừng | R2-13 |
| Health | trả tức thì, không xếp hàng | — | R2-11 |
| Dev-7 settings / vault search / package list / audit | tối đa theo cấu hình (PROVISIONAL), tie-break `(created_ms, id)` | phân trang, từ chối vượt trần | R2-21, R2-32, R2-42, R2-02 |

## 11. Ước lượng (kích cỡ tương đối, không phải lịch; git-delivery: không bịa deadline)
S = một lát: một crate/file chính, vài trăm dòng cộng test. M = một crate đầy đủ hoặc migration + port + adapter. L = nhiều crate hoặc test hệ thống có failure injection.
| Chuỗi | Task | Kích cỡ |
|---|---|---|
| Nền | R2-00 S · R2-01 M · R2-02 M · R2-03 M | S+3M |
| Supervisor | R2-10 M · R2-11 L · R2-12 L · R2-13 M | 2M+2L |
| Settings | R2-20 M · R2-21 M · R2-22 M | 3×M |
| Vault | R2-30 S · R2-31 L · R2-32 L · R2-33 M | S+2L+M |
| Registry | R2-40 S · R2-41 M · R2-42 M · R2-43 L · R2-44 M · R2-45 M | S+4M+L |
| CI | R2-50 S · R2-51 M · R2-52 BLOCKED-USER · R2-53 S | S+M+S |
| Gate | R2-60 L · R2-61 S | L+S |
Tổng 27 task: 6 L (5 trong chuỗi chức năng + harness), 14 M, 6 S, 1 BLOCKED-USER. Rủi ro lớn nhất về thời gian là vault (cần duyệt Security) và chờ làn backend merge, không phải khối lượng code. Nếu phải cắt: giữ supervisor + harness + settings trước (đủ phần lớn G1–G6), registry sau, vault ACL cuối nhưng **bắt đầu ADR ngay** vì thời gian duyệt dài.

## 12. Câu hỏi mở
| # | Câu hỏi | Ai quyết | Mặc định nếu không trả lời | Chặn task |
|---|---|---|---|---|
| Q1 | Duyệt kế hoạch này, thứ tự ưu tiên và thứ tự cắt khi thiếu thời gian (mục 11)? | Owner | Theo mục 11 | R2-00 |
| Q2 | Chấp nhận (accepted) ADR-0004/0005/0008/0010/0011/0014/0015 bằng evidence 1 máy? ADR-0010: có cần mã hóa DB at-rest ngay không? | Owner (TL soạn) | 0010 giữ mặc định A | G0b; ADR-0011 chặn R2-20 |
| Q3 | Remote CI: máy chủ repo nào (GitHub/GitLab/khác), repo public hay private, chi phí tối đa cho phép, cho dùng runner tự host trên Mac mini không? Ai tạo remote? | Owner | Không làm gì; chỉ gate tạm C | R2-52 (BLOCKED-USER) |
| Q4 | Chốt ADR-0018 phương án A (giữ rusqlite + `user_version` + bảng số ít, ngoại lệ so với `persistence.md`)? | TL | A | R2-01 |
| Q5 | **Vault ACL model** — duyệt của Security: (a) phạm vi principal ở M2 (chỉ người dùng cục bộ + principal test); (b) default deny + deny thắng allow?; (c) phương án A (bảng riêng) hay B (gắn lại `grp`/`thread`); (d) nội dung `audit_event` cho allow/deny; (e) chống rò qua FTS (snippet, thứ hạng); (f) tokenizer tiếng Việt có dấu | Security + TL | Phương án A, default deny, deny thắng | R2-30 → toàn chuỗi vault |
| Q6 | Gói không chữ ký có được cài local không, trên kênh nào? Duyệt luồng `pending_approval` khi cập nhật tăng quyền. Gói process là mã tin cậy ngang người dùng khi chưa có sandbox: giới hạn `package.install` ở kênh dev/test (hoặc chỉ publisher first-party) trong M2? | Security + TL | Chỉ ở kênh dev/test; stable từ chối tới M10-01 | R2-40, R2-43 |
| Q7 | Supervisor: bảng mã thoát (5.1) và ADR-0019, ngưỡng backoff/breaker (PROVISIONAL), cơ chế dọn khi supervisor/daemon chết (ống lifeline, kqueue, hay chấp nhận PARTIAL tới M3), health có slot/socket riêng | TL (Dev-1/DevOps đề xuất) | Theo bảng 5.1, không nhận nuôi, provider có cháu = PARTIAL | R2-10, R2-12 |
| Q8 | Lỗi do provider thì fail run + `provider=down` + supervisor restart sau hạn (đề xuất), còn lỗi storage/bất biến thì daemon thoát 70; respawn provider trong tiến trình để M3? | TL | Như đề xuất | R2-11 |
| Q9 | Có thêm `apps/cli` ở run 2 để cài gói/đọc settings/health không? | Owner | Không; dùng ví dụ trong `crates/client/examples` | R2-22, R2-44 (cách chạy evidence) |
| Q10 | Chính sách `down` migration và bản sao DB trước migration | Owner + TL | `down` chỉ dev/test; bản sao DB qua Online Backup API (đã chứng minh ở P14) trước mỗi bước khi chạy trên DB có dữ liệu | R2-01 |
| Q11 | Kéo bảng `audit_event` tối thiểu từ M4-03a lên M2? | TL + Security | Có | R2-02 |
| Q12 | `toml` 0.9.8 (đã kiểm ở P13, offline) hay 1.2.3 (mới nhất, cần mạng)? Có cho `proptest` làm dev-dependency? | TL | 0.9.8; không `proptest` | R2-41, R2-20 |
| Q13 | Giấy phép OrbStack/Docker cho dùng thương mại; cho phép tải image container Linux (egress + tải mã ngoài); Linux headless có là mục tiêu bắt buộc của exit M2 hay chỉ "cố gắng"? | Owner + Security (tải image) | Không tải; R2-51 = BLOCKED-USER; Linux bắt buộc theo `M2-01b` | R2-51 |
| Q14 | Thứ tự merge ba làn (UI, backend, tài liệu run 2) và ai là integrator | Owner | Backend trước, run 2 sau, UI cuối | R2-00 |
| Q15 | Đường chuyển tiếp chọn provider: `stable` giữ đường env tới M3/M10; dev/test dùng registry; gói first-party seed từ thư mục built-in; publisher `emza` giữ riêng; cổng "mock chỉ ở dev/test" giữ ở build/profile (manifest chỉ là điều kiện AND) | Owner + TL | Như đề xuất | R2-44 |

## 13. Nguồn đã kiểm và điều chưa biết
**Đã kiểm (ngày 2026-12-02):**
- crates.io API: `toml` 1.2.3+spec-1.1.0 (MIT OR Apache-2.0, MSRV 1.85, 2026-11-25); `semver` 1.0.28 (MIT OR Apache-2.0, 1.68); `sha2` 0.11.3 (MIT OR Apache-2.0, 1.88; deps `cfg-if`, `cpufeatures`, `digest`); `nix` 0.28.0 (MIT, 1.69; feature `signal = [process]`, có `fs`, `user`, `socket`), bản mới nhất 0.32.0; `proptest` 1.12.0 (MIT OR Apache-2.0, 1.88); `ed25519-dalek` 3.0.0; `jsonschema` 0.64.1; `rusqlite` 0.43.0 (khớp pin).
- `doc.rust-lang.org/std/fs/struct.File.html`: `File::try_lock`/`lock`/`unlock` ổn định từ 1.89.0; Unix dùng `flock(LOCK_EX|LOCK_NB)`; khóa nhả khi mọi descriptor đóng; trả `TryLockError::WouldBlock` khi bị giữ; có thể advisory hoặc mandatory.
- `doc.rust-lang.org/std/io/fn.pipe.html`: `std::io::pipe` ổn định từ 1.87.0.
- crates.io `nix` 0.28.0: có feature `event` (rỗng), `fs`, `signal = [process]`, `socket`.
- `doc.rust-lang.org/std/os/unix/process/trait.CommandExt.html`: `process_group(0)` ổn định từ 1.64.0, tạo nhóm tiến trình mới.
- `docs.github.com` (about billing for GitHub Actions): runner của GitHub miễn phí cho repo public; hạn mức tính bằng đô la theo gói; macOS 3–4 core $0.062/phút, Linux 2 core $0.006/phút; runner tự host miễn phí và không trừ hạn mức (theo trang giá hiện tại; chính sách phí cho runner tự host ở repo private chưa xác minh độc lập: Unknown).
- Code baseline `d99be2c` (đọc, chưa chạy): `apps/server`, `crates/{storage,runtime,plugin-host,transport,application,domain}`.
- Tài liệu: `docs/architecture/*`, `docs/engineering/*`, ADR-0004/0008/0010/0011/0015/0016, `docs/poc/results/{P13,P14}.md`, `docs/delivery/runs/M2/*`.

**Unknown (không tuyên bố):** nhãn runner macOS arm64 của GitHub; Rune/winit/wgpu có build được trên Linux không; `docker`/OrbStack daemon có chạy không và giấy phép; cách xử lý daemon mồ côi khi supervisor chết trên macOS; mã thoát khi khóa DB bị giữ (T16c chốt); hành vi khi đầy của kết nối UDS và ghi tới client chậm (mục 10); phiên bản SQLite đi kèm `bundled`; tokenizer FTS5 cho tiếng Việt có dấu; Keychain headless (không thuộc run 2); sandbox của plugin (P08, chưa kiểm); mọi số ngưỡng backoff/breaker/trang (PROVISIONAL tới khi đo).
