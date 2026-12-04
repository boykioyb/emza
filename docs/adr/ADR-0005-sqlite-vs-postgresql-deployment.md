# ADR-0005: SQLite vs PostgreSQL theo mô hình triển khai

- **Status:** proposed · needs-POC — trước M2: `P14`; phần remote (`ADR-0005.remote`) trước M5: `P11.remote` (control plane trên Mac Mini), `P12.remote` (crash recovery) (node theo `dependency-graph.md` §2.4)
- **Owner:** Dev-4 (Backend dữ liệu & migration) · Review: TL
- **Nguồn:** decisions.md (open ADR #5), `docs/engineering/persistence.md`, `docs/architecture/domain.md`, `system.md`
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:** đóng trước M2 (SQLite migrations, event store)

## Context
Spec: SQLite một writer duy nhất, không đặt DB trên NAS dùng chung; PostgreSQL adapter "khi deployment cần". SQLx, migration riêng mỗi dialect, contract test chung. Control plane MVP là single point of failure, không cam kết HA. Cần FTS5 có scope, outbox, WAL, backup/restore.

Phiên bản SQLx/SQLite và khả năng FTS5 qua SQLx: **UNKNOWN** cho tới M0-T04/P14.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | SQLite (WAL) cho cả local và control plane MVP; Postgres sau MVP | Không cần vận hành DB server; backup file; đủ cho 1 writer | Một writer; không HA; FTS5 khác Postgres FTS |
| B | Postgres cho control plane từ MVP, SQLite cho local | Sẵn sàng scale/HA | Thêm vận hành trên Mac Mini; hai dialect ngay từ M2 → gấp đôi migration/test |
| C | Chỉ Postgres | Một dialect | Local-first nặng nề; trái R09 |

## Trade-offs
A giảm chi phí MVP và khớp local-first; rủi ro là khi cần Postgres phải port FTS và migration. Giảm rủi ro bằng storage port + contract test không phụ thuộc dialect ngay từ M2.

## Decision dự kiến
1. **A**: SQLite là DB authoritative cho local và control plane MVP; một writer service sở hữu file; WAL + busy timeout + foreign keys bật mỗi connection (P14 kiểm).
2. PostgreSQL adapter: không làm trong MVP; mở lại khi có nhu cầu HA/multi-writer (M12-03) bằng ADR mới.
3. Storage port và contract test viết dialect-agnostic từ M2 để thêm Postgres sau không đổi application.
4. ID: UUIDv7 là ứng viên (thứ tự theo thời gian cho index); biểu diễn trên SQLite (BLOB 16 byte hay TEXT) và timestamp (INTEGER epoch hay TEXT RFC 3339) chốt trong P14.
5. Blob lớn ngoài DB (content-addressed), DB chỉ giữ ref.

## Consequences
Không hứa HA. Backup = snapshot nhất quán (backup API/VACUUM INTO, chọn trong P14) + blob store. Cần test migration fresh/upgrade/failure/backup-restore từ M2.

## POC để đóng
- **P14**: migration, backup/restore, FTS5 scoped search, durable events/outbox, WAL/busy timeout, biểu diễn ID/timestamp.
- **P12**: crash giữa transaction, recovery.
- **P11**: control plane trên Mac Mini, tải từ hai node.
- Chặn M2 chỉ cần **P14** (crash giữa transaction thử cục bộ trong P14). P12/P11 là xác nhận trước M5 (`ADR-0005.remote`), không chặn M2.

## POC evidence / rủi ro (M1, cập nhật 2026-12-01)
Status giữ **proposed · needs-POC**: kết quả P14 đã ghi, nhưng còn mục mở bên dưới.
- **P14** (Dev-4, `docs/poc/results/P14.md`), **PASS**, non-critical:
  - migration N→N+1 có rollback khi lỗi; backup/restore bằng Online Backup API, gồm cả dòng chỉ còn trong WAL;
  - FTS theo scope; durable events sau `kill -9` giữa transaction;
  - secret giả không có trong DB/WAL/log/backup.

  Crate dùng: rusqlite 0.43.0 + SQLite bundled 3.54.1. **sqlx 0.9.1 chưa thử** nên chưa chốt crate (Context đang ghi SQLx). Biểu diễn ID/timestamp (#4) chưa kết luận: POC dùng `INTEGER`.
- **Finding:** cách ly FTS theo vault **chỉ có được nhờ gateway**.
  - Đối chứng âm: `MATCH` thô trên `docs_fts` trả 60 dòng của vault khác.
  - Gateway chặn được nhờ hai cơ chế: `fts_quote` ép mỗi token thành phrase, vô hiệu column filter `col:` và toán tử FTS5 (cú pháp ở https://www.sqlite.org/fts5.html §3.6 Column Filters, kiểm 2026-12-01); và luôn gắn `WHERE vault_id = ?`.
- **Đề xuất bổ sung Decision dự kiến** (TL/PO chốt khi đóng ADR):
  - (a) chỉ storage port được phát lệnh FTS; không API nào nhận chuỗi `MATCH` thô;
  - (b) `fts_scope_no_cross_vault_leak` và 7 query tấn công của P14 trở thành contract test ở M2.
  - (c) Phương án thay thế nếu muốn cách ly vật lý: FTS table hoặc DB file riêng cho mỗi vault. Đổi lại sẽ có nhiều file, và migration/backup nhân theo số vault. Chưa cần cho MVP.
- **Chưa kiểm:** concurrency/`SQLITE_BUSY`, WAL checkpoint, mất điện / OS crash, DB lớn, tokenizer tiếng Việt.

## Evidence
Dựa trên spec nội bộ và `docs/poc/results/P14.md` (2026-12-01). Phần SQLx vẫn UNKNOWN.
