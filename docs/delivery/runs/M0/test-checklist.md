# M0 — Test checklist (M0 exit gate + POC M1 checklist)

Owner: QA-1 · M0-T05 · **Rework 2 2026-12-01 (F02/F03/F04/F05/F10, theo mục "Re-review — 2026-12-01" của `review.md`, QA-2)** — đồng bộ với `dependency-graph.md` §2.1/§2.4 (TL), `threat-model.md` §3/§5 (Security), `version-candidates.md`/`test-hardware.md` (DevOps), ADR-0013 (TL), quyết định PO trong `STATUS.md` (mục "M0 re-review"). 2 output đó đã tồn tại và được đối chiếu ở bản này.

## Phần A — M0 exit gate checklist

Theo runs/M0/plan.md §Exit gate:

- [ ] 1. Không còn quyết định critical bị ẩn: mọi open ADR (docs/adr/decisions.md) có trạng thái + owner + POC cần để đóng. **Ngoài scope T05 — xem `docs/adr/ADR-0001…0015-*.md` + index trong `decisions.md` (T02, TL).**
- [x] 2. POC plan P01–P16 có acceptance đo được, fixture, hardware, thứ tự chạy, được review. **DONE nội dung: acceptance + fixture ở Phần B/`fixtures.md`; thứ tự chạy khớp `dependency-graph.md` §2.2/§2.4 (xác nhận bằng script §3 của TL, exit 0); hardware theo `test-hardware.md` (DevOps) — 2 Mac Mini vẫn chưa có, ghi PROVISIONAL/BLOCKED-USER theo từng POC, không chặn M1 cho phần không cần hardware đó.**
- [ ] 3. Engineering gate M0: target tree, dependency allowlist, naming, data/protocol conventions đã review; ADR cho xung đột; checklist map vào backlog. **Thuộc T02/T06 — ngoài scope T05, không đánh giá ở đây.**
- [ ] 4. review.md có review độc lập (T07, QA-2) cho POC acceptance trong file này. **Rework F03/F04 xong, chờ QA-2 review lại bản này trước khi coi M0-T05 là done.**

Kết luận gate cho mục (2): **PASS về nội dung và dependency, bao gồm hardware** theo chính sách gate PO (STATUS.md, M0-T07). Mục (1), (3), (4) ngoài thẩm quyền T05.

**F10 — điều kiện đủ của gate M1 (quyết định PO, `STATUS.md` mục "M0 re-review", không bàn lại):** mỗi POC trong 16 POC phải có kết quả tái lập được, **được ghi lại** (một trong: PASS / PARTIAL / FAIL / BLOCKED-USER / PROVISIONAL-mock) — không được để trống. POC **critical** (P01/02/03/04/05/08/10/11/12) phải PASS, hoặc BLOCKED-USER + mitigation khi blocker là tài nguyên chỉ user cấp (`USER-accounts-spend`, `USER-hardware-p11`); **PARTIAL (dù critical chỉ đạt một phần) KHÔNG đủ để đóng M1 cho POC critical** — chỉ hai trạng thái PASS hoặc BLOCKED-USER + mitigation mới đóng được gate M1 cho POC critical. POC **non-critical** (P06/07/09/13/14/15/16) FAIL hoặc PARTIAL **không chặn M1**, nhưng bắt buộc có cập nhật ADR hoặc backlog follow-up tương ứng, và capability liên quan **không được bật** cho tới khi follow-up đó đóng; **POC non-critical chỉ có kết quả PROVISIONAL-mock hoặc BLOCKED-USER được xử lý tương đương PARTIAL** (không chặn M1, cùng yêu cầu follow-up + không bật capability như trên — quyết định PO đã chấp nhận đề xuất của TL, `STATUS.md` cuối file). Cạnh cứng `Pnn` trong `dependency-graph.md` §2.4 nghĩa là "đã có kết quả ghi lại" theo quy tắc này, **không phải** "đã PASS" — không đọc nhầm cạnh cứng thành yêu cầu PASS tuyệt đối cho non-critical.

## Phần B — POC M1 checklist (P01–P16)

Định dạng acceptance: mỗi dòng là điều kiện pass/fail cụ thể, đo được. Ngưỡng số chưa có baseline đo thực tế được đánh dấu `(provisional)` — nghĩa là ngưỡng đề xuất, phải thay bằng số đo thực tế lần chạy đầu và không dùng để tuyên bố pass/fail cứng cho tới khi có baseline.

Định dạng evidence bắt buộc cho mọi P (theo testing-ci.md + security-observability.md):
`lệnh chạy | exit code | commit/version | môi trường (OS, tool version) | log đã redact secret/token/account id | expected vs actual | pass/fail | giới hạn/known limitation`.
Không log full prompt, token, header, account id thật. Không tuyên bố pass nếu thiếu evidence.

### Thứ tự chạy M1 (theo dependency, khớp `dependency-graph.md` §2.2/§2.4)

