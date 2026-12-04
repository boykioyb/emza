# M3 — Test checklist

Kế hoạch: [plan.md](plan.md); task: [break-task.md](break-task.md). Lập 2026-12-03. **Mọi dòng NOT RUN**: chưa có code M3 và chưa chạy gì.

Cách đọc:
- **Trạng thái:** `NOT RUN` · `PASS` · `PASS headless` (giả lập, chưa máy thật) · `PASS (fixture)` · `PROVISIONAL-mock` · `PARTIAL` · `FAIL` · `BLOCKED-USER`.
- **Loại dữ liệu** (bắt buộc cho test của adapter, vì fixture bị nhầm với bằng chứng thật là rủi ro R13): **thật** = output quan sát từ CLI (hiện chỉ nhánh chưa đăng nhập của P02, P03); **schema** = khớp schema sinh từ binary pin (P03) nhưng nội dung viết tay; **mock-tay** = fixture viết tay (P02 `recorded/mock-*.jsonl`); **sentinel** = chuỗi giả của Emza để phát hiện lộ; **tổng hợp** = giả lập trong tiến trình (IME headless).
- Theo ADR-0028: test acceptance của task code chạy ở **đợt 4**. Ngoại lệ chạy cùng commit: test migration (mục B) và fixture wire (mục B). Gate chặn mỗi lần gộp: xem `break-task.md` đầu trang.
- Evidence ghi lệnh, exit code, tên test, file; không dán credential, không token-shaped example (để `scripts/secret-scan.sh` không báo).
- Không PASS khi thiếu bằng chứng. BLOCKED-USER giữ nguyên tới khi owner cho phép và có evidence thật (plan.md 8.3).

## A. Adapter và contract (M3-T40; task nguồn T02, T12, T13, T17)

| # | Kiểm | Task | Loại dữ liệu | Trạng thái | Evidence | Verify |
|---|---|---|---|---|---|---|
| A1 | Claude: parse `real-unauth-stream.raw.jsonl`, `real-unauth-json.json`, `real-resume-notfound-stream.jsonl`, `real-auth-status.json` → `auth_required`, `session_not_found`, trạng thái đăng nhập đúng | T12 | thật (nhánh chưa đăng nhập) | NOT RUN | | |
| A2 | Claude: phát hiện auth chỉ ghép từ `is_error` + `terminal_reason` + chuỗi; đổi chuỗi thì ra `unknown` an toàn, không coi là đã đăng nhập | T12 | thật + biến thể tổng hợp | NOT RUN | | |
| A3 | Claude: stream `stream_event`/delta/tool/usage/`compact_boundary`; resume giữ id; interrupt SIGINT | T12 | **mock-tay** (tên trường chưa xác nhận trên 2.1.322) | NOT RUN (PROVISIONAL-mock khi chạy) | | |
| A4 | Claude: argv chỉ dùng cờ có trong `help.txt` bản pin (test tự đọc help), có `--setting-sources`, `--settings`, `--strict-mcp-config`, không `--bare`, không `ANTHROPIC_API_KEY` trong env | T12 | thật (help) + binary giả | NOT RUN | | |
| A5 | Claude: parser tổng, không panic với không-JSON, không-object, dòng > 4 MiB, type lạ, `{}`; event lạ được giữ và đếm | T12 | tổng hợp | NOT RUN | | |
| A6 | Claude: usage từ `total_cost_usd` gắn `Estimate`; thiếu số là `None` không phải 0; quota = `Unknown`; compact/model discovery = `Unknown` | T12, T17 | mock-tay | NOT RUN | | |
| A7 | Codex: handshake `initialize`/`initialized`, `account/read` (`account:null`, `requiresOpenaiAuth:true`), `account/rateLimits/read` lỗi `-32600` + message → `auth_required` (chỉ theo cặp) | T13 | thật (nhánh chưa đăng nhập) | NOT RUN | | |
| A8 | Codex: `model/list` 9 entry, gắn `entitlement unknown`; `modelProvider/capabilities/read` với params `{}` | T13 | thật (offline) | NOT RUN | | |
| A9 | Codex: `thread/start`, `turn/start`, delta, `turn/interrupt` (giữ `inProgress` sau ACK, đổi `interrupted` khi terminal), `thread/resume` khớp request/thread id | T13 | **schema** (khớp schema sinh từ bản pin 0.173.0, nội dung viết tay) | NOT RUN (PROVISIONAL-mock khi chạy) | | |
| A10 | Codex: schema sinh lại cho bản pin trùng schema đã dùng làm fixture; lệch → báo `cli_unsupported_version` | T13 | thật (sinh tại chỗ) | NOT RUN | | |
| A11 | Codex: `account/rateLimitResetCredit/consume`, `account/sendAddCreditsNudgeEmail` và method lạ **bị từ chối**, mỗi method một test | T13 | tổng hợp | NOT RUN | | |
| A12 | Codex: quota chỉ nhóm (1) (`account/rateLimits/read`); không gọi nhóm (2),(3) | T17 | thật + tổng hợp | NOT RUN | | |
| A13 | Bảng lỗi có kiểu (ADR-0030): mỗi loại có test; loại **observed** (`auth_required`, `session_not_found`) dựa dữ liệu thật; loại **docs-only** (`rate_limited`, `billing`, `network`…) dựa fixture tay và có nhãn "docs-only" | T02 | thật / mock-tay | NOT RUN | | |
| A14 | Version-drift: bản CLI ≠ pin ⇒ cảnh báo rõ, chạy lại contract trước khi bật; không im lặng | T12, T13 | tổng hợp | NOT RUN | | |
| A15 | SDK additive: dòng SDK cũ (mock) vẫn decode; event lạ → `Unknown`; `Usage` thiếu số vẫn `None` | T02 | tổng hợp | NOT RUN | | |
| A16 | Mutation: parser, allowlist method, danh sách cờ argv | T47 | — | NOT RUN | | |

