# M0-T01 — Audit requirements & traceability matrix

Owner task: M0-T01 (BA-1) · Ngày thực hiện: 2026-12-01 · Chỉ đọc, không sửa requirements gốc, không viết code.

## 1. Tổng quan

**Phạm vi audit**: toàn bộ requirement đã thống nhất trong `docs/product/requirements.md` (R01–R17), đối chiếu với `docs/product/mvp-scope.md`, `docs/product/glossary.md`, 9 tài liệu architecture, `docs/delivery/milestones.md`, `docs/delivery/backlog.md`, `docs/delivery/test-strategy.md`, `docs/poc/plan.md`, 2 tài liệu UI, `docs/adr/decisions.md`, và lướt `docs/engineering/README.md` (đối chiếu sâu thuộc T06).

**Phương pháp**: đọc toàn văn từng file; gán ID REQ-0xx theo thứ tự R01–R17 xuất hiện trong `requirements.md`; với mỗi REQ, xác định (a) architecture doc nào mô tả cơ chế thực hiện, (b) backlog work package nào tương ứng (theo milestone), (c) milestone gate áp dụng, (d) trạng thái Covered/Partial/Gap dựa trên việc có mô tả cơ chế + backlog + milestone rõ ràng hay không. Sau đó liệt kê mâu thuẫn giữa các tài liệu, khoảng trống (không có cơ chế/backlog/milestone), và nội dung không thể kiểm chứng từ tài liệu nội bộ hiện có (Unverifiable → UNKNOWN).

**Danh sách tài liệu đã đọc toàn văn**: CLAUDE.md, README.md, AGENTS.md, STATUS.md, docs/product/requirements.md, docs/product/mvp-scope.md, docs/product/glossary.md, docs/architecture/{system,domain,execution,providers-context,vault-learning,cluster,security,reliability,plugins-settings,self-development}.md, docs/delivery/{milestones,backlog,test-strategy}.md, docs/delivery/runs/M0/{plan,break-task}.md, docs/poc/plan.md, docs/ui/{workspace,composer-workbench}.md, docs/adr/decisions.md, docs/engineering/README.md (lướt).

Ghi chú: tại thời điểm audit, `docs/architecture/threat-model.md` đã tồn tại (output dự kiến của M0-T03, Security) — không nằm trong phạm vi đọc bắt buộc của T01 nên không audit nội dung, chỉ ghi nhận sự tồn tại để T07 đối chiếu.

## 2. Bảng truy vết requirements