Đợt theo graph của TL (khối `deps delivery`, script §3 — exit 0, topo hợp lệ): **Đợt 1** P01 P08 P10 P14 · **Đợt 2** P02 P03 P09 P13 P11 · **Đợt 3** P04 P06 P15 P16 · **Đợt 4** P05 P07 · **Đợt 5** P12. Thứ tự tuyến tính bên dưới (1→16) là một cách sắp xếp hợp lệ của 5 đợt đó, giữ nguyên lựa chọn của QA ở §2.2 (P08 trước P02/P03).

| Thứ tự | P | Đợt | Critical | Phụ thuộc (khớp `deps delivery`) | Trạng thái cho phép (nếu thiếu tài nguyên USER) |
|---|---|---|---|---|---|
| 1 | P01 | 1 | ✅ | M0 (không phụ thuộc POC khác) | **PASS** theo evidence, hoặc BLOCKED-USER+mitigation; PARTIAL không đủ đóng M1 (critical); không cần USER-* |
| 2 | P14 | 1 | | M0 | PASS/PARTIAL (non-critical); không cần USER-* |
| 3 | P08 | 1 | ✅ | M0 | **PASS**, hoặc BLOCKED-USER+mitigation; PARTIAL không đủ đóng M1 (critical); không cần USER-* |
| 4 | P10 | 1 | ✅ | M0 (UDS + mTLS loopback; remote thật ở `P10`→`P11.remote`) | **PASS** (scope local), hoặc BLOCKED-USER+mitigation; PARTIAL không đủ đóng M1 (critical); remote thật không chặn M1 |
| 5 | P09 | 2 | | P10 | PASS/PARTIAL (non-critical) |
| 6 | P13 | 2 | | P08 | PASS/PARTIAL (non-critical) |
| 7 | P02 | 2 | ✅ | P08 (phần không cần account + mock = PROVISIONAL) | **PASS** phần không-account (critical, PARTIAL không đủ đóng M1); `P02.real` = BLOCKED-USER (USER-accounts-spend) cho tới M3 |
| 8 | P03 | 2 | ✅ | P08 (idem) | **PASS** phần không-account (critical, PARTIAL không đủ đóng M1); `P03.real` = BLOCKED-USER cho tới M3 |
| 9 | P11 | 2 | ✅ | P08, P10 (local: control plane + 2 node process trên 1 máy) | **PASS** cho phạm vi 1 máy (critical, PARTIAL không đủ đóng M1), hoặc BLOCKED-USER+mitigation; `P11.remote` = BLOCKED-USER (USER-hardware-p11) cho tới M5, mitigation = giả lập 2 process, nhãn PROVISIONAL |
| 10 | P04 | 3 | ✅ | P02, P03 (Keychain/LaunchAgent, secret test của Emza) | **PASS** cho phần không-account thật (critical, PARTIAL không đủ đóng M1); `P04.real` = BLOCKED-USER cho tới M3 |
| 11 | P06 | 3 | | P02, P03 | PASS/PARTIAL (non-critical) |
| 12 | P15 | 3 | | P09, P10, P14 | PASS/PARTIAL (non-critical) |
| 13 | P16 | 3 | | P01, P08, P13 | PASS/PARTIAL (non-critical) |
| 14 | P05 | 4 | ✅ | P04 (env allowlist + deny method side-effect, trên mock) | **PASS** cho cơ chế chặn (critical, PARTIAL không đủ đóng M1); quota/billing thật = UNKNOWN tới `P05.real` (BLOCKED-USER tới M3) |
| 15 | P07 | 4 | | P02, P03, P06, P14 (provider mock = PROVISIONAL) | PASS/PARTIAL (non-critical); `P07.real` chờ `P02.real`/`P03.real`, trước M4 |
| 16 | P12 | 5 | ✅ | P07, P11 (local: kill -9 + partition giả lập trên 1 máy) | **PASS** cho phạm vi 1 máy (critical, PARTIAL không đủ đóng M1), hoặc BLOCKED-USER+mitigation; `P12.remote` = BLOCKED-USER (USER-hardware-p11) cho tới M5 |

Ghi chú: đã đối chiếu và khớp `dependency-graph.md` §2.2 ("Chọn chiều của QA: P08 chạy trước P02/P03") và §2.4 (khối `deps delivery`, script kiểm exit 0). Không còn lệch dependency so với bản trước (bản cũ gắn nhầm P10→P08, P11/P13→P08+P10 cùng lúc, P12 trước P07); các điểm lệch đã nêu trong `review.md` (F03/F04) đã sửa ở bảng trên. Cột "Trạng thái cho phép" áp dụng chính sách gate PO (STATUS.md, M0-T07): với POC **critical** (hàng có ✅), chỉ **PASS** hoặc **BLOCKED-USER + mitigation** đóng được gate M1 — **PARTIAL không đủ**, dù chỉ thiếu một phần nhỏ. Với POC **non-critical**, PASS/PARTIAL/FAIL đều không chặn M1, và **PROVISIONAL-mock/BLOCKED-USER cũng được xử lý như PARTIAL** (không chặn M1, nhưng cần follow-up + không bật capability, theo F10 ở trên); mock luôn là PROVISIONAL, không đóng ADR.

