# M2-R2-22: SettingsService và wire `settings.*`

Nhánh `m2/r2-settings-wire`, cắt từ `6e48e4e` (`m2/r2-store`). ADR-0028: code trước, test acceptance và mutation dồn về cuối; chỉ có test round-trip fixture của lệnh wire mới.

## Trạng thái: phần daemon CHƯA nối (blocker)

Daemon phục vụ `Backend` bằng `LocalBackend` nằm trong `apps/server/src/wiring/worker.rs`, và store chỉ với tới được qua `Worker::call` (private) trong chính file đó. Đề bài cấm đổi `worker.rs`, nên **không có cách nào nối lệnh vào daemon mà không thêm một method vào `impl Backend for LocalBackend`** (9 dòng, thuần cộng thêm, không đụng hành vi runtime). Việc đó bị chặn và chưa làm. Mọi thứ khác (service, wire, transport, client) đã xong và xanh. Module daemon (`apps/server/src/wiring/settings.rs`, khai báo `emza.core.locale`, ánh xạ DTO) đã viết xong nhưng chưa vào commit vì không có chỗ gọi thì clippy `dead_code` đỏ. Cách nối nằm ở mục "Phần chờ" cuối file.

## Việc đã làm

1. `crates/settings/src/service.rs`: `SettingsService<'a, R: SettingsRepository + AuditLog>` (view mượn `&Registry` và `&mut R` trong một lần gọi; xem "Quyết định tự chọn" 1). `get_effective`, `set`, `reset`. `crates/settings/src/json.rs`: `SettingValue` <-> JSON, `redacted_json`.
2. `crates/protocol/src/settings.rs`: `SettingsCommand` (`settings.get_effective`, `settings.set`, `settings.reset`), `SettingResult` và các DTO phụ, `setting_error::*`. Trường `AckResult::setting` (tùy chọn). `serde_json` chuyển từ dev-dependency sang dependency của `emza-protocol` (đã có trong workspace, không gói ngoài mới).
3. Fixture `crates/protocol/tests/fixtures/settings-*.json` (10 file) và `crates/protocol/tests/settings.rs` (8 test round-trip), cùng commit. Mục "Hợp đồng 14" trong `fixtures/README.md`.
4. `crates/transport`: `Request::Settings`, parse `settings.*` (loại lạ = "unknown command type", loại biết mà body hỏng = "malformed settings command"), `Backend::settings(actor, command)` có default `not_served` (daemon cũ / backend không phục vụ trả đúng câu của daemon cũ), xử lý trong `server.rs` với actor `uid:<peer uid>` đọc từ socket (`peer::uid_of`), không đọc được uid thì từ chối; reply không vừa 64 KiB thì từ chối, không cắt.
5. `crates/client/src/settings.rs`: `settings_get_effective`, `settings_set`, `settings_reset`, `SettingsError`. Chỉ thêm file và hai dòng trong `lib.rs`.

Kiểm bằng `rg`: `apps/desktop` không match `SettingsCommand`, `Command`/`ThreadCommand` không đổi biến thể nào.

## Lệnh sàn (`--locked --offline`)