| ID | Mô tả ngắn | Nguồn | Architecture doc tương ứng | Backlog item | Milestone | Trạng thái |
|---|---|---|---|---|---|---|
| REQ-001 | Rust native + Rune macOS first; core không phụ thuộc Node/Electron; external CLI cho phép; web runtime tùy chọn chưa quyết | requirements.md:R01 | system.md (workspace layout); adr/decisions.md (Rune maturity & fallback, web runtime ADR mở) | M1-01 Rune resize/IME/stream; M2-01 Rust workspace | M1, M2 | Partial — quyết định Rune fallback và web runtime còn mở |
| REQ-002 | Desktop chỉ giao việc/review; local/remote/cluster/hybrid; đóng client không dừng runtime | requirements.md:R02 | system.md (control plane tách khỏi UI); cluster.md ("Client disconnect does not stop jobs") | M2-05 daemon/supervisor; M1-05 IPC/remote hai node; M5-01..08 | M2, M5 | Covered |
| REQ-003 | Mỗi project ≥1 Leader, 1 Primary Leader đề xuất; solo hoặc team; Leader là đầu mối, user trao đổi trực tiếp được | requirements.md:R03 | domain.md (Project.primary_leader_membership_id); execution.md (Leader decides solo vs delegation) | M3-04 solo project leader; M4-01 reusable team/membership; M4-03 leader delegation | M3, M4 | Covered |
| REQ-004 | Bot/Team định nghĩa 1 lần, reuse nhiều project/thread; membership/context riêng; worker scale theo task | requirements.md:R04 | domain.md (BotDefinition/TeamDefinition/TeamInstance/Membership/Worker) | M4-01 reusable team/membership | M4 | Covered |
| REQ-005 | Group thread kiểu MausBot: reply/mention/quote/fork/attachments/multi-message, tab task/changes/artifact/member | requirements.md:R05 | ui/workspace.md (thread tabs); ui/composer-workbench.md (composer, fork) | M3-05 group/thread/chat/composer | M3 | Covered |
| REQ-006 | Claude Code/Codex qua provider plugin; đa account/model; discovery theo engine/account; native resume/compact nếu hỗ trợ; portable handoff | requirements.md:R06 | providers-context.md (Provider plugin contract; "verify exact protocol/version"; entitlement unknown) | M1-02 CLI adapters/auth/model/usage (POC P02–P05); M3-03 account login/discovery | M1, M3 | Partial — protocol/version thực tế và entitlement chưa kiểm chứng |
| REQ-007 | Bot tự học, tạo/cập nhật skill và memory cá nhân/bot/project; evidence, version, evaluation, rollback, policy | requirements.md:R07 | vault-learning.md (learning loop execute→observe→reflect→propose→evaluate→activate→monitor/rollback) | M7-01 Skill/memory proposals/version/evidence | M7 | Covered |
| REQ-008 | Goal-driven adaptive execution; không bắt hard token budget/task; tự xử lý blocker, chống loop, giữ quota/chi phí/quyền | requirements.md:R08 | execution.md (Adaptive governance) | M4-06 adaptive recovery; M4-08 quota | M4 | Covered |
| REQ-009 | Vault local-first, isolation, encrypted sync, backup, resource registry; bot truy cập qua gateway | requirements.md:R09 | vault-learning.md (Gateway MCP vault.*; "Sync later: record/event changes, not live SQLite... E2EE key rotation") | M2-07 vault ACL; M7-05 backup; M11-01 encrypted multi-device sync | M2, M7, M11 | Partial — "encrypted sync" đặt trong M11 (post-MVP) trong khi R09 liệt kê không phân biệt MVP/post-MVP (xem Conflict/Gap #2) |
| REQ-010 | Marketplace động cho skill/bot/team/workflow/provider/MCP/plugin/theme/template/knowledge/policy/bundle; tích hợp Slack/GitHub/Sheets/PM Cockpit/Log Time/Artifact Studio tùy chọn | requirements.md:R10 | plugins-settings.md (package emza.toml, Resource Studio) | M10-01 Marketplace/private registry (P1); M6-05 local packages (P0, MVP) | M6 (local), M10 (marketplace công khai) | Partial — mâu thuẫn bề mặt với Non-goals MVP "không xây public marketplace" (xem Conflict/Gap #3) |
| REQ-011 | Permission theo bot/project/resource/action; external write nhạy cảm cần approval; không bypass qua shell/browser | requirements.md:R11 | security.md (default deny, effective permission intersection; threats incl. shell curl bypass) | M1-04 OS isolation (POC P08); M6-04 MCP gateway | M1, M2, M6 | Covered |
| REQ-012 | Native adaptive layout, resize/dock/split, file explorer/editor/viewer, multi-tab terminal, remote workbench | requirements.md:R12 | ui/workspace.md (Dynamic layout tree); ui/composer-workbench.md (Workbench explorer, Terminal) | M6-01 Remote/local file/editor/diff/preview; M6-02 multi-tab PTY; M6-03 layout | M6 | Covered |
| REQ-013 | Execution Inspector progressive disclosure: tool I/O, timing, token, changes, trace, raw events có redaction | requirements.md:R13 | ui/composer-workbench.md (Inspector Overview/Timeline/Requests/Tools/Context/Usage/Files/Raw Events) | M3-06 streaming/resume/inspector | M3 | Covered |
| REQ-014 | Settings động, account onboarding, scope/inheritance, effective config, plugin contributions | requirements.md:R14 | plugins-settings.md (Settings registry; precedence Defaults→User→Vault→Project→Team/Membership→Thread→Task/Run) | M2-06 settings schema; M3-02 onboarding | M2, M3 | Covered |
| REQ-015 | My Work/Inbox/Calendar, reminder và durable scheduler, integration qua plugin | requirements.md:R15 | ui/workspace.md (Sidebar Personal Inbox/My Work/Calendar); domain.md (WorkItem/Job) | M7-03 My Work/reminders | M7 | Covered |
| REQ-016 | Self-development: dev instance cô lập, diagnostics, UI automation, approval update/rollback | requirements.md:R16 | self-development.md ("MVP diagnostics and manual dev loop, full self-development later") | M7-06 diagnostics (P0, MVP); M11-03 self-dev UI automation and stable update supervisor (P1, post-MVP) | M7 (diagnostics), M11 (automation) | Partial — mvp-scope.md không liệt kê self-development/diagnostics trong danh sách MVP dù M7 (P0, trong critical path M0–M8) có hạng mục diagnostics (xem Conflict/Gap #4) |
| REQ-017 | System health, process lifecycle, cleanup, cache, memory hygiene, archive, recovery, resource governor | requirements.md:R17 | reliability.md (Process supervisor, Cache registry, Resource governor, GC) | M7-04 health/cleanup/archive | M7 | Covered |

Non-goals MVP và mục "Thành công" trong requirements.md không được gán REQ ID riêng (không phải requirement thực thi đơn lẻ) nhưng được dùng làm cơ sở đối chiếu conflict/gap bên dưới.

## 3. Bảng mâu thuẫn & khoảng trống (Conflict/Gap)

| ID | Loại | Mô tả | Vị trí | Mức độ | Đề xuất xử lý |
|---|---|---|---|---|---|
| CG-01 | Unverifiable | Giao thức/API thực tế Claude Code (stream-json) và Codex app-server, bao gồm resume/compact/model-list, chưa được xác minh với upstream thật; providers-context.md tự ghi "verify exact protocol/version" và "entitlement unknown" | docs/architecture/providers-context.md; docs/poc/plan.md (P02, P03, P04 critical) | Critical | Chặn bởi POC P02/P03/P04 ở M1; không viết code adapter cố định protocol cho tới khi có fixture thật; nếu không verify được trước M1, ghi ADR giới hạn capability (ví dụ chỉ hỗ trợ non-interactive stream cơ bản) |
| CG-02 | Gap | R09 (requirements.md) liệt kê "encrypted sync" như một phần của yêu cầu Vault đã thống nhất, không phân biệt MVP/post-MVP; nhưng vault-learning.md ghi "Sync later" và milestones/backlog đặt "Encrypted multi-device sync" ở M11 (post-MVP, sau MVP gate M8) | docs/product/requirements.md:R09; docs/architecture/vault-learning.md; docs/delivery/milestones.md (M11); docs/product/mvp-scope.md (không nhắc "encrypted sync" trong danh sách MVP) | Medium | Thêm chú thích trong requirements.md hoặc mvp-scope.md: "encrypted sync = M11, MVP chỉ có vault local-first + backup/restore"; không tự sửa requirements.md trong phạm vi T01, đề xuất T02 ghi ADR làm rõ |
| CG-03 | Conflict (tài liệu, không phải chức năng) | R10 liệt kê "Marketplace động" trong mục "Yêu cầu đã thống nhất" không kèm ghi chú phạm vi, trong khi cùng file requirements.md mục Non-goals MVP ghi "Không xây public marketplace"; backlog đặt Marketplace ở M10 (P1, sau MVP gate M8) | docs/product/requirements.md:R10 và mục Non-goals; docs/delivery/backlog.md (M10-01) | Medium | Làm rõ R10 = kiến trúc "dynamic resource" nói chung (áp dụng từ M2/M6 local package), còn marketplace công khai là M10; đề xuất thêm 1 dòng chú thích chéo trong requirements.md khi T02 cập nhật ADR |
| CG-04 | Gap | self-development.md xác định rõ phạm vi MVP = diagnostics + manual dev loop (không có automation), và backlog M7-06 "diagnostics" nằm trong critical path (P0); nhưng mvp-scope.md liệt kê các hạng mục MVP mà không nhắc đến self-development/diagnostics | docs/architecture/self-development.md; docs/product/mvp-scope.md; docs/delivery/backlog.md (M7-06) | Medium | Bổ sung "diagnostics/self-development cơ bản" vào câu liệt kê MVP trong mvp-scope.md để tránh bỏ sót khi lập kế hoạch M7 |
| CG-05 | Unverifiable | Rune (UI framework) maturity cho multiwindow/IME tiếng Việt-Nhật/resize/docking chưa có bằng chứng POC thật; decisions.md ghi đây là ADR mở cần "user approval for material stack change" nếu phải thay thế | docs/adr/decisions.md; docs/poc/plan.md (P01, critical); docs/ui/workspace.md | Critical | Chặn gate kiến trúc UI cho tới khi P01 chạy với bằng chứng đo được; nếu P01 fail nghiêm trọng, không tự chuyển Electron/web (theo CLAUDE.md) — phải dừng và hỏi user (xem câu hỏi mở Q3) |
| CG-06 | Unverifiable | SQLite vs PostgreSQL deployment là ADR mở (candidate, chưa pin); domain.md/system.md mô tả "Local SQLite single owner, server PostgreSQL optional" nhưng chưa có tiêu chí chọn khi nào cần Postgres | docs/adr/decisions.md; docs/architecture/system.md; docs/architecture/domain.md | Medium | Thuộc phạm vi M0-T02 (TL) để ra ADR proposed; T01 chỉ flag, không tự quyết |
| CG-07 | Unverifiable | IPC/RPC transport và các crate candidate (Tokio, SQLx, Axum, tonic, rustls, portable-pty/alacritty_terminal/vte, Tailscale/WireGuard) chưa pin version, chưa kiểm license/maturity | docs/architecture/system.md; docs/architecture/cluster.md; docs/ui/composer-workbench.md | Medium | Thuộc phạm vi M0-T04 (DevOps, version-candidates.md); T01 chỉ ghi nhận là Unverifiable, không trùng lặp audit |
| CG-08 | Unverifiable | Plugin isolation: WASM/WIT candidate vs process isolation chưa quyết; "avoid unstable Rust dynamic ABI" nhưng chưa có benchmark/POC cho hiệu năng và an toàn | docs/architecture/plugins-settings.md; docs/adr/decisions.md | Medium | Thuộc M0-T02 (ADR) và POC P13; T01 chỉ flag |
| CG-09 | Gap | POC P11 (Two Mac Mini nodes) yêu cầu phần cứng thật (2 máy macOS ARM64) nhưng không có tài liệu nào xác nhận phần cứng đã có sẵn, ngân sách đã duyệt, hay phương án thay thế (VM/cloud macOS) được chấp nhận | docs/poc/plan.md (P11, critical); docs/delivery/runs/M0/break-task.md (M0-T04 test-hardware.md) | Critical | Chặn M1/M5 cluster POC cho tới khi có quyết định phần cứng/ngân sách; đây là quyết định CHỈ USER QUYẾT (xem Q1) |
| CG-10 | Unverifiable / Gap | Chính sách "subscription-only strict": providers-context.md ghi "verify extra usage/credits/auto reload protection; fail closed for unverifiable paid execution if strict" nhưng chưa xác nhận mặc định là strict hay không, và ai chịu trách nhiệm phê duyệt chi phí vượt quota | docs/architecture/providers-context.md; docs/poc/plan.md (P05, critical) | Critical | Quyết định chính sách billing là CHỈ USER QUYẾT (xem Q4); nếu không trả lời, mặc định fail-closed (an toàn hơn cho user) |
| CG-11 | Gap | Bảng backlog.md: cột "Acceptance" lặp lại y hệt cho mọi work package trong cùng 1 milestone (acceptance ở mức milestone, chưa có acceptance riêng từng item); backlog.md tự ghi "Split each item into implement/test/review tasks" nên đây là gap có chủ đích, không phải lỗi, nhưng cần nhắc khi lập break-task cho từng milestone sau | docs/delivery/backlog.md | Low | Khi mở break-task.md cho M1 trở đi, mỗi work package cần acceptance riêng thay vì copy acceptance milestone; không chặn M0 |
| CG-12 | Gap | mvp-scope.md ghi điều kiện "Claude/Codex nếu POC pass" nhưng không định nghĩa rõ "MVP giới hạn" trông như thế nào nếu provider POC chỉ pass một phần (ví dụ Claude Code pass nhưng Codex fail, hay resume pass nhưng compact fail) — mvp-scope chỉ nói chung chung "giới hạn capability và ghi blocker" | docs/product/mvp-scope.md; docs/poc/plan.md (P02–P05) | High | Đề xuất: M0-T05 (QA-1) khi viết test-checklist.md cần định nghĩa rõ ma trận pass/partial-pass cho từng provider/capability và map sang "constrained MVP" tương ứng, tránh để M3 tự diễn giải |
| CG-13 | Gap | Chưa có bằng chứng approval để dùng tài khoản Claude Code/Codex thật (dù chỉ test account riêng, không phải production) cho POC P02–P05; CLAUDE.md cấm credential thật trong fixture/log/commit nhưng không cấm dùng khi chạy local — tuy nhiên đây vẫn là hành động có chi phí/rủi ro cần được xác nhận trước (theo CLAUDE.md "Dừng hành động nhạy cảm, chi phí chưa được phép") | CLAUDE.md; docs/poc/plan.md (P02–P05, critical) | Critical | CHỈ USER QUYẾT (xem Q2); nếu không trả lời, P02–P05 chỉ chạy ở mức mock fixture, ghi rõ "chưa verified thật" trong mọi ADR liên quan |

## 4. Danh sách câu hỏi mở

1. **Có chấp nhận chi phí mua/thuê 2 Mac Mini (hoặc máy macOS ARM64 tương đương) cho POC P11 (cluster) không?** A) Mua/thuê 2 máy thật B) Dùng VM/cloud macOS instance thay thế C) Hoãn P11.
   Nếu không trả lời: mặc định hoãn P11, đánh dấu blocker rõ ràng cho M1/M5 cluster scope trong STATUS.md, không tự ý mua thiết bị hay đặt cloud instance.
   **[CHỈ USER QUYẾT]** — liên quan chi phí.

