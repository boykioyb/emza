# Tích hợp lần 7 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp lượt chỉnh giao diện cho bố cục feed (Lô 13, M2-T33). Owner đã duyệt việc giao lượt này ("Giao m2-impl làm") sau khi thấy giao diện "nhựa nhựa, thô, không professional".

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/polish` (cắt từ `m2/integration` `846bb78`) | `f2c36d8` | `63deeac` |

- **Kiểu gộp:** fast-forward được, nhưng vẫn gộp `--no-ff` để giữ mốc tích hợp; không có xung đột.
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' 846bb78..f2c36d8` trống).
- **Kích thước:** nhánh thêm 38 ảnh trước/sau cùng file cây phần tử (`evidence/ui-polish/`, khoảng 8,5 MB), cùng cỡ với `group-feed-ui/` (4,5 MB) đã gộp ở lần 6.

## Gate (`target/` riêng của worktree này, trên `63deeac`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 703 pass, 0 fail, 3 ignored; advisories, bans, licenses, sources ok; bộ cảnh báo `duplicate` y hệt lần 6 | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 38 PASS; E2E-SLICE: PASS, cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt). Làn UI đã chạy ci-local với `EMZA_CI_DENY=0`; lần này `cargo deny` chạy thật (cache đã có `jiff-static` từ lần 6).

## Giới hạn
- **Chưa xem trên cửa sổ macOS thật** ở màn 1920×1080 1x của owner; mới có ảnh `--snap` ở `--scale 1` và `2` ([ui-polish](../ui-polish/README.md)).
- **Bảng câu chữ trước → sau** (README `ui-polish`) chờ owner duyệt. Tên dự án "Emza" là đề xuất của làn UI.
- **Còn lại từ Lô 13:**
  - khung soạn ở feed (theme sáng) còn nền `layer_01` hơi xanh;
  - chữ ở 1x vẫn mềm hơn 2x (bộ vẽ chữ của Rune, ngoài phạm vi);
  - việc vòng focus có thật sự được vẽ hay không chỉ kiểm bằng ảnh, vì Rune không lộ thông tin này trong `ElementInfo`.
