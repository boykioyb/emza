# M2-T30: banner, status bar, toast sang kit Rune (TL thay Dev-7, 2026-12-02, làn UI `m2/ui`)

**Kết quả: SUBMITTED.** Gate tất định PASS; chỉ kiểm headless và offscreen. Chưa có Design xem hình, VoiceOver (live region của banner và toast), review độc lập của người.
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 434 pass / 0 fail / 1 ignored ([log](ci-local.log)). `kit-guard`: `OK check-ui-kit: 48 files, 2 baseline hits in 2 entries, 2 kit-gap exemptions, 14 gaps declared`.
- `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)).
- Mutation: 8 lần (thêm: số lần thử trong chữ banner, nút ✕ của toast; bản dưới liệt kê sáu lần đầu), mỗi lần đưa lỗi trở lại và test chỉ định đỏ ([mutation.log](mutation.log)): bỏ màu vạch banner, bỏ nút "Chi tiết" khỏi dòng banner, toast không tự tắt, toast không đếm lại khi sao chép lần hai, nút sao chép của inspector không báo, báo "đã sao chép" khi clipboard từ chối. `wrap_anywhere` so với `wrap` của chữ banner là mutation tương đương (có `min_w(0.0)` thì tên dài không dấu cách vẫn tự ngắt); test `a_long_unbroken_provider_name_stays_inside_the_banner` ghim hành vi.

## Baseline `kit-baseline` (guard: `OK … 2 baseline hits in 2 entries`)

| File | Rule | Trước (sau T29) | Sau |
|---|---|---|---|
| `crates/design-system/src/components/connection_banner.rs` | hand-role | 1 | 0 |

3 → 2 dòng, 3 → 2 mục (T24: 26). Còn lại: `attachment_chip.rs`, `thread_row.rs` (T31). Khớp bảng đích của `break-task.md` (`connection_banner.rs` về 0).

## Đã đổi
- **Banner kết nối** = kit `Card::accent(màu trạng thái)`: vạch accent (đỏ mất kết nối / runtime chưa chạy, vàng đang kết nối lại, xanh đã kết nối lại), icon Lucide (loader, cảnh báo, dấu tích; trước là ký tự ◐ ⚠ ✓), chữ, và nút kit `Button` trên cùng một dòng. Vẫn `role=status`, vùng live lịch sự, nhãn là câu thông báo; giữ khoá `banner`, `banner-action`, `banner-runtime-down`, `restart-runtime`. "Chi tiết" (chỉ khi mất kết nối) giờ là nút ghost cùng dòng (`ConnectionBanner::view_with_actions`); trước nó bị gắn sau cả Card, ngoài dòng. Chỗ đặt dính đầu panel vẫn của Emza (`GAP-04`). **Banner cao ~48 pt** (thanh cũ 32 pt; nút kit cỡ Large giữ vùng chạm 28 pt như nút cũ) và không còn nền/viền tô màu trạng thái; chữ vẫn luôn có cạnh màu (S6-3). Chữ xuống dòng khi hẹp (420 pt). **Chữ không còn số lần thử** ("Đang thử lại…"): vùng live đọc khi chữ đổi, nên nhiều lần thử liên tiếp chỉ là một thông báo. Vạch accent đạt 3:1 (chuẩn) và 7:1 (HC) ở cả bốn bảng màu.
- **Status bar**: chữ kết nối là kit `Badge` (Subtle, mực phụ) sau chấm màu trạng thái; nhóm `status-health` ẩn khỏi trình đọc (nhãn của thanh đã đọc "Dự án, Đã kết nối"); không biết thì vẫn là "Chưa rõ", không giả "Đã kết nối".
- **Toast "Đã sao chép"**: kit `Toast` trong `ToastRegion`, mount một dòng vào `layer` của `shell/view.rs`, **ghim góc trên phải dưới toolbar** (chỗ mặc định của kit là dưới phải, đè nút Gửi của composer); vùng đổi tên "Thông báo" (kit cố định "Notifications", `GAP-07`). Hiện khi sao chép mã (`copy-code-*`), câu trả lời (`copy-N`) và JSON event của inspector (`copy-event-N`), **sau khi clipboard trả lời** (`Tx::copy_then`): hệ thống từ chối thì toast ghi "Không sao chép được" (icon cảnh báo), không báo thành công khi chưa biết; tự tắt sau 2,5 s (đồng hồ đếm từ lần poll đầu sau khi hiện); không có ✕ và không có nút nào (điều kiện của TL); chỉ ghi "Đã sao chép", không lặp lại thứ vừa chép; lần sao chép thứ hai thay toast và đếm lại. Chuyển động là của kit/Rune (không thêm chuyển động riêng).
- Banner: tên provider dài không dấu cách tự ngắt trong banner; "Chi tiết" vẫn có ở mọi banner khi mất kết nối, kể cả "Runtime chưa chạy" (như trước T30).
- Hook dev (debug): `EMZA_DEV_BANNER=disconnected|reconnecting|restored|down`, `EMZA_DEV_TOAST=1` cho ảnh.

## Ảnh (offscreen, @2x, kịch bản `normal`; 9 snap exit 0, [snap-commands.log](snap-commands.log))
`snaps/banner-disconnected-{dark,light,hc}.png`, `banner-reconnecting-light.png`, `banner-restored-light.png`, `banner-down-light.png`, `banner-disconnected-narrow.png` (420x800), `toast-{light,dark}.png`. Ảnh ghép [T24 | T30 | mẫu kit Card]: [composites/T30-banner-now-after-kit.png](composites/T30-banner-now-after-kit.png); [toast | mẫu kit]: [composites/T30-toast-after-kit.png](composites/T30-toast-after-kit.png). "Hiện tại" là snap `disconnected.png` của T24 (khung shell cũ). **Mọi ảnh là offscreen.**

## Chưa làm / chờ
- Chờ Design xem hình: banner cao hơn và không còn nền tô màu, status bar có pill, toast ở góc trên phải (lệch chỗ mặc định của kit).
- BLOCKED-USER: VoiceOver đọc vùng live của banner và toast (không đọc hai lần, không cướp focus), cửa sổ macOS thật, reduced motion trên máy thật (headless chỉ kiểm hiện/tắt, không thấy được slide).
- Không đổi: nguồn trạng thái kết nối (`live_source`), không giả "Connected", `safe_error`, Unknown.
