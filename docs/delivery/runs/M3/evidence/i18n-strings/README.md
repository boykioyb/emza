# M3-T22: chuyển chuỗi sang khóa (VI), làn UI

Nhánh `m3/i18n-strings`, cắt từ `m2/integration` `e302414` (`--no-track`). Theo [ADR-0033](../../../../../adr/ADR-0033-localization.md) (**proposed**, mặc định Q8, Q9 áp dụng: chữ hiện tại là catalog VI nguồn) và [ADR-0028](../../../../../adr/ADR-0028-features-first-then-tests.md): không viết test acceptance hay mutation mới; test có sẵn phải xanh và mỗi assert đổi có lý do. Mã do ba subagent **sonnet** viết (một vùng một lượt, tuần tự); tôi duyệt từng diff, chạy kiểm máy và sàn trước khi commit.

## Kết quả
- **348 khóa VI**: `ds.*` 28 (`crates/design-system/src/i18n/vi.rs`), `shell.*` 58 (28 của Cài đặt từ T21 + 30), `banner.*` 2, `error.*` 17, `inspector.*` 51, `workspace.*` 84, `chat.*` 79, `attach.*` 29. Mỗi khóa đúng một chuỗi; khóa lặp trong một catalog làm build debug báo.
- **Chữ tiếng Việt không đổi một ký tự**: snap trước và sau **giống hệt từng điểm ảnh (23/23)** và cây trợ năng (`--tree`: nhãn, tooltip, tên) **giống hệt từng byte (23/23)**; [compare/report.md](compare/report.md).
- Kiểm máy mỗi vùng (script ném đi, kết quả trong báo cáo): mọi chuỗi Việt bị gỡ khỏi mã là giá trị catalog nguyên văn (trừ chỗ ghép thành câu nguyên, do test của vùng đó phủ); mọi `t_args` điền đúng các lỗ `{tên}` của mẫu câu; mọi khóa `t("…")` có trong catalog.

## Chọn cách lấy chuỗi cho nhãn của `crates/design-system`
**Đã chọn: chuyển phần tra khóa vào DS** (`emza_design_system::i18n`: `Locale`, ngôn ngữ hiện tại, `Translator`, lỗ `{tên}`, `t`, `t_args` cho khóa `ds.*`); app giữ catalog và việc chọn ngôn ngữ, `t` của app hỏi catalog app rồi catalog DS. Không thêm dependency.
| | Truyền chuỗi đã dịch qua tham số | Tra khóa trong DS (chọn) |
|---|---|---|
| Đổi API DS | Mọi component có chữ riêng (banner kết nối, chân run, thanh trạng thái, giá trị Unknown, nhãn ✕ của thẻ, kẹp giấy) đổi chữ ký hoặc nhận một struct nhãn; mọi chỗ gọi và test của DS đổi theo | Không đổi chữ ký (hai hằng thành hàm: `attach_soon()`, `unknown_words()`) |
| Chữ mặc định | Component không có chữ mặc định: gọi quên truyền thì không có nhãn | Component tự có chữ, ngôn ngữ theo cài đặt |
| Phụ thuộc | DS không biết ngôn ngữ | DS biết `Locale`; vẫn không phụ thuộc app (kiểm kiến trúc xanh) |
| Rủi ro | Nhãn a11y bị bỏ sót lặng lẽ | Hai catalog (app và DS) cần khóa không trùng: dùng tiền tố `ds.` |

## Chuỗi tra: ngôn ngữ chọn, rồi en, rồi **vi**, rồi chính khóa
T21 làm "chọn, en, khóa". Khi catalog EN và JA còn gần như trống (T23), chọn `ja` hay `en` sẽ hiện khóa thô trên mọi màn chưa dịch; dòng M3-T23 trong `break-task.md` đã nói "chuỗi không dịch được hiện en rồi VI". Nên VI (nguồn, mọi khóa đều có) chen vào trước khóa; khóa chỉ hiện khi không catalog nào có.

## Test có sẵn phải đổi assert (lý do), 18 chỗ, không xoá, không nới
- Vùng DS, shell, inspector: **1** ([test-changes-ds-shell.md](test-changes-ds-shell.md)): hằng `ATTACH_SOON` thành hàm `attach_soon()`.
- Vùng workspace: **0**.
- Vùng chat, attach: **17** ([test-changes-chat-attach.md](test-changes-chat-attach.md)). Hai nguyên nhân: (a) hằng chứa chữ Việt (`PROVIDER_NO`, `PROVIDER_MAYBE`, `UNKNOWN`, `UNSUPPORTED`, `WAIT_UPLOAD`, `KEY_HINT`, `FIXTURE_NOTE`) giờ giữ **khóa** vì mã lưu nó trong state rồi mới vẽ bằng `t(..)`, nên test so với chữ vẽ ra đổi thành so với `crate::i18n::t(HẰNG)` (cùng chữ ở tiếng Việt, ngôn ngữ mọi test chạy); (b) state từng giữ câu Việt nay giữ khóa (`Load::Failed`, `Chat::composer_error`) nên test đọc qua `t(..)` hoặc `composer_error_text()`. Hai chỗ trong số này giữ cho assert **phủ định** còn nghĩa (`!contains(HẰNG)` sẽ đúng mãi với một khóa). Một chỗ ở test `#[ignore]` (cần daemon thật), biên dịch ở mọi lần chạy nhưng không chạy ở đây.