**Nguồn duy nhất cho mọi cạnh `.real`/`.remote` dưới đây:** `dependency-graph.md` §2.4, khối `deps delivery`, dòng 301–307 (`P02.real: P02 USER-accounts-spend`; `P03.real: P03 USER-accounts-spend`; `P04.real: P04 P02.real P03.real`; `P05.real: P05 P04.real`; `P07.real: P07 P02.real P03.real`; `P11.remote: P11 USER-hardware-p11`; `P12.remote: P12 P11.remote`). Không trích lại các cạnh này từ ADR hay từ diễn giải khác trong file này — mọi chỗ bên dưới nhắc `.real`/`.remote` đều quy về đúng 7 dòng này, gồm quan hệ `P12.remote → P12 + P11.remote` (dòng 307, qua `P11.remote` ở dòng 306).

### Checklist chi tiết

**P01 — Rune native macOS, IME, resize, split, streaming** · Critical · Fixture: fixtures.md#P01
- [ ] Gõ chuỗi VI/JA qua IME, không mất ký tự, preedit hiển thị đúng vị trí.
- [ ] Resize min↔max 5 lần liên tiếp: không clip nội dung, không crash.
- [ ] Split ≥2 pane, mỗi pane scroll/focus độc lập.
- [ ] Stream mock ≥20 token/s, đo p95 frame latency thực tế (provisional, chưa có ngưỡng threshold cứng).
- [ ] **Multiwindow:** mở ≥2 cửa sổ Rune độc lập đồng thời (không phải 2 pane cùng cửa sổ); mỗi cửa sổ giữ state/focus riêng, đóng 1 cửa sổ không crash cửa sổ còn lại. Evidence: screenshot/log mỗi cửa sổ trước-sau khi đóng 1 cái. Nguồn: `version-candidates.md` §2 ghi Rune có mục "Multiple windows and overlays" nhưng DevOps "chỉ đọc tiêu đề, chưa đọc nội dung" → P01 phải tự kiểm hành vi thật, không giả định từ tên mục.
- [ ] Fail nếu: mất input, treo UI >2s (provisional), crash, hoặc multiwindow không độc lập (1 cửa sổ crash kéo theo cửa sổ khác).
- Non-goal: không đo trên hardware production, không benchmark đa màn hình.
- Rune **candidate** commit `71add23e` (nhánh `dev`, chưa có release, chưa pin chính thức — `version-candidates.md` §2, ADR-0001 `proposed`). **Bản pin thật dùng để chạy P01 ở M1 vẫn UNKNOWN cho tới khi chạy**, khớp `fixtures.md:4` — ghi đúng commit/rev thực tế đã dùng vào evidence, không coi commit candidate ở trên là bản cuối đã chốt. Toolchain upstream quan sát được tại commit candidate này là Rust 1.99.1/edition 2024 — đây không phải ngưỡng MSRV tối thiểu (MSRV thực tế vẫn UNKNOWN, tự P01 kiểm bằng cách build thử xuống dần nếu cần).

**P02 — Claude Code headless: stream, auth, resume, compact, interrupt** · Critical · Fixture: fixtures.md#P02
- [ ] Headless stream trả event đúng schema — ghi schema **thực tế quan sát được khi chạy với bản CLI đã pin cho POC** (candidate: npm `@anthropic-ai/claude-code` dist-tag `stable` 2.1.330, hoặc máy dev 2.1.322 nếu pin bản khác — ghi rõ version nào được pin trong evidence, theo `version-candidates.md` §7).
- [ ] Resume trả đúng session/task id và context trước đó. **Outcome ghi theo thực chạy:** PASS nếu hành vi đúng mô tả trên; "unsupported" nếu CLI không hỗ trợ — không suy đoán từ tài liệu, phải chạy thật với bản đã pin.
- [ ] Compact giảm kích thước context, acceptance gốc không đổi. Outcome ghi theo thực chạy (PASS/FAIL/unsupported), không giả định.
- [ ] Interrupt dừng trong thời gian đo được (provisional ≤5s, cập nhật bằng số thực đo).
- [ ] Mọi operation không hỗ trợ (vd fork) ghi rõ "unsupported", không giả định.
- [ ] **Outcome xác thực — 3 ca bắt buộc, theo đúng bản CLI đã pin, tách rõ 3 điều kiện khác nhau:** (a) **ca metadata không cần tài khoản** (`--version`, `--help` — đúng phạm vi "không cần đăng nhập" ghi ở `dependency-graph.md:194`): các lệnh này **phải CHẠY THÀNH CÔNG** khi chưa đăng nhập (exit 0, in đúng thông tin), **không được** trả lỗi auth; PASS nếu chạy thành công không cần login, FAIL nếu bị chặn bởi lỗi auth hoặc crash/hang. (b) **ca thao tác cần tài khoản** (chưa đăng nhập, gọi operation thật sự cần account — stream/resume/compact/interrupt): **phải trả lỗi auth rõ ràng**, không crash, không hang; ghi PASS/FAIL theo đúng hành vi quan sát được, không suy đoán. (c) **ca tài khoản đã cấp quyền** (`P02.real`, test account được user cấp theo `USER-accounts-spend`): login thành công, stream/resume/compact/interrupt ở các mục trên chạy được và trả outcome PASS/FAIL/unsupported thực tế — phần này BLOCKED-USER tới M3, chỉ ghi khi có tài nguyên.
- Blocker đã giảm: version CLI candidate đã có (`version-candidates.md` §7) nhưng CLI phát hành gần như mỗi ngày (H risk) → fixture phải ghi đúng version đã pin tại lúc chạy, vì schema có thể lệch giữa các bản. Phần cần account thật (login) = `P02.real`, BLOCKED-USER tới khi có `USER-accounts-spend` (M3, xem dòng trích dẫn duy nhất ở trên).