| Lệnh | Exit |
|---|---|
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p emza-settings -p emza-protocol -p emza-transport -p emza-client -p emza-server --all-targets --locked --offline -- -D warnings` | 0 |
| `cargo test -p emza-settings -p emza-protocol -p emza-transport -p emza-client -p emza-server --locked --offline` | 0 (tất cả ok) |
| `cargo run --quiet --locked --offline -p xtask -- check-architecture` | 0 (19 crate, 31 cạnh nội bộ) |
| `cargo deny check` | 0 (advisories, bans, licenses, sources ok) |
| `scripts/secret-scan.sh` | 0 (PASS, 0 findings) |
| `cargo check --workspace --all-targets --locked --offline` | 0 (desktop vẫn biên dịch) |

## Hợp đồng wire (contract 14)

Lệnh: `settings.get_effective {request_id, key, chain[]}`, `settings.set {request_id, key, scope, value, chain[]}`, `settings.reset {request_id, key, scope, chain[]}`. `scope` và phần tử `chain` là `{scope, id}` với `scope` là một trong `user | vault | project | team_instance | membership | thread | task_run | device`. `chain` tối đa 16 phần tử (`SETTING_CHAIN_MAX`), `value` tối đa 16 KiB JSON (`SETTING_VALUE_MAX_BYTES`). Không có `actor` trên wire. Ack: `result.setting`.

Lỗi (`error.code`): `setting_unknown`, `setting_scope_not_allowed`, `setting_invalid_chain`, `setting_invalid_value`, `setting_widening_denied`, `setting_locked`, `setting_conflict` (retryable), `setting_internal`; daemon cũ: `invalid_request` "unknown command type".

```json
{"type":"settings.get_effective","request_id":"s-1","key":"emza.core.locale","chain":[{"scope":"user","id":"local"}]}
{"type":"ack","request_id":"s-1","result":{"setting":{"key":"emza.core.locale","value":"vi","source":{"kind":"default","scopes":[]},"reason":"default","reset":{"clear":[]},"layers":[]}}}

{"type":"settings.set","request_id":"s-2","key":"emza.core.locale","scope":{"scope":"user","id":"local"},"value":"ja","chain":[{"scope":"user","id":"local"}]}
{"type":"ack","request_id":"s-2","result":{"setting":{"key":"emza.core.locale","value":"ja","source":{"kind":"scope","scopes":["user"]},"reason":"most_specific","reset":{"clear":["user"]},"layers":[{"scope":"user","outcome":"used"}],"version":1,"changed":true,"apply":"applied"}}}

