# M2-T25: shell, sidebar và header sang kit Rune (TL, 2026-12-02)

**Kết quả: SUBMITTED (cập nhật sau lô 2, làn UI `m2/ui`).** Đã chạy lại trọn gói sau khi `size::HEADER` 44 → 48 pt: `ci-local` exit 0 (401 pass / 0 fail / 1 ignored), `--check` exit 0 (3/3), 27 snap exit 0 (thêm Settings dark/light/HC), `--chrome` 6/6 "0 overlapping elements" (đèn ở y = 25), `compose.sh` exit 0; các log và ảnh dưới đây là của lần chạy lại này. Chi tiết lô 2 ở `review.md` mục "Làn UI — T25 hoàn tất". Gate tất định PASS; chỉ kiểm headless và offscreen (không có cửa sổ macOS thật, trackpad, fullscreen thật, VoiceOver).
- `scripts/ci-local.sh` exit 0, `CI-LOCAL: PASS`, 401 pass / 0 fail / 1 ignored; desktop 187 pass + 1 ignored ([log](ci-local.log)). `kit-guard` 0/0, `kit-guard-selftest` 1/1.
- `scripts/dev-desktop.sh --check` exit 0, 3/3 kịch bản `usage`/`no_usage`/`slow` với daemon thật ([log](dev-desktop-check.log)). Đây là kiểm duy nhất chạy đường live của desktop với `Client` chặt hơn của A2.
- POC: [POC.md](POC.md) (10 test, [log](poc-tests.log)); kết luận: kit đỡ được khung, rail và drawer giữ tự vẽ.
- Mutation: 21 lần (12 của A2, 9 của T25), mỗi lần đưa lỗi trở lại và test được chỉ định phải đỏ: [mutation.log](mutation.log), `../A2-backend-findings/scripts/mutate.py`.
- Một lần chạy `ci-local` và `--check` này phủ cả A2 (finding backend) và T25; bản sao log ở [A2](../A2-backend-findings/).

## Baseline `kit-baseline` (guard `cargo xtask check-ui-kit`: `OK … 13 baseline hits in 12 entries, 2 kit-gap exemptions, 13 gaps declared`)

| File | Rule | Trước | Sau |
|---|---|---|---|
| `apps/desktop/src/sidebar/view.rs` | hand-role | 3 | 0 |
| `apps/desktop/src/sidebar/view.rs` | raw-text-input | 1 | 0 |
| `apps/desktop/src/shell/view.rs` | abs-overlay | 4 | 1 (palette, T28) |
| `apps/desktop/src/shell/view.rs` | hand-modal | 3 | 1 (palette, T28); 2 dòng khác mang `// kit-gap: GAP-09` |
| `apps/desktop/src/shell/view.rs` | hand-role | 4 | 2 (palette, T28) |
| `crates/design-system/src/components/tab_bar.rs` | hand-role | 2 | 0 (file xoá) |
| `crates/design-system/src/components/thread_row.rs` | hand-role | 1 | 1 (T31 xoá file; app thôi dùng) |

Tổng 26 → 13 dòng, 15 → 12 mục. Khớp bảng đích của brief từng dòng.

## Ảnh (offscreen, `emza-desktop --snap`, @2x, kịch bản `normal` 10 s; 27 snap exit 0 (24 của T25 + 3 Settings sau 48 pt), [snap-commands.log](snap-commands.log))
- `snaps/{1440x900,420x900}-{dark,light,hc}-{open,collapsed}.png` (12 ảnh, kèm `.tree.txt`).
- `snaps/900x900-dark-inspector.png` (inspector nổi), `700x900-dark-rail.png`, `540x900-dark-drawer.png`, `540x900-dark-drawer-open.png`.
- `snaps/chrome-{1440x900,700x900,420x900}-{open,collapsed}.png`: `--chrome` vẽ vùng đèn và liệt kê phần tử đè lên nó: **6/6 "0 overlapping elements"** (đường render thật, bổ sung cho `tests_lights.rs`).
- Ảnh ghép [hiện tại (T24) | sau (T25) | mẫu kit]: [composites/T25-now-after-kit.png](composites/T25-now-after-kit.png) (light 1440x900) và [composites/T25-drawer-now-after-kit-peek.png](composites/T25-drawer-now-after-kit-peek.png) (540). Ô "hiện tại" và mẫu kit đọc từ thư mục T24, bản ghép nằm ở đây; script chép sang `scripts/` và chỉ ghi vào thư mục T25.
- **Mọi ảnh là offscreen**, không phải chụp cửa sổ macOS thật. Ảnh HC cho thấy viền thẻ 1 pt (T25-F04).

## Cách chạy lại
```bash
cargo build -p emza-desktop && bash docs/delivery/runs/M2/evidence/T25-shell-sidebar/scripts/snap.sh && bash docs/delivery/runs/M2/evidence/T25-shell-sidebar/scripts/compose.sh
```

## Chưa làm / chờ
- **Chờ parent (TL)**: dải toolbar 48 pt thay 44 (câu 1 lô 1), GAP-12, GAP-13, hệ quả UX T25-F01/F02 (lô 2). `workspace.md` và `size::HEADER` chưa sửa.
- BLOCKED-USER: cửa sổ macOS thật, VoiceOver, IME thật, A-IME-1…4.
- Chưa có review độc lập (đề xuất Dev-6, DevOps).