2. **Có cho phép dùng tài khoản Claude Code/Codex subscription thật (tài khoản test riêng, không phải production/khách hàng) để chạy POC P02–P05 không?** A) Có, dùng tài khoản test riêng do user cấp B) Không, chỉ dùng mock fixture C) Hoãn.
   Nếu không trả lời: mặc định chỉ chạy mock fixture, ghi rõ P02–P05 ở trạng thái "mock-verified, chưa verified thật" trong mọi ADR/POC evidence liên quan.
   **[CHỈ USER QUYẾT]** — liên quan chi phí và credential thật.

3. **Nếu POC P01 (Rune) thất bại nghiêm trọng (vd. không hỗ trợ multiwindow/IME ổn định trên macOS), có cho phép đề xuất giải pháp native thay thế trong hệ sinh thái Rust (không chuyển Electron/web) không, hay dừng lại chờ quyết định?** A) Cho phép team đề xuất thay thế qua ADR, chờ user duyệt trước khi đổi B) Giữ nguyên Rune, chấp nhận UI giới hạn C) Chưa quyết, thảo luận khi có kết quả POC thật.
   Nếu không trả lời: team tự ghi ADR đề xuất (không tự triển khai), dừng lại chờ user approval trước khi đổi stack chính — đúng theo CLAUDE.md.
   **[CHỈ USER QUYẾT]** — liên quan đổi stack Rust/Rune.