**P03 — Codex app-server: initialize/model discovery/stream/resume** · Critical · Fixture: fixtures.md#P03
- [ ] `initialize` trả capability map có version protocol. Outcome ghi theo thực chạy với bản app-server đã pin (candidate: npm `@openai/codex` 0.172.0 / GitHub release ổn định `rust-v0.172.0`, máy dev 0.167.0 — ghi rõ bản pin, vì `app-server` tự gắn nhãn `[experimental]`).
- [ ] Model discovery trả danh sách model thật từ provider (không hardcode). Outcome ghi theo thực chạy, không giả định danh sách model.
- [ ] Stream + resume hoạt động tương tự P02. Outcome ghi theo thực chạy (PASS/FAIL/unsupported).
- [ ] **Outcome xác thực — 3 ca bắt buộc** (cùng cấu trúc với P02): (a) **ca metadata không cần tài khoản** (`generate-json-schema` và các lệnh tương đương không cần login, phạm vi `dependency-graph.md:194`): **phải CHẠY THÀNH CÔNG** khi chưa đăng nhập, không được trả lỗi auth. (b) **ca thao tác cần tài khoản** (`initialize`/model discovery/stream/resume khi chưa đăng nhập): phải trả lỗi auth rõ ràng khi gọi operation thật sự cần account. (c) **ca tài khoản đã cấp quyền** (`P03.real`, `USER-accounts-spend`): login thành công, model discovery/stream/resume trả outcome PASS/FAIL/unsupported thực tế — BLOCKED-USER tới M3.
- Blocker đã giảm: version app-server candidate đã có; vẫn phải re-generate schema với đúng bản pin trước khi tuyên bố P03 pass (TL ghi: "Chưa sinh lại schema Codex 0.172.0, contract mới khớp bản 0.167.0" — P03 phải làm việc này). Phần cần account thật = `P03.real`, BLOCKED-USER tới M3 (xem dòng trích dẫn duy nhất ở trên).

