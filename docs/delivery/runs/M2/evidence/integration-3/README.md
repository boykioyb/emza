# Tích hợp lần 3 · `m2/integration` (2026-12-02)

TL (session cha thay TL). Gộp phần phân trang `thread.list` (hợp đồng chốt 9). Owner đã mở việc này từ thẻ đề xuất "Phân trang thread.list, bỏ trần 256 thread".

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `claude/exciting-kowalevski-5531f9` (cắt từ `fd06738`) | `6ccbfe9` | `7b6cfa4` |

Không có xung đột. 11 commit, tác giả `boykioyb`, không có trailer `Co-Authored-By`. Evidence của chính làn: [thread-list-paging](../thread-list-paging/README.md).

## Gate (chạy trên `target/` riêng của worktree này)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` | 0 | 565 pass, 0 fail, 2 ignored | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | PASS, có mục `[paging]` 300 thread; không còn tiến trình hay thư mục tạm sót lại | [e2e-slice-real.log](e2e-slice-real.log) |

## Giới hạn
- Desktop vẫn chỉ đọc trang đầu của `thread.list`. Nạp nhiều trang thuộc bố cục feed mới (Lô 12), chưa làm.
- Sau lần gộp này owner chốt bố cục kiểu MausBot: sidebar liệt kê group, màn hình chính là feed thread gốc, thread con xen trong dòng chat. Phần wire cho bố cục đó là hợp đồng chốt 10, đang làm.