## B. Migration, wire, daemon (đi cùng commit ở đợt 1 và 2)

| # | Kiểm | Task | Trạng thái | Evidence | Verify |
|---|---|---|---|---|---|
| B1 | Migration account: cài mới; nâng từ bước liền trước; từ chối DB mới hơn (`E_SCHEMA_NEWER`, DB không đổi byte); bị ngắt giữa chừng; **không cột nào chứa secret** (kiểm cấu trúc) | T04 | NOT RUN | | |
| B2 | Migration leader: như B1, cộng nâng từ DB có project/group/thread/run; `rebuilds_tables` bật lại `foreign_keys` trên mọi đường ra | T05 | NOT RUN | | |
| B3 | Migration `thread_session`: như B1; xóa thread dọn hàng liên quan | T06 | NOT RUN | | |
| B4 | Test không hardcode số migration; dùng `SCHEMA_VERSION` | T04–T06 | NOT RUN | | |
| B5 | Fixture round-trip cho `account.*`, `account.models`, `leader.*`; daemon cũ trả "unknown command type" và client báo `unsupported` | T11, T20 | NOT RUN | | |
| B6 | Mọi lệnh mới đi qua `validate()` của server; payload không có đường dẫn tuyệt đối | T11 | NOT RUN | | |
| B7 | Pool: hai account chạy đồng thời; hàng đợi đầy từ chối có mã; không có Leader thì `no_leader` (trừ seed dev/test) | T07, T15 | NOT RUN | | |
| B8 | Run mang snapshot (provider, account, model, tên bot); đổi Leader không đổi lịch sử | T15 | NOT RUN | | |
| B9 | Mọi test của runtime, storage, transport có trước M3 vẫn xanh (sàn gate) | T07 | NOT RUN | | |

## C. Bảo mật, account isolation, không secret trong log (M3-T41, T42, T43)