4. **Chính sách billing "subscription-only strict": nếu không xác minh được bảo vệ auto-reload/overage của provider, có chấp nhận mặc định "fail-closed" (chặn thực thi khi chi phí không xác định) không?** A) Có, fail-closed mặc định B) Cho phép vượt quota có cảnh báo, user tự chịu rủi ro chi phí C) Khác (nêu cụ thể).
   Nếu không trả lời: mặc định fail-closed (an toàn hơn), ghi ADR nêu rõ giả định.
   **[CHỈ USER QUYẾT]** — liên quan chi phí/quyền chi tiêu.

5. **Encrypted vault sync (R09) có nằm trong phạm vi MVP (M0–M8) hay chỉ ở M11 (post-MVP) như vault-learning.md/milestones.md mô tả?**
   Đề xuất: giữ post-MVP (M11); MVP chỉ cần vault local-first + backup/restore, vì mvp-scope.md không liệt kê "encrypted sync" trong danh sách MVP.
   Nếu không trả lời: team tự áp dụng đề xuất trên (sync = M11) và ghi chú trong requirements.md/mvp-scope.md khi T02 cập nhật ADR.
   **[TEAM TỰ QUYẾT]**

6. **Marketplace công khai (R10) có cần ghi chú rõ "post-MVP (M10)" ngay trong requirements.md để tránh đọc nhầm là MVP không?**
   Đề xuất: thêm 1 dòng chú thích chéo tới mvp-scope.md/Non-goals khi T02 cập nhật ADR.
   Nếu không trả lời: team tự thêm chú thích khi chỉnh sửa tài liệu ở bước kế tiếp, không chặn tiến độ M0.
   **[TEAM TỰ QUYẾT]**

