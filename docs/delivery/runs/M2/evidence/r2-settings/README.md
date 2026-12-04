# M2-R2-20 — `crates/settings` (đợt 1 của chuỗi settings)

Phạm vi: crate thuần `emza-settings` (khai báo, validate, resolver). Chưa có storage (R2-21) và wire/daemon (R2-22). Theo ADR-0028 chưa viết test acceptance/mutation; các test đặt tên trong break-task (`intersect_is_never_wider_than_any_scope`, `lock_always_wins`, `secret_key_rejects_values`, `override_order_matches_adr_0011`) thuộc pha test cuối M2.

## Lệnh sàn (`--locked --offline`)
| Lệnh | Exit |
|---|---|
| `cargo fmt --all -- --check` | 0 |
| `cargo clippy -p emza-settings --all-targets --locked --offline -- -D warnings` | 0 |
| `cargo test -p emza-settings --locked --offline` | 0 (0 test, chưa có test theo ADR-0028) |
| `cargo run --quiet --locked -p xtask -- check-architecture` | 0 (17 crates, 25 internal edges, 27 external edges) |
| `cargo deny check` (Cargo.lock đổi) | 0 (advisories, bans, licenses, sources ok) |
| `scripts/secret-scan.sh` | 0 (0 findings) |
| check-graph (python trong `dependency-graph.md`) | 0 (PASS) |

## File
`Cargo.toml` (member + `emza-settings` trong workspace deps), `Cargo.lock` (chỉ thêm package `emza-settings`), `crates/settings/{Cargo.toml,README.md,src/*}`. `dependency-graph.md` không đổi: node `settings` và cạnh `settings: application domain` đã có sẵn; crate chưa dùng cạnh nào, không thêm dependency ngoài (kể cả `semver`).

## Quyết định tự chọn
1. Không serde: `SettingValue` là enum thuần; ánh xạ JSON thuộc R2-21/R2-22.
2. Kiểu: `Bool`, `Int{min,max}`, `Text`, `Choice`, `Set`. `intersect` chỉ cho Bool (AND), Int (min), Set (giao); `union_deny` chỉ Bool (OR), Set (hợp).
3. Key: tối thiểu 3 đoạn `[a-z][a-z0-9_-]*`, hai đoạn đầu phải khớp `owner` `<publisher>/<name>`; đoạn còn lại có thể lồng.
4. Secret: `SettingValue::SecretRef` là giá trị duy nhất được nhận; không default; kiểu Text, `merge=override`.
5. Lock (ADR-0011 #4) chỉ chặn `override`: layer có ưu tiên cao hơn lock thấp nhất bị bỏ qua (`BlockedByLock`). Với `intersect`/`union_deny` mọi layer đã đặt đều tham gia (`Used`), vì layer cao hơn chỉ thu hẹp được (hoặc chỉ thêm deny), không vượt được lock (ADR-0011 #3, #6). `Effective.lock` vẫn báo lock cho inspector. Gợi ý cho R2-22: `set` từ chối ghi vào layer nằm trên lock chỉ với `override`; với `intersect`/`union_deny` cho phép ghi nếu `would_widen` trả `false`.
6. Default chỉ vào kết quả khi không layer nào đặt (default allowlist rỗng không được xóa quyền đã cấp).
7. `device` key: `scopes == [Device]`, `sync = DeviceOnly`, ngoài chuỗi.
8. `would_widen` nằm sẵn cho R2-22 (từ chối mở rộng ở mọi scope).