| # | Kiểm | Task | Loại | Trạng thái | Evidence | Verify |
|---|---|---|---|---|---|---|
| C1 | Hai account cùng provider: env spawn, cwd, đường dẫn profile khác nhau; sentinel của A không xuất hiện ở B (kiểu P04) | T03, T10 | sentinel | NOT RUN | | |
| C2 | Đối chứng âm: cố ý trỏ account A vào profile B thì test phải đỏ | T41 | sentinel | NOT RUN | | |
| C3 | Env spawn chỉ gồm `ALLOWED_ENV` + biến tiêm cố định; `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `*_TOKEN`, `*_KEY`, `HTTP(S)_PROXY` tùy ý đặt ở cha **không** xuống con | T03, T43 | binary giả | NOT RUN | | |
| C4 | Đường dẫn tiêm: từ chối symlink thoát thư mục dữ liệu, thư mục không phải 0700, đường dẫn tương đối chứa `..` | T03 | tổng hợp | NOT RUN | | |
| C5 | Cờ chặn hooks/MCP của repo có trong argv Claude; không `--bare`. Hiệu quả **thật** (repo độc hại có `.claude/settings.json` và `.mcp.json`): chỉ kiểm được với CLI thật | T12, T43 | binary giả; **thật = BLOCKED-USER** | NOT RUN | | |
| C6 | Bảng `account` và `account_model` không có cột token, API key, nội dung credential | T04, T41 | cấu trúc | NOT RUN | | |
| C7 | Gỡ account không xóa profile dir; xóa là hành động riêng | T10 | tổng hợp | NOT RUN | | |
| C8 | Sentinel trong profile dir và stderr giả của provider; chạy e2e; `rg` log daemon, event store, DB, evidence, thông báo gửi client: 0 khớp | T09, T42 | sentinel | NOT RUN | | |
| C9 | Đối chứng âm: tắt redact thì C8 phải đỏ | T42 | sentinel | NOT RUN | | |
| C10 | Thông báo lỗi tới client và UI không chứa đường dẫn tuyệt đối, giá trị biến môi trường, nội dung stderr thô | T09, T30, T42 | tổng hợp | NOT RUN | | |
| C11 | Inspector raw event và nút copy không lộ secret hay đường dẫn tuyệt đối | T28, T42 | sentinel | NOT RUN | | |
| C12 | `scripts/secret-scan.sh` exit 0 trên cây M3 (không token-shaped example trong tài liệu và fixture) | mọi task | — | NOT RUN | | |
| C13 | Audit: tạo/liên kết/gỡ account ghi `audit_event` (nếu R2-02 đã gộp) hoặc log cấu trúc có mã; **không tuyên bố append-only** khi chưa có bảng | T04, T10 | tổng hợp | NOT RUN | | |
| C14 | Egress: nếu owner chọn proxy ghi host, đích khớp allowlist (`api.anthropic.com:443` cho Claude; Codex: `chatgpt.com:443`, `github.com:443` là **quan sát lúc chưa đăng nhập**, chưa có đích khi đã đăng nhập); đích lạ deny + audit | T43, T49 | thật chỉ ở T49 | NOT RUN / BLOCKED-USER | | |
| C15 | Keychain thật và login thật của hai account có lẫn nhau không (`P04.real`) | T49 | thật | **BLOCKED-USER** | | |

## D. Ngắt kết nối, resume, vòng đời (M3-T45)

| # | Kiểm | Task | Loại | Trạng thái | Evidence | Verify |
|---|---|---|---|---|---|---|
| D1 | Đóng client giữa run (provider fixture có độ trễ): run vẫn `running`; mở lại thấy đủ event theo cursor, không nhân đôi | T29, T45 | fixture | NOT RUN | | |
| D2 | Daemon bị kill: khởi động lại quét `lost`; client resume run `lost` **không chờ mãi** (câu hỏi mở của `run2/plan.md` 5.1) | T08, T45 | fixture | NOT RUN | | |
| D3 | Resume native trên fixture: lượt kế tiếp mang `resume`, `SessionBound` ghi `thread_session`; provider báo Unsupported/Unknown thì mở phiên mới **và báo rõ** | T16, T45 | schema / mock-tay | NOT RUN (PROVISIONAL-mock) | | |
| D4 | `session_not_found` khi resume → rơi về phiên mới có báo, không lặp vô hạn | T16 | thật (P02 nhánh lỗi) | NOT RUN | | |
| D5 | Provider chết giữa run → `failed` có kiểu `cli_exited`, không treo; respawn có trần và backoff | T08 | binary giả | NOT RUN | | |
| D6 | Tiến trình cháu của provider bị dọn khi dừng sạch (tái dùng `run_timeout_kills_provider_descendants`) | T08 | binary giả | NOT RUN | | |
| D7 | Daemon SIGKILL cùng provider có cháu: kết quả ghi **PARTIAL/Unknown** nếu không kiểm được (mồ côi) | T08 | binary giả | NOT RUN | | |
| D8 | Interrupt: hạn 5 s của S3 giữ; Claude SIGINT; Codex giữ `inProgress` sau ACK | T12, T13, T29 | mock-tay / schema | NOT RUN | | |
| D9 | Hàng đợi đầy từ chối có mã; hai session không chặn nhau | T07 | fixture | NOT RUN | | |
| D10 | Resume thật giữ context, interrupt thật đo thời gian, compact | T49 | thật | **BLOCKED-USER** | | |

## E. UI headless (M3-T46)

| # | Kiểm | Task | Trạng thái | Evidence | Verify |
|---|---|---|---|---|---|
| E1 | Onboarding: chọn provider, tạo account, hiện đúng một lệnh login, "Kiểm tra lại", `auth_required` có "Thử lại", chọn model (Claude: nhãn "chưa rõ quyền"), tên Leader, tạo project và thread đầu | T24 | NOT RUN | | |
| E2 | Onboarding không lưu hay hiện credential; `mock` chỉ hiện ở dev/test | T24 | NOT RUN | | |
| E3 | Màn account: danh sách, kiểm lại, làm mới model, gỡ có xác nhận; không đường dẫn tuyệt đối | T25 | NOT RUN | | |
| E4 | Leader: `rg '"Leader"' apps/desktop/src` ngoài catalog = 0; ba nơi đọc cùng một chỗ; thread chưa có Leader dẫn tới onboarding, không tên bịa; `t14_s3_10` viết lại, không xóa | T26 | NOT RUN | | |
| E5 | Composer: chip provider·account·model; steer/queue/compact chỉ khi `Supported`; `Unknown` ẩn hoặc "chưa rõ" | T27 | NOT RUN | | |
| E6 | Inspector: nhãn nguồn usage, tên account, model, session rút gọn, trạng thái resume, `Unknown` không thành `0` | T28 | NOT RUN | | |
| E7 | Banner S6 nói đúng "run vẫn chạy trên daemon"; không khẳng định điều daemon chưa xác nhận; `lost` có hành động resume | T29 | NOT RUN | | |
| E8 | Lỗi có kiểu: mỗi loại có câu và hành động; không lộ stderr thô | T30 | NOT RUN | | |
| E9 | Hành vi cũ có test không đổi: ⌘K, ⌘N, ⌘,, ⌘⇧I, Esc, Enter, IME T13, đèn giao thông, `live_source`, `safe_error` | T20–T30 | NOT RUN | | |
| E10 | `check-ui-kit` xanh; không hex/px mới trong view | T20–T30 | NOT RUN | | |
| E11 | Mutation: Leader đọc từ dữ liệu, gate capability, chip | T47 | NOT RUN | | |
| E12 | Cửa sổ macOS thật: VoiceOver, trackpad, fullscreen | T24–T30 | **BLOCKED-USER** | | |

## F. Localization và IME (M3-07; M3-T46)

| # | Kiểm | Task | Loại | Trạng thái | Evidence | Verify |
|---|---|---|---|---|---|---|
| F1 | Mọi chuỗi hiển thị qua khóa; `rg` chữ có dấu tiếng Việt ngoài catalog (trừ test, comment, fixture) = 0 | T22 | — | NOT RUN | | |
| F2 | Mọi khóa có VI; JA có hoặc rơi về en có chủ đích; khóa thiếu không panic, hiện en rồi khóa | T21, T23 | — | NOT RUN | | |
| F3 | Ảnh VI trước/sau chuyển khóa giống nhau (cùng `snap.sh` T24) | T22 | — | NOT RUN | | |
| F4 | JA: không "tofu", không cắt hay chồng chữ ở 540/900/1440; **phông có sẵn trong Rune: Unknown, đo trước** | T23 | — | NOT RUN | | |
| F5 | Tên kỹ thuật (Leader, model, provider, id) không dịch | T22, T23 | — | NOT RUN | | |
| F6 | Đổi ngôn ngữ trong Cài đặt có hiệu lực; locale lưu qua settings (R2-22) hoặc `prefs` tạm (ghi rõ) | T21 | — | NOT RUN | | |
| F7 | IME headless Telex, VNI, Hiragana: preedit/commit ở composer, ô nhãn account, ô tên Leader, ô nhập settings; không submit/cắt khi đang composing; NFC khi gửi | T27 | tổng hợp | NOT RUN | | |
| F8 | Unicode đúng: tiếng Việt có dấu tổ hợp và dựng sẵn, CJK, emoji không làm vỡ cursor hay cắt grapheme | T27 | tổng hợp | NOT RUN | | |
| F9 | **A-IME-1…4** (Telex, VNI, Hiragana) trên macOS thật | T27, T49 | thật | **BLOCKED-USER** (người gõ; P01 PARTIAL) | | |
| F10 | Bản JA do người bản ngữ duyệt | T23 | — | **BLOCKED-USER** (Q8) | | |
| F11 | Nhãn a11y tiếng Anh của kit (`GAP-07`): ghi nhận hoặc bọc; còn lại nằm trong gap audit | T22 | — | NOT RUN | | |

## G. Chấm exit gate (M3-T48, T50; bảng đầy đủ ở plan.md 8.1)

| ID | Tiêu chí | Chạy bằng | Trạng thái hiện tại | Kết quả tối đa nếu thiếu quyền owner |
|---|---|---|---|---|
| G3-1 | Real supported provider end-to-end | M3-T49 | **BLOCKED-USER** (Q1) | PROVISIONAL-mock; không PASS |
| G3-2 | Provider chạy qua package registry | M3-T44 | NOT RUN | PASS có điều kiện nếu R2-44 chưa gộp |
| G3-3 | Account isolation | M3-T41, T49 | NOT RUN | PASS env/filesystem; Keychain thật BLOCKED-USER |
| G3-4 | Disconnect UI preserves run | M3-T45 | NOT RUN | PASS trên fixture; CLI thật BLOCKED-USER |
| G3-5 | No secret logs | M3-T42, T49 | NOT RUN | PASS với sentinel; "credential thật" chỉ ở T49 |
| G3-6 | Typed provider errors | M3-T40 | NOT RUN | PASS loại observed; loại docs-only ghi rõ |
| G3-7 | Real provider contract tests | M3-T40, T49 | NOT RUN | PARTIAL |
| G3-8 | Solo leader thật, đóng ngoại lệ ADR-0027 mục 8 | M3-T46 | NOT RUN | PASS |
| G3-9 | Localization VI/JA + IME | M3-T46, T49 | NOT RUN | headless PASS; máy thật BLOCKED-USER |
| G3-10 | A11y/cửa sổ thật | M3-T49 | **BLOCKED-USER** | — |
| G3-11 | Điều kiện nền (`ci-local`, `--check`, release check, e2e real, migration + fixture) | mỗi lần gộp | NOT RUN | — |
| G3-12 | ADR-0002, 0003, 0013 có status cập nhật | M3-T00, T50 | NOT RUN | ghi "chưa accepted" nếu owner không trả lời |

**Verdict dự kiến nếu owner không cho chạy CLI thật (Q1 mặc định):** PASS có điều kiện, liệt kê G3-1, G3-10, Keychain thật, A-IME, VoiceOver, JA bản ngữ là BLOCKED-USER, kèm mitigation (adapter trên fixture, sentinel). Đây là điều kiện đã dự kiến, không phải FAIL.

## H. Lệnh chạy lại (điền khi có code)

```
scripts/ci-local.sh
scripts/dev-desktop.sh --check
cargo check -p emza-desktop --release --locked --offline
scripts/e2e-slice.sh --real
scripts/exit-gate-m3.sh        # M3-T48
scripts/secret-scan.sh
git log --format='%(trailers:key=Co-Authored-By)' <base>..HEAD   # phải rỗng
```
