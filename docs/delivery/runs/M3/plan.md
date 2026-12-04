# M3 — Single bot vertical slice: plan

Owner: PO, TL: TL. Trạng thái: **PROPOSED** (kế hoạch, chưa có dòng code nào; chờ owner trả lời mục 10).
Lập ngày 2026-12-03 trên baseline `861a708` của `m2/integration`, song song với đợt 1 của run 2 (ADR-0028 mục 1). Chỉ là tài liệu: không task nào ở đây đã chạy.

Nguồn đã đọc (đường dẫn trong repo):
- `docs/delivery/milestones.md` (M2, M3), `docs/delivery/backlog.md` (M3-01…M3-07), `docs/product/requirements.md` (R03, R06, R13, R14).
- ADR: 0002, 0003, 0013 (cả ba còn *proposed* và ghi "đóng trước M3"), 0016, 0017, 0022 đến 0028 (0024, 0027 mục 8, 0028 là gốc của kế hoạch này), `docs/architecture/{domain,providers-context,security}.md`.
- POC: `docs/poc/results/P02.md` (Claude Code CLI 2.1.322), `P03.md` (Codex 0.167.0), `P04.md` (cô lập profile), `P01.md` (IME).
- Run 2: `docs/delivery/runs/M2/run2/plan.md` và `break-task.md` (ID R2-xx), `runs/M2/plan.md` mục "Việc còn lại", `evidence/integration-17/README.md`.
- Mã: `apps/desktop/src`, `apps/server/src/wiring.rs`, `crates/{application,plugin-host,runtime,protocol}`, `sdk/src/lib.rs`, `packages/providers/mock`.

## 1. Mục tiêu và kết luận ngắn

**Mục tiêu M3** (`milestones.md`): một bot Leader đơn lẻ chạy end-to-end bằng provider thật (Claude Code CLI hoặc Codex app-server) từ UI native, với account cô lập, UI ngắt kết nối mà run vẫn sống, không secret trong log.

**Kết luận (đọc trên tài liệu và mã, chưa chạy gì mới):**
1. Phần "vỏ" của M3 đã có trên mock từ run 1 của M2: shell, group, thread, composer, streaming, interrupt, inspector tối giản, đính kèm, project tối giản. M3-01 và M3-05 gần như xong về mặt giao diện; M3-06 xong một phần.
2. **Chưa có dòng code nào cho:** provider thật, account, onboarding, Leader và membership thật, resume native, localization, thành phần "không secret trong log" ở mức hệ thống. Đó là khối việc chính của M3.
3. Daemon hiện chỉ có **một provider session, một run chạy tại một thời điểm, chọn lúc khởi động bằng biến môi trường** (`crates/runtime/src/service.rs`, `apps/server/src/wiring.rs`). Gắn account vào Leader của project đòi đổi mô hình này. Đó là quyết định kiến trúc đầu tiên của M3 (mục 5.1).
4. Điều kiện cứng của exit gate, "provider thật end-to-end", **cần owner cho chạy CLI đã đăng nhập, tốn chi phí và đụng credential**. Không có phép đó thì M3 dừng ở "code xong, test trên fixture đã ghi" (ADR-0028 mục 8). Mục 8 nói rõ chấm thế nào.
5. Đa số API của hai CLI **chưa từng chạy với account thật**. Fixture của P02 là hai loại: output **thật** chỉ của nhánh chưa đăng nhập, và file `recorded/mock-*.jsonl` **viết tay** (tên trường `stream_event`, `compact_boundary` chưa xác nhận trên 2.1.322). Fixture P03 chỉ khớp schema sinh từ binary 0.167.0. Mọi adapter chạy trên đó là **PROVISIONAL-mock**, không phải contract test thật.

## 2. Phạm vi, non-goals

**Trong M3** (khớp `backlog.md` M3-01…M3-07, bản solo):
- Provider thật: package `emza/claude-code` và `emza/codex`, chạy qua package registry (R2-44).
- Account độc lập với bot: tạo, kiểm trạng thái, discovery model, cô lập thư mục profile.
- Onboarding lần đầu.
- Solo project leader: một bot definition, một membership, `project.primary_leader_membership_id`, thay hằng số trong `apps/desktop/src/chat/bot.rs`.
- Resume native (nếu provider hỗ trợ), inspector hiện dữ liệu provider thật, ngắt kết nối UI mà run vẫn sống.
- Localization VI/JA có khung tài nguyên và IME trên các ô nhập chính (M3-07).
- Không secret trong log, event store, DB, evidence.

**Ngoài M3 (non-goals):**
- Team, reusable bot definition, nhiều Leader, handoff Leader (M4, `domain.md`: "solo has one membership, zero teams").
- Goal/task DAG, worker song song, worktree (M4). Pooling/routing tự động nhiều account (ADR-0013 mục 2: tắt tới khi pháp chế review; chỉ chọn thủ công).
- Quota hard cap, quản trị chi tiêu (M4). Chỉ **đọc** quota nhóm (1) của Codex và nhãn estimate/unknown.
- Compact và portable handoff (M4/M7). Provider không có thì giao diện ghi "không hỗ trợ", không giả.
- Gắn vault vào project (xem Q6). Remote/cluster, workbench, terminal (M5, M6).
- Chữ ký gói, marketplace (M10). Sandbox OS mạnh (P08 còn Unknown; M3 chỉ dùng env allowlist, cờ CLI chặn hooks/MCP của repo, và egress theo ADR-0013).
- Sửa mã Rune hay kit vendored (nhãn kit tiếng Anh `GAP-07` chỉ ghi, không vá).

## 3. Kiểm kê: run 1 của M2 đã giao gì cho M3

Nguồn trạng thái: cột status của `runs/M2/break-task.md` và `evidence/integration-17` (gộp ở `c93febb`, ci-local 1018 pass, e2e real 53 PASS). `runs/M2/plan.md` mục "Việc còn lại" ghi ngày 2026-12-02, đã cũ ở vài dòng; ở đây dùng bản mới hơn.

Quy ước: **ĐỦ** = đã giao và có test cho phần M3 cần; **MỘT PHẦN** = còn thiếu cụ thể; **THIẾU** = chưa có.