7. **Self-development/diagnostics (R16 phần MVP) có nên được bổ sung rõ vào danh sách MVP trong mvp-scope.md không (hiện đang bị bỏ sót dù M7-06 là P0)?**
   Đề xuất: có, thêm "diagnostics cơ bản" vào câu liệt kê MVP.
   Nếu không trả lời: team tự bổ sung ghi chú tham chiếu, giữ nguyên phạm vi M7 (diagnostics)/M11 (automation).
   **[TEAM TỰ QUYẾT]**

8. **Ma trận "constrained MVP" khi provider POC chỉ pass một phần (CG-12) nên được định nghĩa ở bước nào?**
   Đề xuất: M0-T05 (QA-1) định nghĩa trong test-checklist.md/fixtures.md trước khi M1 chạy POC, thay vì để M3 tự diễn giải.
   Nếu không trả lời: team tự áp dụng đề xuất trên khi viết test-checklist.md.
   **[TEAM TỰ QUYẾT]**

9. **Các ADR mở về hạ tầng kỹ thuật (SQLite vs PostgreSQL — CG-06, IPC/RPC transport & crate version — CG-07, plugin isolation WASM vs process — CG-08) có cần giải quyết trước khi T01 đóng, hay chuyển nguyên trạng cho M0-T02/T04?**
   Đề xuất: chuyển nguyên trạng cho M0-T02 (TL, ADR) và M0-T04 (DevOps, version-candidates.md); T01 chỉ bàn giao danh sách flag ở trên.
   Nếu không trả lời: giữ trạng thái "open ADR", T07 (review tổng hợp) kiểm tra đã có owner/POC gắn vào từng ADR chưa.
   **[TEAM TỰ QUYẾT]**