## Chữ lưu trong state (vẽ sau) và vì sao quan trọng
Chữ tính lúc xảy ra việc nhưng vẽ về sau bị đóng băng theo ngôn ngữ của lúc đó. Đã làm: chữ **cố định** lưu dưới dạng khóa và vẽ bằng `t(..)` (mọi `Stage` lý do, chi tiết quá lớn qua `Over`, `Reported::Unknown` của token, `Load::Failed`, `Feed::note`, `create_error`, `composer_error` từ hằng của chat); `Run.error` vẽ lại bằng `safe_error(code).1`; giá trị phiên bản dòng ảo của thread có ngôn ngữ để đổi ngôn ngữ dựng lại dòng. **Còn đóng băng** (ghi ở review): câu "tin quá dài" (có số KB), các `safe_error(code).1` làm dự phòng trong `live.rs` (`Load::Failed`, `Feed::note`, `create_error`, `Feed::composer_error` khi lỗi đến từ daemon), `title::display` (tiêu đề rỗng thành "(không tên)" lúc lưu dữ liệu), tên tệp dán ("Ảnh dán …png") và dự phòng "tệp" (dữ liệu gửi sang daemon). Hướng sửa: `safe_error::safe_key(code)` rồi đổi các chỗ gọi ở `live.rs`; lưu tiêu đề thô và thay lúc vẽ.

## Chưa chuyển, có chủ ý
Chú thích; test; dữ liệu mẫu và công cụ dev (`dev_source.rs`, `workspace/fixture.rs`, `slice_playback.rs`, `Attach::demo`, `gallery.rs` của DS, `chat/mod.rs` `DEV_MARKDOWN`, `chat/state.rs` `FIXTURE_PROMPT`); `ErrorBody.message` trong `chat/{state,live}.rs` (không vẽ lên màn: màn chỉ vẽ `safe_error(code)`); khóa phần tử của hàng số liệu trong Inspector (`metric(key, name, …)`: id mà `slice_tests.rs` tìm; tên hiển thị đã qua `t`); tên kỹ thuật (Leader, Runtime, provider, model, id, `Unknown`, `Emza`); dạng số, ngày, giờ, đơn vị (`1,2 MB`, `dd-mm-yyyy`, `HH:MM`) và ký tự ngăn (`, ` và ` · `).
`GAP-07` (kit có nhãn a11y tiếng Anh cố định): `ToastRegion` đã đổi tên qua khóa `shell.toast.region` và `SplitView` qua `grip_labels(t(..), t(..))`; không còn nhãn kit tiếng Anh nào được biết (ghi ở `docs/ui/rune-kit-gap-audit.md`).

## Chưa kiểm / rủi ro
- JA và EN chưa có khóa nào ngoài Cài đặt (T23): chọn `ja` hay `en` vẫn hiện tiếng Việt ở mọi màn khác (đúng theo chuỗi tra ở trên). Chưa có bằng chứng nhìn thấy một chuỗi đã chuyển đổi ngôn ngữ ngoài Cài đặt; cơ chế (khóa, ngôn ngữ hiện tại, lỗ, chuỗi tra) đã có test từ T21 cho Cài đặt và chạy y như vậy cho mọi khóa.
- Hàng Leader tách quanh `{name}` với khoảng `gap(XS)`: ở tiếng Nhật (không viết cách) sẽ có khoảng trắng thừa; T23 xử lý.
- Dấu phân cách `, ` và ` · ` của tên trợ năng và tooltip còn nằm trong mã (tiếng Nhật muốn `、`).
- Ảnh tối và 1108 x 716 sáng; không chụp ở 1x của máy khác; chưa chạy VoiceOver; `ci-local`, `--check`, e2e chưa chạy (ngoài sàn của đợt này).

## Lệnh và kết quả (trên cây trước commit cuối)
| Lệnh | Exit | Kết quả |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | sạch |
| `cargo clippy -p emza-desktop -p emza-design-system --all-targets --offline --locked -- -D warnings` | 0 | sạch |
| `cargo test -p emza-desktop -p emza-design-system --offline --locked` | 0 | 80 + 469 pass, 0 fail (2 ignored: cần daemon thật) |
| `cargo xtask check-ui-kit` | 0 | 78 file, 0 baseline hit |
| `cargo xtask check-architecture` | 0 | 19 crate, 30 cạnh nội bộ, 30 cạnh ngoài |
| `scripts/secret-scan.sh` | 0 | PASS, 0 finding (trước mỗi commit) |
| `scripts/snap.sh` + `scripts/compare.py` | 0 | 23 snap trước, 23 sau, 23/23 giống hệt điểm ảnh, 23/23 cây trợ năng giống hệt |

## Ảnh
1108 x 716, 1x, tiếng Việt (prefs `locale=vi`), sáng (và tối cho feed, thread, thread có tệp, thread trống, inspector, palette, Cài đặt, menu dự án) cộng ba tab inspector và bốn kịch bản của run (lỗi, ngắt, thiếu usage), cửa sổ 480 cho ngăn kéo. "Trước" là binary của `e302414`. Dựng: `BIN=<binary> scripts/snap.sh <before|after>` rồi `scripts/compare.py`.
