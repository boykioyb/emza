# M3 — Review

Theo ADR-0016 #3 và ADR-0028: gate chặn mỗi lần gộp là sàn của ADR-0028 mục 2 (`break-task.md` đầu trang). Review QA độc lập dồn về **pha test** (đợt 4). Mỗi review ghi đủ: verdict PASS/FAIL/BLOCKED, finding (mức độ + file:dòng + evidence + ảnh hưởng + cách sửa), test đã chạy, rủi ro còn lại, bước tiếp (`docs/engineering/review-checklist.md`).

Không có task code nào đã chạy; mục dưới là bản tự review của **kế hoạch** và chỗ trống cho các review sau.

## 0. Tự review kế hoạch (2026-12-03, người lập: subagent lập kế hoạch M3)

**Verdict:** PROPOSED, chưa review độc lập. Chưa chạy lệnh nào ngoài đọc tài liệu và mã.

### 0.1 Đã kiểm (đọc)
| Điều | Nguồn | Ghi chú |
|---|---|---|
| Phạm vi M3 và exit gate | `docs/delivery/milestones.md`, `backlog.md` M3-01…M3-07 | Khớp nguyên văn |
| ADR-0002, 0003, 0013 còn `proposed` và ghi "đóng trước M3" | đầu từng ADR | Đưa vào M3-T00 kèm mặc định |
| Hằng số Leader ở `bot.rs`, hết hạn ở M3 | `apps/desktop/src/chat/bot.rs`, ADR-0027 mục 8 | M3-T26 |
| Một session, một run, provider chọn lúc khởi động | `crates/runtime/src/service.rs`, `apps/server/src/wiring.rs` | Điểm xuất phát của ADR-0029 |
| Env allowlist không có `HOME`, `CLAUDE_CONFIG_DIR`, `CODEX_HOME` | `crates/plugin-host/src/env.rs` | M3-T03 |
| T05-F01 (kill nhóm tiến trình con) đã làm | `evidence/T05-F01-T08a/test-plugin-host-descendants.log`, `nix` trong `Cargo.toml` | Chỉ còn SIGKILL daemon + cháu và respawn |
| P05 chưa chạy | `docs/delivery/runs/M1/test-checklist.md` dòng P05 `NOT RUN`, `.real` BLOCKED-USER | **Unknown** trạng thái sau đó; không có `P05.md`. Test env/method của M3-T43 thay phần "adapter từ chối nhóm (2),(3)" trên fixture |
| Lệnh login của hai CLI | `help.txt` chỉ có tên `auth`, `setup-token`; P03 chỉ có `codex login status` | **Unknown**; M3-T12/T13 bước 1 đọc `--help` không tốn chi phí |
| Fixture `recorded/mock-*.jsonl` viết tay | P02 "Chưa kiểm chứng" | Đánh nhãn mock-tay trong test-checklist |

### 0.2 Điều không kiểm được từ tài liệu (Unknown, ghi để người sau không coi là đã biết)
- Hình dạng event Claude có account (stream, tool, delta, compact); hành vi SIGINT của CLI thật; resume thành công; interrupt thật.
- Payload thật của `thread/start`, `turn/start` của Codex; hành vi `thread/resume` thật; entitlement theo account.
- Keychain theo từng `CLAUDE_CONFIG_DIR`; hai account thật có lẫn nhau không.
- `--max-budget-usd` có áp cho subscription không; `DISABLE_NONESSENTIAL_TRAFFIC` có chặn nhầm egress cần cho suy luận không.
- Egress khi đã đăng nhập; Claude Code bản mới hơn pin (2.1.330); Codex bản pin 0.173.0 chưa chạy app-server (mọi quan sát O của Codex là trên 0.167.0).
- Phông có glyph tiếng Nhật trong Rune; số session đồng thời hợp lý.
- Rune có API locale hệ thống không (chưa kiểm).

### 0.3 Điểm yếu đã biết của chính kế hoạch (để reviewer soi)
1. **Giả định pool session (ADR-0029 A)** có thể phình diff của `RunService`. Phương án dự phòng: pool chỉ hai session (Claude, Codex) cho M3.
2. **Ánh xạ task ↔ backlog không 1-1** (M3-05 phần lớn đã đủ trên mock; M3-T14 và M3-T27 là phần còn lại). Reviewer nên kiểm xem có task nào nên gộp.
3. **Đường găng đi qua ba migration tuần tự và R2-44**: nếu run 2 trượt thì M3 trượt; mục 6.1 ghi đường lùi nhưng đường lùi không tính là "registry".
4. **UI 11 task tuần tự một làn** là nút cổ chai; chỉ M3-T21 đến T23 chạy sớm được.
5. **Chưa ước lượng thời gian**; không bịa deadline (git-delivery). Có thể thêm kích cỡ S/M/L khi owner duyệt.
6. **Q2 (Claude làm provider đầu tiên)** là lựa chọn của người lập, dựa vào lượng quan sát; owner có thể chọn Codex.

