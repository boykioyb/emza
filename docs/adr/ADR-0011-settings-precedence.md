# ADR-0011: Thứ tự ưu tiên settings

- **Status:** proposed · không cần POC ở M1 · đóng ở review M0 (M0-T07), kiểm bằng property test ở M2-06
- **Owner:** TL
- **Nguồn:** decisions.md (open ADR #11), `plugins-settings.md`, `test-strategy.md` ("settings resolution", "policy intersection")
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M2-06 (settings schema)

## Context
`plugins-settings.md`: "Defaults→User→Vault→Project→Team/Membership→Thread→Task/Run; device separate. Explicit precedence for overlapping team/member, security intersection. Effective inspector source/lock/reason/reset." Spec chưa nói rõ: (a) Team và Membership xung đột thì bên nào thắng; (b) setting bảo mật/chi tiêu xử lý thế nào khi scope thấp hơn muốn "mở rộng"; (c) lock.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Một chuỗi override cho mọi key: scope cụ thể nhất thắng | Đơn giản, dễ giải thích | Scope thấp có thể mở rộng quyền/chi tiêu → vi phạm "no privilege expansion" |
| B | Hai lớp: **preference** override theo scope; **security/spend** lấy giao (intersection, chặt nhất thắng); có lock từ scope cao | Không cho mở rộng quyền; khớp "security intersection" | Registry phải gắn loại merge cho từng key |
| C | Mọi thay đổi ở scope thấp phải được duyệt | An toàn | Quá nặng cho preference thường |

## Trade-offs
B thêm một thuộc tính (`merge`) cho mỗi key nhưng là cách duy nhất vừa giữ được UX override, vừa không cho mở rộng quyền.

## Decision dự kiến
1. **B.** Settings registry khai báo cho mỗi key: `merge = override | intersect | union_deny`, `lockable`, `sensitivity`, `apply_mode`.
2. **Thứ tự override** (thấp → cao): `Defaults < User < Vault < Project < TeamInstance < Membership < Thread < Task/Run`. Membership (bot trong team cụ thể) cụ thể hơn TeamInstance nên thắng. **Device** là chiều riêng, chỉ dùng cho key có `scope = device` (font, cửa sổ, đường dẫn local), không tham gia chuỗi.
3. **Intersect** cho quyền, capability, network/file allowlist, chi tiêu/quota, provider/account được phép: giá trị hiệu lực = giao của mọi scope đã đặt; danh sách deny thì hợp (union).
4. **Lock:** scope cao đặt `locked` → scope thấp không override được; inspector hiện nguồn, lý do lock, cách reset.
5. Mở rộng quyền ở bất kỳ scope nào → cần approval của người (đúng `security-observability.md`).
6. Resolver là hàm thuần trong `crates/settings` (không I/O), property test: kết quả `intersect` không bao giờ rộng hơn scope nào đã đặt; lock luôn thắng.

## Consequences
Plugin khai báo key qua SDK phải chọn `merge`; mặc định cho key có `sensitivity = security|spend` là `intersect` và CI chặn khai báo sai. Inspector settings ở M3/M6 dùng output của resolver (source + reason).

## POC để đóng
Không cần POC ở M1. Đóng ở review M0 (T07); bằng chứng ở M2-06 (property test + unit test cho các xung đột Team/Membership, lock, intersect).