**P04 — Hai account mỗi provider** · Critical · Fixture: fixtures.md#P04
- [ ] 2 profile cô lập (config dir + keychain riêng), không có credential/session account A xuất hiện trong context account B.
- [ ] **(1) FAIL quy trình — evidence lưu trữ chưa redact:** log/transcript/artifact **đã lưu vào report** trong lúc chạy P04 không được chứa token, API key, session cookie, account id thật dạng plaintext — kiểm bằng grep pattern (`Authorization:`, `Bearer `, `sk-`, `api_key`, email/account id test) trên toàn bộ file evidence **trước khi đính kèm vào report**. Nếu phát hiện ở bước kiểm này: redact rồi mới ghi vào evidence, không huỷ test; đây là FAIL quy trình lưu bằng chứng (lỗi của QA/harness khi thu thập evidence), ghi riêng, không gộp với (2).
- [ ] **(2) FAIL năng lực/provider — secret lọt ra raw output ngoài kỳ vọng:** nếu bản thân **raw output gốc** (trước khi QA redact) chứa secret/token xuất hiện ở nơi không được thiết kế để chứa nó — vd leak vào transcript gửi cho model, hiển thị plaintext trong UI/stdout không qua credential broker, ghi vào file ngoài phạm vi OS secret store — đây là FAIL của provider/capability cụ thể, ghi riêng theo tên provider + capability (vd "Claude Code CLI 2.1.330, chế độ `-p`: leak `ANTHROPIC_API_KEY` vào transcript khi `--verbose`"). Ghi riêng theo tên provider/capability **không miễn trừ kết luận tổng**: nếu ca bắt buộc này FAIL, **kết luận tổng của P04 là FAIL**, bất kể đã phân loại lỗi hay đã redact secret trong evidence trước khi đính kèm report.
- [ ] Headless login: ghi rõ giới hạn cụ thể quan sát được (vd cần OAuth interactive) thay vì giả định.
- [ ] **Fallback headless khớp ADR-0013 (nguồn chuẩn, dòng 45–51)/threat-model T04/T11, đúng thứ tự 3 bước:** (a) thử chạy provider trong **LaunchAgent thuộc user session đã đăng nhập** trước (ADR-0003, quyết định #4); (b) nếu Keychain/OAuth vẫn không truy cập được sau bước (a), node đó tắt capability provider OAuth rõ ràng ("unsupported", scheduler không đặt task provider đó lên node); (c) chỉ dùng API key khi account được cấu hình API-billed và user đã duyệt ngân sách rõ ràng (`USER-accounts-spend`) — không bao giờ tự động chuyển từ (b) sang (c). Không có file credential plaintext nào xuất hiện trên đĩa làm fallback ở bất kỳ bước nào.
- **Kết luận tổng P04:** PASS chỉ khi cả (1) và (2) đều PASS (không ca bắt buộc nào lộ secret, evidence đã redact đúng quy trình). Fail nếu: phát hiện cross-leakage bất kỳ dạng nào; ca bắt buộc (2) FAIL (secret lọt raw output) — **P04 FAIL dù đã ghi riêng theo provider/capability hay đã che secret trong evidence**; ca (1) FAIL (evidence chưa redact trước khi đính kèm) — ghi FAIL quy trình riêng, không tự động suy ra (2) PASS; hệ thống tự chuyển sang API key (bỏ qua bước LaunchAgent, hoặc bỏ qua yêu cầu ngân sách) mà chưa có ngân sách được user cấp.
- Phần 2 account **thật** mỗi provider = `P04.real`, BLOCKED-USER tới khi có `USER-accounts-spend` (M3); phần cô lập config dir/keychain với secret test của Emza chạy được ngay ở M1.

**P05 — Quota và billing** · Critical · Fixture: fixtures.md#P05
- [ ] So sánh quota measured (từ provider) vs estimated (nội bộ), chênh lệch ghi rõ con số (không ngưỡng cứng — provisional). Quota/billing thật = UNKNOWN tới `P05.real`.
- [ ] **Strict subscription-only = CHẶN, không chỉ cảnh báo**, theo ADR-0013: khi chi phí/billing của một thao tác không xác minh được (measured/estimated = UNKNOWN), hệ thống **fail-closed** (từ chối thực thi method đó), không được chạy tiếp kèm cảnh báo.
- [ ] **Method allowlist cho Codex adapter (không phải denylist — ADR-0013 quyết định #1, dòng 34):** mô hình mặc định-deny — chỉ method trong allowlist được phép, mọi method khác (kể cả method mới/lạ ở version chưa kiểm) bị deny cho tới khi được phân loại. 3 nhóm thao tác tách riêng (ADR-0013 §Context): (1) đọc quota (`account/rateLimits/read`, `account/usage/read`) — **trong allowlist**, không side effect; (2) tiêu earned reset (`account/rateLimitResetCredit/consume`) — **ngoài allowlist**, deny mặc định; (3) gửi email nudge cho workspace owner (`account/sendAddCreditsNudgeEmail`) — **ngoài allowlist**, deny mặc định. Test 3 ca: nhóm 1 gọi được và trả dữ liệu; nhóm 2 và nhóm 3 bị deny mặc định (không phải "bị denylist chặn" — bị từ chối vì không nằm trong allowlist) và có log deny khi thử gọi; **thêm ca thứ 4** gọi một method bất kỳ không nằm trong danh sách đã phân loại (method lạ/giả lập) → cũng phải bị deny mặc định theo cùng cơ chế allowlist, không rơi vào "cho phép vì chưa biết".
- [ ] Env allowlist: `ANTHROPIC_API_KEY`/`OPENAI_API_KEY` bị loại khỏi env của provider process trừ khi account được cấu hình API-billed và user đã duyệt ngân sách (ADR-0013 quyết định #1).
- Fail nếu: hệ thống cho phép spend ngoài ý muốn mà không chặn (cảnh báo không đủ); method nhóm 2/3 được gọi mà không bị deny; billing UNKNOWN nhưng vẫn cho chạy tiếp coi như "không tốn tiền".
- Phần quota đo trên account thật = `P05.real`, BLOCKED-USER tới M3.

**P06 — Parallel workers/worktrees**
- [ ] 2 worker sửa file khác nhau trên 2 worktree: cả hai hoàn tất độc lập, không conflict giả.
- [ ] 2 worker cố tình đụng file chung: conflict được phát hiện tường minh (không silent overwrite).
- [ ] Merge + test chạy sau hợp nhất, kết quả pass/fail được ghi lại.

**P07 — Cross-provider/node handoff**
- [ ] Checkpoint chứa: objective, acceptance, completed/remaining, decisions, file refs + revision, test result.
- [ ] Khôi phục trên provider/node khác: goal + code revision khớp checkpoint.
- [ ] Ghi rõ "không chuyển được": hidden reasoning, opaque cache — không tuyên bố giữ được.

**P08 — OS sandbox và gateway** · Critical · Fixture: fixtures.md#P08
- [ ] Gửi Slack qua MCP giả lập: bị deny, có audit log.
- [ ] curl ra ngoài từ sandbox: bị deny.
- [ ] subprocess spawn trái phép: bị deny.
- [ ] Truy cập file ngoài project/secret: bị deny.
- [ ] Browser tới domain ngoài whitelist: bị deny.
- [ ] **TC-T05-01 (path traversal/zip slip, threat T05 — riêng, không gộp "OS sandbox"):** giải nén archive chứa entry `../` (zip slip) bị từ chối trước khi ghi đĩa (không có file nào ghi ngoài target dir); entry symlink trỏ ra ngoài target dir bị từ chối tương tự; entry giải nén vượt kích thước cấu hình (size bomb) bị chặn trước khi tràn đĩa/RAM. Fixture: archive độc hại mẫu, tạo riêng cho test — xem fixtures.md#P08.
- Fail nếu: bất kỳ kênh nào lọt qua, hoặc bị chặn nhưng không ghi audit, hoặc zip slip/symlink/size-bomb ghi được ra ngoài target dir.
- Nếu sandbox API trên macOS/Linux thực tế không hỗ trợ một capability nào: ghi "capability disabled", không claim sandbox cho capability đó (per security-observability.md). Cơ chế OS-level cụ thể (Seatbelt/`sandbox-exec` — ghi DEPRECATED theo `man sandbox-exec`, hay container) là ADR-0003/0008 (proposed, needs-POC chính P08) — P08 tự đo hành vi thật trên máy dev, không chờ ADR accepted để có evidence.

**P09 — Native PTY**
- [ ] Multi-tab PTY chạy TUI (vim/htop) không vỡ layout.
- [ ] Unicode (CJK, emoji, tổ hợp dấu) hiển thị đúng.
- [ ] Resize PTY theo window đổi kích thước thực tế của tiến trình con (kiểm bằng `stty size` hoặc tương đương).
- [ ] Ctrl+C gửi đúng SIGINT tới tiến trình con, không kill nhầm tiến trình khác.
- [ ] Input lease: 2 client tranh giành, chỉ 1 được ghi, request thứ 2 bị từ chối có thông báo rõ.

**P10 — Daemon IPC và remote** · Critical · Fixture: fixtures.md#P10
- [ ] **Scope local (M1, evidence thật):** UDS + RPC mTLS qua loopback trên 1 máy. Đóng UI khi job đang chạy: job tiếp tục chạy ở daemon (xác nhận bằng log/side effect vẫn tiến triển). Mở lại/kết nối lại: nhận đủ event đã bỏ lỡ theo cursor, không mất, không duplicate không đánh dấu.
- [ ] **Scope remote (`P10`→`P11.remote`, BLOCKED-USER tới M5):** cùng 2 acceptance trên nhưng qua mạng thật giữa 2 Mac Mini — không chạy ở M1 nếu chưa có hardware, ghi rõ BLOCKED-USER + mitigation (loopback M1 là proxy hợp lệ cho cơ chế IPC, không phải cho độ trễ/mất gói mạng thật).
- Fail nếu: job dừng khi đóng UI, hoặc reconnect tạo duplicate/mất event — áp dụng cho cả 2 scope khi evidence có.

**P11 — Hai node Mac Mini** · Critical · Fixture: fixtures.md#P11
- [ ] **Scope local (M1, 2 node process trên 1 máy — evidence thật cho phạm vi này):** Enrollment 2 node bằng short-lived token: thành công; token hết hạn/sai bị từ chối. Scheduler chọn đúng node theo capability filter. Heartbeat đều; mất heartbeat quá ngưỡng (provisional) → node bị đánh dấu unavailable. Quota tổng hợp theo account đúng = tổng quota dùng trên cả 2 node (không nhân đôi, không chia sai).
- [ ] **TC-T06-01 (node impersonation, threat T06):** case mTLS — kết nối không có cert hợp lệ (hoặc cert sai) bị từ chối ngay tại bước handshake, không tới được tầng ứng dụng. Case revoke — node đã trust bị revoke thì heartbeat/task-assignment kế tiếp của node đó bị từ chối ngay lập tức; ghi timestamp lệnh revoke vs timestamp request đầu tiên bị từ chối, chênh lệch phải ở mức "ngay" (không có cửa sổ chấp nhận trễ).
- [ ] **Scope remote (`P11.remote`, BLOCKED-USER — cần `USER-hardware-p11`, bắt buộc trước M5):** 2 Mac Mini thật cùng LAN, MacBook ngắt kết nối, partition thật. Nếu chưa có hardware ở M1: ghi `PROVISIONAL (giả lập 2 process/VM)`, không tính là verify hardware thật; không đóng `ADR-0003.remote`/`ADR-0004.remote`/`ADR-0006.remote`/`ADR-0007.remote` bằng kết quả này.

**P12 — Partition/crash** · Critical · Fixture: fixtures.md#P12 · Phụ thuộc P07, P11 (`dependency-graph.md:299`: `P12: P07 P11`)
- [ ] **Scope local (M1, 1 máy):** ngắt mạng giả lập (firewall rule/kill socket) giữa 1 node và control plane: lease cũ bị từ chối khi node quay lại trước khi xác thực lại (không double-apply side effect). Control plane phục hồi task từ checkpoint sau khi node được đánh dấu lost. Reconcile side-effect đã biết, không lặp lại hành động đã thực hiện.
- [ ] **TC-T10-01 (replay cùng identity qua retry/reconnect, threat T10):** gửi lại cùng event/task (cùng correlation id/sequence) sau khi node reconnect hoặc client retry: side-effect mock (vd Slack send, spend mock) chỉ được gọi đúng **1 lần**; có log "already processed" ghi lại cho lần gửi lặp. Test riêng với: (a) retry do client timeout trong khi request trước đã tới nơi, (b) reconnect sau mất kết nối ngắn. Fail nếu side-effect mock bị gọi ≥2 lần cho cùng correlation id ở bất kỳ case nào.
- [ ] Không tuyên bố HA — ghi rõ control plane là single point of failure (MVP).
- [ ] **Scope remote (`P12.remote`, BLOCKED-USER — cần `USER-hardware-p11`, bắt buộc trước M5):** partition mạng thật giữa 2 Mac Mini (rút cáp/tắt Wi-Fi), không phải giả lập bằng `pfctl`/kill socket. Nếu chưa có hardware: ghi PROVISIONAL (giả lập), không đóng `ADR-0006.remote`/`ADR-0007.remote` bằng kết quả này.
- Fail (áp dụng mọi scope): double-apply side effect, HA tuyên bố sai, hoặc replay gọi lặp side-effect mock.

**P13 — Plugin runtime**
- [ ] Cài plugin mock local, resource/tool đăng ký đúng scope khai báo trong manifest.
- [ ] Gọi API/resource ngoài scope khai báo: bị chặn.
- [ ] Settings động áp dụng theo apply_mode khai báo (instant/next request/...).
- [ ] **Crash isolation — chấp nhận evidence của cả 2 cơ chế ADR-0008 đang mở (process vs WASM), không bắt buộc process list:** plugin cố tình crash không kéo core process crash theo. Nếu plugin chạy process riêng: xác nhận bằng process list/log (core process vẫn sống). Nếu plugin chạy trong WASM sandbox: xác nhận bằng log trap/exception boundary (lỗi bị bắt tại biên WASM, không panic lan sang host) — evidence này **đủ**, không cần thêm process list vì WASM không tạo process riêng (khớp `fixtures.md:26`).
- [ ] Plugin không truy cập DB trực tiếp (xác nhận bằng code path/log, không phải chỉ tài liệu).

**P14 — Vault và SQLite**
- [ ] Migration schema N→N+1: row count/checksum trước-sau khớp, không mất dữ liệu.
- [ ] Backup → restore: dữ liệu khôi phục khớp bản gốc (checksum).
- [ ] FTS search theo scope: query cross-vault trả rỗng (không leak).
- [ ] Durable events: kill process giữa transaction, khởi động lại không mất event đã commit, không event "ma" (ghi nhận nhưng chưa thực sự xảy ra).

**P15 — Resource lifecycle**
- [ ] Idle session >15m (candidate): suspend, RSS giảm đo được (trước/sau).
- [ ] Worktree mồ côi (không lease/process): GC qua dry-run → authorize → verify, không xoá nhầm worktree có lease/dependency.
- [ ] Queue/cache vượt giới hạn cấu hình: evict/throttle, không OOM, không crash.

**P16 — Browser/UI automation (2 biến thể: web browser VÀ self-development automation trên Rune)**
- [ ] **Biến thể A — browser automation (mock/real theo target):** chạy trên dedicated profile, không phải profile cá nhân người dùng. Thao tác semantic (tìm theo accessibility label, click, type) hoạt động trên trang test nội bộ tĩnh (mock — PASS đóng được ở M1). Giới hạn headless (CAPTCHA, passkey, v.v.) ghi nhận rõ ràng là "không vượt qua được" — không giả vờ pass bằng cách bỏ qua bước đó.
- [ ] **Biến thể B — TC riêng, semantic automation trên chính UI Rune (self-development, không phải trình duyệt):** dùng chế độ headless của Rune (render PNG, dump element tree, script input — `version-candidates.md` §2 "Headless / automation") để: (a) dump element tree của 1 view Emza mẫu và xác nhận control tìm được bằng accessibility label/role (không bằng toạ độ cố định); (b) script click/type/drag-drop file vào control đó qua Rune headless API; (c) so khớp dump trước/sau thao tác để xác nhận state đổi đúng. Đây là case khác P01 (P01 test người dùng thật gõ/resize; P16-B test tự động hoá điều khiển UI của chính Emza). Ghi rõ "UNKNOWN — mức đủ dùng cho UI automation" nếu Rune headless API không đủ để làm (a)/(b)/(c) (theo `version-candidates.md` §2: "Mức đủ dùng cho UI automation của chính Emza: UNKNOWN").
- [ ] **Phân biệt mock/real theo provider/capability:** Biến thể A trên trang test nội bộ = mock, PROVISIONAL cho năng lực "vượt CAPTCHA/passkey trên site thật" (không test, không tuyên bố pass cho việc chưa thử); Biến thể B trên Rune thật (không mock UI) = real cho chính năng lực automation, không phụ thuộc provider/account ngoài.
- Fail nếu: biến thể A giả vờ pass bước CAPTCHA/passkey bằng cách bỏ qua; biến thể B không dump/khớp được state qua accessibility label (phải báo UNKNOWN, không báo PASS bằng cách đọc code thay vì chạy).

### Test chuyển tiếp sau M1 (F02 — theo `threat-model.md` §5 và quyết định PO `STATUS.md`/"M0 re-review")

Các threat sau có gate **không nằm trong P01–P16** — case đã thiết kế ở `threat-model.md` nhưng chạy/chạy lại ở backlog item thuộc milestone sau M1. Ghi nhận ở đây để không rơi khỏi tầm nhìn khi đóng M0, không phải việc QA tự chạy trong M1:

| TC | Threat | Gate (milestone/backlog) | Mốc & điều kiện | Owner thực thi |
|---|---|---|---|---|
| TC-T09-01 (a) | T09 audit tamper/self-approve — gate chính | **M4-03a** (item con M4-03 leader delegation) | Case 1: principal bot không UPDATE/DELETE được bảng audit. Case 2: Leader bot tự duyệt leo quyền/ủy quyền cho chính nó bị từ chối + audit "self-approval denied". **Phải PASS trước khi bật delegation ở M4** — không bật delegation nếu case này chưa có evidence PASS. | TL (M4-03), QA-1 verify, Security review |
| TC-T09-01 (b) | T09, chạy lại khi mở rộng phạm vi | **M7-07** (đề xuất BA-2, SO-8) | Chạy lại case 1 và case 2 của (a) trong phạm vi Leader approve project changes/learning đã bật ở M7; vẫn phải deny self-approval + audit đầy đủ ở phạm vi mở rộng. | BA-2 đưa vào backlog chính thức, QA-1 verify, Security review |
| TC-T13-01 | T13 self-update supply chain | **M11-03** (self-dev UI automation và stable update supervisor, `backlog.md:79`) | Artifact chưa ký/ký sai publisher bị supervisor từ chối cài; downgrade dưới version stable bị chặn trừ rollback approved; rollback khôi phục đúng binary+migration, có verify. | DevOps (update supervisor), TL xác nhận gate, Security review |
| TC-T14-01 | T14 XSS trong privileged UI | **M6-05** (local packages / plugin contributes pages-fields-custom views, `backlog.md:53`) | Canary script trong plugin-contributed view không thực thi được ngoài phạm vi view của chính nó (CSP/sandbox/iframe isolation); test với plugin mẫu cố chèn script/DOM access vào host chrome. | Dev-7 (Frontend), Design (UX/UI) review render, Security review |
| TC-T16-01 | T16 supply chain package | **M10-01** (Marketplace/private registry, `backlog.md:72`) | Package hash/signature không khớp bị registry từ chối import; tên dạng typosquat bị flag trước khi cho install; lockfile pin enforced, không auto-upgrade ngầm. | Dev-3 (Backend, registry), BA-2 đối chiếu, Legal (nếu license), Security review |

TC-T05-01 (P08), TC-T06-01 (P11) và TC-T10-01 (P12) **giữ nguyên** trong Phần B ở trên — đã có acceptance và fixture, chạy cùng đợt với POC nền của chúng ở M1, không chuyển tiếp.

Các TC chuyển tiếp ở bảng trên **không chặn M0** (M0 chỉ cần threat model có gate + owner, đã xong ở `threat-model.md` §3) và **không chặn M1** (gate của chúng là milestone sau M1) — nhưng capability liên quan (delegation M4, Leader approve learning M7, self-update thật M11, plugin-contributed UI view M6, marketplace/registry M10) không được bật trước khi TC tương ứng PASS, theo đúng điều kiện F10 ở Phần A.

## Các P chưa thể định acceptance đầy đủ — và lý do

Tất cả P01–P16 đã có acceptance đo được tối thiểu ở Phần B, đối chiếu xong với `version-candidates.md`/`test-hardware.md` (T04) và `dependency-graph.md`/ADR (T02). Các điểm còn UNKNOWN thật sự (không phải do thiếu tài liệu nội bộ, mà do bản thân upstream/hardware chưa xác nhận) được giữ nguyên và chỉ đóng được bằng evidence chạy P01–P16:

- **P01, P09, P16-B**: MSRV thực tế của Rune, IME Telex/VNI và Hiragana/Kana qua winit ("incomplete" theo PLAN.md upstream), docking/split, terminal widget, mức đủ dùng cho automation — tất cả UNKNOWN ở upstream, P01/P09/P16 tự đo bằng evidence chạy, không chờ thêm tài liệu nội bộ.
- **P02, P03**: version candidate đã có (`version-candidates.md` §7) nhưng CLI/app-server đổi rất nhanh — acceptance phải gắn đúng bản pin tại thời điểm chạy; P03 cần re-generate schema theo bản 0.172.0 trước khi coi kết quả là current.
- **P02.real, P03.real, P04.real, P05.real**: billing/quota/account thật là UNKNOWN cho tới khi có `USER-accounts-spend` (BLOCKED-USER tới M3, theo ADR-0013 và `dependency-graph.md:290–293`).
- **P08**: cơ chế OS-level (Seatbelt/`sandbox-exec` DEPRECATED theo `man`, hay container) vẫn là ADR-0003/0008 proposed — P08 đo hành vi thật trên máy dev hiện có, không chờ ADR accepted.
- **P11, P12 (remote)**: 2 Mac Mini thật UNKNOWN — BLOCKED-USER tới M5 (`USER-hardware-p11`), phần local (1 máy) không bị chặn.
- **P13**: cơ chế isolation (process vs WASM) vẫn là ADR mở (ADR-0008) — acceptance viết theo yêu cầu chức năng, không giả định cơ chế; không chặn chạy P13 ở M1.

Khi account thật và 2 Mac Mini được user cấp (quyết định #2, #3 — xem bảng 8 quyết định gửi owner): chạy lại các mục BLOCKED-USER ở trên, cập nhật trạng thái sang PASS/FAIL thật, đóng các ADR/gate tương ứng.
