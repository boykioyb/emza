# M3-T21: hạ tầng i18n (làn UI)

Nhánh `m3/i18n`, cắt từ `m2/integration` `e6c7f06` (`--no-track`). Theo [ADR-0033](../../../../../adr/ADR-0033-localization.md) (**proposed**: mặc định Q8, Q9 của `runs/M3/plan.md` mục 10.2 áp dụng vì owner chưa trả lời) và [ADR-0028](../../../../../adr/ADR-0028-features-first-then-tests.md): không viết test acceptance hay mutation mới ở đợt này (pha test làm sau); test có sẵn phải xanh.

## Việc đã làm
- **`apps/desktop/src/i18n/`** (mới): `Locale { Vi, Ja, En }`, `LocalePref { System, Vi, Ja, En }` (giá trị lưu `locale=system|vi|ja|en`), `t(key)` (đúng ngôn ngữ đang chọn, rồi en, rồi hiện chính khóa; không panic), ba catalog `vi.rs` (nguồn), `en.rs` (dự phòng), `ja.rs` (**dịch máy, chưa người bản ngữ duyệt**, ADR-0033 mục 8). Khóa dạng `<khu>.<màn>.<nội dung>`. Bảng tra là `HashMap` dựng một lần mỗi ngôn ngữ; khóa lặp trong một catalog làm build debug báo (release giữ cái đầu).
- **Ngôn ngữ đang dùng** là một giá trị trên luồng UI, đặt mỗi khung ở đầu `shell::view::view` từ pref và ngôn ngữ hệ thống (`LocalePref::resolve`): theo hệ thống nếu là `vi` hoặc `ja`, còn lại `vi` (kể cả hệ thống tiếng Anh: `en` chỉ khi người dùng chọn). Đổi ngôn ngữ là một thay đổi state như mọi thay đổi khác: khung kế tiếp vẽ lại mọi chuỗi đã chuyển khóa, **không khởi động lại**.
- **Ngôn ngữ hệ thống không cần crate mới:** Rune có `Cx::locale()` (`NSLocale.preferredLanguages` trên macOS). Trong test, `system_language` trả `None` để máy dev đặt tiếng Nhật không đổi chữ mà test đang đọc.
- **Setting `locale`:** `Prefs::locale`, lưu ở `shell-prefs.txt` cùng theme (R2-22, settings wire, chưa có nên **tạm thời**; chuyển sang đó sau). Giá trị lạ đọc ra mặc định (`system`).
- **Bộ chọn trong Cài đặt:** một mục "Ngôn ngữ" (Tự động | Tiếng Việt | 日本語 | English; mỗi ngôn ngữ bằng tên của chính nó, không dịch) giữa "Giao diện" và "Chuyển động". Bốn lựa chọn không vừa cạnh một nhãn ở cửa sổ hẹp nhất (420), mà tiêu đề mục đã nói tên hàng, nên hàng chỉ có điều khiển, nằm bên phải, padding đoạn `space::SM`; hàng giữ nhãn làm tên truy cập.
- **Chuyển khóa:** cả màn Cài đặt (`settings.rs`, 28 khóa `shell.settings.*`): tiêu đề, nút quay lại, tên mục và hàng, lựa chọn chủ đề và mật độ, giá trị động cơ và trạng thái. Chữ tiếng Việt giữ nguyên từng ký tự (snap "trước" và "sau, vi" khác nhau đúng ở mục mới). `Unknown` giữ nguyên là chính chữ ấy ở mọi ngôn ngữ (S3 mục 8).

## Cái gì chưa làm (đúng phạm vi)
- **T22** (chuyển hết chuỗi sang khóa) và **T23** (catalog JA đầy đủ, đo phông). Ngoài màn Cài đặt, mọi chữ vẫn tiếng Việt viết thẳng: chọn `ja` thì sidebar, thanh trạng thái, thread vẫn tiếng Việt (thấy trong ảnh JA).
- Nhãn trong `crates/design-system` (nhãn a11y như "Xoá {tên}", "Sao chép mã"): chưa đụng. **Câu hỏi cho T22:** DS không phụ thuộc được `apps/desktop` (kiểm kiến trúc), nên nhãn của DS hoặc nhận chuỗi từ tham số, hoặc phần tra cứu (`Locale`, `t`) dời xuống DS. Chưa chọn.
- Menu và tiêu đề cửa sổ của macOS.
- Views dùng `memo` (nếu có khi chuyển T22) phải đưa ngôn ngữ vào version của memo; màn Cài đặt dựng lại mỗi khung nên không cần.

## Lệnh và kết quả (trên cây làm việc trước khi commit)
| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | sạch |
| `cargo clippy -p emza-desktop -p emza-design-system --all-targets --offline --locked -- -D warnings` | 0 | sạch |
| `cargo test -p emza-desktop -p emza-design-system --offline --locked` | 0 | 80 + 469 pass, 0 fail (2 ignored: cần daemon thật) |
| `cargo xtask check-ui-kit` | 0 | 67 file, 0 baseline hit |
| `cargo xtask check-architecture` | 0 | 19 crate, 30 cạnh nội bộ, 30 cạnh ngoài |
| `scripts/secret-scan.sh` | 0 | PASS, 0 finding (trước commit) |

Một kiểm tra tạm (test ném đi, **không commit**, theo ADR-0028) xác nhận: bấm "日本語" thì nhãn màn Cài đặt thành "設定" ngay khung kế, `locale=ja` được ghi vào file prefs, bấm "English" thì thành "Settings", bấm "Tự động" khi không có ngôn ngữ hệ thống thì về "Cài đặt"; `resolve` cho `ja-JP`→ja, `vi`→vi, `en-US`→vi, `fr_FR`→vi, không có→vi, `en` chọn tay→en; khóa không có hiện chính khóa.

## Test có sẵn phải đổi assert (lý do)
Thêm mục "Ngôn ngữ" làm đổi ba chỗ mà test ghim danh sách mục và hàng của Cài đặt: `t22_only_real_settings_and_unknown_is_shown` (danh sách nhãn hàng và tiêu đề mục), `t22_layout_follows_the_rune_settings_demo` (các mục cách nhau XL, thêm mục mới vào danh sách). Cũng `round_trips` của `prefs.rs`: literal `Prefs` đủ trường nên thêm `locale`. Không xoá test nào. `t22_minimum_width_fits_without_cut_text` đã bắt bộ chọn bốn đoạn kèm nhãn bị cắt ở 420 (nhãn rộng 0): lý do hàng chỉ có điều khiển.

## Ảnh
1108×716, sáng, 1x: [trước | sau vi | sau ja | sau en](compare/settings-light-1108.png), và ở cửa sổ hẹp nhất [420 vi | ja](compare/settings-light-420.png). Còn `after/settings-ja-dark-1108.png`. "Trước" là binary của `e6c7f06`. Dựng: `BIN=<binary> scripts/snap.sh <before|after>` rồi `scripts/compare.py` (hook `EMZA_DEV_SETTINGS`; prefs mỗi cảnh ghi `locale=` riêng).

## Chưa kiểm
Phông và ngắt dòng tiếng Nhật ngoài máy này (ảnh JA vẽ đúng trên máy dev; R9 Unknown), người bản ngữ duyệt bản JA (Q8), VoiceOver đọc bộ chọn và nhãn đã dịch, đọc ngôn ngữ hệ thống thật khi chọn "Tự động" (test và snap không có ngôn ngữ hệ thống: giá trị mặc định `vi`).