## 1. Review của TL / session cha
_Chưa có._ Cần xác nhận: phạm vi đợt, ADR đề xuất, mặc định Q1–Q11, cách cấp số migration, việc tách làn UI.

## 2. Review bảo mật (Security)
_Chưa có._ Cần duyệt trước khi code: env tiêm theo account (M3-T03, ADR-0031), cờ chặn hooks/MCP của repo (M3-T12), danh sách method Codex được phép (M3-T13), chính sách kênh `stable` cho gói first-party (Q4), quy trình chạy CLI thật (plan.md 8.3). Mọi task mở mạng, chạy CLI thật hay đụng credential phải qua Security (ADR-0016 #4).

## 3. Review từng task
Mẫu (điền khi task lên SUBMITTED, QA độc lập ở pha test):

```
### M3-Txx — <tên> (<người review>, <ngày>)
Verdict: PASS | FAIL | BLOCKED | PROVISIONAL-mock
Test đã chạy: <lệnh> → exit <n>, <số pass/fail>
Loại dữ liệu: thật | schema | mock-tay | sentinel | tổng hợp
Finding: <ID> · <Major|Minor|Info> · <file:dòng> · <evidence> · <ảnh hưởng> · <cách sửa>
Rủi ro còn lại:
Bước tiếp:
```

| Task | Review | Verdict | Finding mở |
|---|---|---|---|
| M3-T00…T50 | chưa có | — | — |

### M3-T21 — Hạ tầng i18n (TL, tự review, 2026-12-04)
Verdict: PROVISIONAL (đợt này không viết test mới, ADR-0028; test cũ xanh, snap có)
Test đã chạy: `cargo test -p emza-desktop -p emza-design-system --offline --locked` → exit 0, 80 + 469 pass, 0 fail; fmt, clippy `-D warnings`, `check-ui-kit` (67 file), `check-architecture`, `secret-scan` → exit 0. Evidence (`docs/delivery/runs/M3/evidence/i18n-infra/README.md`)
Loại dữ liệu: tổng hợp (catalog viết tay; JA là dịch máy chưa người bản ngữ duyệt)
Finding: I-1 · Info · `apps/desktop/src/shell/settings.rs` · bốn lựa chọn ngôn ngữ không vừa cạnh nhãn ở 420 (`t22_minimum_width_fits_without_cut_text` bắt) · hàng chỉ có điều khiển, tiêu đề mục đã nói tên · xong
Finding: I-2 · Info · `crates/design-system` · nhãn a11y của DS vẫn tiếng Việt viết thẳng, DS không gọi được `apps/desktop::i18n` · T22 phải chọn: tham số nhãn hay dời `Locale`/`t` xuống DS · mở
Rủi ro còn lại: bản JA dịch máy (Q8); phông/ngắt dòng JA ngoài máy dev Unknown (R9); `locale` ở prefs là tạm tới R2-22; view có `memo` phải đưa ngôn ngữ vào version khi chuyển khóa (T22).
Bước tiếp: T22 (chuyển hết chuỗi), T23 (JA đầy đủ).

### M3-T22 — Chuyển chuỗi sang khóa (VI) (TL, tự review, 2026-12-04)
Verdict: PROVISIONAL (đợt này không viết test mới, ADR-0028; test cũ xanh, snap và cây trợ năng giống hệt trước)
Test đã chạy: `cargo test -p emza-desktop -p emza-design-system --offline --locked` → exit 0, 80 + 469 pass, 0 fail (2 ignored: cần daemon thật); fmt, clippy `-D warnings`, `check-ui-kit` (78 file), `check-architecture`, `secret-scan` → exit 0. Snap trước và sau (23 cảnh, 1108 × 716, 1x, sáng và tối): 23/23 giống hệt điểm ảnh, 23/23 cây trợ năng giống hệt byte. Evidence (`docs/delivery/runs/M3/evidence/i18n-strings/README.md`)
Loại dữ liệu: tổng hợp (catalog VI là chính chữ cũ; EN và JA chưa có khóa ngoài Cài đặt, T23)
**Cách lấy chuỗi cho nhãn của `crates/design-system` (lựa chọn và lý do, theo yêu cầu):** chuyển phần tra khóa vào DS (`emza_design_system::i18n`), không truyền chuỗi đã dịch qua tham số. Lý do: component có chữ riêng (banner kết nối, chân run, thanh trạng thái, giá trị Unknown, nhãn ✕ của thẻ, kẹp giấy) sẽ phải đổi chữ ký hoặc nhận struct nhãn, mọi chỗ gọi và test của DS đổi theo, và một nhãn quên truyền sẽ mất lặng lẽ; còn tra khóa trong DS không đổi chữ ký (hai hằng thành hàm), component luôn có chữ. DS không phụ thuộc app (kiểm kiến trúc xanh), không thêm dependency, khóa DS có tiền tố `ds.`. So sánh đầy đủ ở README của evidence.
Finding: J-1 · Info · `apps/desktop/src/i18n/mod.rs` · chuỗi tra T21 "chọn, en, khóa" hiện khóa thô ở mọi màn chưa dịch khi catalog EN và JA gần như trống · đổi thành chọn, en, **vi**, khóa (dòng M3-T23 đã nói "en rồi VI") · xong
Finding: J-2 · Minor · chữ lưu trong state rồi mới vẽ bị đóng băng theo ngôn ngữ lúc lưu · chữ cố định nay lưu dưới dạng khóa và vẽ bằng `t(..)` (mọi lý do của `Stage`, chi tiết quá lớn, token Unknown, `Load::Failed`, `Feed::note`, `create_error`, `composer_error` từ hằng của chat); còn đóng băng: câu "tin quá dài" (có số), các `safe_error(code).1` dự phòng trong `chat/live.rs` (đi vào `Load::Failed`, `Feed::note`, `create_error`, `Feed::composer_error`), `title::display` (tiêu đề rỗng thành "(không tên)" lúc lưu), tên tệp dán và dự phòng "tệp" (dữ liệu gửi sang daemon) · mở · sửa: `safe_error::safe_key(code)` rồi đổi các chỗ gọi, lưu tiêu đề thô và thay lúc vẽ, quyết định tên tệp dán có theo ngôn ngữ hay không
Finding: J-3 · Info · hàng Leader tách chuỗi quanh `{name}` với `gap(XS)`; tên avatar của người dùng băm theo `format!("message-{name}")` nên màu avatar đổi theo ngôn ngữ khi "Bạn" được dịch; dấu `, ` và ` · ` của tên trợ năng nằm trong mã · mở (T23)
Finding: J-4 · Info · `workspace/feed.rs` · `virtual_rows_version(epoch)` của feed chưa có ngôn ngữ (thread đã có), đổi ngôn ngữ dựng lại feed nhờ băm nhãn nhóm, chưa đo · mở
Test có sẵn đổi assert: 18 chỗ, mỗi chỗ có lý do ở `evidence/i18n-strings/test-changes-*.md` (1 ở DS/shell/inspector, 0 ở workspace, 17 ở chat/attach; không xoá, không nới).
Rủi ro còn lại: EN và JA chưa có khóa (T23); JA là dịch máy chưa duyệt (Q8); phông JA ngoài máy dev Unknown (R9); số và ngày vẫn dạng Việt (`1,2 MB`, `dd-mm-yyyy`).
Bước tiếp: T23 (EN và JA đầy đủ, đo phông JA), sửa J-2 trước hoặc cùng T23.

## 4. Finding còn mở
Chưa có finding nào (chưa chạy code). Dòng Unknown ở mục 0.2 là rủi ro đã biết, không phải finding.

## 5. Chấm exit gate (điền ở M3-T50)
| ID | Verdict | Evidence | Ghi chú |
|---|---|---|---|
| G3-1 … G3-12 | NOT RUN | — | Bảng và quy tắc verdict ở `plan.md` mục 8 |

**Verdict M3:** chưa chấm. Không tự đánh dấu pass nếu thiếu bằng chứng (CLAUDE.md).

## 6. Báo cáo khi kết thúc milestone (mẫu theo CLAUDE.md)
- Đạt gì:
- Chưa đạt gì:
- Evidence (lệnh, exit code, file):
- Rủi ro:
- Bước tiếp theo:
