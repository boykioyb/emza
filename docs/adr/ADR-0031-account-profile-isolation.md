# ADR-0031: Account, profile và cô lập

- **Status:** proposed (chờ owner; mặc định Q1, Q3, Q7 của `docs/delivery/runs/M3/plan.md` mục 10.2 áp dụng khi owner chưa trả lời: không chạy CLI đã đăng nhập; người dùng tự chạy login ở Terminal; gỡ account không xóa profile). Phần env, profile, egress **cần Security duyệt** (break-task M3-T01). Chưa có dòng code nào theo ADR này.
- **Owner:** TL; phần bảo mật: Security · người quyết: owner, qua session cha
- **Ngày:** 2026-12-03
- **Nguồn:** `docs/delivery/runs/M3/plan.md` mục 4, 5.3, 8.1 (G3-3, G3-5), 10.1 (R4 đến R6, R11); `docs/poc/results/P02.md`, `P03.md`, `P04.md`; `docs/architecture/threat-model.md`; task M3-T03, T04, T10 trong `break-task.md`.
- **Liên quan:** [ADR-0002](ADR-0002-provider-protocol-auth-model-quota.md) (quyết định 3: env allowlist), [ADR-0003](ADR-0003-macos-sandbox-headless-keychain-browser.md) (quyết định 4: LaunchAgent), [ADR-0010](ADR-0010-encryption-key-management.md), [ADR-0013](ADR-0013-cloud-cost-account-terms.md) (subscription-only, pooling tắt, egress), [ADR-0029](ADR-0029-provider-session-pool.md), [ADR-0030](ADR-0030-sdk-additive-extension.md), [ADR-0032](ADR-0032-solo-leader-membership.md).
- **Không đổi:** `ALLOWED_ENV` tĩnh của plugin-host (`PATH, LANG, LC_ALL, LC_CTYPE, TZ, TMPDIR, EMZA_CHANNEL, EMZA_MOCK_SCENARIO`); quy tắc "secret không đi qua env" của plugin-host; không sao chép credential giữa account (`providers-context.md`).

## Context
- Hôm nay không có khái niệm account trong code hay DB (schema v1 đến v5 không có bảng account). Plugin-host không cho `HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME` (`crates/plugin-host/src/env.rs`). P04 chỉ cô lập bằng secret giả.
- Cô lập account cần host **tiêm** biến theo từng account, không thừa kế từ daemon.
- Căn cứ (O = quan sát thật, D = tài liệu, U = Unknown):
  - Claude: đặt `CLAUDE_CONFIG_DIR` thì `claude auth status` ra `loggedIn:false` dù máy có login thật (O, mức lỗi). Credential thật nằm ở Keychain hay file theo từng config dir: **U**. `--bare` bỏ OAuth và keychain, chỉ API key (trái chính sách); `ANTHROPIC_API_KEY` trong env ở `-p` luôn được dùng nếu có (D, ADR-0002 rủi ro 1, 2).
  - Codex: `CODEX_HOME` cô lập file auth store, `--strict-config` tắt analytics, `auth.json` vắng trước và sau trên account giả (O). Account thật: **U**.
  - Egress khi chưa đăng nhập: Claude chỉ `api.anthropic.com:443`, và `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` đưa số CONNECT từ 4 về 0 (O, P02-F01); Codex `chatgpt.com:443`, `github.com:443`, cả hai bị 403 mà RPC vẫn đúng (O, P03-F01). Egress khi đã đăng nhập: **U**.
- Luồng đăng nhập trong app là **U** cho cả hai CLI (plan mục 4.3).

## Phương án

| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **Account là bản ghi tham chiếu**; profile dir do Emza sở hữu, 0700; host tiêm biến theo từng lần spawn, tên cố định; login do người dùng tự chạy ở Terminal | Không lưu credential trong DB; không đổi allowlist tĩnh; không cần biết lệnh login của CLI | Người dùng phải chạy một lệnh tay; Keychain còn là U |
| B | Emza chạy login giúp trong app | Trải nghiệm liền mạch | Lệnh login của cả hai CLI là U; có thể đụng credential và trình duyệt; vượt phạm vi M3 |
| C | Lưu token của account trong vault hoặc DB rồi tiêm qua env | Tự động hóa cao | Trái "secret không qua env" và ADR-0002 quyết định 3; mở rộng bề mặt lộ secret |
| D | Dùng profile mặc định của người dùng (`~/.claude`, `~/.codex`) | Không cần login lại | Không cô lập; hai "account" dùng chung credential; trái G3-3 |