| Backlog | Phần đã có (căn cứ) | Còn thiếu cho M3 | Đánh giá |
|---|---|---|---|
| M3-01 Native shell | Shell, sidebar, header, palette ⌘K, settings, banner, toast chạy trên Rune kit (T25 đến T31; `apps/desktop/src/shell/*`, `banner/`). `kit-baseline` rỗng (T31). Cửa sổ chạy thật với daemon thật (T16c, `live_source.rs`) | Cửa sổ macOS thật: VoiceOver, trackpad, fullscreen chưa kiểm (BLOCKED-USER, `runs/M2/plan.md` mục 2). Chưa có màn onboarding và màn account | **ĐỦ** cho khung; thiếu màn M3 |
| M3-02 Onboarding | Không có (`rg -i onboard apps crates` trả không file) | Toàn bộ luồng lần đầu | **THIẾU** |
| M3-03 Account login/discovery | Không có account trong code hay DB (schema v1 đến v5 không có bảng account). Settings screen T22/T29 chỉ có theme, density, high contrast và link runtime. Plugin-host không cho `HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME` (`crates/plugin-host/src/env.rs`). P04 chỉ cô lập bằng secret giả | Account model, profile dir, đọc trạng thái đăng nhập, discovery model, cô lập, màn hình | **THIẾU** |
| M3-04 Solo project leader | Project tối giản v4 (ADR-0024: id, tên, giờ, hoạt động; `project.list/create/rename`). Hàng "Leader nhận thread này" và tên bot **là hằng số** `NAME = "Leader"` trong `apps/desktop/src/chat/bot.rs`, đọc ở `chat/view.rs`, `chat/head.rs` và câu trạng thái trống của shell; ADR-0027 mục 8 ghi hết hạn ở M3 | Bot definition, membership, `primary_leader_membership_id`, runtime chọn provider theo Leader, UI đọc từ dữ liệu | **MỘT PHẦN** (chỉ phần hiển thị giả) |
| M3-05 Group/thread/chat/composer | Đủ trên mock: group feed (T32), thread, composer NFC, Enter/Shift+Enter, không gửi khi IME preedit (T13), Dừng, đính kèm (ADR-0025), project switcher. 1018 test, mutation L21/L22 | Composer chưa biết provider/account/model; chưa gate theo capability thật (steer/queue/compact); IME Telex/VNI/Hiragana **chưa kiểm tay** (A-IME BLOCKED-USER, `P01.md` PARTIAL) | **ĐỦ** trên mock; **MỘT PHẦN** với provider thật |
| M3-06 Streaming/resume/inspector | Streaming theo `RunState`, interrupt (đã có ack "Đang dừng" và hạn 5 s), inspector overview/timeline/usage có nhãn nguồn (T15, T27), banner kết nối S6, client cursor/gap/reconnect (T09), e2e đóng UI giữa run rồi mở lại và daemon khởi động lại (T16b, `e2e-slice.sh --real`), quét `lost` | **Resume native của provider không tồn tại**: SDK `HostCommand::Start` không có resume handle, `ProviderEvent` không báo session id native. Inspector chưa có dữ liệu provider thật (usage trên mock). Provider thật chưa bao giờ chạy | **MỘT PHẦN** (resume của *client* ĐỦ; resume của *provider* THIẾU) |
| M3-07 Localization + IME | Toàn bộ chữ tiếng Việt viết thẳng trong mã (`rg -il "i18n\|locale\|l10n"` không thấy hạ tầng locale). Nhãn a11y trong `crates/design-system` tiếng Việt, nhãn kit tiếng Anh `GAP-07` (ToastRegion, SplitView) chưa xử lý. Test IME headless giả lập preedit (T13, T23) | Hạ tầng resource key, locale setting, catalog VI và JA, font/độ rộng chữ Nhật, IME thật | **THIẾU** (IME headless có sẵn) |

### 3.1 Điểm xuất phát kỹ thuật phải biết
- **Một session, một run, chọn lúc khởi động.** `RunService` có "one provider session with one active run and a bounded FIFO" (`crates/runtime/src/service.rs:135`). Provider chọn bằng `EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM` (`apps/server/src/wiring.rs`); `mock` chỉ ở kênh `dev`/`test`. Thread chưa có cột provider, account, model.
- **Giao thức SDK v1** (`sdk/src/lib.rs`, `SDK_PROTOCOL_VERSION = 1`) có `Hello{sdk, provider, capabilities{interrupt, steer, queue, resume, usage, attachments}}`, `HostCommand{Start, AttachmentData, AttachmentUnavailable, Interrupt, Tick, Shutdown}`, `ProviderEvent{Started, Delta, ToolStarted/Finished, Usage, Completed, Failed, Interrupted, InterruptUnsupported, ReadAttachment, Unknown}`. **Không có**: tài khoản, danh sách model, tham số model, resume handle, session id native. Mọi thứ đó là mở rộng additive (mục 5.2).
- **Env allowlist** của plugin-host: `PATH, LANG, LC_ALL, LC_CTYPE, TZ, TMPDIR, EMZA_CHANNEL, EMZA_MOCK_SCENARIO`. Comment trong file: secret không đi qua env. Cô lập account cần host *tiêm* biến theo account (thư mục 0700), không thừa kế. Cần Security duyệt.
- **T05-F01 (kill nhóm tiến trình con của provider) đã có**: `nix` 0.28.0 feature `signal`+`socket` trong `Cargo.toml`, log `evidence/T05-F01-T08a/test-plugin-host-descendants.log` (`run_timeout_kills_provider_descendants ... ok`, exit 0). Chưa giải: daemon bị SIGKILL cùng provider có tiến trình cháu, và respawn provider trong tiến trình (run 2 giao cả hai cho M3: Q8 và mục 5.1 của `run2/plan.md`).
- **Migration:** ADR-0028 mục 7 chốt v1 đến v10. Migration M3 là **v11 trở đi, số cấp lúc merge**, mỗi bước kèm test của `persistence.md` (cài mới, nâng từ bước liền trước, từ chối DB mới hơn, bị ngắt giữa chừng) **trong cùng commit** (ADR-0028 mục 3). Lệnh wire mới kèm fixture round-trip trong `crates/protocol/tests/fixtures` cùng commit.

## 4. Điều đã biết và điều chưa biết về hai CLI (căn cứ để không bịa API)

Chỉ dùng những gì có trong `P02.md`, `P03.md`, `ADR-0002`, `ADR-0013`, `poc/P02-claude-code/logs/help.txt`. Ký hiệu: **O** = quan sát thật trong POC; **D** = chỉ có trong tài liệu hay `--help`; **U** = Unknown.

### 4.1 Claude Code CLI (bản pin POC 2.1.322; `stable` 2.1.330, `latest` 2.1.333 chưa chạy)
| Hạng mục | Trạng thái | Căn cứ |
|---|---|---|
| Chạy headless `claude -p --output-format stream-json --verbose --include-partial-messages` | O với nhánh chưa đăng nhập (event `system/init`, `system/status`, `assistant` giả, `result`); D với luồng có account | P02 |
| Phát hiện chưa đăng nhập | O nhưng **so khớp chuỗi** `Not logged in` + `is_error:true` + `terminal_reason:"api_error"`; `api_error_status` là `null`; exit 1. Mong manh theo CLI/locale | P02 mục (b) |
| `claude auth status` | O: JSON `loggedIn`, `authMethod`, `apiProvider`; exit 1 khi chưa đăng nhập | P02 mục (a) |
| Lệnh đăng nhập (`claude auth …`), `setup-token` | Chỉ biết *tên* lệnh `auth` ("Manage authentication") và `setup-token` ("requires Claude subscription") trong help cấp trên. **Không có `claude auth --help` nào được chụp**: subcommand đăng nhập là **U** | `help.txt` dòng 273, 301 |
| Resume | O chỉ nhánh lỗi: `--resume <id lạ>` exit 1, `SessionNotFound`. Resume thành công và giữ context là **U** (BLOCKED-USER) | P02 |
| Interrupt | D: SIGINT kết thúc turn. Trên mock 17,7 ms. Trên CLI thật chưa đo. Không có control-protocol interrupt trong `--help` nên ghi *unsupported-by-docs* | P02, ADR-0002 |
| Compact headless, quota còn lại, model discovery | **U** (không có API máy đọc) | ADR-0002 |
| Cost | D: `total_cost_usd` là ước tính phía client | ADR-0002 |
| Cờ chặn hooks, MCP của repo | D (có trong `--help`): `--setting-sources user,project,local`, `--settings`, `--strict-mcp-config`. Hiệu quả thật chưa kiểm | `help.txt`, ADR-0002 |
| Cờ quyền | D: `--permission-mode` (`acceptEdits, auto, bypassPermissions, manual, dontAsk, plan`), `--permission-prompts host|none`, `--tools`, `--allowedTools`, `--disallowedTools`, `--max-budget-usd` (ghi "API"; có áp cho đăng nhập subscription hay không là **U**) | `help.txt` |
| Cấm | `--bare` (bỏ OAuth/keychain, chỉ API key, trái chính sách subscription-only); `ANTHROPIC_API_KEY` trong env (ở `-p` luôn được dùng nếu có) | ADR-0002 rủi ro 1, 2 |
| Egress chưa đăng nhập | O: chỉ `api.anthropic.com:443`; `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` đưa số CONNECT từ 4 về 0. Tác động lên suy luận thật là **U** | P02-F01 |
| Cô lập `CLAUDE_CONFIG_DIR` | O ở mức lỗi: đặt biến thì `loggedIn:false` dù máy có login thật. Credential thật nằm ở Keychain hay file theo từng config dir là **U** | P02, ADR-0002, P04 |

