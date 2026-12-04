# M2-T29: Settings sang kit Rune (TL thay Dev-8, 2026-12-02, làn UI `m2/ui`)

**Kết quả: SUBMITTED.** Gate tất định PASS; chỉ kiểm headless và offscreen. Chưa có Design xem hình, VoiceOver, review độc lập của người.
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 419 pass / 0 fail / 1 ignored ([log](ci-local.log)). `kit-guard`: `OK check-ui-kit: 47 files, 3 baseline hits in 3 entries, 2 kit-gap exemptions, 14 gaps declared`.
- `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)).
- Mutation: 5 lần, mỗi lần đưa lỗi trở lại và test chỉ định đỏ ([mutation.log](mutation.log)): bỏ `press_on_return`, bỏ `justify_between`, bỏ màu chữ nhãn, đảo logic bật/tắt, bỏ núm HC.

## Baseline `kit-baseline` (guard: `OK … 3 baseline hits in 3 entries`)

| File | Rule | Trước (sau T28) | Sau |
|---|---|---|---|
| `apps/desktop/src/shell/settings.rs` | hand-role | 1 | 0 |

4 → 3 dòng, 4 → 3 mục (T24: 26). Còn lại: `connection_banner.rs` (T30), `attachment_chip.rs`, `thread_row.rs` (T31). Khớp bảng đích của `break-task.md` (`settings.rs` về 0).

## Đã đổi
- **Sửa kèm (khe hở có từ T21):** `kit::switch` ở HC dùng núm `accent_fg` (≥ 7:1 trên track accent; trước: núm trắng ~1,8:1 ở HC tối) và viền track tắt là `theme.border` ở độ dày HC; test ở design-system, ảnh `settings-hc.png`.
- Dòng "Tương phản cao" là **kit `Switch` làm cả dòng** (`Switch::new(on).label("Tương phản cao").flat().control_size(Small).on_toggle(..)`), thay cho dòng tự dựng có `role("switch")`, `checked`, `focusable` quanh một nút gạt bị ẩn. Role, trạng thái, tên truy cập và Space do kit; Return thêm bằng `press_on_return` (hành vi T22 giữ). `justify_between` đưa nút gạt về mép phải như các dòng khác; hover/press giữ.
- Preset mới `kit::switch_row` trong `crates/design-system`: nhãn của `Switch` trong kit là chữ nhỏ mờ, preset đổi thành chữ UI 13 pt, mực chính, như nhãn các dòng khác của thẻ. Vẫn dựa trên `kit::switch` (phẳng, viền 1 pt khi tắt, núm trắng).
- Khoá `settings-contrast` giờ là gốc của `Switch` (trước: dòng); nút gạt vẽ là `control` bên trong (trước: `settings-contrast-switch`).
- `Page`: rà `Theme::grouped` + `kit::settings_card` (đã là kit); không đổi. Header màn Settings là kit `Toolbar` (T25), đèn giao thông chừa theo `SplitView::titlebar_inset` (`tests_lights.rs` pass nguyên).
- **Không thêm `description`** cho dòng (T22 không có; `Switch::description` vẽ chữ nhỏ ngay cạnh nút gạt, không dưới nhãn, nên không hợp bố cục dòng thẻ).

## Ảnh (offscreen, @2x, kịch bản `normal` 10 s; 5 snap exit 0, [snap-commands.log](snap-commands.log))
`snaps/settings-{dark,light,hc}.png` (1440x900), `settings-hc-on-light.png` (HC bật, nền sáng, nút gạt bật), `settings-narrow-dark.png` (420x800). Ảnh ghép [T25 | T29 | mẫu kit]: [composites/T29-now-after-kit.png](composites/T29-now-after-kit.png); "hiện tại" là snap Settings light của T25 (header 48 pt). **Mọi ảnh là offscreen.**

## Chưa làm / chờ
- Chờ Design xem hình (dòng nút gạt); BLOCKED-USER: VoiceOver đọc dòng (role switch, tên, trạng thái), cửa sổ macOS thật.
- Không đổi: phím tắt, đèn giao thông (T20-fix), `live_source`, `safe_error`, Unknown.
