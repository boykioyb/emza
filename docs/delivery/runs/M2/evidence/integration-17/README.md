# Tích hợp lần 17 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp Lô 22 của làn UI (M2-T47): giao diện M2 không tạo thread con, hàng Leader mở đầu mọi thread ([ADR-0027](../../../../../adr/ADR-0027-no-child-threads-in-ui.md)).

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/ui-no-child-threads` (cắt từ `m2/integration` `c17ff33`, đã gộp `9128045` bằng `cb675e7`) | `8ce571a` | `c93febb` |

- **Lô 22:**
  - `f227219`: giao diện không tạo thread con:
    - không còn nút "Thread con", hộp thoại "+ Thread con" và chế độ `child` của `slice_playback`;
    - không đếm thread con ở hàng feed, nhãn truy cập của hàng feed và dòng phụ của đầu thread;
    - thread gốc đã có thread con vẫn hiện liên kết tới chúng, chỉ đọc;
    - hàng "Leader nhận thread này" ngay sau dòng sự kiện, ở mọi thread;
    - tên và avatar bot ở một chỗ, `apps/desktop/src/chat/bot.rs`, ghi là ngoại lệ tạm tới M3;
    - "Group mới" điền sẵn ngày hôm nay, "Thread mới" để trống.
  - `1f5a82e`: test với daemon thật tạo thread con bằng một client khác trên cùng socket; giao diện mở lại phải liệt kê và vẽ được nó.
  - `e932d92`, `8ce571a`: evidence [no-child-threads](../no-child-threads/README.md).
  - `t14_s3_10_an_empty_thread_shows_the_composer_and_nothing_invented` được viết lại, không xóa:
    - thread trống có đúng một hàng Leader;
    - vẫn không có số đo run hay token.
- **Gộp:** không có xung đột. Lô 22 đã gộp lần 16 (`9128045`) trên nhánh của nó; `m2/integration` chỉ thêm `e0bab16` (mẫu thẻ tệp, chỉ có tài liệu).
- **Tác giả:** `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' e0bab16..c93febb` trống).

## Session cha duyệt ảnh trước khi gộp
- (a) thread trống ở 1x sáng 1108×716: khớp màn 1 của mẫu.
- (b) thread có tin: hàng Leader đúng chỗ, dòng phụ không đếm thread con.
  - Fixture của cảnh này có sẵn hai thread con (dữ liệu cũ), nên hai liên kết vẫn hiện, đúng mục 3 của ADR-0027.
- Màu huy hiệu "L" theo token của code, khác màu cam minh hoạ trong mẫu; README mẫu ghi màu trong code là chuẩn.

## Gate (`target/` riêng của worktree này, trên `c93febb`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 1018 pass, 0 fail, 5 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow, attachments PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 53 PASS; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Giới hạn
- **Chưa xem trên cửa sổ thật ở màn owner.** VoiceOver chưa kiểm.
- **Thread con vẫn tạo được qua wire** từ client khác. Giao diện mở được chúng qua thread cha nhưng không đếm.
- **Lô 18.1 (thẻ tệp xếp ngang) chưa gộp.** Làn UI đang làm, cắt từ `e0bab16`.
