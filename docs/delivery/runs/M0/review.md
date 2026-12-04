# M0-T07 — Review độc lập kiến trúc Emza

**Verdict M0 exit gate: FAIL — M0 chưa đủ điều kiện đóng.** T01–T06 đã nộp đủ file. Graph khai báo qua kiểm tra cấu trúc, cả 16 POC đều có fixture và thứ tự chạy tuần tự hợp lệ. Cần giải quyết ba nhóm chặn: đường găng và chính sách chạy POC, coverage kiểm chứng threat, và truy vết engineering gate. PO tổng hợp vào STATUS sau T07.

Reviewer: QA-2 · 2026-12-01 (giờ Việt Nam). Scope: tài liệu M0, graph khai báo và quét mẫu credential trong cây dự án. Tiêu chí: [M0 plan, exit gate và DoD](plan.md#exit-gate-từ-milestonesmd), [break-task](break-task.md), [engineering review checklist](../../../engineering/review-checklist.md). Build, CI workspace, `cargo deny` và P01–P16 đều **NOT RUN**. M0 là review tài liệu, workspace/CI thuộc M2 và thực thi POC thuộc M1.

## Verdict theo deliverable

| Task và deliverable | Verdict | Evidence và finding | Severity · Owner sửa |
|---|---|---|---|
| T01 · `audit-requirements.md` | PASS | Dòng 15–35 đối chiếu đúng tập R01–R17 trong `requirements.md:3–19`; dòng 39–98 có 13 conflict/gap, severity, đề xuất và 9 câu hỏi mở. CG-01 là trạng thái lúc audit; T02 đã có evidence upstream cục bộ/tài liệu, còn hoạt động thật để M1 xác minh. CG-12 chuyển sang F04. | — |
| T02 · 15 ADR + `decisions.md` | PASS có điều kiện | Index `decisions.md:14–28` trỏ đúng 15 file, đủ status, owner và mục POC hoặc lý do không cần POC. ADR-0001/0002 có evidence upstream kèm ngày. ADR-0002/0013 gộp thao tác email với thao tác tiêu credit; ADR-0006/0007 kéo phần remote về M4. | High (F01, F05) · TL |
| T02 · `dependency-graph.md` | PASS có điều kiện | Khối crate/rule `82–157` và graph delivery `224–283`; kiểm tra độc lập exit 0, hai đối chứng đều exit 1. Quan hệ chặn M1/M2/M4 khi thiếu thiết bị hoặc tài khoản còn lệch cách diễn giải trong skeleton và bảng chạy QA. | High (F01, F03) · TL, QA-1 |
| T02 · `architecture-skeleton.md` | PASS có điều kiện | Dòng 13–81 có target tree, lịch tạo và allowlist; 83–128 có naming/data/protocol và ADR cho xung đột; 130–138 có nguồn upstream/ngày/UNKNOWN. Dòng 127 chưa phản ánh đường phụ thuộc thật trong graph. | High (F01) · TL |
| T03 · `threat-model.md` | FAIL | Dòng 5–44 mô tả assets, trust boundary và luồng dữ liệu; dòng 50–66 bao phủ 17 threat với mitigation và trạng thái UNKNOWN. Acceptance T03 yêu cầu mỗi threat có POC/test kiểm chứng. Còn gap hoặc map một phần; fallback headless ở dòng 73 không khớp ADR-0013 dòng 33. | Critical (F02), High (F05) · Security, QA-1, TL |
| T04 · `version-candidates.md` | PASS có điều kiện | Dòng 3–85 có ngày, nguồn, license/maturity và UNKNOWN trên đa số mục. Dòng 70 gom bốn crate nhưng chỉ dẫn một repo; dòng 25 biến toolchain upstream thành ngưỡng tối thiểu dù MSRV UNKNOWN. Dòng 51 ghi tuổi release lệch với ngày kiểm. | Medium (F06) · DevOps |
| T04 · `test-hardware.md` | PASS có điều kiện | Dòng 24–39 có đủ 16 POC, ghi rõ chưa xác nhận Mac Mini và tài khoản; dòng 45–48 có UNKNOWN cho OS/runner. Dòng 49 gán quyết định deploy của pm-cookpit vào Emza. | High (F07) · DevOps |
| T05 · `fixtures.md`, `test-checklist.md` | FAIL | Đủ 16 fixture/acceptance cơ sở, có môi trường và format evidence (`fixtures.md:6–29`, `test-checklist.md:18–43`). Đủ 9 POC critical. Cột dependency lệch graph, tài liệu còn ghi thiếu T02/T04, và một số acceptance không đủ bao phủ POC gốc hoặc điều kiện an toàn. | High (F02–F05) · QA-1, TL, Security |
| T06 · `engineering-backlog-map.md` | FAIL | Có bảng cho các standard và 12 hàng DoD (`10–200`), 5 item đề xuất (`206–210`). Acceptance yêu cầu mỗi MUST có ít nhất một backlog item/milestone kiểm chứng. Một số hàng mới dừng ở tài liệu/quy tắc khác hoặc chưa có mapping; tổng đếm không khớp. | Medium (F08) · BA-2, TL, PO |
| T07 · `review.md` + `STATUS.md` | PASS có điều kiện | Review độc lập, verdict, finding/owner và bằng chứng chạy ở tài liệu này. `STATUS.md:2–8,20–27` vẫn để M0 NOT STARTED và ghi T07 chưa thực hiện; PO tổng hợp theo phân công. | Medium (F09) · PO |

## Finding phải xử lý trước khi đóng M0

| ID | Severity · Owner sửa | Evidence, ảnh hưởng và điều kiện đóng |
|---|---|---|
| F01 | High · TL + PO, QA-1 đối chiếu | `dependency-graph.md:180–183,225–244,246–270`: graph coi blocker kèm mitigation được chấp nhận là một kết quả; cạnh USER vẫn là cạnh cứng cho P02/P03/P11. P11/P12 đi qua M1 tới M2 và qua ADR-0006/0007 tới M4, trong khi `architecture-skeleton.md:127` và báo cáo PO mô tả phần remote chỉ chặn M5. Ghi rõ điều kiện nào đủ cho M1 và từng gate sau: mock/provisional, blocker + mitigation được chấp nhận, hay evidence thật. Tách gate local và remote trong graph/ADR/checklist theo điều kiện đó. M5 vẫn yêu cầu hai Mac Mini thật theo `milestones.md:45–48`. |
| F02 | Critical · Security + QA-1, TL xác nhận gate | `threat-model.md:54,58–65,72–89`: T09/T13 (Critical) chưa có test/gate cụ thể. T10 có coverage một phần ở P12 (`test-checklist.md:118–121`), còn thiếu kiểm replay cùng định danh qua retry/reconnect. T14/T16 chưa có acceptance cụ thể; `test-strategy.md:2` mới nêu malicious package nói chung. T05 (path/archive) mới map chung P08 và chưa có case cho path/archive; T06 (node impersonation) mới có kiểm enrollment token, còn mTLS/revoke chưa có acceptance ở P11. Gắn từng threat với test/POC hoặc backlog/gate, owner, điều kiện pass/fail và evidence dự kiến. Có thể gắn self-update vào M11-03 và package vào M6-05/M10-01, với điều kiện kiểm chứng trước khi bật capability. T09 cần gate tại milestone đầu tiên cho bot duyệt/điều chỉnh quyền; M7-07 đề xuất chỉ hữu ích nếu còn chặn sớm ở milestone có capability. Giữ UNKNOWN tới khi có evidence. |
| F03 | High · QA-1 + TL | `test-checklist.md:3–14,24–45,63,147–156` và `fixtures.md:4,14–29,31–37` còn trạng thái chờ file đã nộp. Thứ tự tuần tự hiện tại hợp lệ; cột dependency lệch trực tiếp ở 10 POC (bảng bên dưới). Cập nhật theo khối graph machine-readable, phân biệt cạnh cứng/cạnh mềm và wave có điều kiện; thay trạng thái hết hạn bằng candidate đã có, bản pin M1/khả năng thực tế còn UNKNOWN. |
| F04 | High · QA-1 + TL + Security | `poc/plan.md:6–10,15,21–23` so với `test-checklist.md:49–79,107–109,142–145`: P01 thiếu ghi nhận multiwindow; P02/P03 cần outcome auth/protocol theo bản thực chạy; P04 cần evidence redaction trong các bề mặt log/transcript/artifact; P10 cần ghi rõ scope local/remote; P16 thiếu ca semantic automation riêng trên Rune. P05 dòng 79 có thể hiểu cảnh báo là đủ, trong khi strict yêu cầu chặn khi chi phí UNKNOWN. Bổ sung acceptance và evidence, phân biệt mock/real và trạng thái pass/partial/unavailable theo provider/capability (audit CG-12). `fixtures.md:21` cần fixture browser cho P08 và môi trường kiểm soát; `fixtures.md:26` cần tiêu chí isolation dùng được với cả variant đang proposed. |
| F05 | High · Security + TL, QA-1/DevOps đồng bộ | `threat-model.md:73` gợi ý headless chỉ dùng API key, còn `ADR-0013:25–38` xử lý theo LaunchAgent → disable provider OAuth → API key chỉ khi được cấp ngân sách. `test-hardware.md:28` và P05 phải ghi cùng điều kiện. `ADR-0002:42–43`, `ADR-0013:25` và skeleton dòng 135 cần phân biệt đọc quota, tiêu một earned reset và gửi email tới workspace owner; upstream không chứng minh hai thao tác sau cùng gây tính tiền. Giữ deny mặc định cho thao tác có side effect, xác nhận contract theo phiên bản ở P03/P05 và giữ quota/zero spend thực tế là UNKNOWN. [Codex App Server](https://learn.chatgpt.com/docs/app-server#9-notify-a-workspace-owner-about-a-limit) |
| F06 | Medium · DevOps | `version-candidates.md:25,51,70,76–83`: dùng cụm “toolchain upstream tại commit” cho 1.99.1, để MSRV/compatibility thực tế UNKNOWN; đồng bộ `test-hardware.md:24` và skeleton dòng 34. Bổ sung link phiên bản/license riêng cho nhóm bốn crate, chuẩn hóa UNKNOWN cho license chưa kiểm, và chỉnh tuổi release của portable-pty (2025-02 đến 2026-12 là khoảng 22 tháng). Ghi nguồn/phiên bản chính xác cho dữ kiện lấy từ package registry; `man sandbox-exec` là evidence local theo OS. [Toolchain Rune tại commit đã ghi](https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/rust-toolchain.toml) |
| F07 | High · DevOps + TL | `test-hardware.md:49` ghi Docker Compose web/worker/Caddy/PostgreSQL là quyết định deploy đã chốt. Quyết định được viện dẫn thuộc pm-cookpit; phần SQLite/PostgreSQL của Emza đang proposed tại ADR-0005. Bỏ gán chéo; ghi trạng thái đúng của Emza và liên kết ADR. |
| F08 | Medium · BA-2 + TL + PO | `engineering-backlog-map.md:30–31,49–55,118–122,134,149,164–170,206–226`: đếm hàng có nhãn cho kết quả **139 MUST + 1 SHOULD**, có **11** hàng ghi “KHÔNG CÓ — đề xuất mới” (phần tổng kết ghi 140 MUST, 10 gap). UI-12 chỉ trỏ RV-9, PC-8 chỉ trỏ SO-9; cần chỉ rõ gate/backlog cuối cùng. Chuẩn hóa đếm, gắn các mục hở vào gate/ID đề xuất và ghi tình trạng đề xuất; không cần sửa backlog gốc ở T06. Đối chiếu năm item bên dưới. |
| F09 | Medium · PO | `STATUS.md:2–8,20–27` và `plan.md:19–23`. Cập nhật verdict M0, link T07, các blocker có owner và evidence graph/credential. Reviewer chỉ tạo `review.md`; PO tổng hợp trạng thái. |

### Đối chiếu thứ tự chạy QA và graph

Đã đối chiếu cột POC trong `test-checklist.md:26–43` với `deps delivery` ở `dependency-graph.md:225–244`. Thứ tự tuần tự `P01 P14 P08 P10 P09 P02 P03 P04 P05 P06 P07 P11 P12 P13 P15 P16` tôn trọng mọi cạnh POC trực tiếp. Nếu chạy song song theo đợt, dùng các cạnh cứng và điều kiện hardware/account đã thống nhất trong F01/F03.

| POC | Cạnh chỉ có ở checklist | Cạnh POC chỉ có ở graph |
|---|---|---|
| P02, P03 | P10 | — |
| P06 | P09 | — |
| P07 | — | P06 |
| P09 | P08 | — |
| P10 | P08 | — |
| P12 | — | P07 |
| P13 | P10 | — |
| P15 | — | P09, P10 |
| P16 | — | P08 |

### Đối chiếu 5 đề xuất của BA-2 với ADR-0014

| Đề xuất | Kết quả đối chiếu |
|---|---|
| M1-07 · pin toolchain | Khớp engineering gate M1 (`milestones.md:113`) và `decisions.md:7`. Tách pin/ghi evidence POC ở M1 khỏi lockfile workspace và `cargo deny` CI ở M2 theo skeleton dòng 34–35 và `testing-ci.md:4–15`. Rune git rev thuộc manifest, Rust toolchain thuộc `rust-toolchain.toml`. |
| M2-10 · xtask/allowlist | Trùng phạm vi ADR-0014 dòng 19–28, nơi đã giao xtask cho M2-01. Nếu tách item con, giữ yêu cầu có xtask trước crate thứ ba và tách rule được review khỏi dữ liệu quan sát từ `cargo metadata`. |
| M2-11 · CI | Khớp baseline workspace lint/CI, dùng kết quả M2-10 cho architecture gate. Gắn với M2-01 hoặc item con rõ ownership để CI và xtask có một mốc bàn giao, giữ đủ gate theo `testing-ci.md`. |
| M3-07 · localization/IME | Scope riêng, khớp UI-8. P01 kiểm năng lực IME của Rune, M3 kiểm UI Emza và resource key. |
| M7-07 · audit trail | Scope riêng, khớp SO-8 và bổ sung coverage T09. Xác định gate kiểm anti-self-approval ngay ở milestone đầu tiên bật quyền tương ứng (F02). |

## Quyết định thuộc owner

Đã gộp audit Q1–Q4 (`audit-requirements.md:57–73`), hardware §4, index ADR và tổng hợp T02. Mặc định dưới đây là phương án ghi nhận cho planning, không phải phê duyệt chi tiêu, cấp quyền hay thay đổi scope.

| Quyết định | Mặc định khi chưa duyệt · ảnh hưởng |
|---|---|
| Chấp nhận rủi ro Rune pre-release, giới hạn UI hoặc đổi stack nếu P01 fail (ADR-0001) | Giữ Rust/Rune, ghi ADR và chờ duyệt trước khi đổi stack. Danh tính Rune đã được xác nhận, IME/docking/multiwindow thực tế còn UNKNOWN. |
| Cho phép dùng tài khoản test riêng Claude/Codex và mức chi tối đa cho P02–P05 (ADR-0013) | Chỉ dùng mock và ghi trạng thái thực tế là chưa kiểm trên provider. |
| Cấp/mua/thuê hai Mac Mini hoặc duyệt phương án thay thế cho P11/P12 | Hoãn phần cần máy thật; nếu dùng mô phỏng thì PROVISIONAL. Ghi blocker cho P11/P12 ở M1; M5 vẫn cần evidence hai máy thật theo gate hiện tại. |
| Chính sách subscription strict và quyền phát sinh phí vượt quota (ADR-0013) | Fail-closed khi chưa xác định chi phí; deny tiêu credit và deny thao tác gửi email mặc định. Mọi ngoại lệ có chi phí cần phê duyệt riêng. |
| Mã hóa DB tầng ứng dụng ngay trong MVP (ADR-0010) | FileVault + Keychain cho secret trên macOS; nếu chọn mã hóa DB ở tầng ứng dụng, cập nhật scope P14 và gate M2. |
| Thêm web runtime vào MVP hoặc đổi phạm vi sau MVP (ADR-0009) | Giữ viewer native trong MVP, xét lại ở M9. |
| Bật pooling tài khoản sau review pháp lý (ADR-0013) | Tắt pooling; pháp chế kiểm điều khoản trước khi đưa đề xuất cấp quyền. |
| Tổ chức/remote Git cho M2 | Chưa có mặc định được giao. `git status --short` tại thư mục Emza trả exit 128, thư mục chưa là Git repo. |
| Chi phí runner macOS hoặc ngân sách cloud giai đoạn sau (`test-hardware.md:48,58`, `ADR-0013:27`) | Không tạo tài nguyên tính phí khi chưa được duyệt. Nếu dùng lại thiết bị/runner sẵn có thì ghi rõ khả năng và chi phí thực tế. |

## Evidence chạy độc lập

Môi trường ghi nhận: Darwin 27.0.0 arm64, Python 3.12.10, ripgrep 15.2.0. Đã mở đối chiếu upstream ngày 2026-12-01 theo phiên review. README Rune xác nhận pre-release và workspace patch cùng rev, file ở commit ghi Rust 1.99.1. Claude Code docs xác nhận stream headless và hành vi khởi tạo ở cấp tài liệu; Codex docs xác nhận nhóm account/rate limits và side effect của từng method. Kiểm tra upstream theo mẫu, chưa tái xác minh toàn bộ phiên bản/license, chưa chạy CLI với tài khoản và chưa chứng minh enforcement. [Rune upstream](https://github.com/anomalyco/rune) · [Rune toolchain](https://github.com/anomalyco/rune/blob/71add23e500d76f4fc62802b5b8203ed111c6c03/rust-toolchain.toml) · [Claude Code headless](https://code.claude.com/docs/en/headless) · [Codex App Server](https://learn.chatgpt.com/docs/app-server)

### Graph

Chạy script nguyên văn từ block Python §3 dẫn đến evidence §4 của `dependency-graph.md`, từ root Emza.

```sh
python3 -I -c "$(sed -n '/^```python check-graph/,/^```$/p' docs/architecture/dependency-graph.md | sed '1d;$d')" docs/architecture/dependency-graph.md
```

| Lượt | Exit code | Kết quả |
|---|---:|---|
| Lệnh nguyên văn trên | 0 | `RESULT: PASS`. Crate 30 node, 89 cạnh, 13 rule cấm, max depth 3; delivery 55 node, 140 cạnh. Không cycle, không cạnh bị cấm theo rule khai báo. |
| Cùng lệnh + `--inject-crate desktop:runtime` | 1 | `FORBIDDEN desktop -> runtime` như kỳ vọng. |
| Cùng lệnh + `--inject-delivery P08:P02` | 1 | Báo cycle P02/P08 và thứ tự QA sai như kỳ vọng. |

Các đợt script in ra: **1** P01 P08 P10 P14 · **2** P02 P03 P09 P11 P13 · **3** P04 P06 P15 P16 · **4** P05 P07 · **5** P12. Script kiểm graph nội bộ khai báo và cú pháp/đích của rule external. Cargo graph, license và enforcement external để kiểm ở M2. Đã đối chiếu thêm thứ tự trích trực tiếp từ checklist vì script dùng một danh sách hardcode.

### Credential

Tại root Emza, quét file text, gồm file ẩn/ignore ngoài metadata Git và .DS_Store. Trước khi tạo review có 64 file thuộc phạm vi. Mẫu gồm private-key header, cloud/provider token, Bearer/JWT, gán secret/password có dấu nháy và URL nhúng credential. Lệnh che mọi chuỗi khớp trước khi in.

```sh
rg --hidden --no-ignore -n -o --replace '[ĐÃ ẨN]' --glob '!.git/**' --glob '!**/.git/**' --glob '!**/.DS_Store' -e '-----BEGIN ([A-Z0-9]+ )*PRIVATE KEY-----' -e '\b(AKIA|ASIA)[A-Z0-9]{16}\b' -e '\b(gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-(proj-|ant-)?[A-Za-z0-9_-]{20,}|xox[baprs]-[A-Za-z0-9-]{10,}|AIza[A-Za-z0-9_-]{35}|glpat-[A-Za-z0-9_-]{20,}|(sk|rk)_live_[A-Za-z0-9]{12,})\b' -e '(?i)\b(bearer +[A-Za-z0-9._~+/=-]{20,}|(api[_-]?key|access[_-]?token|refresh[_-]?token|client[_-]?secret|password|passwd|secret)[\x22\x27]? *[:=] *[\x22\x27][^\x22\x27\r\n]{8,}[\x22\x27])' -e '\beyJ[A-Za-z0-9_-]{8,}\.eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b' -e '(?i)\b(postgres(ql)?|mysql|redis|mongodb(\+srv)?|https?)://[^/[:space:]@:]+:[^/[:space:]@]+@' .
```

**Exit 1, 0 dòng khớp, không có lỗi đọc được báo.** Không phát hiện credential theo mẫu trong phạm vi quét. Secret không theo mẫu và dữ liệu ngoài cây dự án nằm ngoài kết luận.

## Điều kiện đánh giá lại

1. **Quyết định critical có owner và POC** — Đã hiện diện trong index; F01, F05, F07 cần đồng bộ cách hiểu gate và quyết định đang proposed.
2. **POC P01–P16 có acceptance, fixture, hardware, thứ tự đã review** — FAIL ở F02–F05; cần sửa thiết kế kiểm chứng, có thể giữ UNKNOWN cho các kết quả M1.
3. **Engineering gate** — Target tree/allowlist/convention và ADR xung đột đã có; F08 cần hoàn tất traceability. F06 hoàn thiện bằng chứng candidate.
4. **DoD tổng hợp** — Review độc lập có evidence trong file này; PO cập nhật STATUS (F09) và yêu cầu review lại các mục đã sửa trước khi đóng M0.

## Re-review — 2026-12-01

**Verdict M0 exit gate: FAIL.** Gate tài nguyên đã được tách đúng trong graph và bảng chạy QA khớp 16/16 POC cơ sở. Gate kiểm T09 vẫn chưa có mốc thống nhất. Checklist còn thiếu hoặc mâu thuẫn ở một số điều kiện pass/fail cần dùng trong M1.

Reviewer: QA-2. Phạm vi: F01–F08 trên bản rework, đối chiếu chéo với DoD và chạy lại kiểm tra tĩnh. Bảng và verdict đầu file là lịch sử lần review đầu.

| Finding | Trạng thái | Bằng chứng và điều kiện đóng | Severity · Owner |
|---|---|---|---|
| F01 | Đã đóng phần gate tài nguyên | `dependency-graph.md:179–214,289–324`, `architecture-skeleton.md:127`, ADR-0006/0007 dòng 7–9 và `STATUS.md:32–35` thống nhất: M1/M2 chấp nhận nhánh thiếu tài nguyên ở trạng thái BLOCKED-USER + mitigation. Account thật là cạnh cứng từ M3, hai Mac Mini thật từ M5. ADR-0006 local cần thêm evidence provider thật đã qua gate M3; ADR-0007 local dùng một máy; cả hai nhánh remote ở M5. Script và đối chứng xác nhận quan hệ cứng/mềm. Xem F10 về các điều kiện ngoài gate tài nguyên. | High · TL, PO |
| F02 | Còn mở | `threat-model.md:52–68` có đủ 17 threat với owner, gate, pass/fail, evidence dự kiến và UNKNOWN; T13/T14/T16 khớp các ID M11-03/M6-05/M10-01 trong `backlog.md:79,53,72`. TC-T05/T06/T10 đã có trong cả checklist và fixtures. T09 vẫn có hai hướng gate khác nhau: threat model dòng 60, 89 chỉ dùng M7-07 và khẳng định không cần gate sớm hơn, trong khi map dòng 149, 212 tách audit ở M7 và nêu M4 là ứng viên trước đó. `vault-learning.md:4` mô tả quyền Leader mà không gán milestone; `milestones.md:37–40,61–64` phân biệt delegation M4 với learning M7, chưa xác nhận milestone nào bật endpoint phê duyệt tương ứng. Cần thống nhất gate chặn trước lần đầu bật quyền, owner và backlog ID cho cả hai phần TC-T09-01. Checklist cũng thiếu mục chuyển tiếp bốn ca sau M1 (TC-T09/T13/T14/T16) theo phân công rework; ba ca còn lại cần giữ nguyên. | Critical · Security, TL, BA-2, PO; QA-1 cập nhật checklist |
| F03 | Còn mở | `test-checklist.md:28–45` khớp 16/16 tập cạnh trực tiếp và 16/16 đợt trong `dependency-graph.md:268–288`; thứ tự tuyến tính hợp lệ. Không còn hai chuỗi báo thiếu T02/T04 ở cặp hồ sơ QA. Tuy nhiên `test-checklist.md:128` chỉ nêu P11 cho P12, thiếu P07; dòng 165 có node `P14.real-account` ngoài graph và bỏ sót `P02.real`; dòng 59 và `fixtures.md:14` diễn đạt rev của Rune như bản đã chọn, mâu thuẫn với bản pin UNKNOWN ở `fixtures.md:4`. Dùng đúng node và mô tả rev là candidate. Dẫn một nguồn rõ cho toàn bộ cạnh trực tiếp của các nhánh .real/.remote, gồm quan hệ `P12.remote → P12 + P11.remote`. | High · QA-1, TL |
| F04 | Còn mở | P01 multiwindow có evidence trước/sau (checklist dòng 56), P05 fail-closed khi chi phí UNKNOWN (85–89), P10 tách local/remote (118–121), P16 có ca Rune riêng (153–157) và fixtures có browser kiểm soát cùng tiêu chí process/WASM (21, 26, 29). Còn thiếu outcome auth pass/fail cho P02/P03 theo bản pin: dòng 61–73 nêu protocol và blocker login nhưng thiếu ca không-account từ graph dòng 194 và tiêu chí auth với tài khoản đã cấp quyền. P04 dòng 77 yêu cầu redact rồi tiếp tục, dòng 80 đặt fail khi evidence chưa redact; cần phân biệt lỗi phát sinh secret ở đầu ra gốc với việc che secret khi lưu bằng chứng, và ghi kết quả riêng theo provider/capability. P13 dòng 139 còn bắt process list/log, cần chấp nhận evidence trap/isolation của WASM như fixture dòng 26. | High · QA-1, Security, TL |
| F05 | Còn mở | ADR-0002 dòng 42–45, 65, ADR-0013 dòng 17–21, 32–37 và skeleton dòng 135 đã tách đọc quota, tiêu earned reset và gửi email. ADR-0013 dòng 45–51, threat model dòng 75 (sau rework) và hardware dòng 28 khớp thứ tự LaunchAgent → tắt OAuth nếu vẫn lỗi → API key khi đã cấp ngân sách. Quota, billing và zero spend thực tế vẫn UNKNOWN. Checklist P04 dòng 79 thiếu bước LaunchAgent dù fixture dòng 17 đã có. Checklist P05 dòng 86 và hardware dòng 28 còn gọi cơ chế là denylist, trong khi ADR-0013 dòng 34 yêu cầu method allowlist theo bản pin. Cần ghi và kiểm mặc định từ chối method ngoài allowlist, ngoài hai ca side effect đã nêu. | High · QA-1, DevOps, TL |
| F06 | Còn mở | `version-candidates.md:25,51,70–73,86,99–128` và `test-hardware.md:24` ghi đúng Rust 1.99.1 là toolchain upstream tại rev đã nêu, MSRV UNKNOWN, tuổi portable-pty khoảng 22 tháng, link/license riêng bốn crate và nguồn local của `man sandbox-exec`. `STATUS.md:27` đã đồng bộ. `architecture-skeleton.md:34` vẫn ghi “≥ toolchain Rune, hiện là 1.99.1”, hàm ý ngưỡng sàn chưa kiểm. Đồng bộ câu này và các chỗ còn ghi license UNKNOWN trong bảng khi phụ lục đã xác minh đúng version (`version-candidates.md:97,128`). | Medium · TL, DevOps |
| F07 | Đã đóng | `test-hardware.md:49` liên kết ADR-0005 của Emza ở trạng thái proposed và quy đúng quyết định Docker Compose về pm-cookpit. | High · DevOps |
| F08 | Đã đóng phần traceability | Đếm độc lập 139 MUST, 1 SHOULD, 11/11 dòng gap gốc nay trỏ ID đề xuất và 0 hàng còn nhãn “KHÔNG CÓ”. `engineering-backlog-map.md:122,134,208–212,225–239` có đích cho UI-12/PC-8 và 5 ID đề xuất. M2-01a/b là item con M2-01, xtask trước crate thứ ba khớp ADR-0014 dòng 19–25; pin POC ở M1 và lockfile/`cargo deny` ở M2. M7-07 còn đề xuất, mốc kiểm anti-self-approval theo F02. | Medium · BA-2, PO |

### Finding bổ sung

| Finding | Severity · Owner | Bằng chứng, ảnh hưởng và điều kiện đóng |
|---|---|---|
| F10 · Điều kiện đủ của gate M1 và index ADR-0003 | High · TL, PO | `STATUS.md:33` và `milestones.md:13–16` diễn đạt gate theo POC critical; `dependency-graph.md:209,320` yêu cầu cả 16 node cơ sở hoàn tất qua cạnh cứng. Chưa rõ một POC non-critical FAIL/PARTIAL có chặn M1 hay chỉ cần kết quả tái lập được. Chốt cách diễn giải nhất quán trong graph, checklist và STATUS. Thêm nữa, `decisions.md:16` ghi P04 và P11, trong khi graph dòng 300–301 yêu cầu `P04.real` trước M3 và `P11.remote` trước M5; cập nhật index và ADR-0003 dòng 3, 7 để người chạy biết đúng evidence. |

### Kiểm chứng độc lập

Chạy từ root Emza, Darwin arm64, Python 3.12.10, ripgrep 15.2.0. Trích nguyên block Python §3, chạy riêng từng lệnh và đọc exit code trực tiếp. Các ca đối chứng thêm cạnh vào graph trong bộ nhớ.

```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"
python3 -I -c "$script" "$g" --inject-delivery P11:USER-hardware-p11
python3 -I -c "$script" "$g" --inject-delivery P02:USER-accounts-spend
python3 -I -c "$script" "$g" --inject-crate desktop:runtime
```

| Lượt | Exit | Kết quả |
|---|---:|---|
| Bản hiện tại | 0 | RESULT: PASS. Crate 30 node, 89 cạnh, 13 quy tắc cấm; delivery 64 node, 171 cạnh (6 mềm). Account cứng sớm nhất M3, hardware cứng sớm nhất M5. |
| Inject cạnh cũ P11:USER-hardware-p11 | 1 | Báo M1–M4 phụ thuộc cứng vào hardware quá sớm. |
| Inject cạnh cũ P02:USER-accounts-spend | 1 | Báo M1/M2 phụ thuộc cứng vào account quá sớm. |
| Inject desktop:runtime | 1 | Báo FORBIDDEN theo ranh giới crate. |

Đối chiếu bằng Python giữa cột phụ thuộc thực tế của checklist với khối `deps delivery`: **16/16 tập cạnh cơ sở, 16/16 đợt, thứ tự topo hợp lệ**, exit 0. Năm đợt lần lượt là P01/P08/P10/P14, P02/P03/P09/P11/P13, P04/P06/P15/P16, P05/P07 và P12. Quét `rune-rs` trong docs chỉ thấy các ghi chú phân biệt tên với `anomalyco/rune`.

Đếm mapping bằng `rg -c` theo hàng MUST/SHOULD: lần lượt **139 / 1**, exit 0 cho mỗi lượt. Kiểm đúng 11 ID gap gốc với cột mapping chứa một ID đề xuất: **11**, exit 0. Mẫu hàng còn nhãn “KHÔNG CÓ”: **0**, exit 1.

Chạy lại nguyên lệnh `rg` đã ghi ở mục Credential trên 65 file trong phạm vi liệt kê, gồm file ẩn/ignore và loại metadata Git/.DS_Store. **Exit 1, 0 kết quả khớp**, không có lỗi đọc được báo. Kết luận giới hạn theo mẫu quét.

**Điều kiện đánh giá lại:** thống nhất gate T09, xử lý các mục còn mở trong bảng, làm rõ điều kiện gate M1 và đồng bộ index. F09 bàn giao PO tổng hợp kết quả mới vào `STATUS.md`; mục 38–39 hiện là snapshot trước re-review. Build, CI và P01–P16 đều NOT RUN. Chỉ cập nhật tài liệu review này.

## Re-review 2 — 2026-12-01

**Verdict M0 exit gate: FAIL.** Gate T09 đã thống nhất trước khi bật delegation ở M4. Acceptance của hai POC critical vẫn có thể dẫn tới kết quả sai: P02 yêu cầu lỗi auth cả với lệnh không cần đăng nhập, còn phần chấm tổng P04 cho phép hiểu rằng ghi đúng loại lỗi là đủ dù secret đã lộ.

Reviewer: QA-2. Phạm vi: kiểm lại F02–F06 và F10 trên đĩa theo quyết định PO ở `STATUS.md:53–54,60`. Evidence gồm đối chiếu tài liệu và kiểm tra tĩnh. Điều kiện kết thúc lần review này là ghi verdict cùng kết quả kiểm tra; PO quyết định đóng M0 sau khi xử lý finding chặn.

| Finding | Trạng thái | Bằng chứng và điều kiện đóng | Severity · Owner |
|---|---|---|---|
| F02 | Đã đóng lỗi Critical, còn ghi chú cũ | `threat-model.md:60,89–90`, `engineering-backlog-map.md:149,212–213`, `test-checklist.md:166–180` và `STATUS.md:53` thống nhất: **M4-03a** phải PASS trước khi bật delegation, **M7-07** chạy lại khi mở rộng quyền Leader. Threat model có pass/fail và evidence cho hai phần, trạng thái vẫn UNKNOWN. Checklist giữ TC-T05/T06/T10 và đã thêm TC-T09/T13/T14/T16 sau M1. Hai ID T09 vẫn ở mức đề xuất trong engineering map dòng 240. Câu tổng hợp ở `threat-model.md:96` còn bỏ sót M4/M4-03a dù bảng chi tiết đã ghi rõ. | Low · Security sửa câu tổng hợp, PO đưa hai ID đã đề xuất vào backlog trước milestone liên quan |
| F03 | Đã đóng lệch cạnh, còn tham chiếu cũ | Bảng checklist dòng 30–47 khớp 16/16 cạnh trực tiếp và 16/16 đợt. P12 có P07 + P11 ở dòng 47,135. Không còn node sai hoặc ghi chú thiếu T02/T04. Rune là candidate (`test-checklist.md:63`, `fixtures.md:4,16`). Bảy quan hệ kể ở checklist dòng 51 đúng nội dung graph, kể cả `P12.remote: P12 P11.remote`, nhưng dẫn dòng 290–296 thay vì 301–307; fixture dòng 6 cũng vậy. Cập nhật dẫn chiếu theo §2.4 và ghi đủ P07 + P11 ở ghi chú fixture P12 dòng 27. | Low · QA-1 |
| F04 | **Còn mở, chặn M0** | `test-checklist.md:78` đã tách thao tác không cần đăng nhập khỏi thao tác cần tài khoản ở P03; dòng 146 chấp nhận log WASM trap. **P02 dòng 71** lại đặt `--version`/`--help` vào cùng điều kiện “phải trả lỗi auth rõ ràng”, trái phạm vi không-account ở `dependency-graph.md:197`. Tách điều kiện thành công của lệnh metadata khỏi điều kiện từ chối rõ ràng cho thao tác cần auth; giữ outcome theo bản pin. **P04 dòng 83–84** đã tách hai lớp FAIL, nhưng dòng 87 chỉ đưa hai lỗi vào điều kiện fail tổng khi “không được ghi riêng”, và dòng 84 còn bảo không gộp vào kết luận P04. Làm rõ rằng ca/provider/capability bị ảnh hưởng vẫn FAIL dù đã phân loại hoặc đã che bằng chứng; evidence chưa redact không được đính kèm. Kết quả tổng phải phản ánh các ca bắt buộc bị FAIL. | High · QA-1, Security đối chiếu |
| F05 | Đã đóng | `ADR-0013:17–21,32–37,45–50` tách đọc quota, tiêu earned reset, gửi nudge email, giữ quota/zero spend thật UNKNOWN. Fallback khớp ở `threat-model.md:75`, `test-hardware.md:28`, `test-checklist.md:86`, `fixtures.md:19`: LaunchAgent trong user session → tắt OAuth nếu vẫn lỗi → API key chỉ khi được cấp ngân sách. Checklist dòng 92–95 kiểm fail-closed khi chi phí UNKNOWN, kiểm hai method side effect và một method lạ ngoài allowlist; hardware dòng 28 cũng mặc định từ chối ngoài allowlist. | — |
| F06 | Còn tồn tài liệu, không chặn | `architecture-skeleton.md:34,136`, `version-candidates.md:25` và `test-hardware.md:24` thống nhất 1.99.1 là toolchain upstream ở `71add23e`; MSRV thực tế UNKNOWN. Các ô license đích ở dòng 43,63,67,69 có dữ liệu theo đúng version đã ghi trong phụ lục; bản postcard RC vẫn UNKNOWN. Dòng 128 còn ghi chú cũ về bảng “chưa đối chiếu”. Đối chiếu nội bộ cùng version cũng thấy `interprocess` 2.4.11 ở dòng 64 chỉ ghi 0BSD, phụ lục dòng 114 ghi `0BSD OR Apache-2.0`. Đồng bộ hai chỗ theo nguồn registry đã lưu. | Low · DevOps |
| F10 | Đã đóng phần gate chính và ADR; còn đồng bộ hướng dẫn QA | `dependency-graph.md:182–187,212,221–225,332`, `test-checklist.md:16` và `STATUS.md:54,60` thống nhất 16/16 cần kết quả ghi lại, critical cần PASS hoặc BLOCKED-USER + mitigation đúng phạm vi, non-critical FAIL/PARTIAL cần follow-up và giữ capability tắt. Graph dòng 225 còn nhãn đề xuất dù PO đã chấp nhận; checklist dòng 16 chưa ghi rõ non-critical chỉ có PROVISIONAL-mock/BLOCKED-USER xử lý như PARTIAL. Bảng dòng 30–47 vẫn có thể đọc nhầm PARTIAL của critical là đủ để đóng M1. Cập nhật nhãn và hướng dẫn theo quyết định đã ghi. `decisions.md:16–18,23` và phần Status/Gate của ADR-0003 khớp graph dòng 311–312 về P04.real, P08, P16 trước M3 và P11.remote trước M5; index ADR-0004/0005/0010 cũng gọi đúng nhánh remote. | Medium, không chặn sau khi áp dụng quyết định PO · TL, QA-1 |

Không mở finding mới ngoài các tồn đã ghi theo ID liên quan. F01, F07 và F08 giữ trạng thái đã đóng từ lần trước. F09 là bàn giao PO cập nhật kết quả review vào STATUS.

### Kiểm chứng độc lập

Chạy từ root Emza trên Darwin arm64, Python 3.12.10, ripgrep 15.2.0. Hai đối chứng thêm cạnh trong bộ nhớ.

```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P05'
python3 -I -c "$script" "$g" --inject-crate desktop:runtime
sed -n '/^rg --hidden --no-ignore -n -o --replace /p' docs/delivery/runs/M0/review.md | sh
```

| Lượt | Exit code | Kết quả |
|---|---:|---|
| Graph hiện tại | 0 | PASS. Crate 30 node, 89 cạnh, 13 quy tắc cấm. Delivery 64 node, 171 cạnh, 6 cạnh mềm. Account là cạnh cứng từ M3, hardware từ M5. |
| Inject `M1:~P05` | 1 | Từ chối cạnh mềm vào P05 cơ sở vì node này không bị USER-* chặn. |
| Inject `desktop:runtime` | 1 | Từ chối cạnh crate theo quy tắc FORBIDDEN. |
| Quét credential | 1 | Chạy nguyên lệnh rg ở mục Credential, 65 đường dẫn thuộc phạm vi liệt kê, 0 kết quả khớp và không có lỗi đọc được báo. Phạm vi kết luận giới hạn theo mẫu. |

Đối chiếu bằng Python cột phụ thuộc của checklist với `deps delivery`, lấy danh sách cạnh trước phần chú thích trong ngoặc. Kết quả 16/16 tập cạnh, 16/16 đợt và thứ tự topo hợp lệ, exit 0. Đếm lại engineering map được 139 MUST và 1 SHOULD.

**Điều kiện đánh giá lại:** sửa cách chấm P02/P04 trong F04 rồi đối chiếu lại hai ca critical. Build, CI, P01–P16 và các ca threat chuyển tiếp đều NOT RUN trong lần review tài liệu này. Bản pin, hành vi provider thật và hiệu lực các gate runtime vẫn chờ evidence ở milestone tương ứng. Chỉ cập nhật `review.md`.

## Re-review 3 — 2026-12-01

**Verdict M0 exit gate — PASS có điều kiện.** F04 đã đóng. Các finding còn lại có owner và không chặn M0. PO cập nhật `STATUS.md` khi đóng M0 và theo dõi các việc còn lại trước khi dùng hồ sơ ở milestone tương ứng.

Reviewer: QA-2. Phạm vi: kiểm lại acceptance F04, quy tắc gate M1 của F10 và các tồn từ Re-review 2. Đầu vào là checklist sau rework, graph và quyết định PO trong `STATUS.md`. Lần review kết thúc khi ghi verdict và bằng chứng kiểm tra tĩnh vào tài liệu này.

| Finding | Trạng thái | Bằng chứng và việc còn lại | Severity · Owner |
|---|---|---|---|
| F04 | **Đã đóng lỗi chặn** | `test-checklist.md:71–72`: `--version`/`--help` phải exit 0 và in đúng thông tin khi chưa đăng nhập; thao tác thật sự cần tài khoản phải trả lỗi auth rõ ràng; phần `P02.real` cần tài khoản test, bắt buộc trước M3. Dòng 74–79 giữ ca metadata P03 và đánh giá auth theo hành vi quan sát trên bản pin. Dòng 83–87 tách FAIL quy trình lưu bằng chứng khỏi FAIL của provider/capability; secret lọt đầu ra gốc trong ca bắt buộc làm ca đó, provider/capability tương ứng và P04 tổng đều FAIL, kể cả khi đã phân loại và che secret trong evidence. Chỉ đính kèm evidence sau redaction. Tiêu đề P02 ghi “2 ca bắt buộc” nhưng liệt kê (a), (b), (c); từng ca và scope đã rõ. Sửa nhãn thành hai ca M1 và một ca `P02.real` trước M3. | Low · QA-1 sửa nhãn P02 trước khi chạy M1 |
| F10 | **Đã đóng phần tiêu chí QA** | `test-checklist.md:16,32–49`, `dependency-graph.md:182–187,212,221–225,332` và `STATUS.md:54,60` khớp về 16/16 kết quả tái lập được và được ghi lại. Critical chỉ đủ gate khi PASS hoặc BLOCKED-USER + mitigation do thiếu tài nguyên chỉ user cấp; cả 9/9 hàng critical ghi rõ PARTIAL không đủ. Non-critical chỉ có PROVISIONAL-mock/BLOCKED-USER xử lý như PARTIAL: cần cập nhật ADR hoặc backlog follow-up và giữ capability tắt. Nhãn “TL đề xuất” ở graph dòng 225 đã cũ. Ngoài ra graph dòng 222 mô tả script kiểm đủ 16 cạnh cứng; bỏ cạnh `M1 → P13` trên bản tạm vẫn exit 0. Graph hiện tại đã được kiểm độc lập có đủ 16/16 cạnh cứng. Đồng bộ nhãn theo quyết định PO và sửa script hoặc mô tả đúng phạm vi kiểm trước khi dùng làm cổng tự động cho M1. | Low · TL |
| F02 | Đã đóng lỗi Critical; ghi chú và backlog còn theo dõi | `threat-model.md:60,89–90`, `engineering-backlog-map.md:149,212–213` và `test-checklist.md:172–173` giữ M4-03a trước khi bật delegation, M7-07 chạy lại khi mở rộng quyền. `threat-model.md:96` còn thiếu M4 trong câu tổng hợp. Hai ID vẫn ở trạng thái đề xuất trong engineering map. | Low · Security sửa câu tổng hợp; PO đưa ID vào backlog trước các milestone liên quan |
| F03 | Đã đóng lệch cạnh; còn dẫn chiếu và ghi chú fixture | `test-checklist.md:51,135` và `fixtures.md:6` còn dẫn số dòng cũ. Dùng §2.4 của graph: P12 cơ sở ở dòng 299, các cạnh .real/.remote ở dòng 301–307. Ghi đủ P07 + P11 trong cột ghi chú fixture P12 ở `fixtures.md:27`. | Low · QA-1 |
| F06 | Còn tồn tài liệu; không chặn | `version-candidates.md:128` còn ghi chú “chưa đối chiếu” đã cũ. Cùng version `interprocess` 2.4.11, dòng 64 ghi 0BSD, dòng 114 ghi 0BSD OR Apache-2.0. Đồng bộ theo dữ liệu registry đã lưu trước khi pin. | Low · DevOps |
| F09 | Chờ PO tổng hợp | `STATUS.md:2,6,30` còn verdict cũ. Ghi verdict hiện tại và owner của các việc theo sau khi đóng M0. | PO · PO |

F01, F05, F07 và F08 giữ trạng thái đã đóng từ các lượt trước.

### Kiểm chứng độc lập

Chạy từ root Emza, Darwin arm64, Python 3.12.10 và ripgrep 15.2.0.

```sh
g=docs/architecture/dependency-graph.md
script="$(sed -n '/^```python check-graph/,/^```$/p' "$g" | sed '1d;$d')"
python3 -I -c "$script" "$g"
python3 -I -c "$script" "$g" --inject-delivery 'M1:~P05'
python3 -I -c "$script" "$g" --inject-crate desktop:runtime
```

| Lượt | Exit code | Kết quả |
|---|---:|---|
| Graph hiện tại | 0 | PASS. Crate 30 node, 89 cạnh, 13 quy tắc cấm. Delivery 64 node, 171 cạnh, 6 cạnh mềm. Account cứng từ M3, hardware cứng từ M5. |
| Inject `M1:~P05` | 1 | Báo cạnh mềm sai vì P05 cơ sở không bị chặn bởi USER-*. |
| Inject `desktop:runtime` | 1 | Báo cạnh crate FORBIDDEN. |
| Đối chứng bỏ cạnh `M1 → P13` | 0 | Trên bản tạm ngoài repo, bỏ riêng `P13` khỏi dòng `M1:` rồi chạy `python3 -I -c "$script" "$graph_copy"`. Script vẫn báo PASS, tái hiện giới hạn kiểm nêu ở F10. |
| Đối chiếu riêng bằng Python | 0 | 16/16 tập cạnh trực tiếp và 16/16 đợt chạy khớp checklist, thứ tự topo hợp lệ; node M1 có trực tiếp đủ 16/16 cạnh cứng P01–P16. Cả 9/9 hàng critical từ chối PARTIAL tại gate M1. |
| Quét credential | 1 | Chạy nguyên bộ đối số của lệnh rg ở mục Credential, tách đối số bằng `shlex.split` rồi gọi trực tiếp. 65 đường dẫn thuộc phạm vi liệt kê, 0 dòng khớp, 0 dòng báo lỗi. Kết luận giới hạn theo mẫu và phạm vi quét. |

Chỉ cập nhật `review.md`. Build, CI, P01–P16 và các ca threat chuyển tiếp đều NOT RUN. Bản pin, hành vi provider và hiệu lực runtime của các gate chờ kiểm ở milestone tương ứng.
