# R2-30 và R2-31: vault ACL, đợt 1 (ADR và crate thuần)

- **Nhánh:** `m2/r2-vault`, tách từ `861a708` (không theo dõi upstream).
- **Phạm vi:** ADR-0020 (proposed, chờ Security duyệt) và `crates/vault` thuần. Chưa có storage, migration, FTS5 (R2-32), test bảo mật (R2-33), wire.
- **Theo ADR-0028:** không viết test acceptance hay mutation; chỉ vài test đơn vị nhỏ đi cùng code. Chưa chấm R2-30/R2-31 là xong: thiếu duyệt của Security và bộ test `default_deny_without_grant`, `deny_beats_allow`, `revoke_applies_to_next_action`, `unknown_layer_fails_closed`, `stale_version_update_is_conflict` ở pha test.

## File
- `docs/adr/ADR-0020-vault-acl-model.md`, `docs/adr/decisions.md` (một dòng chỉ mục)
- `crates/vault/{Cargo.toml,README.md,src/lib.rs,src/acl.rs,src/gateway.rs}`
- `crates/application/src/vault.rs` (từ vựng và port `VaultRepository`, `VaultAudit`), `crates/application/src/lib.rs`
- `crates/domain/src/{principal.rs,ids.rs,lib.rs}` (`Principal`, `PrincipalId`, `VaultId`, `VaultDocId`)
- `Cargo.toml` (member và `emza-vault` trong `[workspace.dependencies]`), `Cargo.lock` (chỉ thêm gói `emza-vault`), `docs/architecture/dependency-graph.md` (mô tả node; cạnh `vault: application domain` đã có sẵn)

## Lệnh sàn (`--locked --offline`)
| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | sạch |
| `cargo clippy -p emza-vault -p emza-application -p emza-domain --all-targets --locked --offline -- -D warnings` | 0 | không cảnh báo |
| `cargo test -p emza-vault -p emza-application -p emza-domain --locked --offline` | 0 | domain 5, application 7, vault 6 test đều qua |
| `cargo run --quiet --locked --offline -p xtask -- check-architecture` | 0 | 17 crates, 27 cạnh nội bộ, 27 cạnh ngoài |
| `... check-architecture --inject vault:storage` (tự kiểm) | 1 | bị từ chối (UNDECLARED, FORBIDDEN) |
| `scripts/secret-scan.sh` | 0 | 0 finding |

`Cargo.lock` thêm bằng `cargo check -p emza-vault --offline` (không `--locked` một lần, chỉ thêm gói mới, không đổi phiên bản nào).

## Không chạy
`emza-desktop`, `emza-design-system`, `scripts/ci-local.sh` (theo yêu cầu), cargo-deny.

## Duyệt của session cha
- **Quyết định (sửa lỗ hổng leo quyền):** `VaultGateway::grant/revoke` trước đó chỉ kiểm `Action::Grant`, nên người chỉ có `grant` trên S tự cấp được `read`/`update`. Nay thao tác làm rộng quyền (thêm `Allow`, bỏ `Deny`) cần cả `Grant` trên `grant.scope` **và** chính người thực hiện được phép `grant.action` trên scope đó; hai lần `evaluate`, hai audit event; không đạt thì `Denied`. Thao tác thu hẹp (thêm `Deny`, bỏ `Allow`) chỉ cần `Grant`. Logic phân loại là hàm thuần `acl::widens_access`, có một test đơn vị (`only_adding_allow_or_removing_deny_widens`). Ghi ở ADR-0020 mục b.8. Gateway vẫn chưa có test (chưa có fake repo).
- **Điểm còn chờ người duyệt bảo mật:** 2 (`Principal::test` công khai; sẽ xét chặn bằng xtask ở pha test), 3 (fail closed khi audit lỗi: giữ), 4 (kiểm quyền rồi ghi không cùng giao dịch), 5 (tokenizer tiếng Việt Unknown, đề xuất NFC), 6 (tiến trình cùng uid giữ handle DB bỏ qua ACL, sandbox Unknown), 7 (chưa có liên kết thread-vault, phương án A).
- ADR-0020 giữ trạng thái **proposed**.
