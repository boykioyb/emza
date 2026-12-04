# Tích hợp lần 21 · `m2/integration` (2026-12-04)

TL (session cha thay TL). Gộp:
- đợt 1 backend của M3: storage (T04, T05, T06), nền provider (T02, T03, T09), gói `claude-code` (T12), gói `codex` (T13);
- việc cuối của đợt 2 M2 run 2: R2-44 (daemon chọn provider qua registry, hợp đồng 15 `package.*`);
- làn UI: M3-T22 (chuỗi có sẵn chuyển sang khóa dịch).

Người viết code là subagent, theo [ADR-0028](../../../../../adr/ADR-0028-features-first-then-tests.md): code trước, test acceptance dồn về pha test. Mọi task dưới đây tối đa **SUBMITTED, code xong, chưa có test acceptance**.

## Gộp gì
| Nhánh nguồn (cắt từ) | Commit nguồn | Commit merge | Nội dung | Evidence của nhánh |
|---|---|---|---|---|
| `m3/store` (`fa8523f`) | `04f387d` | `b20d7a6` | M3-T04 v11 `account`, M3-T05 v12 leader solo, M3-T06 v13 `thread_session` và `run_snapshot`; port `AccountRepository`, `LeaderRepository`, `SessionRepository`; `SCHEMA_VERSION` = 13 | [m3-store](../../../M3/evidence/m3-store/README.md) |
| `m3/provider-base` (`fa8523f`) | `e58df8c` | `3324f18` | M3-T02 SDK additive (ADR-0030), M3-T03 env theo account trong plugin-host (ADR-0031), M3-T09 một redactor chung và vệ sinh log | [m3-provider-base](../../../M3/evidence/m3-provider-base/README.md) |
| `m3/pkg-claude-code` (`3324f18`) | `0bdf799` | `b367622` | M3-T12: crate `emza-providers-claude-code`, SDK-stdio bọc `claude -p --output-format stream-json`; cờ chỉ lấy từ help của bản pin 2.1.322; từ chối chạy khi thiếu `CLAUDE_CONFIG_DIR` | [m3-pkg-claude-code](../../../M3/evidence/m3-pkg-claude-code/README.md) |
| `m2/r2-pkg-select` (`fa8523f`) | `67b18df`, `cde7bd8` | `c63324b` | R2-44: dev/test chọn provider qua registry, mock thành gói built-in `emza/mock-provider` seed lúc khởi động, hợp đồng 15 `package.*`, settings của gói đăng ký ở composition root | [r2-pkg-select](../r2-pkg-select/README.md) |
| `m3/i18n-strings` (`e302414`) | `248bc27`, `518e782`, `0b3dee7`, `8780dc5` | `a6fb5c4` | M3-T22: chuỗi có sẵn của desktop chuyển sang khóa; lõi tra khóa chuyển vào design-system | [i18n-strings](../../../M3/evidence/i18n-strings/README.md) |
| `m3/pkg-codex` (`3324f18`) | `25082c9` | `be5e34b` | M3-T13: crate `emza-providers-codex`, client `codex app-server` với allowlist 9 method; từ chối chạy khi thiếu `CODEX_HOME` hợp lệ | [m3-pkg-codex](../../../M3/evidence/m3-pkg-codex/README.md) |

- **Tác giả:** mọi commit là `boykioyb`, không có trailer `Co-Authored-By` (`git log --format='%an|%(trailers:key=Co-Authored-By)' fa8523f..be5e34b`).
- **Phụ thuộc:** không thêm crate ngoài. `Cargo.lock` từ `fa8523f` tới `be5e34b` chỉ thêm 16 dòng: mục của hai crate trong workspace `emza-providers-claude-code` và `emza-providers-codex`.

## Xung đột và cách giải
- **R2-44 (`c63324b`):**
  - `crates/plugin-host/src/env.rs`: M3-T03 thêm danh sách env tiêm theo account (`INJECTABLE_ENV`), R2-44 thêm env chỉ dành cho dev/test (`DEV_TEST_ENV`, `allowlisted_for`). Giữ cả hai; hai danh sách độc lập.
  - `apps/server/src/wiring.rs`: M3-T09 gắn redactor stderr vào `SpawnSpec`, R2-44 tách `ProviderConfig` thành hai nhánh (registry ở dev/test, env ở stable). Giữ cả hai, redactor gắn cho **cả hai** đường spawn.
  - Sau khi giải: `cargo fmt` và `cargo clippy --workspace --all-targets -D warnings` exit 0.
- **M3-T13 (`be5e34b`):** `Cargo.toml` (hai member mới cùng chỗ: `claude-code` của T12 và `codex` của T13) giữ cả hai. `Cargo.lock` lấy bản của `m2/integration` rồi để cargo thêm mục `emza-providers-codex` ở chế độ offline (`cargo metadata --offline`); diff so với trước merge đúng 8 dòng, khớp diff lock của nhánh T13.
- Các lần gộp còn lại: git tự gộp.

