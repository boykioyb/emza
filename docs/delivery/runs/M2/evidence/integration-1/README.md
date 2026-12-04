# Tích hợp lần 1 · `m2/integration` (2026-12-02)

TL (session cha thay TL), theo yêu cầu "Gộp ngay" của owner.

## Gộp gì
| Bước | Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|---|
| Gốc | `m2/ui` (làn UI: T25, T28, T29, T30) | `6a4e926` | (nhánh cắt từ đây) |
| 1 | `claude/awesome-tharp-7eb0fc` (làn backend: T05-F01, T08a, T02-F02, T03-F01, T16c) | `195afef` | `84450f1` |
| 2 | `claude/inspiring-euler-bbcd43` (làn tài liệu: kế hoạch run 2, PROPOSED) | `cbf94a1` | `c0bc875` |

- **Xung đột:** chỉ ở `STATUS.md`, `docs/delivery/runs/M2/review.md`, `test-checklist.md`, do hai làn cùng thêm mục mới vào cùng chỗ. Giữ cả hai, mục làn UI trước.
- **Code:** gộp không có xung đột. `chat/view.rs` tự gộp, giữ hai dòng của làn backend theo Lô 5.
- **`Cargo.toml`/`Cargo.lock`:** chỉ làn backend đổi (`nix` feature `socket`, `memoffset`), nên không phải tạo lại lock.

## Gate
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (ngay sau hai merge) | 1 | `test` 101: 1 fail, `t25_holding_down_in_the_sidebar_sends_nothing_to_the_daemon` | [ci-local-before-fix.log](ci-local-before-fix.log) |
| `scripts/dev-desktop.sh --check` (ngay sau hai merge) | 0 | usage, no_usage, slow đều PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/ci-local.sh` (sau khi sửa test) | 0 | 488 pass, 0 fail, 1 ignored. fmt, check, clippy, doctest, check-architecture, kit-guard, check-graph, cargo-deny đều 0; ba selftest đều 1/1 như mong đợi | [ci-local.log](ci-local.log) |

Bản sửa chỉ đụng một file test, nên không chạy lại `--check`.

## Test phải sửa khi tích hợp
`apps/desktop/src/shell/tests_t25_requests.rs` (của T25) chốt: lúc khởi động chỉ có `thread.list`. T16c thêm đúng một `thread.history(t-1, before: None)` cho thread daemon đang hiện, và đây là hợp đồng của T16c. Comment cũ trong test đã báo trước chuyện này. Đã sửa:
- **Khởi động:** chờ đúng `thread.list` rồi một `thread.history` trang đầu của `t-1`.
- **Transport giả:** trả `thread.history` bằng trang rỗng. Nếu để request treo, mọi request sau bị giữ tới hạn 10 s, và phần giữ ↓ sẽ pass sai lý do.
- **Phần giữ ↓ qua các thread cục bộ:** vẫn phải 0 request. Debounce của T16c đã có test riêng trong `chat/tests_t16c.rs`.

## Chưa làm / giới hạn
- `m2/ui` còn đang chạy. Khi làn UI xong sẽ gộp lần 2.
- **Run cũ chưa replay:** chưa có dòng "Nội dung trả lời chưa tải". Việc này làm trên `m2/integration` sau lần gộp `m2/ui` cuối (Lô 7, Lô 8).
- Chưa kiểm cửa sổ macOS thật, VoiceOver, A-IME (BLOCKED-USER).
- `target/` của worktree này từng là symlink tới `target/` của worktree backend để khỏi build lại Rune (không commit). Ở lần 2 cách này làm cargo dùng nhầm artifact của worktree kia, nên đã bỏ; con số gate của [integration-2](../integration-2/README.md) thay cho con số ở đây.
- Dòng `M2-T22` trong `break-task.md` lệch cột từ trước merge, không do merge.
