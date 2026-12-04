# Tích hợp lần 4 · `m2/integration` (2026-12-02)

TL (session cha thay TL). Gộp sớm lát 1 của hợp đồng chốt 10 (kiểu dữ liệu và API client cho bố cục feed, Lô 12), để làn UI dựng feed trên kiểu dữ liệu mới.

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `claude/exciting-kowalevski-5531f9` | `2e0832f` (`group.list`, `group.create`, `thread.list` theo `kind`, các trường mới của `ThreadSummary`, API client) | `1bc9d5c` |

Không có xung đột; tác giả `boykioyb`, không có trailer. Làn backend mới chạy test theo crate, chưa chạy ci-local đầy đủ; gate dưới đây là lần chạy đầy đủ đầu tiên.

## Gate (`target/` riêng của worktree này)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | 588 pass, 0 fail, 2 ignored | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |

## Giới hạn
- **Daemon chưa phục vụ** `group.list`, `group.create`, hay `thread.list` theo `kind`: mọi lời gọi mới trả `unsupported` cho tới lát daemon của hợp đồng 10.
- Chưa có giao diện feed (làn UI, nhánh `m2/feed`).
