# M2-T27: inspector sang kit Rune (TL thay Dev-7/Dev-8, 2026-12-02)

**Kết quả: SUBMITTED.** Gate tất định PASS; chỉ kiểm headless và offscreen. Chưa kiểm cửa sổ macOS thật, VoiceOver, chưa có review độc lập.
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 399 pass / 0 fail / 1 ignored ([log](ci-local.log)). `kit-guard` 0/0: `OK check-ui-kit: 46 files, 8 baseline hits in 7 entries`.
- `scripts/dev-desktop.sh --check` exit 0, 3/3 ([log](dev-desktop-check.log)).
- Mutation: 4 lần (T15-F03, F04, F05, tab theo lựa chọn), mỗi lần đưa lỗi trở lại và test chỉ định đỏ: [mutation.log](mutation.log) (chạy lại sau lần chỉnh Overview cuối; mã nguồn đã được `mutate.py` khôi phục, kiểm lại bằng `rg`).
- Gate chạy **sau** hai chỉnh sửa hình cuối (tiêu đề Card, nhãn tab "Raw"), nên log phản ánh mã cuối. Hook dev `EMZA_DEV_INSPECTOR_TAB` nằm trong chuỗi đó.

## Baseline `kit-baseline` (guard: `OK … 8 baseline hits in 7 entries`)

| File | Rule | Trước (sau T26) | Sau |
|---|---|---|---|
| `apps/desktop/src/inspector/view.rs` | hand-role | 1 | 0 |
| `crates/design-system/src/components/inspector_tab.rs` | hand-role | 1 | 0 (file xoá) |

10 → 8 dòng, 9 → 7 mục (T24: 26). Khớp bảng đích của `break-task.md` (`inspector/view.rs`, `inspector_tab.rs` về 0). Còn lại: `shell/view.rs` (palette, T28), `shell/settings.rs` (T29), `connection_banner.rs` (T30), `attachment_chip.rs`, `thread_row.rs` (T31).

## Đã đổi
- **Thanh tab** = `SegmentedControl::as_tabs` (role `tablist`, một Tab stop, ←/→ đổi tab và chọn, Home/End về hai đầu), khoá `inspector-tabs`, các đoạn là `inspector-tabs/segment0…3` (trước: `inspector-overview|timeline|tools|raw`). DS `InspectorTab` xoá; gallery dùng `SegmentedControl`.
- **Overview** = hai `Card` (Hiệu năng, Usage) ngăn bằng `Divider`, giữ nguyên hàng số liệu có khoá (`TTFT`, `Input tokens`, …) và `UnknownValue` (giá trị chưa báo vẫn là Unknown, không thành 0). Tiêu đề là chữ thường đặt trên `Card`; vạch accent của `Card` là màu `border` trung tính. Lý do: `Card::title(.., None)` vẽ một dấu "—" mờ thay icon và vạch mặc định là `icon_base` (đen đậm ở light), xem ảnh trước khi sửa trong [review.md](../../review.md) mục T27.
- **Chi tiết tool** = `Collapsible::ghost` (khoá `tool-details-{seq}`): chỉ có thông báo «redacted» và số byte, không có nội dung.
- **Timeline và Raw**: dòng chọn được giữ kit `Button` (kit `List` là danh sách chọn có ô tìm, không phải log; gap audit #26 ghi "GAP: không"). Raw chỉ hiện `SafeEvent` đã lọc; nút "Sao chép JSON" giữ nguyên.
- **Nhãn tab thứ 4** "Raw Events" → "Raw" kèm tooltip "Raw Events": ở khung 360 pt, `SegmentedControl` chia đều bốn đoạn và cắt chữ thành "Raw Ev…". Lệch so với wireframe `slice-1-screens.md` (S5), finding T27-F01: parent chọn giữ "Raw" + tooltip (tạm, Design duyệt hình). Kit không cho đặt tên truy cập riêng cho một đoạn: tên truy cập là "Raw", tooltip và mô tả truy cập là "Raw Events".
- **T15-F03** (inspector giữ 256 event, bỏ cũ mà không báo) FIXED: đếm `dropped_events`, Timeline và Raw ghi "Đã bỏ N event cũ nhất; chỉ giữ M event gần nhất." **T15-F04** (câu trả lời trong inspector không giới hạn) FIXED: giữ 64 KiB, ghi "Hiển thị tối đa 64 KiB…". **T15-F05** (một delta ra "0.000 ms (observed)") FIXED: thời gian stream chỉ có khi first ≠ last delta, ngược lại Unknown.
- Hook dev (debug): `EMZA_DEV_INSPECTOR_TAB=overview|timeline|tools|raw` chọn tab cho `--snap` (không bấm được); `EMZA_DEV_INSPECTOR` giờ mở inspector trên `Target::Chat(latest_attempt)` để ảnh có dữ liệu run thật, không phải "Run không còn dữ liệu".

## Ảnh (offscreen, @2x, kịch bản `normal` 10 s; 6 snap exit 0, [snap-commands.log](snap-commands.log), [snap-run.log](snap-run.log))
`snaps/overview-{dark,light,hc}.png`, `timeline-dark.png`, `tools-dark.png`, `raw-dark.png` (kèm `.tree.txt`). Ảnh ghép [T24 | T27 | mẫu kit]: [composites/T27-now-after-kit.png](composites/T27-now-after-kit.png). **Cột "hiện tại" là snap `inspector.png` của T24**: lúc đó hook dev chưa mở run nên inspector hiện "Run không còn dữ liệu"; so được cấu trúc (tab, vị trí), không so được nội dung. Mọi ảnh là offscreen.

## Chưa làm / chờ
- Chờ Design xem hình: nhãn "Raw" so với wireframe "Raw Events" (T27-F01; parent đã chọn giữ "Raw", tạm).
- BLOCKED-USER: cửa sổ macOS thật, VoiceOver đọc tab và Collapsible.
- Chưa có review độc lập (Dev-6 UI).
- Không đổi: phím tắt, `live_source`, `safe_error`, Unknown, redact, copy JSON.