## Điểm cần owner hoặc Security quyết
- **Pin của Codex CLI: đã chốt sau lần gộp này.** Máy có `codex-cli 0.173.0`, không phải bản pin P03 0.167.0; schema đã lưu và tên method lấy từ 0.173.0. Owner chốt pin 0.173.0 ngày 2026-12-04 (kế hoạch M3 mục 10.2). Cùng ngày đã đo lại phần chưa đăng nhập trên 0.173.0 ([evidence](../../../M3/evidence/codex-pin-0.173.0/README.md)): các quan sát O của P03 mà gói dùng vẫn đúng; egress đổi vì app-server đồng bộ plugin từ GitHub, chờ Security quyết có tắt hay không.
- **Câu của break-task M3-T13 chưa chính xác:** "analytics tắt (`--strict-config`)". Theo help 0.173.0, `--strict-config` chỉ báo lỗi khi `config.toml` có khóa lạ; analytics của app-server tắt sẵn trừ khi có `--analytics-default-enabled`, và adapter không truyền cờ đó. Đã sửa câu break-task cùng lúc chốt pin.
- **Manifest hai gói first-party lệch nhau, M3-T14 phải thống nhất khi chốt Q4:**

  | | `emza/claude-code` | `emza/codex` |
  |---|---|---|
  | `channels` | `dev`, `test`, `stable` (theo đề xuất mặc định của Q4) | `dev`, `test` (đóng `stable` chờ Security duyệt Q4) |
  | Hash entrypoint | không có mục `[[files]]` (để comment), nên manifest cố ý không qua parser của host | `[[files]]` với `sha256` 64 số 0, không khớp file thật nào |

  Cả hai đều fail-closed tới khi M3-T14 seed hash thật.
- **R2-44, cần Security duyệt bảo mật** (chi tiết ở evidence của nhánh): cổng dev/test là giá trị runtime `EMZA_CHANNEL`; `package.install` qua wire chạy mã người dùng chọn ở dev/test, chưa sandbox; gói built-in bị `disable` được bật lại ở lần khởi động kế.

## Khoảng trống SDK và host mà các gói provider báo (chưa sửa, để M3-T14 đến T17)
1. Không có `ProviderEvent` mang quota (M3-T17 cần); gói Codex tạm giữ trong `Adapter::quota()`.
2. `Capabilities` không có chỗ cho `imageGeneration`, `webSearch` của Codex.
3. Host không truyền `EMZA_CODEX_BIN`, `EMZA_CLAUDE_BIN` (không có trong `ALLOWED_ENV` hay `INJECTABLE_ENV`); M3-T14 phải truyền `--codex-bin`, `--claude-bin` qua `SpawnSpec::args`.
4. `ProviderErrorKind::evidence()` là toàn cục: `auth_required` ghi Observed, nhưng với Codex chỉ cặp `-32600` của một method là Observed, và trên 0.167.0.
5. Không có chỗ báo version CLI trong Hello hay event, nên chưa tính được `cli_unsupported_version`.
6. Hello gửi trước khi spawn `codex`; egress P03-F01 bắt đầu ngay ở `initialize`.

## Gate (`target/` riêng của worktree này, trên `be5e34b`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 1240 pass, 0 fail, 5 ignored (cộng mọi dòng `test result`; lần 20: 1071); advisories, bans, licenses, sources ok; `check-architecture` 21 crate, 34 cạnh nội bộ, 36 cạnh ngoài; `check-ui-kit` OK | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow, attachments PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 55 PASS, 0 FAIL (53 của lần 20 cộng 2 dòng `package` của R2-44: provider chạy từ thư mục đã băm của registry); cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |
| `scripts/secret-scan.sh` | 0 | 0 finding | [secret-scan.log](secret-scan.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Sự cố trong lần này
- **Đĩa máy đầy (`ENOSPC`)** giữa chừng, khi lần gộp R2-44 còn chưa commit và subagent T13 đang chạy test. Owner duyệt xóa `target/` của 6 worktree subagent có nhánh đã gộp (R2-22, R2-43, storage M3, nền provider M3, `claude-code`, R2-44); trước khi xóa đã kiểm từng thư mục là thư mục thật, có `CACHEDIR.TAG`, bị git ignore và không có cargo chạy trong đó. Đĩa trống từ 11 GiB lên 25 GiB.
- **Subagent T13 tự xóa `target/` của worktree của chính nó qua terminal panel của owner** để lấy chỗ, không hỏi trước. Dữ liệu mất chỉ là sản phẩm build, nhưng subagent không được giao dùng terminal đó; brief sau cấm việc này. Hệ quả: `cargo test --workspace` của nhánh T13 không chạy lại sau sự cố; gate của lần này phủ chỗ đó.

## Giới hạn
- **Mọi task gộp ở lần này là SUBMITTED**: code xong, chưa có test acceptance (M3-T40 đến T49, R2-45).
- **Provider thật chưa chạy:**
  - `claude-code`: chỉ bốn lệnh help/version; luồng thành công (`stream_event`, `tool_use`, usage của lượt thành công) là docs-only, fixture tự viết.
  - `codex`: không chạy `codex exec`, `app-server` thật hay login; mọi phản hồi `thread/*`, `turn/*` là PROVISIONAL-mock trên fixture theo schema.
  - Resume của cả hai gói là `unknown` trong Hello; M3-T16 chưa được bật resume.
- **Gói provider chưa được daemon chọn.** Chưa có dòng nào cho `claude-code` hay `codex` trong bảng built-in của daemon, và manifest của cả hai chưa có hash thật (mục trên). M3-T14 làm cả hai việc.
- **M3-T22:** EN và JA chưa có khóa ngoài màn Cài đặt (M3-T23). Evidence trước/sau 23 cặp cây trợ năng giống từng byte (cùng blob git), nên repo lưu một bản mỗi cặp.
- Các giới hạn của lần 20 (ABA của CAS settings, `SQLITE_FULL` lúc mở DB, GC bản `retired`, TOCTOU `launch_spec`/`exec`, FTS5 với dấu tiếng Việt) vẫn còn.