## 5. Tóm tắt số liệu

- Tổng số requirement đã truy vết: **17** (REQ-001 → REQ-017)
- Covered: **12** (REQ-002,003,004,005,007,008,011,012,013,014,015,017)
- Partial: **5** (REQ-001,006,009,010,016)
- Gap: **0** (không có requirement thiếu hoàn toàn mapping, nhưng nhiều mapping ở trạng thái Partial do ADR/POC còn mở)
- Tổng Conflict/Gap/Unverifiable: **13** (CG-01 → CG-13)
  - Critical: **5** (CG-01, CG-05, CG-09, CG-10, CG-13)
  - High: **1** (CG-12)
  - Medium: **6** (CG-02, CG-03, CG-04, CG-06, CG-07, CG-08)
  - Low: **1** (CG-11)
- Tổng câu hỏi mở: **9**
  - **[CHỈ USER QUYẾT]**: 4 (Q1, Q2, Q3, Q4)
  - **[TEAM TỰ QUYẾT]**: 5 (Q5, Q6, Q7, Q8, Q9)

### Tự kiểm tra
- Mỗi REQ-0xx là duy nhất, gán theo thứ tự R01–R17 trong requirements.md. Đã rà soát, không trùng ID.
- Mỗi CG-xx có cột Mức độ (Critical/High/Medium/Low) đầy đủ.
- Mỗi câu hỏi mở (Q1–Q9) có "Nếu không trả lời: ..." và nhãn **[CHỈ USER QUYẾT]** hoặc **[TEAM TỰ QUYẾT]** rõ ràng.
