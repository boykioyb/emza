# ADR-0013: Chi phí cloud và điều khoản tài khoản provider

- **Status:** proposed · needs-POC (`P04.real`, `P05.real`; lần chạy mock `P04`/`P05` ở M1 chỉ là PROVISIONAL) · **cần user quyết** (chính sách chi tiêu, dùng account thật, ngân sách cloud) · cần pháp chế review (account terms/pooling)
- **Owner:** Legal (Pháp chế & Tuân thủ) cho điều khoản · TL cho kỹ thuật
- **Nguồn:** decisions.md (open ADR #13), R06, R08, `providers-context.md`, `cluster.md`, `security-observability.md`; audit CG-10, CG-13, Q2, Q4 (`runs/M0/audit-requirements.md`)
- **Ngày:** 2026-12-01 (M0-T02)
- **Gate:**
  - Chính sách strict áp dụng từ lần chạy đầu tiên của P02–P05 (M1, kể cả mock).
  - ADR này đóng trước **M3** bằng `P04.real`/`P05.real`, là cạnh USER cứng (`dependency-graph.md` §2.1).
  - Cloud spend: trước M12.

## Context
Spec đề xuất "subscription-only strict": kiểm extra usage/credits/auto reload; fail closed nếu không kiểm được thực thi có trả tiền. Có tùy chọn pool/routing account "with eligible account and terms". Cloud infrastructure plugin (M12) cần spend được cấp trước, reconcile orphan billing, không tự phát sinh chi phí.

Upstream (xem ADR-0002, kiểm 2026-12-01):
- Claude Code: ở chế độ `-p`, `ANTHROPIC_API_KEY` trong env luôn được dùng nếu có → có thể tính tiền API thay vì subscription. `total_cost_usd` là ước tính phía client.
- Codex app-server (https://developers.openai.com/codex/app-server, kiểm 2026-12-01; schema local 0.167.0, chi tiết ở ADR-0002) có 3 nhóm thao tác liên quan quota. Cần tách riêng vì rủi ro khác nhau:
  1. **Đọc quota**, không side effect: `account/rateLimits/read` (kể cả danh sách `rateLimitResetCredits`), `account/usage/read`.
  2. **Tiêu một earned reset**: `account/rateLimitResetCredit/consume` dùng một lượt reset rate limit đã được cấp, có hạn dùng và không hoàn lại.
  3. **Gửi email cho workspace owner**: `account/sendAddCreditsNudgeEmail` nhờ ChatGPT email owner khi hết credit hoặc chạm usage limit, tức liên lạc ra ngoài thay mặt user.
  - Upstream **không** nói nhóm 2 hay 3 làm phát sinh tiền, nhưng cũng không chứng minh là không. Billing của hai nhóm này: **UNKNOWN**.
- Điều khoản dịch vụ của Anthropic/OpenAI về tự động hóa CLI bằng subscription, dùng nhiều account, pooling: **chưa đọc/chưa review pháp chế → UNKNOWN**.

## Alternatives
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | Strict subscription-only, fail closed: chặn mọi đường có thể tính tiền mà không kiểm chứng được | Không có chi phí bất ngờ | Có thể chặn workflow hợp lệ khi provider không báo quota rõ |
| B | Cho phép vượt quota có cảnh báo; user tự chịu | Linh hoạt | Rủi ro chi phí; trái nguyên tắc "no unauthorized cost" |
| C | Ngân sách chi tiêu có trần, user cấp trước | Cân bằng | Cần đo chi phí thật, mà provider chỉ cung cấp ước tính |

## Decision dự kiến (chờ user)
1. **Mặc định A** (đồng thuận với audit Q4): fail closed.
   - **Env allowlist** cho provider process: loại `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, trừ khi account được cấu hình là API-billed và user đã duyệt ngân sách.
   - **Method allowlist** cho Codex adapter, theo version đã pin. Nhóm 1 (đọc quota) được phép. Nhóm 2 (tiêu earned reset) và nhóm 3 (gửi email cho workspace owner) **deny mặc định**, vì chúng có side effect không hoàn tác được: tiêu tài nguyên có hạn, hoặc gửi thư cho người khác. Lý do deny **không** phải vì đã biết chúng tính tiền.
   - Method mới hoặc lạ ở version chưa kiểm cũng bị deny cho tới khi được phân loại.
   - Muốn mở nhóm 2 hoặc 3 thì cần quyết định riêng của user cho từng account, kèm audit. Việc này nằm ngoài MVP.
   - Quota và zero spend thực tế giữ **UNKNOWN** cho tới khi `P05.real` đo được. UI và báo cáo không được ghi "không tốn tiền" khi chưa có evidence.
2. Account pooling/routing tự động: **tắt** cho tới khi pháp chế review điều khoản; chỉ cho chọn account thủ công.
3. Cloud spend (M12): không có trong MVP; khi làm cần ngân sách user cấp trước + reconcile billing.
4. Báo cáo quota/chi phí luôn ghi rõ measured / estimated / unknown.

## Consequences
Một số capability (quota realtime của Claude) có thể là `unknown` → scheduler xử lý bảo thủ. Cần pháp chế viết ghi chú điều khoản trước M3.

**Fallback cho node headless: ADR này là nguồn chuẩn.** `threat-model.md` (T04/T11, §4), `test-hardware.md` (P04/P05) và `test-checklist.md` (P04/P05) phải trích đúng thứ tự dưới đây:
1. Chạy provider trong LaunchAgent thuộc user session đã đăng nhập (ADR-0003, quyết định #4).
2. Nếu `P04`/`P04.real` cho thấy OAuth/Keychain vẫn không dùng được, node đó **tắt capability provider OAuth** (`unsupported`). Scheduler không đặt task của provider đó lên node.
3. Chỉ dùng API key (tính tiền theo API) khi user cấp ngân sách rõ ràng cho account đó. Đây là quyết định của user (`USER-accounts-spend`).

Hệ thống không bao giờ tự chuyển từ bước 2 sang bước 3. "Node headless chỉ chạy provider dùng API key" **không** phải mặc định, vì phương án đó tính tiền theo API, trái chính sách A.

## Egress allowlist cho từng CLI (đề xuất, M1-T17; chưa phải quyết định)
Trạng thái ADR giữ **Proposed**. Nguồn: [P02.md](../poc/results/P02.md) mục P02-F01 (Claude Code 2.1.322) và [P03.md](../poc/results/P03.md) mục P03-F01 (Codex app-server 0.167.0), cùng đo ngày 2026-12-01, chưa đăng nhập, không MITM (chỉ đọc hostname ở bước `CONNECT` của proxy log).

| CLI (bản đã đo) | Allowlist tối thiểu | Điều kiện kèm | Evidence |
|---|---|---|---|
| Claude Code 2.1.322 | `api.anthropic.com:443` | Đặt `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` trong env process con; ép đi qua proxy nội bộ bằng `HTTPS_PROXY`/`HTTP_PROXY` (CLI tôn trọng) | P02-F01: không đặt biến → 4 `CONNECT` tới `api.anthropic.com:443`; đặt biến → 0 `CONNECT` ở ca lỗi auth |
| Codex app-server 0.167.0 | `chatgpt.com:443`, `github.com:443` | Qua proxy allowlist (`HTTPS_PROXY`/`HTTP_PROXY`); không tìm thấy biến tắt telemetry tương đương Claude Code, không bịa | P03-F01: 2 `CONNECT` (`chatgpt.com:443`, `github.com:443`) ngay sau `initialize`; không proxy thì có kết nối TCP trực tiếp (đối chứng `lsof`) |

Quy tắc áp dụng:
1. Mặc định deny; mỗi CLI chỉ được các đích trong dòng của nó. Đích lạ ghi audit và bị chặn (fail closed, cùng chính sách A).
2. Allowlist gắn theo CLI **và theo version đã pin**; đổi version phải đo lại trước khi mở rộng.
3. Mục đích của 2 kết nối Codex (version-check, crash report, probe phiên hay khác) **chưa biết**; allowlist chỉ phản ánh quan sát, không kết luận egress đó cần thiết.

Bổ sung của TL (2026-12-01, M1-T17):

4. **Cả hai host Codex có thể chưa cần.** Ở ca P03-F01 `F01-denyall`, proxy trả 403 cho cả `chatgpt.com` và `github.com`. App-server vẫn exit 0, các RPC trả kết quả giống hệt ca log, không treo. Vậy khi chưa đăng nhập, Codex 0.167.0 không cần hai host này. Ứng viên thu hẹp: bỏ `github.com:443` khỏi allowlist. Chỉ quyết định sau khi `P03.real` đo egress lúc đã đăng nhập. Đến lúc đó giữ nguyên dòng trong bảng, kèm ghi chú này.
5. **Chặn đường vòng qua proxy.** Process con chỉ nhận `HTTPS_PROXY`/`HTTP_PROXY` trỏ về proxy loopback của Emza. Bỏ `NO_PROXY`, `ALL_PROXY` và các biến viết thường tương ứng khỏi env (cùng cơ chế env allowlist ở Decision #1). Biến proxy chỉ là lớp đầu, vì P03-F01 cho thấy không có proxy thì CLI kết nối thẳng. Lớp chặn thật phải nằm ở OS: Seatbelt `(deny default)` chặn network (P08 mục 2, PASS) rồi chỉ mở port proxy loopback. **Profile "chỉ mở port proxy loopback" chưa được kiểm.** P08 mới kiểm hai đầu: chặn hết và `(allow network*)`.
6. **Egress allowlist không thay env allowlist về chi phí.** `api.anthropic.com` vừa là đích bắt buộc của Claude Code vừa là endpoint tính tiền API. Cho phép host này không ngăn được việc tính tiền nếu `ANTHROPIC_API_KEY` lọt vào env. Chính sách A vẫn dựa vào env allowlist và method allowlist ở Decision #1. Allowlist egress chỉ giới hạn nơi dữ liệu được gửi tới.
7. **Allowlist so khớp theo `host:port`, không chỉ host, và lọc IP đích sau khi phân giải.**
   - **Cổng.** Proxy P08 hiện chỉ so tên host: `CONNECT example.com:80` vẫn mở được tunnel (M1 review, P16-F02 Major, ca R8). Vì vậy các dòng trong bảng trên chỉ mở cổng `443`. Audit phải ghi cả cổng. Host được chuẩn hóa trước khi so khớp: chữ thường, bỏ dấu chấm cuối (P16-F03).
   - **IP literal.** Đích dạng IP literal bị deny (ca R1 đã cho kết quả 403).
   - **IP sau phân giải.** Host khớp allowlist mà DNS trả về địa chỉ không public thì vẫn deny, vì nếu không sẽ bị DNS rebinding (P16-F04, Info, mới đọc code, chưa test). Dải bị deny:
     - IPv4: loopback `127.0.0.0/8`; `0.0.0.0/8`; RFC 1918 (`10/8`, `172.16/12`, `192.168/16`); link-local `169.254/16` (gồm metadata `169.254.169.254`); CGNAT `100.64/10`; multicast và dải dành riêng.
     - IPv6: `::1`, `::`, ULA `fc00::/7`, link-local `fe80::/10`, IPv4-mapped trỏ vào các dải IPv4 trên.
   - **Quy tắc kèm theo.**
     - Proxy phải kết nối tới **đúng IP vừa kiểm**, không phân giải lại lần nữa. Nếu không, vẫn bị rebinding theo kiểu TOCTOU.
     - Một tên phân giải ra nhiều IP thì chỉ cần **một** IP thuộc dải cấm là deny cả host, và audit ghi rõ IP đó.
     - Ngoại lệ duy nhất cho loopback là chính port proxy của Emza, đặt ở lớp sandbox (quy tắc 5), không đặt ở đích của proxy.
   - Trạng thái: **đề xuất, chưa kiểm**. Security đang sửa proxy P08 theo P16-F02/F04. Phải có ca test port lệch, IP literal, domain trỏ về `127.0.0.1`/`10.x`, và đa IP trước khi dùng làm gateway sản phẩm.
8. **Đích mới chưa phân loại thì deny và ghi audit**, giống method lạ ở Decision #1. Mỗi lần đổi version CLI phải chạy lại phép đo F01 (`poc/P02-claude-code/scripts/run-f01.sh`, `poc/P03-codex/scripts/run-f01.py`) và cập nhật bảng trước khi mở thêm đích.

Chưa kiểm chứng: egress khi đã đăng nhập và gọi API thật (M3, `P02.real`/`P03.real`), CLI bỏ qua proxy theo đường khác (gọi thẳng IP), Linux/OS khác, và cách proxy allowlist của P08 thực thi trên node headless.

## POC để đóng
- **P05** (M1, mock): env allowlist loại API key; adapter từ chối từng method nhóm 2 và 3; fail closed khi không đọc được quota.
- **`P05.real`** (trước M3): quota reported vs estimated trên account thật; xác nhận lại contract 3 nhóm với version Codex đã pin (P03 sinh lại schema).
- **P04** (M1): cô lập config dir; Keychain với secret test của Emza.
- **`P04.real`** (trước M3): hai account mỗi provider, không lẫn credential/session; login headless theo thứ tự fallback ở trên.
- Nếu user chưa cấp test account: M1 ghi `P04.real`/`P05.real` là `BLOCKED-USER` kèm mitigation, kết quả mock = PROVISIONAL (audit Q2). ADR này **không** đóng bằng mock.

## Câu hỏi cho user
1. Chấp nhận chính sách A (strict, fail closed) làm mặc định? **Mặc định:** có.
2. Cấp test account Claude Code/Codex riêng cho P02–P05 và giới hạn chi tiêu cho phép? **Mặc định:** không có → mock only.
3. Pooling nhiều account: cho phép nghiên cứu sau khi pháp chế review? **Mặc định:** tắt.

## Unknown
ToS về automation/pooling; cách Claude Code báo quota subscription ở chế độ headless; cơ chế auto-reload credit của từng provider.