### 4.2 Codex app-server (bản pin **0.173.0** từ 2026-12-04, owner chốt; các quan sát O ở bảng dưới đo trên 0.167.0 của POC P03; app-server ghi `[experimental]`)
| Hạng mục | Trạng thái | Căn cứ |
|---|---|---|
| Handshake `initialize` → `initialized` | O: trả `codexHome, platformFamily, platformOs, userAgent`, không có version giao thức hay capability map | P03 |
| `account/read` | O: `account:null, requiresOpenaiAuth:true` khi chưa đăng nhập | P03 |
| `account/rateLimits/read` chưa đăng nhập | O: lỗi `-32600` "codex account authentication required to read rate limits". Code `-32600` đứng riêng là lỗi chung; phân loại theo **cặp** code + message | P03 |
| `model/list` | O: 9 entry khi chưa đăng nhập, offline (catalog của bản này). Danh sách theo entitlement của account là **U** | P03 |
| `modelProvider/capabilities/read` (params `{}`) | O: `imageGeneration, webSearch`. Là cờ của provider cấu hình, không phải quyền theo account | P03 |
| `thread/start`, `turn/start`, `turn/interrupt`, `thread/resume` | Tên có trong schema sinh từ binary 0.167.0 (106 method; 180 với `--experimental`). Chỉ `turn/interrupt` và `thread/resume` có fixture mock (8 frame); **chưa chạy thật**; payload là **U** ngoài những gì schema nói | P03 P03-F02 |
| `thread/compact/start`, `turn/steer`, `thread/fork` | D (tên trong schema/ADR-0002), chưa thử | ADR-0002 |
| `account/login/start` | D, **chưa chạy**. Có `codex login status` (O: exit 1 "Not logged in") | P03, ADR-0002 |
| Method có side effect | `account/rateLimitResetCredit/consume`, `account/sendAddCreditsNudgeEmail`: **deny mặc định** (ADR-0002 quyết định 6, ADR-0013 mục 1); phải có test từng method | ADR-0002 |
| Egress chưa đăng nhập, không bọc Seatbelt | O: `chatgpt.com:443`, `github.com:443`, hai host đều bị 403 mà RPC vẫn đúng. Egress khi đã đăng nhập là **U** | P03-F01, ADR-0013 |
| Cô lập `CODEX_HOME` | O: file auth store, tắt analytics (`--strict-config`), `auth.json` vắng trước và sau. Account thật là **U** | P03 |

### 4.3 Hệ quả cho thiết kế (không phải tuyên bố về CLI)
- Luồng đăng nhập trong app là **U** cho cả hai CLI. Mặc định của kế hoạch (Q3): app **không tự thực hiện login**. Onboarding tạo account (thư mục profile 0700 do Emza sở hữu), hiện đúng **một lệnh** để người dùng tự chạy trong Terminal với biến `CLAUDE_CONFIG_DIR` hay `CODEX_HOME` trỏ vào thư mục đó, rồi nút "Kiểm tra lại" gọi lệnh đã quan sát (`claude auth status`, Codex `account/read`). Bước 1 của task M3-T12 và M3-T13 là chạy `claude auth --help` và `codex login --help` (không cần account, không tốn chi phí) để ghi lệnh đăng nhập thật vào evidence trước khi viết văn bản hướng dẫn.
- Không sao chép credential giữa account (`providers-context.md`: "No automatic credential copying").
- Sau khi login thật, mọi trường "Unknown" trên có thể đổi. Mỗi lần đổi version CLI phải chạy lại contract test và phép đo egress F01 (ADR-0013 mục 8).

## 5. Quyết định kiến trúc cần chốt (ADR, "số kiểm lúc tạo")

Run 2 đã dành ADR-0018 đến 0021 (chưa có file); ADR-0022 đến 0028 đã tồn tại. ADR của M3 đề xuất từ **0029**, số thật kiểm lúc tạo file. Mỗi ADR do task M3-T01 viết; không task code nào bắt đầu trước ADR của nó được owner (hoặc session cha thay TL) nhận.

### 5.1 ADR-0029 — Mô hình session provider: một session theo (package, account)
| # | Phương án | Ưu | Nhược |
|---|---|---|---|
| A | **Pool session theo (gói, account)** trong một daemon; `RunService` giữ một hàng đợi có trần cho mỗi session; Leader quyết định session | Một daemon, một DB, một socket; khớp "Account độc lập với bot" | Sửa `RunService` (một session cố định hôm nay); phải giữ hạn mức đồng thời tổng |
| B | Một daemon cho mỗi account | Không đổi runtime | Nhiều socket/DB lock; supervisor nhân đôi; trái "một writer SQLite" (`persistence.md`) |
| C | Giữ một session, đổi provider bằng restart daemon | Không code | Mất run đang chạy; không đạt "disconnect UI preserves run" khi đổi account |

**Đề xuất: A**, trần số session đồng thời PROVISIONAL (đo ở pha test), bounded queue theo session, health `provider` báo theo từng session (R2-11). Đây là quyết định của làn backend; M3-T07 thực thi.