{"type":"settings.reset","request_id":"s-3","key":"emza.core.locale","scope":{"scope":"user","id":"local"}}
{"type":"ack","request_id":"s-3","result":{"setting":{"key":"emza.core.locale","value":"vi","source":{"kind":"default","scopes":[]},"reason":"default","reset":{"clear":[]},"layers":[],"changed":true,"apply":"applied"}}}
```

## Quyết định tự chọn

1. **Service là view mượn, không sở hữu store.** `SqliteStore` đã nằm trong `RunService` của `Wiring` (một kết nối ghi duy nhất); `impl SettingsRepository for &mut R` không viết được (orphan rule), nên `SettingsService::new(&registry, &mut store)` được dựng mỗi lần gọi. Ràng buộc `R: SettingsRepository + AuditLog` vì `SqliteStore` có cả hai và lần từ chối cần `AuditLog::append`.
2. **`reset` cũng bị kiểm "làm rộng".** Xóa một layer của key `intersect` / `union_deny` bỏ một ràng buộc nên làm rộng; so `Effective` trước và sau bằng `would_widen`, từ chối và ghi audit `Denied` (action `settings.clear`). Với `override` không bao giờ bị từ chối vì lý do này.
3. **Mốc so sánh của `set`:** giá trị hiện có ở chính scope đó; nếu scope chưa có giá trị thì so với giá trị hiệu lực của các layer còn lại (gồm default). Hệ quả đúng với ADR-0011 #5: mặc định `[]` của allowlist không thể mở rộng bằng `set` cho tới khi có đường approval.
4. **Lock:** `set` / `reset` ở scope cao hơn lock thấp nhất bị từ chối chỉ với `merge = override`. Ghi đè đúng layer đang khóa giữ nguyên `locked` và `lock_reason`. `reset` một layer đang khóa bị từ chối (chưa có lệnh mở khóa trên wire, M2 không có đường tạo lock qua wire).
5. **`reset` giá trị chưa đặt không phải lỗi:** `changed = false`, không audit, không ghi.
6. **Audit từ chối** chỉ cho từ chối theo chính sách (làm rộng, bị khóa); input sai (key lạ, scope sai, giá trị sai) trả lỗi, không audit. Scope audit cùng dạng với storage: `settings:<kind>:<id>`; action `settings.set` / `settings.clear`; `before_json` / `after_json` qua `redacted_json` (key `secret` luôn là `"[redacted]"`). `correlation_id` = `request_id` nếu đủ "sạch" để audit nhận.
7. **Key `secret`:** reply không có `value`, có `redacted: true`; request chỉ nhận chuỗi tham chiếu, `validate_value` kiểm dạng.
8. **`apply`:** `applied` cho `instant`, `next_request`, `next_run`; `not_applied` cho các mode còn lại (`is_enforced_in_m2`).
9. **"`list` có trần":** không có lệnh list trong ba lệnh được giao; phần trần áp dụng là `chain` ≤ 16, giá trị ≤ 16 KiB, reply < 64 KiB. Không thêm lệnh list.
10. **Giá trị set trùng phần tử** (`["a","a"]`) bị từ chối là `setting_invalid_value`; số có phần thập phân không phải integer.

## Chưa làm

- Nối daemon (blocker ở đầu file) và khai báo lõi `emza.core.locale` ở composition root.
- Test acceptance, mutation, test service, test e2e qua socket thật (ADR-0028: dồn về cuối).
- UI (M3-T21), khai báo từ gói (R2-44), `apply_mode` ngoài ba mode đã nêu.

## Phần chờ: cách nối daemon

Thêm vào `impl Backend for LocalBackend` trong `apps/server/src/wiring/worker.rs`:

```rust
fn settings(
    &self,
    actor: &str,
    command: &emza_protocol::SettingsCommand,
) -> Result<emza_protocol::SettingResult, ErrorBody> {
    let (actor, command) = (actor.to_owned(), command.clone());
    self.0.call(move |wiring| wiring.settings(&actor, &command))
}
```

Rồi `mod settings;` và trường `settings: emza_settings::Registry` (khởi tạo bằng `settings::core_registry()`) trong `Wiring`, thêm `emza-settings.workspace = true` vào `apps/server/Cargo.toml`, và module `apps/server/src/wiring/settings.rs` (khai báo `emza.core.locale`: `Choice{vi,ja,en}`, scopes `[User]`, mặc định `vi`, `instant`, `normal`, `override`, không lockable, `sync = device_only`; ánh xạ `Effective` sang `SettingResult`; lỗi sang `setting_error::*`).

## Session cha nối daemon (2026-12-04)
- Session cha gỡ hạn chế "không sửa `worker.rs`" (hạn chế này do chính session cha đặt, để tránh đụng chuỗi storage), rồi nối phần chờ:
  - `apps/server/src/wiring/settings.rs`;
  - trường `settings` của `Wiring`, khởi tạo bằng `core_registry()`;
  - `emza-settings` trong `apps/server/Cargo.toml` và `Cargo.lock`;
  - method `settings` trong `impl Backend for LocalBackend`: 9 dòng, chuyển việc vào worker qua `Worker::call` như mọi lệnh khác.
- **Lệnh và exit:**
  - `cargo fmt --all -- --check`: 0;
  - `cargo clippy -p emza-server --all-targets --locked --offline -- -D warnings`: 0;
  - `check-architecture`: 0 (32 cạnh nội bộ);
  - `cargo test -p emza-server`: 0 (61 + 3 pass).
- **Kiểm khói trên daemon thật** (debug build, `EMZA_CHANNEL=test`, DB tạm), gửi bảy lệnh qua socket:
  - `get_effective` khi chưa đặt: `"vi"`, nguồn `default`.
  - `set` `ja` ở scope `user`: nguồn `user`; đọc lại cũng ra `ja`.
  - `set` `fr`: `setting_invalid_value`.
  - `set` ở scope `project`: `setting_scope_not_allowed`.
  - `reset`: quay về `"vi"`, nguồn `default`.
  - Key lạ: `setting_unknown`.
  - Daemon thoát 0 khi nhận SIGTERM.
  - Bảng `audit_event` có hai dòng: actor `uid:501`, `settings.set` (sau = `"ja"`) và `settings.clear` (trước = `"ja"`).
- Đây là kiểm khói, không phải test acceptance (ADR-0028). Test của service vẫn để dồn sang pha test.