## Quyết định
Chọn **A**.
1. **Bảng `account` chỉ chứa tham chiếu và trạng thái:** id, provider, nhãn, chế độ (`subscription` | `api_key`), `profile_ref` (đường dẫn **tương đối**), trạng thái, thời điểm kiểm cuối, thời điểm tạo, version. **Không cột nào chứa token, API key hay nội dung credential**; một test cấu trúc bảng khẳng định điều này. Bảng `account_model` giữ model đã khám phá (nguồn, thời điểm, entitlement, ghi chú chi phí).
2. **Profile dir `0700`** tại `<data>/accounts/<id>/{config,home}`, do daemon tạo. Đường dẫn tiêm phải nằm dưới thư mục dữ liệu, là thư mục 0700 thật, không symlink thoát ra ngoài.
3. **Tiêm env theo từng lần spawn, danh sách tên cố định.** `SpawnSpec` nhận mảng tiêm có tên: `CLAUDE_CONFIG_DIR`, `CODEX_HOME`, và `HOME`/`TMPDIR` trỏ vào profile **chỉ nếu** thử nghiệm cho thấy CLI cần (U, chọn ở M3-T12/T13 và ghi vào evidence). Tên ngoài danh sách bị từ chối. `ALLOWED_ENV` tĩnh giữ nguyên. Hai spawn khác account có env khác nhau; cwd không lẫn.
4. **Không bao giờ vào env:** `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, mọi `*_TOKEN`, `*_KEY`, `HTTP(S)_PROXY` tùy ý (ADR-0002 quyết định 3, ADR-0013). Adapter tự kiểm env trước khi spawn CLI (R6). Test âm ở M3-T43.
5. **Chế độ chi phí.** Account là `subscription` hay `api_key`. **Mặc định M3: chỉ subscription.** `api_key` chỉ khi owner cấp ngân sách rõ cho account đó (ADR-0013 mục 3, `USER-accounts-spend`). Không cấp thì không tạo được account `api_key`.
6. **Không hỗ trợ `CLAUDE_CODE_OAUTH_TOKEN`** (token sinh từ `claude setup-token`) trong M3: đưa token qua env mâu thuẫn "secret không qua env". Ghi **Unknown** về cách nào khác an toàn hơn; mở lại bằng ADR khác nếu owner muốn.
7. **Đăng nhập (Q3 mặc định).** App **không** tự thực hiện login. Onboarding tạo account (profile dir), hiện đúng **một lệnh** để người dùng tự chạy trong Terminal với biến trỏ vào profile, rồi nút "Kiểm tra lại" gọi lệnh đã quan sát (`claude auth status`; Codex `account/read`). Bước 1 của M3-T12 và M3-T13 là chạy `claude auth --help` và `codex login --help` (không cần account, không tốn chi phí) để ghi lệnh login thật vào evidence **trước** khi viết văn bản hướng dẫn.
8. **Gỡ account** bỏ bản ghi và **không xóa profile dir**: đánh dấu mồ côi. Xóa thư mục là hành động riêng có xác nhận (nằm ngoài phạm vi ADR). Ghi `audit_event` (R2-02) khi tạo, liên kết, gỡ account; nếu R2-02 chưa gộp thì ghi log cấu trúc có mã và **không** tuyên bố audit append-only.
9. **`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` là ứng viên**, bật mặc định chỉ sau khi đo lại ở lần chạy BLOCKED-USER (tác động lên suy luận thật là U). Egress allowlist theo ADR-0013; M3 không có proxy egress bắt buộc.
10. **Ranh giới còn lại, nói thẳng.** Plugin chạy **cùng uid** với daemon, nên quyền 0700 **không** chặn một tiến trình độc hại đọc profile của account khác nếu đoán được đường dẫn. Cô lập mạnh cần sandbox OS (P08, Unknown). Test cô lập của M3 chứng minh **env và cwd không lẫn**, không chứng minh sandbox, không chứng minh cô lập Keychain.
11. **Keychain.** Hành vi theo từng config dir với login thật là **U** (P04 chỉ dùng Keychain tạm với secret giả). Không tuyên bố cô lập Keychain; UI cảnh báo. Ưu tiên file auth store của Codex (P03). ADR-0003 quyết định 4 (LaunchAgent trong user session) giữ nguyên; M3 chỉ chạy trên MacBook của owner.

## Hệ quả
- **Code:** M3-T03 (plugin-host env), M3-T04 (migration + `AccountRepository`), M3-T10 (account service), M3-T09 (redact đường dẫn profile, id account).
- **Migration:** thêm `account` và `account_model` (M3-T04), từ v11 trở đi, số cấp lúc gộp; kèm test `persistence.md` (cài mới, nâng từ bước liền trước, từ chối DB mới hơn, ngắt giữa chừng) trong cùng commit. Gộp sau task giữ số liền trước.
- **Wire:** lệnh account mới ở M3-T11 kèm fixture round-trip cùng commit.
- **Tài liệu:** `docs/engineering/plugin-conventions.md` ghi ngoại lệ có chủ đích của mảng tiêm (M3-T03).
- **Test:** G3-3 trên sentinel kiểu P04 (hai account cùng provider không lẫn env, cwd, profile); G3-5 sentinel trong account dir và stderr giả.
- **Non-goals:** login trong app; pooling hay routing account; lưu secret; xóa profile; sandbox OS; proxy egress bắt buộc.

## Rollback
Gỡ mảng tiêm khỏi `SpawnSpec` và revert M3-T10 đưa plugin-host về allowlist tĩnh. Bảng `account` có thể để nguyên (không chứa secret). Profile dir không bị xóa bởi rollback; người dùng tự xóa nếu muốn.

## Chưa biết
- Lệnh login thật của `claude auth` và `codex login`; có cần `HOME`/`TMPDIR` riêng hay không.
- Credential của Claude thật nằm ở Keychain hay file theo từng `CLAUDE_CONFIG_DIR`; hai account có thực sự tách rời không (R4, `P04.real`).
- Egress của cả hai CLI khi đã đăng nhập; tác động của `DISABLE_NONESSENTIAL_TRAFFIC` lên suy luận thật.
- Cách an toàn hơn `CLAUDE_CODE_OAUTH_TOKEN` để dùng token dài hạn (nếu có).
- `--max-budget-usd` có áp cho đăng nhập subscription hay không.
- Sandbox OS (P08) và ADR-0003: chưa đóng; ADR-0002, 0003, 0013 vẫn `proposed`.
- Cách `codex login --help` và `account/login/start` hành xử với `CODEX_HOME` riêng.
