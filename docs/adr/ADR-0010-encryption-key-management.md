# ADR-0010: Mã hóa và quản lý khóa

- **Status:** proposed · needs-POC — trước M2-07: `P04`, `P14` (secret test của Emza, 1 máy); phần remote (`ADR-0010.remote`) trước M5: `P11.remote` (node theo `dependency-graph.md` §2.4) · một câu hỏi cần user quyết (mã hóa DB at-rest)
- **Owner:** Security · Review: TL
- **Nguồn:** decisions.md (open ADR #10), R09, `security.md`, `vault-learning.md`, `security-observability.md`, `persistence.md`; audit CG-02 (`runs/M0/audit-requirements.md`)
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** phần secret/mTLS trước M2-07 (vault ACL) và M5 (node enrollment); phần backup trước M7-05; phần sync E2EE trước M11

## Context
Spec: secret trong OS store, không sync mặc định; không có credential plaintext trong DB/argv/log/context/fixture; node dùng mTLS, enrollment ngắn hạn, revoke; backup mã hóa tách khỏi sync; E2EE (device key, recovery, rotate, mã hóa metadata/FTS) cho sync sau này. R09 liệt kê "encrypted sync" nhưng `vault-learning.md` và milestones đặt sync ở M11 (audit CG-02).

Khóa được quản lý ở bốn chỗ: (1) secret provider/integration; (2) danh tính node (mTLS); (3) khóa backup; (4) khóa sync E2EE (post-MVP). Còn một câu hỏi mở: có mã hóa SQLite at-rest ở tầng ứng dụng hay không.

Upstream: `rune::credentials` (Keychain macOS) có trong README Rune (ADR-0001). Thư viện mã hóa SQLite (SQLCipher hoặc tương đương) và Keychain API cho daemon headless: **chưa kiểm → UNKNOWN**.

## Alternatives (mã hóa DB at-rest)
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Dựa vào mã hóa đĩa của OS (FileVault/LUKS) + quyền file; secret không bao giờ nằm trong DB | Đơn giản, không ảnh hưởng hiệu năng/FTS5, backup dễ | Không bảo vệ khi máy đang mở khóa hoặc khi file bị copy bởi process cùng user |
| B | Mã hóa toàn DB ở tầng ứng dụng (SQLCipher hoặc tương đương) | Bảo vệ file bị copy ra ngoài | Phụ thuộc thêm, ảnh hưởng build/FTS/backup; khóa phải lấy từ Keychain lúc daemon khởi động headless (P04/P11) |
| C | Mã hóa theo field nhạy cảm | Chọn lọc | Phức tạp, dễ sót, khó tìm kiếm |

## Trade-offs
A đủ cho MVP nếu secret luôn ở OS store và log/transcript đã redact. B tăng an toàn khi file bị copy nhưng thêm rủi ro vận hành (mất khóa = mất dữ liệu) và phụ thuộc Keychain chạy headless, vốn chưa kiểm.

## Decision dự kiến
1. **Secret:** OS store (Keychain trên macOS; Linux dùng Secret Service/file quyền 0600 sẽ có ADR riêng). DB chỉ giữ reference. Credential broker inject vào tool đã được authorize; không đưa vào argv/log/context.
2. **Danh tính node:** mTLS với CA riêng của control plane; enrollment token ngắn hạn, dùng một lần; private key của node nằm trong OS store; có revoke list. Chi tiết transport ở ADR-0004.
3. **DB at-rest MVP:** **A** (mặc định), chờ user xác nhận (xem dưới). Nếu user chọn B → P14 phải kiểm build + FTS5 + backup với thư viện mã hóa trước M2-03.
4. **Backup:** mã hóa bằng khóa riêng, không phải khóa sync; restore phải được kiểm chứng (M7-05). Cách lưu khóa backup chốt ở M7.
5. **Sync E2EE:** post-MVP (M11), theo audit CG-02; ADR riêng trước M11 (device key, recovery key, rotation, mã hóa metadata/FTS).

## Consequences
MVP không hứa bảo vệ dữ liệu khi máy đã mở khóa; tài liệu onboarding phải nói rõ cần bật FileVault. Sync và public share không có trong MVP.

## POC để đóng
- **P04**: Keychain/OAuth tách theo profile; daemon headless đọc được secret không (LaunchAgent vs SSH session). Để đóng phần local trước M2-07 chỉ cần phần Keychain với secret test **của Emza**, chạy được trên máy dev mà không cần account provider. Login account thật (`P04.real`) phục vụ ADR-0002/0003/0013, không chặn ADR này (`dependency-graph.md` §2.1).
- **P11**: enrollment + mTLS giữa hai node thật, revoke. *Phần này (`ADR-0010.remote`) chỉ chặn M5; phần secret/Keychain local đóng bằng P04 + P14 trước M2-07.*
- **P14**: nếu chọn B, kiểm mã hóa SQLite cùng FTS5 và backup/restore.

## POC evidence / rủi ro (M1, cập nhật 2026-12-01)
Status giữ **proposed · needs-POC**; câu hỏi user về DB at-rest giữ nguyên.
- **P14** (Dev-4, `docs/poc/results/P14.md`):
  - Chạy theo mặc định **A**: không mã hóa ở tầng ứng dụng; `fdesetup status` trên máy dev là FileVault On.
  - Secret giả chỉ nằm trong keystore giả (file 0600); không có trong `.db`, `-wal`, `-shm`, log hay backup (grep exit 1 cả 5 file, đối chứng dương exit 0).
  - Keystore giả không phải Keychain thật; phần Keychain thật do P04 lo.
  - Phương án B (SQLCipher) chưa thử. Backup trong POC không mã hóa (M7-05).
- **Finding liên quan:** mã hóa at-rest, dù A hay B, **không** cách ly vault. Process nào có handle DB đã mở khóa đều chạy được `MATCH` thô ra mọi vault (đối chứng âm của P14). Cách ly vault dựa vào ba lớp:
  - gateway (ADR-0005);
  - không cấp handle DB cho plugin (ADR-0008 #3);
  - sandbox chặn đọc thư mục DB (ADR-0003/0008, chưa kiểm).

  Tài liệu giới hạn của phương án A cần ghi rõ điểm này.
- **Index FTS lưu plaintext trong file DB.** Điều này ảnh hưởng mục sync E2EE (#5, "mã hóa metadata/FTS"); để lại cho ADR M11.

## Câu hỏi cho user
Có cần mã hóa DB ở tầng ứng dụng (B) ngay trong MVP không? **Mặc định nếu không trả lời:** A (FileVault + secret trong Keychain), ghi rõ giới hạn trong tài liệu.

## Unknown
Keychain truy cập từ daemon headless/SSH; thư viện mã hóa SQLite tương thích SQLx/FTS5; quản lý khóa trên Linux node.
