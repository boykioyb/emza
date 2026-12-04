# Tích hợp lần 19 · `m2/integration` (2026-12-03)

TL (session cha thay TL). Gộp năm ADR đề xuất của M3 và Lô 18.1 của làn UI (thẻ tệp xếp ngang, owner chọn).

## Gộp gì
| Nhánh nguồn | Commit nguồn | Commit merge | Nội dung |
|---|---|---|---|
| `m3/adrs` (cắt từ `4cf9bf5`) | `2a6075a` | `cfbdffa` | M3-T01: ADR-0029 pool session, 0030 SDK additive, 0031 account và cô lập, 0032 solo leader và membership, 0033 localization. Cả năm proposed, mặc định Q1..Q11 của `runs/M3/plan.md` áp dụng |
| `m2/ui-attachment-cards` (cắt từ `e0bab16`, đã gộp `c93febb` bằng `23120a6`) | `9b4fbc8` | `ce4034b` | Lô 18.1 (M2-T45): chip đính kèm thành thẻ hai dòng xếp ngang theo màn 3 của [mẫu](../../../../../ui/mockups/owner-1x/README.md) |

- **Commit của session cha:**
  - `80ac59f`: evidence lần 18.
  - `e6c7f06`: đặc tả mẫu ghi viền thẻ ở chế độ tối.
- **Xung đột:** không có.
- **Tác giả:** mọi commit là `boykioyb`, không có trailer.

## Session cha duyệt trước khi gộp
- **Lô 18.1:** so ảnh 1x sáng 1108×716 (thread và feed) với màn 3 của mẫu (`attachment-cards/compare/`). Khớp:
  - thẻ 196×44 xếp ngang, 3 thẻ một hàng;
  - dòng 2 theo trạng thái ("Đang tải 0%", "25 MB, quá 20 MB" và "Không tìm thấy tệp" màu đỏ);
  - cảnh báo provider một dòng dưới các thẻ;
  - dưới tin đã gửi là thẻ không có ✕.
- **Chỗ lệch mẫu đã nhận:** viền thẻ ở chế độ tối dùng `border` thay `border-weak`, vì ở tối `#282828` gần như trùng nền composer `#242424`. Ghi ở ADR-0025 mục 34 và đặc tả mẫu (`e6c7f06`).
- **Gate riêng của làn trên `23120a6`:** ci-local 1032, `--check` 4/4, e2e thật, release check; mutation LAC 33/33, L18 36/36.
- **Năm ADR M3:** chỉ tài liệu. Các điểm subagent tự ghi là còn thiếu trong kế hoạch M3 (liên kết membership với account, bảng snapshot của run, trần 1 KiB của `system.health` khi báo theo từng session) phải chốt trước khi code M3.

## Gate (`target/` riêng của worktree này, trên `e6c7f06`)
| Lệnh | Exit | Kết quả | Log |
|---|---|---|---|
| `scripts/ci-local.sh` (gồm `cargo deny check`) | 0 | 1058 pass, 0 fail, 5 ignored; advisories, bans, licenses, sources ok | [ci-local.log](ci-local.log) |
| `scripts/dev-desktop.sh --check` | 0 | usage, no_usage, slow, attachments PASS | [dev-desktop-check.log](dev-desktop-check.log) |
| `cargo check -p emza-desktop --release --locked --offline` | 0 | sạch | [release-check.log](release-check.log) |
| `scripts/e2e-slice.sh --real` | 0 | 53 PASS; cleanup leftover=0 | [e2e-slice-real.log](e2e-slice-real.log) |
| `scripts/secret-scan.sh` | 0 | 0 finding | [secret-scan.log](secret-scan.log) |

Exit code ghi lúc chạy ở [exits.txt](exits.txt); commit được kiểm ở [head.txt](head.txt).

## Giới hạn
- **Lô 18.1 chưa kiểm trên máy thật:** tooltip khi rê chuột (macOS dựng bằng AppKit; mới kiểm chuỗi `help`), VoiceOver, màn thật, tương phản cao bằng mắt.
- **Năm ADR của M3 còn proposed.** Owner chưa trả lời 11 câu hỏi của kế hoạch M3, nên mặc định áp dụng.
