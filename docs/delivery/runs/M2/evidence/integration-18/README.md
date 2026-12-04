# Tích hợp lần 18 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp đợt 1 của M2 run 2 và kế hoạch M3, theo [ADR-0028](../../../../../adr/ADR-0028-features-first-then-tests.md): code tính năng trước, test acceptance dồn về pha test. Người viết code là subagent sonnet, mỗi chuỗi một worktree, cắt từ `861a708`.

## Gộp gì
| Chuỗi | Nhánh nguồn, commit | Commit merge | Task |
|---|---|---|---|
| CI | `m2/r2-ci` `f00aa15` | `c1af818` | R2-50 (workflow ở `ci/gha/`, chưa bật), R2-53 (`merge-gate.sh`, hook `pre-merge-commit`, chưa cài) |
| registry | `m2/r2-registry` `8fcec3a`, `e147181` | `f284663` | R2-40 (ADR-0021 proposed), R2-41 (parse `emza.toml` v1; `toml =0.9.8`, `semver =1.0.28`) |
| kế hoạch M3 | `m3/plan` `f6b9f6f` | `7884d41` | `docs/delivery/runs/M3/` (40 task, ADR đề xuất từ 0029) |
| settings | `m2/r2-settings` `5a63ed3`, `fea6319` | `e0eaff3` | R2-20 (`emza-settings` thuần, resolver ADR-0011) |
| vault | `m2/r2-vault` `01d4411`, `dfac139` | `b1b7fff` | R2-30 (ADR-0020 proposed), R2-31 (`emza-vault` thuần) |
| nền | `m2/r2-nen` `0dfcba5`, `a4f0e68`, `001b610`, `da2964c` | `9221521` | R2-01 (ADR-0018, v6 `schema_step`), R2-02 (v7 `audit_event`), R2-03 (trần truy vấn) |
| supervisor | `m2/r2-supervisor` `3fd8816`, `dfe49d4`, `2683571`, `4e0d72c` | `8f2c259` | R2-10 (`system.health`, ADR-0019 proposed), R2-11, R2-12 (`emza-supervisor`) |

- **Commit của session cha:** `4cf9bf5`.
  - `E_SCHEMA_MISMATCH` của sổ `schema_step` thoát 78 như `E_MIGRATION`. Không có dòng này thì daemon thoát 70 và supervisor khởi động lại mãi một DB không mở được (R2-01 gặp R2-11).
  - Thêm dòng ADR-0019 vào `decisions.md`.
- **Tác giả:** mọi commit là `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' 861a708..4cf9bf5` trống).

## Session cha duyệt trước khi gộp (hai lỗi trả lại subagent)
- **Settings, `fea6319`:** lock đang bỏ qua layer cao hơn với key `intersect`. Ví dụ Project khóa `{a,b}`, Thread đặt `{a}`, kết quả ra `{a,b}`, trái ADR-0011 mục 3 và 6.
  - Sửa: lock chỉ chặn `override`; `intersect` và `union_deny` giao hay hợp mọi layer đã đặt.
  - Test hồi quy `lock_does_not_widen_intersect_above_it`.
- **Vault, `dfac139`:** người chỉ có quyền `grant` tự cấp được `read` hay `update` cho mình.
  - Sửa: thêm Allow hay gỡ Deny phải qua hai lần `evaluate`, có `grant` và có chính quyền đang cấp; mỗi lần ghi audit. Quy tắc ghi ở ADR-0020 mục b.8.
- **Nền:**
  - SQL của v1 đến v5 so lại bằng script với bản ở `861a708`, kể cả SQL trong test: khớp từng chữ.
  - Sổ `schema_step` không kiểm DB dưới v6, nên DB ở v1 (`~/.emza` của owner) vẫn nâng bình thường.
- **Phụ thuộc mới (duyệt trước):** `toml 0.9.8` (kéo theo `serde_spanned 1.1.3`, `toml_datetime 0.7.5`, `winnow 0.7.15`) và `semver 1.0.28` cho `plugin-host`. Dòng `allow` có trong `dependency-graph.md`. Crate nội bộ mới: `emza-settings`, `emza-vault`, `emza-supervisor`.

## Xung đột
- `docs/adr/decisions.md`, hai lần (vault rồi nền): giữ mọi dòng, xếp theo số ADR 0018, 0019, 0020, 0021.
- `crates/transport/src/server.rs`: nền thêm `MAX_SUBSCRIPTIONS_PER_CONNECTION`, supervisor thêm `HEALTH_RESERVED_CONNECTIONS` cùng chỗ; giữ cả hai.
- `Cargo.toml`, `Cargo.lock`, `dependency-graph.md`, `crates/application/src/lib.rs`, `apps/server/src/wiring.rs`: git tự gộp. Sau mỗi lần gộp đều chạy `cargo check --workspace --all-targets --locked --offline` (exit 0).

## Gate (`target/` riêng của worktree này, trên `4cf9bf5`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 1044 pass, 0 fail, 5 ignored (cộng mọi dòng `test result` trong log); advisories, bans, licenses, sources ok; architecture và các self-test đúng mã | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow, attachments PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 53 PASS; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |
| `scripts/secret-scan.sh` | 0 | 0 finding | [secret-scan.log](secret-scan.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Giới hạn
- **Mọi task của đợt này là SUBMITTED, nghĩa là code xong, chưa có test acceptance** (ADR-0028 mục 4). Trạng thái từng task ở [run2/break-task.md](../../run2/break-task.md).
- **Test có sẵn:** chỉ bước migration v6, v7 có test `persistence.md`, và lệnh wire mới `system.health` có fixture (ADR-0028 mục 3). `emza-supervisor` chưa có test nào.
- **ADR proposed:** ADR-0019, 0020, 0021 vẫn proposed; 0020 chờ người duyệt bảo mật.
- **Test đo thời gian dễ fail khi máy tải nặng:** `the_largest_file_is_read_without_waiting_a_poll_for_every_chunk` (plugin-host) fail một lần ở hai subagent khi máy chạy nhiều việc cùng lúc, chạy lại thì pass; lần này pass. `scripts/daemon-sigterm-check.sh` đếm provider trên toàn máy, nên fail khi session khác đang chạy mock. Hai việc này để pha test xử lý.
- **Daemon:** chưa tự sao lưu DB trước khi migrate (ADR-0018 mục 8), dù câu `DB_UNUSABLE_MESSAGE` bảo khôi phục bản sao.
- **Storage:** vẫn báo `E_STORAGE` cho mọi lỗi mở DB khác, nên DB hỏng hay sai quyền thoát 70 thay vì 78 hay 73. Đĩa đầy (`SQLITE_FULL` retryable) có thể thành vòng khởi động lại tới khi breaker dừng. Giao cho chuỗi storage đợt 2.
- **Hook merge gate chưa cài:** thư mục hooks dùng chung mọi worktree, cài thì mỗi lần merge ở làn khác chạy đủ `ci-local`.
- **Lô 18.1 của làn UI chưa gộp** (nhánh `m2/ui-attachment-cards`, cắt trước đợt này).