### 5.2 ADR-0030 — Mở rộng SDK additive và trách nhiệm của adapter
- `SDK_PROTOCOL_VERSION` **giữ 1** nếu mọi thay đổi additive với `#[serde(default)]` và `Unknown` (mẫu đã dùng ở `attachments`). Nếu một thay đổi phá tương thích thì tăng lên 2 kèm ADR riêng. Đề xuất: giữ 1.
- Thêm (tên là đề xuất của Emza, không phải API của CLI): `HostCommand::Start` mang `model` (tùy chọn) và `resume` (chuỗi mờ, tùy chọn); `ProviderEvent::SessionBound{native_session}`; cặp lệnh/sự kiện đọc **trạng thái account** (đã đăng nhập / chưa / không rõ, kèm loại lỗi có kiểu) và **liệt kê model** (kèm nguồn, thời điểm, nhãn entitlement). Provider không hỗ trợ thì trả `Unsupported`/`Unknown`, không bịa.
- **Lỗi có kiểu** (M3 engineering row "typed provider errors"): `auth_required`, `session_not_found`, `rate_limited`, `billing`, `network`, `cli_unsupported_version`, `cli_exited`, `unknown`. Mỗi loại gắn cờ **observed** (đã thấy trong POC) hay **docs-only**: hôm nay chỉ `auth_required` và `session_not_found` của Claude, và `auth_required` của Codex (cặp `-32600` + message) là observed. `rate_limit`, `billing_error`, `authentication_failed` của Claude (event `system/api_retry`) chỉ là D.
- Adapter là **process plugin** theo SDK stdio (ADR-0008, ADR-0015 #3): gói phụ thuộc `emza-sdk` + `emza-protocol`, không import crate POC; chép có chọn lọc mã POC (parser tổng của `poc/P02-claude-code/src/lib.rs`, `poc/P03-codex/src`).
- Không có control-protocol interrupt của Claude (không trong help) nên `interrupt` của Claude = SIGINT tới tiến trình con; hạn 5 s theo S3 giữ nguyên.

### 5.3 ADR-0031 — Account, profile và cô lập
- `account` độc lập với bot (`domain.md`, `providers-context.md`). Bảng chỉ chứa **tham chiếu và trạng thái**: id, provider, nhãn, đường dẫn tương đối của profile dir, trạng thái, lần kiểm cuối. **Không** cột nào chứa token, API key, hay nội dung credential.
- Profile dir `0700` dưới thư mục dữ liệu của Emza (`<data>/accounts/<id>/{config,home}`), tạo bởi daemon; plugin-host tiêm `CLAUDE_CONFIG_DIR`/`CODEX_HOME` (và `HOME`, `TMPDIR` trỏ vào profile nếu thử nghiệm cho thấy cần) **theo từng lần spawn**; allowlist tĩnh `ALLOWED_ENV` giữ nguyên; thêm mảng tiêm có tên cố định, mọi tên khác bị từ chối. `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `*_TOKEN`, proxy tùy ý: không bao giờ vào env (ADR-0002 quyết định 3, ADR-0013).
- Chế độ chi phí: account là **subscription** hay **API key**; API key chỉ khi owner cấp ngân sách rõ cho account đó (ADR-0013 mục 3, `USER-accounts-spend`). Mặc định M3: chỉ subscription.
- `CLAUDE_CODE_OAUTH_TOKEN` (từ `claude setup-token`): đưa token qua env mâu thuẫn quy tắc "secret không qua env". **Mặc định: không hỗ trợ trong M3**, ghi Unknown.
- `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`: **ứng viên** mặc định (P02-F01); tác động lên suy luận thật là U, nên bật chỉ sau khi chạy lại phép đo ở BLOCKED-USER.
- Gỡ account: bỏ bản ghi và **không xóa profile dir** (đánh dấu mồ côi, giống "gỡ không xóa dữ liệu người dùng im lặng" của registry); xóa thư mục là hành động riêng có xác nhận. Ghi `audit_event` (R2-02) khi tạo/liên kết/gỡ account.
- Ranh giới còn lại, nói thẳng: plugin chạy cùng uid, nên quyền file 0700 **không** chặn một tiến trình độc hại đọc profile của account khác nếu đoán được đường dẫn; cô lập mạnh cần sandbox OS (P08, Unknown). Test cô lập của M3 chứng minh **env và cwd không lẫn**, không chứng minh sandbox.
- Keychain: hành vi theo từng config dir với login thật là U (P04 chỉ dùng Keychain tạm với secret giả). ADR-0003 quyết định 4 (LaunchAgent trong user session) giữ nguyên cho node; ở M3 chỉ máy MacBook của owner.

### 5.4 ADR-0032 — Solo leader và membership (thay một phần ADR-0024)
- Bảng (đề xuất): `bot_definition(id, name, provider, default_model, avatar_key, version)`, `membership(id, project_id, bot_definition_id, role, created_ms)`, cột `project.primary_leader_membership_id` (nullable cho tới khi onboarding tạo). Một project solo: **một** membership role `leader`, **không** team.
- Cột `thread` hoặc bảng `thread_session` giữ (thread, membership) → `native_session` để resume.
- Run mang snapshot bất biến: provider, account, model, tên bot lúc chạy (đúng `domain.md`: "Live definition references resolved to immutable run snapshot"). Đổi Leader không viết lại lịch sử.
- Không có Leader thì thread **không chạy** và UI dẫn tới onboarding; riêng kênh `dev`/`test` seed một Leader dùng `mock` để `scripts/dev-desktop.sh` và e2e vẫn chạy, ghi rõ là seed.
- M4 mở rộng (team, nhiều membership) mà không đổi nghĩa của các cột trên.

### 5.5 ADR-0033 — Localization
- Khóa tài nguyên dạng `<khu>.<màn>.<nội dung>`; catalog VI là nguồn (mọi chữ hiển thị hiện nay), JA là bản dịch, EN là dự phòng cho chuỗi thiếu. Tên kỹ thuật (Leader, model, provider, id) **không dịch**.
- Locale là setting (key theo quy ước `<publisher>.<name>.<key>`, qua R2-22), mặc định theo OS rồi `vi`.
- Mọi chuỗi mới của M3 đi qua khóa ngay từ đầu; chuỗi cũ chuyển khóa trong M3-T22.
- Nhãn kit tiếng Anh (`GAP-07`): không vá kit vendored; chỉ ghi nhận hoặc bọc ở `crates/design-system` nếu kit cho tham số nhãn. Phần không bọc được ghi vào gap audit.
- Phông và ngắt dòng tiếng Nhật trong Rune: Unknown, kiểm ở M3-T23 trước khi hứa.

## 6. Đợt, làn, thứ tự (ADR-0028)

Nguyên tắc (ADR-0028 mục 1 đến 5): **code theo đợt cho subagent sonnet** (mỗi chuỗi một worktree, nhánh `m3/<chuỗi>`, tác giả `boykioyb`, không push, không trailer `Co-Authored-By`), session cha duyệt diff và gộp, **không task nào lên quá SUBMITTED trước pha test**, test dồn về pha cuối. Hai phần *không* được dời sang cuối: **mỗi bước migration kèm test `persistence.md` cùng commit; mỗi lệnh wire mới kèm fixture round-trip cùng commit.** Mọi lần gộp qua sàn gate của ADR-0028 mục 2 (fmt, clippy `-D warnings`, build, **mọi test cũ vẫn xanh**, `check-architecture`, `check-ui-kit`, `cargo deny`, `scripts/secret-scan.sh`, không `Co-Authored-By`).

**Hai làn, không chạm nhau:**
- **Làn Backend (BE):** `sdk/`, `crates/{protocol,transport,application,runtime,storage,plugin-host,telemetry}`, `apps/server`, `packages/providers/*`, `scripts/` e2e. Chuỗi migration gộp **tuần tự** (một mảng `MIGRATIONS`).
- **Làn UI:** `apps/desktop`, `crates/design-system`, `crates/client`. **Một người một lúc** trong làn này (tiền lệ T25 đến T31 chạy tuần tự vì cùng đụng `shell/view.rs`). Task nào chạm `apps/desktop` hoặc `crates/design-system` có cột Làn = **UI**, đi qua làn UI hiện có; `crates/client` đặt vào làn UI vì chỉ làn UI dùng nó (khớp `run2/plan.md` mục 6.3).

| Đợt | Nội dung | Điều kiện vào | Chạy với |
|---|---|---|---|
| **Đợt 0** (tài liệu, ngay bây giờ) | M3-T00 (cổng owner), M3-T01 (năm ADR) | Owner xem mục 10 | Đợt 1 của run 2 |
| **Đợt 1: nền backend** | M3-T02 SDK, M3-T03 plugin-host env, M3-T04/T05/T06 migration, M3-T09 redaction | Đợt 2 của run 2 đã gộp cho phần chạm `crates/storage`, `protocol`, `wiring`; ADR của đợt 0 được nhận | Làn UI: M3-T21 (hạ tầng i18n, không cần backend) |
| **Đợt 2: backend lõi và provider** | M3-T07 pool, M3-T08 vòng đời, M3-T10 account service, M3-T11 wire, M3-T12 Claude, M3-T13 Codex, M3-T14 đăng ký gói, M3-T15 Leader, M3-T16 resume, M3-T17 usage | Đợt 1 gộp; **R2-44** (registry), **R2-22** (settings), **R2-11/R2-12** (health, supervisor) đã gộp | Làn UI: M3-T22 đến M3-T23 (chuỗi sang khóa, JA) |
| **Đợt 3: UI M3** | M3-T20, T24 đến T30 | `M3-T11` gộp (wire + fixture); `M3-T21` xong | Làn BE: sửa theo review |
| **Đợt 4: pha test** | M3-T40 đến M3-T49 | Mọi task code SUBMITTED | không |
| **Đợt 5: chấm gate** | M3-T50 | Pha test xong | không |

### 6.1 Đồ thị phụ thuộc

Nút `R2-*` là task của run 2 (`runs/M2/run2/break-task.md`): R2-02 audit, R2-11 daemon health, R2-12 supervisor, R2-21/22 settings, R2-42/43/44 registry. `OWN` = quyết định owner ở M3-T00.

```mermaid
flowchart TD
  OWN[M3-T00 cổng owner] --> ADR[M3-T01 năm ADR 0029-0033]
  ADR --> SDK[M3-T02 SDK additive]
  ADR --> ENV[M3-T03 env theo account]
  ADR --> MIGA[M3-T04 migration account]
  ADR --> MIGL[M3-T05 migration leader]
  MIGA --> MIGS[M3-T06 migration thread_session]
  MIGL --> MIGS
  ADR --> RED[M3-T09 redaction]

  R2_02[R2-02 audit_event] --> MIGA
  R2_44[R2-44 registry + chọn provider] --> POOL
  R2_11[R2-11 health] --> POOL
  R2_12[R2-12 supervisor + lifeline] --> LIFE
  R2_22[R2-22 settings wire] --> L10N

  SDK --> POOL[M3-T07 pool session]
  ENV --> POOL
  MIGL --> POOL
  POOL --> LIFE[M3-T08 respawn + mồ côi]
  MIGA --> ACC[M3-T10 account service]
  ENV --> ACC
  RED --> ACC
  ACC --> WIRE[M3-T11 wire account + leader]
  MIGL --> WIRE
  POOL --> LEAD[M3-T15 Leader service]
  WIRE --> LEAD
  SDK --> CL[M3-T12 gói claude-code]
  SDK --> CX[M3-T13 gói codex]
  RED --> CL
  RED --> CX
  CL --> PKG[M3-T14 manifest + seed + chọn gói]
  CX --> PKG
  R2_44 --> PKG
  MIGS --> RES[M3-T16 resume native]
  CL --> RES
  CX --> RES
  LEAD --> RES
  CX --> USE[M3-T17 usage + quota đọc]
  CL --> USE

  WIRE --> CLI[M3-T20 client]
  CLI --> ONB[M3-T24 onboarding]
  L10N[M3-T21 hạ tầng i18n] --> STR[M3-T22 chuỗi sang khóa]
  STR --> JA[M3-T23 catalog JA]
  CLI --> ACS[M3-T25 màn account]
  LEAD --> LDR[M3-T26 Leader thay bot.rs]
  CLI --> LDR
  ONB --> ACS
  LDR --> CMP[M3-T27 composer chip + IME]
  RES --> INS[M3-T28 inspector thật]
  USE --> INS
  LIFE --> DISC[M3-T29 ngắt kết nối + resume UX]
  RES --> DISC
  CMP --> ERR[M3-T30 lỗi có kiểu]
  DISC --> ERR

  ERR --> TEST[Đợt 4: M3-T40..T49]
  JA --> TEST
  INS --> TEST
  PKG --> TEST
  TEST --> GATE[M3-T50 chấm gate]
```

**Đường găng:** owner (M3-T00) → ADR → M3-T04 → M3-T05 → M3-T06 (migration tuần tự, mỗi bước có test) → M3-T07 → M3-T15 → M3-T16 → UI (M3-T26, T28, T29) → pha test → M3-T50. Chuỗi provider (M3-T12/T13 → T14) và chuỗi i18n (M3-T21 → T22 → T23) chạy song song, không qua migration.

**Cạnh phụ thuộc vào run 2 (chặn thật):**
| Run 2 | M3 bị chặn | Nếu chưa xong |
|---|---|---|
| R2-44 registry + chọn provider theo gói (kênh `stable` hiện vẫn đi đường env) | M3-T07, M3-T14 | Chạy provider thật bằng `EMZA_PROVIDER` + `EMZA_PROVIDER_PROGRAM` ở dev; **không** tính là "chạy qua registry"; ghi vào exit gate như một điều kiện chưa đạt |
| R2-22 settings wire (khóa `locale`, và settings theo gói) | M3-T21 (cài đặt ngôn ngữ), M3-T25 | Lưu locale trong `prefs` của desktop tạm (như theme hôm nay), ghi là tạm |
| R2-11 health thật (`provider=up/down` theo session), R2-12 supervisor + lifeline | M3-T07, M3-T08, M3-T29 | Giữ health hiện có; test mồ côi PARTIAL |
| R2-02 `audit_event` | M3-T04, M3-T10 | Ghi audit bằng log cấu trúc có mã; thiếu bảng thì **không** tuyên bố audit append-only |
| R2-21 migration v8, R2-42 v9, R2-32 v10 | số migration M3 | Số M3 cấp sau v10; nếu run 2 cắt vault (mục 11 của `run2/plan.md`) thì số lùi, không đánh lại số đã phát hành |

### 6.2 Sổ cấp số migration M3 (đề xuất, số thật cấp lúc merge)
| Thứ tự | Task | Nội dung | Ghi chú |
|---|---|---|---|
| kế sau v10 | M3-T04 | `account`, `account_model` | Không cột secret; test cài mới, nâng từ bước trước, từ chối DB mới hơn, ngắt giữa chừng |
| kế tiếp | M3-T05 | `bot_definition`, `membership`, `project.primary_leader_membership_id` | Có thể dựng lại `project` như v4 (SQLite không thêm FK vào bảng có sẵn); dùng bộ chạy `rebuilds_tables` của ADR-0024 mục 4 |
| kế tiếp | M3-T06 | `thread_session(thread_id, membership_id, native_session, bound_ms)` | Index theo thread |
Quy tắc như `run2/plan.md` 6.2: task mang migration chỉ gộp sau task giữ số liền trước; test dùng `SCHEMA_VERSION`, không số literal; chủ máy chép `~/.emza/emza.sqlite` trước lần đầu chạy build có migration mới (ADR-0024 mục 12).

## 7. Task: tóm tắt (chi tiết ở `break-task.md`)

Số lượng: **40 task** (T00 đến T50, số cách quãng): 2 tài liệu đợt 0, 6 nền backend, 10 backend lõi và provider, 11 UI, 10 test, 1 chấm gate (chi tiết ở `break-task.md`).

| Nhóm | Task | Làn |
|---|---|---|
| Cổng và ADR | M3-T00, M3-T01 | tài liệu |
| Nền backend | M3-T02, T03, T04, T05, T06, T09 | BE |
| Runtime và provider | M3-T07, T08, T10, T11, T12, T13, T14, T15, T16, T17 | BE |
| UI (**chạm `apps/desktop` hoặc `crates/design-system`, làn UI tuần tự**) | M3-T20 đến T30 | UI |
| Pha test | M3-T40 đến T49 | BE + UI |
| Chấm gate | M3-T50 | session cha |

Ánh xạ về backlog:
| Backlog | Task |
|---|---|
| M3-01 Native shell | M3-T24, T25 (màn mới); khung đã có |
| M3-02 Onboarding | M3-T24 |
| M3-03 Account login/discovery | M3-T03, T04, T10, T11, T12, T13, T25 |
| M3-04 Solo project leader | M3-T05, T07, T15, T26 |
| M3-05 Group/thread/chat/composer | M3-T14, T27, T30 |
| M3-06 Streaming/resume/inspector | M3-T06, T08, T16, T17, T28, T29 |
| M3-07 Localization + IME | M3-T21, T22, T23, T27, T46 |
| Xuyên suốt: không secret trong log | M3-T09, T42 |

## 8. Exit gate M3 và cách chấm

Exit gate (`milestones.md`): **"Real supported provider end-to-end; account isolation; disconnect UI preserves run; no secret logs"**. Hàng engineering M3: "Feature UI structure, typed provider errors, account isolation and real provider contract tests".

### 8.1 Bảng chấm

Trạng thái đầu vào: tất cả **NOT RUN**. Cột cuối là kết quả cao nhất đạt được **không cần owner cấp thêm quyền** (mặc định của ADR-0028 mục 8).

| ID | Tiêu chí | Chấm bằng | Cần owner | Kết quả tối đa nếu thiếu quyền |
|---|---|---|---|---|
| G3-1 | Real supported provider end-to-end | Một prompt cố định chạy qua UI → daemon → gói `emza/claude-code` (hoặc `emza/codex`) → CLI **đã đăng nhập** → stream về UI, kèm interrupt và resume; log đã redact; số tiền đo được ≤ trần | **Có**: cho chạy CLI đã đăng nhập, **trần chi phí bằng số** | **BLOCKED-USER.** Fixture đã ghi cho ra "PROVISIONAL-mock", **không** tính PASS (STATUS.md, quyết định PO M1: evidence mock = PROVISIONAL) |
| G3-2 | Provider chạy **qua package registry** | Daemon chọn gói first-party qua R2-44 trên kênh định nghĩa ở Q4; hash khớp; gói tắt thì không chạy | Không | PASS có điều kiện nếu R2-44 chưa gộp: chạy bằng đường env, ghi rõ |
| G3-3 | Account isolation | Hai account cùng provider: biến môi trường, cwd, thư mục profile không lẫn (test sentinel kiểu P04); không thừa kế `ANTHROPIC_API_KEY`/`OPENAI_API_KEY`; spawn từ chối biến ngoài danh sách tiêm | Không (sentinel) | PASS ở mức **env/filesystem trên fixture**. Isolation của **Keychain và login thật** = BLOCKED-USER (`P04.real`) |
| G3-4 | Disconnect UI preserves run | Đóng UI giữa run (provider fixture có độ trễ) → run vẫn `running` trong daemon, đủ event khi mở lại; daemon khởi động lại → run `lost`, resume native chỉ khi provider báo hỗ trợ | Không (fixture) | PASS trên provider fixture; với CLI thật BLOCKED-USER |
| G3-5 | No secret logs | Plant sentinel vào mỗi account dir và vào stderr giả của fixture; chạy e2e; `rg` log của daemon, event store, DB, evidence, stderr được lưu: 0 khớp; `scripts/secret-scan.sh` exit 0 | Không | PASS với sentinel. "Không lộ credential **thật**" chỉ kiểm được trong lần chạy G3-1: BLOCKED-USER |
| G3-6 | Typed provider errors | Bảng lỗi ở ADR-0030, mỗi loại có test; loại docs-only ghi rõ không có evidence | Không | PASS cho loại observed; loại docs-only ghi "chưa có evidence thật" |
| G3-7 | Real provider **contract tests** (hàng engineering M3) | Test khớp schema/fixture theo từng phiên bản CLI pin; test version-drift báo rõ | Không cho phần fixture; **Có** cho phần thật | PARTIAL: fixture `real-*` của P02 và schema P03 là bằng chứng thật cho nhánh chưa đăng nhập; còn lại mock |
| G3-8 | Solo leader thật | Không còn hằng số tên bot ngoài dữ liệu; `rg` xác nhận `bot.rs` không có chữ "Leader" cứng; ADR-0027 mục 8 đóng | Không | PASS |
| G3-9 | Localization VI/JA + IME | Mọi chuỗi qua khóa; catalog đủ; test headless IME Telex/VNI/Hiragana giả lập preedit; A-IME-1…4 trên máy thật | **Có**: người gõ trên máy thật | Headless PASS; máy thật = BLOCKED-USER (như A-IME của M2) |
| G3-10 | A11y/cửa sổ thật | VoiceOver, fullscreen, trackpad | Có (owner) | BLOCKED-USER |
| G3-11 | Điều kiện nền | `scripts/ci-local.sh` exit 0; `--check`; release check; e2e real; migration và wire fixture đủ | Không | — |
| G3-12 | ADR-0002/0003/0013 đóng | Mỗi ADR có status cập nhật và mặc định ghi sẵn (mục 9) | Owner nhận | "accepted với mặc định" hoặc ghi còn mở trong verdict |

### 8.2 Quy tắc verdict
- **PASS** chỉ khi G3-1 đạt bằng provider thật trong trần chi phí **và** G3-3, G3-4, G3-5 đạt không còn BLOCKED-USER cho phần liên quan.
- **PASS có điều kiện** khi mọi tiêu chí không cần owner đạt, mục BLOCKED-USER liệt kê tường minh với mitigation (adapter trên fixture + sentinel), và không có finding Major bảo mật mở. **Đây là trạng thái thật mà kế hoạch dự kiến nếu owner không cho phép chạy CLI thật.**
- **FAIL** nếu có secret lọt log, biến `*_API_KEY` lọt env spawn, hay account lẫn nhau. Không tuyên bố PASS cho điều chưa chạy (CLAUDE.md: "Không tự đánh dấu pass nếu thiếu bằng chứng").
- Không tuyên bố hard token cap, sandbox, quota, zero spend (CLAUDE.md). Chi phí thật chỉ ghi measured khi có số từ lần chạy thật; còn lại "estimated" hoặc "unknown".

### 8.3 Quy trình chạy provider thật (BLOCKED-USER, task M3-T49)
Chỉ chạy khi owner nói bằng lời trong chat: *provider nào, tài khoản nào, trần chi phí bằng số (USD hoặc số lượt), cho phép đăng nhập hay đã đăng nhập sẵn*. Mặc định không có phép = không chạy.
1. Account thử riêng, không phải account công việc; **chỉ subscription**, không API key (ADR-0013).
2. Prompt cố định, nhỏ, không công cụ ghi (Claude: bộ công cụ tối thiểu qua `--tools` và `--permission-mode` thận trọng; **giá trị nào bảo đảm không ghi là Unknown**, chọn lúc chạy, ghi vào evidence). `--max-budget-usd` ghi ở help là cho API; có hiệu lực với subscription hay không là **U**, nên trần chi phí thật là **số lượt** và phiên theo dõi của owner, không dựa vào cờ này.
3. Egress qua proxy ghi host (script `run-f01.sh` kiểu P02-F01) để đo lại đích khi đã đăng nhập (U), và quyết định `DISABLE_NONESSENTIAL_TRAFFIC`.
4. Mọi output qua redact trước khi lưu; sau đó quét sentinel và `secret-scan.sh`.
5. Evidence: lệnh, exit code, số lượt, chi phí owner đọc từ dashboard của nhà cung cấp, không chép credential. Ghi bản CLI thật đã dùng; khác bản pin thì chạy lại contract test trước.
6. Sau lần chạy: chuyển các dòng "U" ở mục 4 thành O hoặc giữ U; cập nhật fixture thành bản **thật** (khác `mock-*.jsonl` viết tay).

### 8.4 Mặc định khi chưa có phép
Adapter chạy trên fixture đã ghi của P02 và P03 (thư mục `poc/P02-claude-code/recorded/`, `poc/P03-codex/fixtures/`, chỉ chép có chọn lọc vào `packages/providers/*/tests/fixtures`). Mọi test ghi rõ nhãn **PROVISIONAL-mock**; test-checklist có cột "Loại dữ liệu" (thật / mock viết tay / schema).

## 9. Điều kiện vào: ba ADR còn proposed

ADR-0002, 0003, 0013 đều ghi "đóng trước M3" và còn `proposed`. M3-T00 xin owner nhận với mặc định dưới đây; không nhận thì kế hoạch vẫn chạy trên mặc định nhưng exit gate ghi "ADR chưa accepted".

| ADR | Quyết định cần | Mặc định nếu không trả lời |
|---|---|---|
| 0002 | Chọn A: process `claude -p` stream-json, Codex `app-server` stdio; env allowlist; nhóm method (2),(3) của Codex deny mặc định | Nhận theo đề xuất |
| 0003 | Node cần Keychain/browser chạy LaunchAgent trong user session; sandbox thiếu thì **tắt capability nhạy cảm**, không tuyên bố có sandbox | Nhận; M3 chỉ chạy trên MacBook của owner; không tuyên bố sandbox |
| 0013 | Chính sách A: fail closed, subscription-only; pooling tắt; API key chỉ khi owner cấp ngân sách | Nhận; không test account = mock only |

## 10. Rủi ro, câu hỏi mở cho owner

### 10.1 Rủi ro
| # | Rủi ro | Ảnh hưởng | Giảm thiểu |
|---|---|---|---|
| R1 | Hình dạng event Claude (`stream_event`, tool, delta, compact) **chưa từng quan sát thật** | Parser sai khi có account | Parser tổng (không panic với event lạ, đã có ở P02), giữ và đếm event lạ; hiển thị Unknown; contract test khi có lần chạy thật |
| R2 | Phát hiện lỗi auth Claude bằng **so khớp chuỗi** `Not logged in` | Vỡ khi CLI đổi chữ hay locale | Ghép với `terminal_reason`/`is_error`; test chạy lại mỗi bản pin; fallback `unknown` an toàn (không retry vô hạn, không đoán là đã đăng nhập) |
| R3 | Codex app-server ghi **experimental**; bản pin 0.173.0 mới có help và schema, app-server của bản này chưa chạy; payload `thread/*`, `turn/*` chưa thấy thật | Adapter Codex dễ vỡ | Pin version, sinh lại schema theo bản pin, adapter chỉ gọi tập method đã liệt kê; method lạ bị từ chối mặc định |
| R4 | Cô lập Keychain theo từng profile **chưa kiểm với login thật** (P04 chỉ secret giả) | Hai account có thể dùng chung credential | Không tuyên bố cô lập Keychain; ưu tiên file auth store của Codex (P03 đã chọn); cảnh báo trong UI; BLOCKED-USER |
| R5 | `claude -p` **chạy hooks `.claude/settings.json` và `.mcp.json` của repo không hỏi** (ADR-0002 rủi ro 3) | Repo độc hại chạy lệnh | `--setting-sources`, `--strict-mcp-config`, `--settings` trong acceptance của M3-T12; hiệu quả thật U, kiểm trên fixture repo độc hại ở pha test; thiếu bằng chứng thì chỉ chạy trong thư mục làm việc do Emza chọn, không phải repo người dùng |
| R6 | `ANTHROPIC_API_KEY` lọt env → chi tiền API ngoài ý muốn | Spend | Allowlist tĩnh + test âm (M3-T43); adapter tự kiểm env trước spawn CLI |
| R7 | Mô hình một-session sửa thành pool (M3-T07) chạm vùng đã ổn định của `RunService` | Hồi quy run 1 | Sàn gate "mọi test cũ vẫn xanh"; mutation `crates/runtime` ở pha test |
| R8 | Spawn CLI theo mỗi lượt tạo tiến trình cháu; daemon bị SIGKILL để mồ côi; respawn trong tiến trình chưa có | Tiến trình rác, tốn tiền nếu CLI thật chạy tiếp | M3-T08 làm sớm (đợt 2), dựa lifeline của R2-12; kết quả PARTIAL/Unknown nếu không kiểm được với CLI thật (đã ghi ở `run2/plan.md`) |
| R9 | Phông và độ rộng chữ Nhật trong Rune chưa thử | UI JA vỡ | M3-T23 đo trước; không hứa JA đẹp, chỉ hiển thị đúng và không cắt chữ |
| R10 | UI đã nhiều (1018 test) nhưng mọi chuỗi viết cứng | Chuyển khóa sinh nhiều diff, dễ hồi quy | M3-T22 chạy riêng một làn, snapshot hình trước/sau theo cùng `snap.sh` của T24; test cũ nào đổi assert thì ghi lý do trong review.md |
| R11 | Login của hai CLI chưa rõ (U) | Onboarding sai hướng dẫn | Mặc định người dùng login ở Terminal; bước 0 đọc `--help` không tốn chi phí (mục 4.3) |
| R12 | Gộp migration tuần tự trên cùng mảng với run 2 | Xung đột số | Sổ cấp số 6.2; số cấp lúc merge; không đánh lại số đã có DB dev |
| R13 | Fixture sẽ bị nhầm với bằng chứng thật | Tuyên bố PASS sai | Cột "Loại dữ liệu" trong test-checklist; verdict nói thẳng PROVISIONAL-mock |

### 10.2 Câu hỏi mở cho owner (kèm mặc định nếu không trả lời)
| # | Câu hỏi | Mặc định |
|---|---|---|
| Q1 | Cho phép chạy CLI **đã đăng nhập** (Claude Code và/hoặc Codex) để chấm G3-1, kèm trần chi phí bằng số và account thử riêng? | Không. Adapter chỉ chạy trên fixture; G3-1 = BLOCKED-USER; verdict tối đa PASS có điều kiện |
| Q2 | Provider nào làm "real supported provider" đầu tiên cho exit gate? | Claude Code. Lý do: có nhiều quan sát nhất (P02, cả egress F01) và là CLI owner đang dùng; Codex làm song song nhưng gate cần một cái. Codex app-server đang ghi experimental |
| Q3 | Đăng nhập: người dùng tự chạy lệnh login ở Terminal với biến trỏ profile, Emza chỉ kiểm trạng thái? Hay Emza phải tự khởi động login trong app (cần chạy thử `account/login/start` của Codex và lệnh `claude auth` chưa biết)? | Tự chạy ở Terminal; không in-app login trong M3 |
| Q4 | Kênh `stable`: gói first-party `emza/claude-code`/`emza/codex` được chọn qua registry (khác mock, vốn bị cấm ở stable), hay vẫn qua `EMZA_PROVIDER` env cho tới khi có chữ ký/sandbox (R2-44, Q15 của run 2)? | Gói first-party built-in (publisher `emza`, hash lúc seed) chọn qua registry ở mọi kênh khi người dùng bật; `EMZA_PROVIDER` giữ làm ghi đè dev. Cần Security duyệt |
| Q5 | Cho mọi phiên bản CLI hay chỉ pin? Có chấp nhận chặn CLI ngoài danh sách pin (`cli_unsupported_version`) hay chỉ cảnh báo? | Chỉ cảnh báo, chạy tiếp, ghi Unknown; chặn khi contract test báo schema lệch |
| Q6 | ADR-0024 liệt kê vault ở M3. M3 có gắn `project.vault_id` không? | Không. R2-32 chỉ có mô hình ACL thuần, chưa gắn vào project (`run2/plan.md` 5.3); cột để null; vault vào M6/M7 |
| Q7 | Gỡ account có xóa profile dir (token ở đó) không? | Không xóa; đánh dấu mồ côi; xóa là hành động riêng có xác nhận |
| Q8 | Ngôn ngữ mặc định và dự phòng? | Theo OS nếu là vi/ja, nếu không thì vi; chuỗi thiếu dùng en. Chữ Nhật do ai duyệt: nếu không có người bản ngữ, bản JA ghi "dịch máy chưa duyệt" |
| Q9 | Bảng câu chữ Lô 13 (tên project mặc định "Emza", nhãn) đã duyệt chưa? (ADR-0024 mục 5 ghi chờ owner duyệt) | Giữ nguyên chữ hiện tại làm catalog VI nguồn |
| Q10 | Đổi tên hiển thị của Leader (không phải chữ "Leader") ở M3 hay để M4? | Cho đổi tên bot definition ở onboarding; tên mặc định lấy từ catalog, không hằng số |
| Q11 | Bao nhiêu session đồng thời trong pool (ADR-0029)? | PROVISIONAL 4, đo ở pha test; vượt thì xếp hàng có trần |

**Owner đã trả lời:**
- **2026-12-04, bản pin Codex CLI: `codex-cli 0.173.0`** (bản đang cài trên máy dev, thay 0.167.0 của POC P03). Schema và help lưu ở `packages/providers/codex/fixtures/`; binary và SHA-256 ghi ở evidence M3-T13 (`docs/delivery/runs/M3/evidence/m3-pkg-codex/README.md`). Cùng ngày, owner cho đo lại phần chưa đăng nhập trên 0.173.0 (evidence (`docs/delivery/runs/M3/evidence/codex-pin-0.173.0/README.md`)): khung JSON-RPC, `initialize`, `account/read`, lỗi `-32600` của `account/rateLimits/read`, `modelProvider/capabilities/read` cần `params:{}` vẫn đúng (nay là O trên bản pin); `model/list` có 11 entry; `account/read` thêm `userId`, `workspaceRouting` (null khi chưa đăng nhập). Egress đổi: app-server đồng bộ plugin từ GitHub mỗi lần khởi động; tắt bốn feature flag thì 0 kết nối trong khung đo. Owner duyệt cho gói Codex tạo profile mới với bốn flag đó tắt; có bắt profile có sẵn hay không và allowlist egress chờ Security (P03-F01, M3-T14). Câu hỏi Q5 (chỉ cảnh báo hay chặn khi CLI khác bản pin) vẫn theo mặc định.

### 10.3 Dependency ngoài có thể cần (chỉ liệt kê, **không thêm**; thêm phải hỏi session cha: tên, phiên bản, giấy phép, lý do)
- Không crate mới là điều kiện bắt buộc của kế hoạch. Đã có trong workspace: `serde`, `serde_json`, `base64`, `sha2`, `nix` 0.28.0 (`signal`, `socket`), `unicode-normalization`, `unicode-segmentation`, `rusqlite` theo ghim.
- Có thể cần, **chưa quyết, chưa kiểm**: (a) crate đọc locale hệ thống macOS cho M3-T21 (hoặc gọi API qua mã có sẵn của Rune, **chưa kiểm** Rune có sẵn không); (b) `nix` feature `process` hoặc `event` nếu M3-T08 chọn kqueue (ứng viên của R2-12, "chưa đọc API"); (c) thư viện parse TOML cho manifest đã được R2-41 xử lý (`toml` 0.9.8, ADR-0028 mục 6), M3 không thêm; (d) phông có glyph tiếng Nhật nếu Rune không có dự phòng (**Unknown**, kiểm ở M3-T23, có thể là tài nguyên không phải crate).
- CLI ngoài workspace: `claude` (pin 2.1.322 POC, `stable` 2.1.330), `codex` (pin 0.173.0 từ 2026-12-04; POC P03 đo trên 0.167.0). Gói của Emza **không đóng gói** CLI; máy dev đã có sẵn. Cài hay nâng CLI là quyết định của owner.

## 11. Quy trình mỗi task, bàn giao
- Mỗi task một nhánh `m3/<chuỗi>`, một worktree, subagent sonnet; commit tác giả `boykioyb`, **không `Co-Authored-By`, không "Generated with"**; kiểm `git log --format='%(trailers:key=Co-Authored-By)' <base>..HEAD` rỗng trước khi báo xong. Không push.
- Trạng thái tối đa trước pha test: `SUBMITTED (code xong, chưa có test acceptance)`.
- Task đụng `apps/desktop` hay `crates/design-system`: báo làn UI, một người một lúc, không đụng file ngoài cột "Phạm vi file".
- `STATUS.md` và `milestones.md` do session cha cập nhật (M3 chuyển `IN PROGRESS` khi đợt 1 bắt đầu).
- Báo cáo cuối task: đạt gì, chưa đạt gì, evidence, rủi ro, bước tiếp.
