# ADR-0020: Mô hình vault ACL trong M2

- **Status:** proposed. Chờ Security duyệt các mục Q5(a–f). Code R2-31 (`crates/vault`) đã viết theo mặc định Q5 của plan run 2 mục 12; nếu Security yêu cầu sửa thì sửa code theo ADR này, không ngược lại. Nhánh `m2/r2-vault` chưa merge.
- **Owner:** TL · người duyệt: Security
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M2/run2/plan.md` mục 5.3 và 12 (Q5), `break-task.md` dòng R2-30..R2-33, `docs/architecture/threat-model.md` T08 và B6, `docs/architecture/vault-learning.md`, ADR-0008 #1 và #3, ADR-0018 (một kết nối ghi), ADR-0028 (code trước, test dồn cuối).
- **Liên quan:** ADR-0024 (project tối giản, vault ở M3), ADR-0010 (mã hóa khóa), ADR-0021 (registry, viết riêng).

## Context
- M2 cần vault có ACL để chấm exit gate (G5, G7, G9): truy vấn luôn có scope, không rò chéo vault/project/thread, mọi quyết định có dấu vết.
- Schema chưa có `vault_id`; `grp` và `thread` chưa thuộc vault nào (ADR-0024: vault, leader, membership ở M3).
- Vault **không ra wire** ở M2 (`vault.*` qua wire/MCP là M6-04). Bề mặt chỉ là API trong tiến trình.
- Câu trả lời dưới đây theo **mặc định Q5** (plan mục 12), vì chưa có ghi nhận khác của Security.

## Quyết định (trả lời Q5 a–f)

### (a) Principal ở M2
1. Chỉ hai loại: **người dùng cục bộ** (`PrincipalKind::LocalUser`) và **principal test** (`PrincipalKind::Test`). Bot, member, node, tool: chưa có (M4/M5); xem mục "Lớp" bên dưới.
2. Kiểu `Principal` và `PrincipalId` nằm ở **`emza-domain`** (`principal.rs`, `ids.rs`), để settings, plugin-host, audit và vault dùng chung mà không phụ thuộc lẫn nhau (F3). `domain` không có serde nên `Principal` **không giải mã được từ wire**.
3. **Chỉ composition root dựng `Principal`** (binary trong `apps/*` hoặc harness test), từ điều nó tự xác thực (người dùng OS cục bộ). Crate thư viện nhận `Principal`, không tạo. **Không ép được ở mức kiểu** (hàm dựng là `pub`); ràng buộc là quy ước, ghi ở doc của `principal.rs`, README `emza-vault` và test R2-33 (SEC-V-06). Nối với uid của peer (T08a) thuộc lúc vault ra wire (M6-04).
4. Khởi tạo quyền: composition root ghi grant ban đầu của người dùng cục bộ (qua `VaultRepository::put_grant`, không qua gateway vì chưa có ai giữ quyền `grant`). Việc này ở R2-32 và app server, ngoài phạm vi ADR.

### (b) Hiệu lực: default deny, deny thắng allow
1. **Mặc định từ chối:** không có grant phủ lên mục tiêu thì từ chối.
2. **Deny thắng allow** ở mọi độ sâu: một grant `deny` phủ lên mục tiêu thắng mọi `allow`, dù `allow` hẹp hơn.
3. **Phủ lên:** grant trên scope S phủ S và mọi scope hẹp hơn dưới S (vault → project → thread), không phủ scope rộng hơn, không phủ vault khác.
4. **Hành động:** `read | search | list | create | update | grant`. Mỗi grant có đúng một hành động (không ký tự đại diện, không "all").
5. **Lớp và giao:** hiệu lực = **giao** mọi lớp có mặt. M2 chỉ có lớp `Principal` (grant theo principal trên cây vault→project→thread). Các lớp `Bot`, `Node`, `Tool` đã có tên trong kiểu nhưng **chưa triển khai: gặp lớp lạ hoặc không có lớp nào thì từ chối** (`DecisionReason::UnknownLayer`), nên thêm lớp sau này chỉ có thể thu hẹp quyền.
6. **Thu hồi có hiệu lực ở hành động kế tiếp:** gateway đọc lại grant từ repository ở **mỗi lần gọi**, không cache.
7. **`update` dùng `version` (optimistic):** version cũ → `Conflict`, không ghi đè.
8. **Quyền `grant` và quy tắc "không ai cấp được quyền mình không có":** mọi thêm/bỏ grant đòi `Action::Grant` trên scope của grant. Thao tác **làm rộng quyền** (thêm grant `Allow`, hoặc bỏ một grant `Deny`) đòi **thêm** điều kiện thứ hai: chính người thực hiện được `evaluate` cho phép `grant.action` trên `grant.scope`. Hai lần `evaluate` riêng, mỗi lần một audit event. Không đạt thì `Denied`. Thao tác **thu hẹp** (thêm `Deny`, bỏ `Allow`) chỉ cần `Grant`. Vì vậy người chỉ giữ `grant` không tự cấp được `read`/`update` cho mình hay cho người khác. Hàm thuần `acl::widens_access` quyết định thao tác nào làm rộng. Sửa lỗ hổng leo quyền do session cha phát hiện sau báo cáo đầu.

### (c) Phương án lưu: A (bảng riêng)
- **A:** mô hình ACL thuần + bảng vault mới (`vault`, `vault_doc`, `vault_acl`, FTS5 `vault_doc_fts`, R2-32), **chưa gắn `vault_id` vào `grp`/`thread`**. Không đụng `ThreadRepository` và mọi query v1.
- Hệ quả tạm: **chưa có liên kết thread↔vault**. `project_id`/`thread_id` trong scope vault là id do vault lưu, chưa có khóa ngoại tới `project`/`thread` của chat cho tới M3 (ADR-0024). Ghi nhận ở đây; gắn lại ở M3.
- Phương án B (gắn lại toàn bộ) và C (chỉ tài liệu) bị bỏ vì lý do ở plan 5.3.
- Ràng buộc R2-32 phải giữ: `vault_id` NOT NULL; `project_id`/`thread_id` tùy chọn kèm CHECK `thread_id` chỉ khi có `project_id` (khớp `VaultScope::new`); khóa ngoại kép chặn tham chiếu chéo vault.

### (d) Nội dung `audit_event` cho allow và deny
Bảng `audit_event` do chuỗi khác dựng; ADR chỉ chốt **nội dung** (`VaultAuditEvent` trong `application::vault`):
- `principal` (id), `principal_kind`, `action`, `scope` (vault, project?, thread?), `doc` (id, khi thao tác theo id), `effect` (`allow`|`deny`), `reason` (`allowed`, `default_deny`, `explicit_deny`, `unknown_layer`, `not_found`).
- **Không** chứa tiêu đề, nội dung, snippet hay chuỗi tìm kiếm. Thời gian do bên hiện thực sink gắn.
- Ghi **cả allow lẫn deny**. Allow được ghi **trước** khi làm (nghĩa là "được phép", không phải "đã xong"). Nếu ghi allow thất bại thì **không làm gì và trả lỗi store** (fail closed). Nếu ghi deny thất bại thì vẫn từ chối (câu trả lời đã là không).
- Với thao tác theo id mà tài liệu không tồn tại: ghi deny `not_found` ở scope cả vault.
- Sink chỉ có `record` (append). Không có đường sửa hay xóa qua gateway.

### (e) Chống rò qua FTS: snippet và thứ hạng
1. Gateway tính `ScopeFilter` (include/exclude) từ grant, **trước** khi gọi repository. Với `list` và `search` trên scope S: deny phủ S → từ chối cả yêu cầu; deny hẹp hơn S → vào `exclude`; allow hẹp hơn S → thu `include` về đúng allow đó; không còn gì để include → từ chối.
2. Repository (R2-32) **áp bộ lọc trước khi xếp hạng và trước khi cắt snippet**: bằng JOIN `rowid` với bảng tài liệu đã lọc scope, **không** bằng điều kiện đặt trong biểu thức `MATCH`. Tài liệu ngoài quyền không tham gia khớp, không ảnh hưởng thứ hạng (bm25 tính trên tập đã lọc), không có mặt trong snippet.
3. Chỉ storage phát `MATCH`. Gateway truyền `SearchQuery` là **văn bản thuần** (không rỗng, ≤ 256 byte, không NUL); storage phải trích dẫn và escape thành chuỗi FTS5 (R7 của plan, 7 truy vấn tấn công P14).
4. Mọi lời gọi có trần: `limit` kẹp 1..=100 (mặc định 20, PROVISIONAL); tìm kiếm không có con trỏ tiếp, danh sách phân trang theo `(created_ms, id)`.
5. Thao tác theo id: từ chối và "không tồn tại" cho **cùng một lỗi** `NotFound` (SEC-V-10), nên không lộ tồn tại. Thao tác theo scope (`list/search/create/grant`) trả `Denied`, quyết định chỉ dựa trên scope, không phụ thuộc scope có tồn tại hay không.

### (f) Tokenizer tiếng Việt có dấu: **Unknown**
- Chưa đo. Không biết `unicode61` (có hay không `remove_diacritics`) khớp "tiếng" với "tieng" hay không, và hệ quả cho snippet/thứ hạng. **Không tuyên bố hỗ trợ tiếng Việt.**
- R2-32 chọn cấu hình tokenizer và **ghi nhận hành vi quan sát được** (SEC-V-09, loại A: ghi nhận, không khẳng định). Tokenizer riêng cho tiếng Việt ngoài phạm vi M2.
- Rủi ro: chuẩn hóa Unicode khác nhau (NFC/NFD) có thể khiến cùng một chữ không khớp; storage nên chuẩn hóa NFC trước khi lập chỉ mục và trước khi truy vấn (đề xuất cho R2-32, chưa quyết).

## Giới hạn đã biết (không tuyên bố mạnh hơn)
- **ACL không chặn được tiến trình giữ handle DB đã mở.** Provider dạng process chạy cùng uid với daemon; file DB 0600 thuộc uid đó nên quyền file không chặn việc đọc trực tiếp nếu đoán được đường dẫn (mặc định `~/.emza/emza.sqlite`). P13 PASS dựa trên WASM, không áp cho process; ADR-0008 #1 cần process plugin + OS sandbox, mà sandbox còn **Unknown** (P08).
- Cách ly vì vậy dựa vào: (1) mọi đường tới vault qua gateway; (2) **không cấp** handle hay đường dẫn DB cho plugin (ADR-0008 #3, F7 của xtask: `plugin-host` và `packages/*` không phụ thuộc `storage`/`vault`); (3) env allowlist. Đọc trực tiếp file DB từ tiến trình cùng uid **không chặn được** khi chưa có sandbox: rủi ro còn lại, **Unknown**, không ghi PASS.
- **Kiểm tra quyền và ghi là hai bước**, không cùng một giao dịch: một thu hồi rơi vào giữa chúng có hiệu lực từ lần gọi sau. Với worker một kết nối ghi (ADR-0018) khoảng này nhỏ nhưng tồn tại.
- `Principal` chỉ do composition root dựng là quy ước, không ép được ở mức kiểu.
- Mã hóa DB (ADR-0010), tokenizer tiếng Việt, backup (M7-05), ra wire/MCP (M6-04), memory và học (M7), cross-project promotion: ngoài phạm vi.

## Phương án đã bỏ
- **B, gắn lại `grp`/`thread` với `vault_id`:** migration đụng toàn bộ storage và wire, trùng làn backend/UI, đòi `project` đầy đủ (M3).
- **C, chỉ viết tài liệu ACL:** không đạt "vault ACL" ở exit gate.
- **Cache grant trong gateway:** nhanh hơn nhưng thu hồi không có hiệu lực tức thì.
- **Allow thắng deny, hoặc deny chỉ cùng độ sâu:** mở đường nâng quyền bằng grant hẹp.
- **Lọc scope sau khi xếp hạng:** snippet và thứ hạng sẽ chạm tài liệu ngoài quyền.

## Hệ quả
- `crates/vault` (`emza-vault`) thuần, chỉ phụ thuộc `application` và `domain` (cạnh đã có trong `dependency-graph.md`; không thêm phụ thuộc ngoài). Từ vựng và port ở `application::vault`; `Principal` ở `domain`.
- R2-32 hiện thực `VaultRepository` và sink audit trong `storage` (migration theo sổ, số thật lúc merge). R2-33 viết test bảo mật theo bảng dưới ở pha test.
- Không thêm lệnh wire; không đụng `crates/protocol` hay `apps/server` trong đợt này.

## Điểm cần Security xem
1. ~~Quyền `grant` quản trị rộng~~ đã sửa (mục b.8): không cấp được quyền mình không có. Còn lại: người giữ `grant` vẫn bỏ được grant `Allow` của người khác trên scope đó (thu hẹp, cho phép có chủ ý).
2. Mặc định "chỉ người dùng cục bộ + principal test", hàm dựng `Principal::test` công khai (không gắn cfg vì harness ở crate khác cần): chấp nhận hay cần xtask cấm dùng ngoài `tests/` và `apps/*`?
3. Fail closed khi ghi audit của allow thất bại: có thể làm vault ngưng hoạt động khi bảng audit đầy; chấp nhận?
4. Khoảng hở kiểm quyền rồi ghi (không cùng giao dịch).
5. Tokenizer tiếng Việt Unknown và đề xuất NFC.

## Ánh xạ T08 sang test (chỉ liệt kê; viết ở pha test, R2-33)
Tiêu chí T08 (`threat-model.md`): *Pass:* search từ scope A không trả kết quả của vault/project B; truy cập DB trực tiếp bị từ chối. *Fail:* rò chéo vault/project qua search hoặc đường bypass.

| Ca T08 | Test (`test-checklist.md`) | Ghi chú |
|---|---|---|
| Đọc tài liệu vault B bằng principal chỉ có quyền vault A | SEC-V-01 | `read` → `NotFound` |
| list/search/update chéo vault, chéo project, chéo thread | SEC-V-02 | deny hoặc rỗng; gồm bộ lọc exclude/include |
| Bypass gateway: plugin không được *cấp* handle/đường dẫn DB | SEC-V-03 | đọc trực tiếp cùng uid: **Unknown**, không PASS |
| Plugin/provider không phụ thuộc `storage`/`vault` | SEC-V-04 | `check-architecture --inject providers-mock:storage`, `plugin-host:vault` exit 1 |
| Log không chứa nội dung tài liệu / từ khóa tìm | SEC-V-05 | cũng kiểm `VaultAuditEvent` không có trường nội dung |
| Principal chỉ từ composition root; principal không grant → deny | SEC-V-06 | giả mạo qua wire: N/A ở M2 |
| Hai ghi đồng thời cùng tài liệu: một thắng, một `Conflict` | SEC-V-07 | |
| DB hỏng/đầy: FTS và bảng gốc không lệch | SEC-V-08 | |
| Tiếng Việt có dấu: ghi nhận hành vi | SEC-V-09 | loại A, không tuyên bố |
| Không lộ tồn tại (`NotFound` như nhau) | SEC-V-10 | |
| Audit chỉ append, deny cũng được ghi | SEC-V-11 | |
| Snippet và thứ hạng không lộ nội dung ngoài quyền | SEC-V-12 | bm25 trên tập đã lọc |
| 7 truy vấn tấn công FTS5 của P14 + ca mới | R2-32 `fts_query_is_escaped`, `fts_scope_no_cross_vault_leak`, `fts_rejects_cross_vault_reference` | storage |
| Tính chất ACL (vét cạn tổ hợp grant/deny/lớp) | R2-31 `default_deny_without_grant`, `deny_beats_allow`, `revoke_applies_to_next_action`, `unknown_layer_fails_closed`, `stale_version_update_is_conflict` | `cargo test -p emza-vault`; viết ở pha test, trừ vài ca đơn vị đã có |
