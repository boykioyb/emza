# ADR-0033: Localization (VI nguồn, JA bản dịch, EN dự phòng)

- **Status:** proposed (chờ owner; mặc định Q8 và Q9 của `docs/delivery/runs/M3/plan.md` mục 10.2 áp dụng khi owner chưa trả lời: locale theo OS nếu là `vi`/`ja`, nếu không thì `vi`; chuỗi thiếu dùng `en`; bản JA ghi "dịch máy chưa duyệt" nếu không có người bản ngữ; chữ hiện tại là catalog VI nguồn). Chưa có dòng code nào theo ADR này.
- **Owner:** TL · người quyết: owner, qua session cha
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M3/plan.md` mục 3 (M3-07), 5.5, 8.1 (G3-9), 10.1 (R9, R10), 10.3; task M3-T21, T22, T23 trong `break-task.md`; `docs/poc/results/P01.md` (IME).
- **Liên quan:** [ADR-0011](ADR-0011-settings-precedence.md), [ADR-0017](ADR-0017-rune-kit-ui-foundation.md) (kit-first, không vá kit vendored), [ADR-0032](ADR-0032-solo-leader-membership.md) (tên bot từ dữ liệu), R2-22 trong `runs/M2/run2/` (settings wire).
- **Không đổi:** mã Rune và kit vendored; cách xử lý IME và NFC của composer (T13, T23).

## Context
- Toàn bộ chữ tiếng Việt hiện viết thẳng trong mã (`rg -il "i18n|locale|l10n"` không thấy hạ tầng locale; lúc lập plan). Nhãn a11y trong `crates/design-system` bằng tiếng Việt. Nhãn của kit bằng tiếng Anh (`GAP-07`: ToastRegion, SplitView) chưa xử lý.
- M3-07 yêu cầu localization VI/JA và IME trên các ô nhập chính.
- UI đã nhiều (1018 test) và mọi chuỗi viết cứng: chuyển khóa sinh nhiều diff, dễ hồi quy (R10).
- Test IME headless giả lập preedit đã có; IME Telex/VNI/Hiragana trên máy thật chưa kiểm (BLOCKED-USER, `P01.md` PARTIAL).
- Phông và ngắt dòng tiếng Nhật trong Rune: **Unknown** (R9).

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **Khóa tài nguyên** `<khu>.<màn>.<nội dung>`; catalog VI là nguồn, JA là bản dịch, EN là dự phòng; locale là setting | Mọi chuỗi mới có chỗ ở ngay; test kiểm đủ khóa; khớp luật không hardcode | Chuyển chuỗi cũ sang khóa là một đợt diff lớn (M3-T22) |
| B | Chỉ thêm bản JA cho chuỗi đang có, không có khóa (dịch theo nội dung tiếng Việt) | Ít diff | Không kiểm được thiếu chuỗi; đổi câu VI là mất bản JA; không dự phòng EN |
| C | Dùng thư viện i18n ngoài (ví dụ Fluent) | Plural, định dạng sẵn | Thêm dependency chưa kiểm với Rune; phải hỏi session cha (tên, version, giấy phép, lý do); M3 chưa cần plural phức tạp |

## Quyết định
Chọn **A**, không thêm dependency. Nếu sau này cần plural hay định dạng phức tạp, mở ADR riêng.
1. **Khóa** dạng `<khu>.<màn>.<nội dung>` (ví dụ khu `chat`, `shell`, `account`). Mỗi khóa có đúng một chuỗi trong mỗi catalog.
2. **Catalog VI là nguồn:** mọi chữ hiển thị hiện nay (Q9 mặc định: giữ nguyên chữ hiện tại). **JA là bản dịch.** **EN là dự phòng** cho chuỗi thiếu ở locale đang chọn; thiếu cả EN thì hiện khóa và ghi lỗi test, không panic.
3. **Tên kỹ thuật không dịch:** Leader (khi là tên kỹ thuật/role), model, provider, id, tên lệnh.
4. **Locale là setting** (key theo quy ước `<publisher>.<name>.<key>`) lưu và đọc qua settings wire của R2-22; **giá trị cụ thể của key chốt ở M3-T21**. Mặc định: theo OS nếu là `vi` hoặc `ja`, nếu không thì `vi`. Nếu R2-22 chưa gộp thì tạm lưu trong `prefs` của desktop như theme hôm nay và ghi rõ là tạm.
5. **Mọi chuỗi mới của M3 đi qua khóa ngay từ đầu.** Chuỗi cũ chuyển khóa ở M3-T22, chạy một làn riêng, snapshot hình trước/sau theo cùng `snap.sh`; test cũ nào đổi assert thì ghi lý do vào `review.md`.
6. **Nhãn kit tiếng Anh (`GAP-07`):** **không vá kit vendored** (ADR-0017). Ghi nhận trong gap audit; chỉ bọc ở `crates/design-system` nếu kit cho tham số nhãn. Phần không bọc được vẫn tiếng Anh và được liệt kê.
7. **Phông và ngắt dòng tiếng Nhật:** **Unknown**, đo ở M3-T23 trước khi hứa. Không hứa JA đẹp, chỉ hiển thị đúng và không cắt chữ. Nếu Rune không có glyph dự phòng thì cần một phông (tài nguyên, không nhất thiết crate): quyết định riêng, chưa kiểm.
8. **Bản JA do ai duyệt:** nếu không có người bản ngữ thì ghi "dịch máy chưa duyệt" (Q8). Không tuyên bố bản JA đã duyệt.
9. **Test:** đủ khóa ở cả ba catalog (VI và JA đủ, EN đủ hoặc có chủ ý thiếu), IME headless Telex/VNI/Hiragana giả lập preedit; A-IME-1…4 trên máy thật do owner chạy (BLOCKED-USER). Không tuyên bố IME thật đã đạt.

## Hệ quả
- **Code:** M3-T21 (hạ tầng khóa và locale trong làn UI), M3-T22 (chuyển chuỗi), M3-T23 (catalog JA, đo phông), M3-T27/T46 (IME). Làn UI chạy tuần tự một người một lúc.
- **Migration:** **không có.** Locale là setting (qua R2-22), không phải cột DB. Nếu R2-22 chưa gộp thì không có thay đổi lưu trữ phía daemon.
- **Wire:** chỉ nếu R2-22 chưa có key này; khi có lệnh mới thì kèm fixture round-trip cùng commit.
- **Dependency:** không thêm. Có thể cần (chưa quyết, chưa kiểm): crate đọc locale hệ thống macOS (hoặc mã có sẵn của Rune, chưa kiểm Rune có không); phông có glyph tiếng Nhật.
- **Rủi ro:** R9 (phông JA), R10 (diff chuyển khóa lớn), A-IME máy thật chưa kiểm.
- **Non-goals:** ngôn ngữ khác ngoài VI/JA/EN; plural và định dạng số/ngày phức tạp; RTL; vá kit vendored; dịch tên kỹ thuật.

## Ghi chú triển khai (M3-T22, 2026-12-04)
- **Chuỗi tra:** ngôn ngữ chọn, rồi `en`, rồi `vi` (nguồn: mọi khóa đều có), rồi chính khóa. Quyết định 2 ghi "thiếu cả EN thì hiện khóa"; khi EN và JA còn gần như trống thì khóa thô sẽ hiện ở mọi màn chưa dịch, nên VI chen vào trước khóa (khớp dòng M3-T23: "chuỗi không dịch được hiện en rồi VI").
- **Nhãn của `crates/design-system`:** phần tra khóa (`Locale`, ngôn ngữ hiện tại, `Translator`, lỗ `{tên}`, `t`, `t_args`) nằm trong DS (`emza_design_system::i18n`); khóa của component có tiền tố `ds.`. App giữ catalog (một tệp một vùng ở `apps/desktop/src/i18n/vi/`) và việc chọn ngôn ngữ. Lý do và so sánh với phương án "truyền chuỗi qua tham số" ở `runs/M3/review.md` (M3-T22).
- **Câu có số hoặc tên** là mẫu câu có lỗ đặt tên (`"Xoá {name}"`), không ghép mảnh: ngôn ngữ khác đặt chữ theo thứ tự khác. Số, ngày, giờ và đơn vị vẫn do mã định dạng (non-goal: định dạng số và ngày).
- **Chữ lưu trong state:** chữ cố định lưu dưới dạng khóa và vẽ bằng `t(..)`; chỗ còn đóng băng theo ngôn ngữ lúc lưu ghi ở `runs/M3/review.md` (J-2).

## Rollback
Locale mặc định `vi` và catalog VI là nguồn nên đặt locale về `vi` đưa giao diện về như trước. Revert M3-T22 trả chuỗi về dạng viết thẳng; M3-T21 và T23 độc lập, revert không đụng dữ liệu.

## Chưa biết
- Rune có glyph tiếng Nhật và ngắt dòng đúng hay không; có cần phông riêng: **chưa kiểm** (R9).
- Rune có sẵn cách đọc locale hệ thống macOS không, hay cần crate ngoài: **có** (M3-T21): `Cx::locale()` / `Cx::system_languages()` (`NSLocale.preferredLanguages` trên macOS), không cần crate ngoài.
- Tên key locale cụ thể và việc R2-22 có nhận key của desktop hay không: M3-T21 lưu `locale=system|vi|ja|en` ở `prefs` của desktop (tạm; `system` = theo OS nếu `vi`/`ja`, không thì `vi`; `en` chỉ khi chọn). Session cha chốt (lần tích hợp 20): key là **`emza.core.locale`**, do composition root của daemon khai báo ở R2-22, kiểu `Choice{vi, ja, en}`, scope `User`, mặc định `vi`, `override`. "Tự động" **không phải một giá trị**: nghĩa là scope `User` chưa đặt (resolver trả nguồn `Default`), và desktop khi đó theo ngôn ngữ hệ thống như hiện tại. Chọn "Tự động" là `settings.reset`. Khi R2-22 gộp, desktop chuyển từ `prefs` sang key này.
- `GAP-07`: kit có tham số nhãn để bọc không: chưa kiểm.
- IME Telex/VNI/Hiragana trên máy thật: BLOCKED-USER (`P01.md` PARTIAL).
- Ai duyệt bản JA (Q8) và bảng câu chữ Lô 13 (Q9): owner chưa trả lời.

## Amendment 2026-12-04 (owner): English is the source
The owner chose English as the default and the source language; Vietnamese and Japanese stay selectable. This replaces decision 2, the lookup chain, the default locale and the rollback above:
- **Catalogs:** `en` is the source and holds every key (app `apps/desktop/src/i18n/en/`, components `crates/design-system/src/i18n/en.rs`). `vi` and `ja` are translations of it; the JA catalog is still machine-translated and not reviewed by a native speaker (Q8).
- **Lookup:** the chosen language, then `en`, then the key itself. Vietnamese is no longer a fallback.
- **Default locale:** "Auto" follows the system when it is Vietnamese or Japanese and is English otherwise. The thread-local current language of `emza-design-system` starts as `en`. The daemon's `emza.core.locale` defaults to `en`.
- **Plurals:** a template filled with `count` = 1 uses `<key>.one` when the current language has it (`Translator::singular`), so English says "1 reply" and "2 replies". A language without plural forms (`vi`, `ja`) simply has no `.one` keys.
- **Rollback:** set the locale to `vi` to get the previous interface back; reverting the amendment restores the Vietnamese source catalog.
