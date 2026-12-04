# Tích hợp lần 15 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp Lô 21 của làn UI: màn thread theo mẫu owner đã duyệt ([mẫu và đặc tả](../../../../../ui/mockups/owner-1x/README.md)).

## Gộp gì
| Nguồn | Commit nguồn | Commit merge |
|---|---|---|
| `m2/composer-polish` (đã gộp `m2/integration` `e3c85c8` bằng `3a3aadf`) | `6905832` | `6b8dfc0` |
| Sửa lockfile trên `m2/integration` | — | `1a14f3b` |

- **Gộp đúng `6905832`, không lấy ngọn nhánh:** làn UI đang commit tiếp Lô 18 trên cùng nhánh.
- **Lô 21 (T43, T44):**
  - `68ad142`: khuôn thread của mẫu:
    - đầu thread có tiêu đề và dòng phụ;
    - dòng mở đầu "Bạn tạo thread này … lúc HH:MM";
    - composer 640 với chữ gợi ý theo thread;
    - breadcrumb không có nút quay lại;
    - "Thread con" trên thanh;
    - nhãn GROUP;
    - ghi chú trạng thái bên trái;
    - dòng số đo của run viết theo mẫu.
  - `0b7de0d`: thread con là liên kết phẳng kiểu Slack, mỗi thread con một dòng:
    - không viền, không nền, cao 26, màu liên kết của theme;
    - phụ "chưa có tin" hoặc "N trả lời · cuối HH:MM";
    - rê chuột hay focus thì hiện "Xem thread ›".
  - `a1a49be`: test nội dung ngắn nằm trên cùng khi `stick_bottom` bật; composer ghim đáy.
  - `55b8fa2`, `a875a87`: test; `6905832`: evidence [thread-form](../thread-form/README.md).
  - Spike composer đi theo nội dung (`9f28391`, `b97bcf5`) đã bị bỏ bằng revert `b225635` sau khi owner chốt "composer mặc định phải ở dưới bottom". Lịch sử giữ nguyên, không viết lại.
- **Gộp:** không có xung đột. Tác giả `boykioyb`, không có trailer (`git log --format='%(trailers:key=Co-Authored-By)' e3c85c8..1a14f3b` trống).
- **Session cha duyệt ảnh trước khi gộp:**
  - thread trống có hai thread con, thread có nội dung, thread dài hơn cửa sổ, ở 1x sáng 1108×716: khớp mẫu;
  - thread trống ở tối: đọc rõ.
- **Chấp nhận các chỗ lệch mẫu làn UI ghi trong `review.md`:**
  - thanh trên 48 thay vì 44, panel bo 12 thay vì 10 (hằng số của kit);
  - chữ phụ và nhãn GROUP dùng `#6f6f6f` (4,9:1) vì `text-weak` (3,3:1) dưới AA;
  - feed giữ cột 760;
  - "Unknown" khi chưa đo token;
  - không có avatar người trả lời;
  - "Xem thread ›" giữ chỗ lúc nghỉ.

## Lockfile: `pin-project-lite` 0.2.18 bị rút
- **Lần chạy gate đầu trên `6b8dfc0`:** `ci-local` exit 1, chỉ vì `cargo deny`: "advisories FAILED", `error[yanked]` cho `pin-project-lite 0.2.18`. Test 963 pass, 0 fail. Log giữ ở [ci-local-before-bump.log](ci-local-before-bump.log), exit code ở [exits-before-bump.txt](exits-before-bump.txt).
- **Nguyên nhân:**
  - Tác giả crate rút 0.2.14 đến 0.2.18 vì lỗi soundness: chấp nhận nhầm cú pháp làm hỏng drop guarantee của `Pin`, hoặc bỏ qua được kiểm tra. Lỗi này sửa ở 0.2.19, ra ngày 2026-12-02 (CHANGELOG của crate).
  - Lockfile không đổi từ lần 14 (`78dd5f0`).
- **Sửa (`1a14f3b`):** `cargo update -p pin-project-lite --precise 0.2.19`.
  - Chỉ đổi `Cargo.lock`, hai dòng; crate gián tiếp qua `zbus` và `tokio`, không thêm cạnh phụ thuộc.
  - Checksum `f120c8d5…ffe` khớp số crates.io công bố.
  - Không thêm ngoại lệ vào `deny.toml`.
- **Làn UI đã được báo:** khi chạy gate cho Lô 18 phải gộp `m2/integration` (từ `1a14f3b`) hoặc nâng như trên.

## Gate (`target/` riêng của worktree này, trên `1a14f3b`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 963 pass, 0 fail, 4 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 53 PASS, có `[demo]` và `[attachments]`; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Giới hạn
- **Chưa xem trên cửa sổ thật ở màn owner.** Chỉ có snap headless và mẫu dựng bằng trình duyệt. VoiceOver, rê chuột và Tab bằng tay chưa kiểm; test headless có kiểm Tab và tên truy cập.
- **Feed chưa theo mẫu,** vì mẫu chưa vẽ feed. Feed và thread đang khác bề rộng cột (760 và 640).
- **Đính kèm trên giao diện** (Lô 18) chưa có; làn UI đang làm.
