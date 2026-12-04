# Slice 1 — Screen specification (first UI vertical slice)

Sources: `docs/ui/workspace.md`, `docs/ui/composer-workbench.md`, `docs/product/requirements.md` (R03, R05, R08, R13), `docs/product/mvp-scope.md`, `glossary.md`.
Audience: Dev-7/Dev-8 building on Rune. ASCII mockups; colour/spacing tokens follow `workspace.md` (4px grid, radius 4/6/8/12, Lucide).

## 0. Scope

**In slice 1:** S1 Shell · S2 group/thread sidebar · S3 single-bot chat · S4 Composer · S5 minimal run inspector · S6 connection/error banner.
**Outside slice 1 (non-goals):** Tasks/Changes/Artifacts/Members tabs (disabled tabs only), terminal, workbench/file viewer, My Work/Calendar (disabled sidebar entries), team/multi-bot, fork/compact/schedule, multi-bot @mention, marketplace, docking, multi-window. No fake values for quota/token/cost.

**Assumptions (stated explicitly, not verified):** providers emit an event stream through a plugin (delta/tool/usage/end/error). It is not known which providers report usage or support steering or native resume → everything that depends on them has an `Unknown` state/hidden button (see §7). IME on Rune has not been confirmed by a POC → it has its own acceptance (A-IME) and is a blocker if it fails.

## 1. Main flow

```
Open app → S1 Shell
  ├─ no project yet  → Empty: "Create project" (pick a folder + 1 Leader bot)
  └─ has a project → S2 pick a Group → pick a Thread (or Cmd N to create a new thread)
        → S3 Chat: type (S4) → Enter sends → Streaming
              ├─ Stop/Esc → Interrupted (keeps what was received)
              ├─ Provider error → Error + Retry
              ├─ Runtime connection lost → S6 Banner, draft kept, automatic reconnect
              └─ Click the message footer → S5 run Inspector
```
Closing the client does not stop the runtime (R02): reopening must show running/finished runs with the correct status.

## 2. S1 — Main shell

```
┌───────────────────────────────────────────────────────────────────────┐
│ ● ● ●   Emza · <project>                    [●Connected] [⌘K] [⚙]    │ titlebar 40
├────────────┬──────────────────────────────────────────┬───────────────┤
│ 260 (200–  │ ──────────────────────────────────────── │ (hidden by    │
│ 360)       │ MESSAGE LIST                             │  default)     │
│            │                                          │ 360 (320–480) │
│            │                                          │               │
│            │ ──────────────────────────────────────── │               │
│            │ COMPOSER                                 │               │
└────────────┴──────────────────────────────────────────┴───────────────┘
- Default: sidebar + chat. Inspector closed (no clutter, per workspace.md). No terminal.
- Illustrative breakpoints 1440/1100/800/560: <1100 the inspector becomes a right overlay; <800 the sidebar becomes a 48px rail; <560 single pane (the sidebar is a drawer). The composer is never clipped; the message list scrolls internally.
- Shortcuts: ⌘K palette (slice 1 only: switch thread, new thread, open settings), ⌘N new thread, ⌘, settings (placeholder), ⌘⇧I toggle inspector, Esc stops the run (when the composer has focus and a stream is active).
- Dark theme by default `#141517/#1B1C1F/#202226`, accent `#10B981`; light per the workspace.md table. Follows the OS, can be changed.
- Titlebar connection badge: `Connected` (green) / `Reconnecting…` (yellow) / `Disconnected` (red) — with text, not colour alone.
- Titlebar badge kết nối: `Connected` (xanh) / `Reconnecting…` (vàng) / `Disconnected` (đỏ) — kèm chữ, không chỉ màu.
**S1 states:**
| State | Display |
| State | Hiển thị |
| Loading (startup) | Shell frame + sidebar skeleton; chat pane "Connecting to the runtime…" |
| Empty (0 projects) | Centre of the screen: "No projects yet" + **Create project** button; the sidebar has only Settings |
| Runtime not running | S6 banner of type `runtime-down`, button "Restart runtime" |
| Ready | as in the mockup |
| Ready | như mockup |
**S1 acceptance**
- S1-1 Startup → shell shown ≤ 1 s (frame), skeleton until data arrives; no white screen.
- S1-2 Resize down to 560 px: the composer is not clipped, no page-wide horizontal scroll.
- S1-3 Inspector closed on first open; open/closed state and sidebar width are remembered per device.
- S1-4 Dark/light switch instantly, main text contrast ≥ 4.5:1 (also check secondary `#A1A4AE` on `#202226`).
- S1-5 Tab order: sidebar → header → message list → composer → inspector; visible focus ring.
- S1-5 Thứ tự Tab: sidebar → header → message list → composer → inspector; focus ring nhìn thấy được.
- S1-6 Reduced motion: disables streaming animation/skeleton shimmer.

## 3. S2 — Sidebar (group / thread)

```
┌─ SIDEBAR ───────────────┐
│ [▾ Project: emza     ]  │ project switcher
│ [🔍 Find thread…  ⌘K ]  │
│ ─ Personal ──────────── │
│  ✉ Inbox        (soon)  │  disabled + tooltip "Not in this version yet"
│  ☑ My Work      (soon)  │
│  📅 Calendar    (soon)  │
│ ─ Groups ──────[+ new]─ │
│ ▾ # general             │
│   📌 Shell design     ● │  pin, ● = unread
│   Fix login bug  2 ◐    │  ◐ = running, 2 = replies
│   Weekly report   ✓     │  ✓ = done
│   Build error     ⚠     │  ⚠ = error
│ ▸ # research            │
│ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ │
│ ⚙ Settings              │
└─────────────────────────┘
```
Thread row (32 tall, 2 lines in the comfortable density): title (1 line, ellipsis) · relative time · status (idle / running / done / error) · unread dot · reply count · mention badge (`@` – slice 1 shows it only if the data has it). Pinned threads go to the top of the group. Sorting: pinned, then most recent activity.

**Behaviour:** click selects a thread (opens S3, keeps the previous thread's draft); right click: Pin/Unpin, Rename, Archive (with confirmation). Group collapse remembers its state. Search filters by title (client-side, slice 1); typing Vietnamese with diacritics or Japanese matches correctly, case-insensitive; matching without diacritics is a nice-to-have.

**States:** Loading = 5 skeleton rows · Empty group = "No threads yet. ⌘N to start" · Empty search = "No threads match “{q}”" · Load error = "Could not load the list" + Retry · Runtime disconnected = keep the cached list, slightly dimmed, cache badge "Stale data".

**S2 acceptance**
- S2-1 Selecting a thread → S3 shows the right title/history; a running thread shows ◐ updating without a reload.
- S2-2 The unread dot disappears when the thread is opened and scrolled to the end; the reply count is correct.
- S2-3 Keyboard navigation: ↑/↓ select, Enter opens, → / ← expand/collapse a group; each row has a complete aria-label "name, status, unread".
- S2-4 A 200-character title (Vietnamese/Japanese) is ellipsised and does not push the layout.
- S2-5 1,000 threads scroll smoothly (virtualised); switching threads makes no LLM call.
- S2-6 The Inbox/My Work/Calendar entries cannot be clicked and report no error.

## 4. S3 — Chat with 1 bot

```
┌ Thread header ─────────────────────────────────────────────────────┐
│ Shell design          Bot: Leader-A (claude)  ● Running   [ⓘ] [⋯] │
│ [Chat] [Tasks·] [Changes·] [Artifacts·] [Members·]   (· = disabled)│
├────────────────────────────────────────────────────────────────────┤
│                                    ┌───────────────────────────┐   │
│                                    │ Build the sidebar…      U │   │ user, right
│                                    └───────────────────────────┘   │
│ ┌──────────────────────────────────────────────────────────┐       │
│ │ ◆ Leader-A                                       10:42   │       │ bot, left
│ │ Read workspace.md. Plan: …▍                              │       │ ▍ = streaming
│ │ ▸ Tool: read_file docs/ui/workspace.md  ✓ 0.3s           │       │ collapsed activity
│ │ ─ 12.4s · tokens: Unknown · 3 steps ─────────────────    │       │ footer, click → S5
│ └──────────────────────────────────────────────────────────┘       │
│                              [↓ New messages]                      │
├────────────────────────────────────────────────────────────────────┤
│ COMPOSER (S4)                                                      │
└────────────────────────────────────────────────────────────────────┘
Content rules (per workspace.md): by default only the Leader/bot answer is shown; internal activity (tool calls, provider-supplied thinking summaries) is collapsed under `▸` and can be expanded. **Do not show or promise “hidden reasoning”**; show only what the provider actively emits.
Quy tắc nội dung (theo workspace.md): mặc định chỉ hiện câu trả lời của Leader/bot; hoạt động nội bộ (tool call, thinking-summary do provider cung cấp) thu gọn dưới `▸`, mở rộng được. **Không hiển thị hay hứa “hidden reasoning”**; chỉ hiện nội dung provider chủ động phát ra.
**A message has:** avatar/name, time, content (basic markdown: paragraphs, lists, code blocks with copy, links, tables scrolling horizontally inside their block), attachments (chips), a footer `duration · tokens · steps` (click opens S5). Hover actions (slice 1): Copy, Quote, Retry (only for failed/interrupted bot messages), Inspect. Forward/Fork/Reminder/Pin/Export/Delete: outside the slice (not rendered).
**Message gồm:** avatar/tên, giờ, nội dung (markdown cơ bản: đoạn, danh sách, code block có copy, link, bảng cuộn ngang trong khối), file đính kèm (chip), footer `thời lượng · token · số bước` (click mở S5). Hành động hover (slice 1): Copy, Quote, Retry (chỉ message bot lỗi/interrupted), Inspect. Forward/Fork/Reminder/Pin/Export/Delete: ngoài slice (không render).
### State machine of a run (bot message)
### Máy trạng thái của một run (bot message)
```
queued → starting → streaming ⇄ tool-running → completed
                      │  └→ interrupting → interrupted
                      └→ failed(error)           ; disconnected → (reconnecting → resumed | lost)
| State | Display | Controls |
| Trạng thái | Hiển thị | Điều khiển |
|---|---|---|
| Empty thread | "Bắt đầu với Leader-A" + 3 gợi ý prompt (tĩnh) + hint ⌘N | Composer enabled |
| Loading history | 4 skeleton message; composer enabled | — |
| Queued/starting | Bubble bot "Đang khởi động…" (spinner), hiện sau ≤ 100 ms | Nút **Stop** |
| Streaming | Text append theo delta, con trỏ ▍, header ● Running; tự cuộn nếu user đang ở đáy | **Stop** (thay Gửi) |
| Tool-running | Dòng `▸ Tool: <tên> …` spinner + thời gian chạy | Stop |
| Completed | Bỏ ▍, footer hiện; header ● Idle | — |
| Interrupting | "Đang dừng…" (≤ 5 s, quá thời gian → "Dừng chưa xác nhận" + Thử lại/ Bỏ qua) | Stop disabled |
| Interrupted | Giữ nguyên text đã nhận + nhãn "Đã dừng bởi bạn" + nút Retry. Tool đã chạy xong **không** bị hoàn tác; ghi chú "Side effect đã xảy ra không được hoàn tác" nếu có tool ghi | Retry |
| Failed | Khối lỗi trong bubble: mã lỗi + câu dễ hiểu (vd "Provider từ chối: quota" / "Hết thời gian") + [Retry] [Xem chi tiết → S5 Raw]. Text partial giữ lại | Retry |
| Disconnected giữa stream | Bubble gắn "Mất kết nối — run có thể vẫn đang chạy trên runtime" (không nói đã dừng); S6 hiện; khi nối lại → đồng bộ lại từ log: Streaming tiếp / Completed / Lost | — |
| Lost (không khôi phục được) | "Không xác định được kết quả run" + giữ partial + Retry; không giả Completed | Retry |

**Interrupt:** Stop (nút hoặc Esc khi composer focus) gửi lệnh interrupt; UI chuyển Interrupting ngay (optimistic), chốt Interrupted chỉ khi runtime xác nhận. Gửi tin mới khi đang chạy: slice 1 chỉ **“Dừng rồi gửi”** (interrupt & send) — hoặc xếp hàng nếu runtime hỗ trợ queue; **steer** ẩn trừ khi provider báo hỗ trợ (Unknown → không hiện).

**Acceptance S3**
- S3-1 Gửi tin → bubble user xuất hiện ngay (≤ 50 ms), bubble bot "starting" ≤ 100 ms, delta đầu hiển thị khi nhận (không đệm toàn bộ).
- S3-2 Streaming 5.000 ký tự không giật; UI thread không block > 16 ms/frame ở máy chuẩn (đo bằng POC Rune).
- S3-3 User cuộn lên khi đang stream → không bị kéo xuống; hiện nút "↓ Tin mới"; click về đáy và bật auto-follow.
- S3-4 Stop khi streaming: ≤ 300 ms hiện "Đang dừng…"; khi runtime xác nhận → Interrupted, text partial còn nguyên; không còn delta nào append sau đó.
- S3-5 Stop mà runtime không xác nhận trong 5 s → hiện "Dừng chưa xác nhận", không tự coi là đã dừng.
- S3-6 Lỗi provider (inject lỗi giả) → khối lỗi có mã + Retry; Retry tạo run mới, không ghi đè message lỗi.
- S3-7 Ngắt kết nối runtime giữa stream: S6 hiện ≤ 2 s; draft composer không mất; sau reconnect trạng thái khớp runtime (Streaming/Completed/Lost), không trùng lặp text.
- S3-8 Đóng cửa sổ rồi mở lại khi run đang chạy → thấy run tiếp tục (R02), nếu runtime hỗ trợ; nếu chưa → hiển thị Lost/Unknown, không im lặng.
- S3-9 Code block copy hoạt động; bảng rộng cuộn ngang trong khối; message Việt/Nhật xuống dòng đúng, không clip.
- S3-10 Thread rỗng, thread 2.000 message (virtualized, cuộn mượt), thread đang loading đều có trạng thái đúng.
- S3-11 Screen reader: vùng stream là `aria-live=polite`, đọc theo khối (không đọc từng ký tự); trạng thái run được đọc ("Đang trả lời", "Đã dừng", "Lỗi").
- S3-12 Không có UI nào gợi ý chain-of-thought ẩn; "Thinking" chỉ hiện nếu provider phát ra như nội dung hiển thị được.

## 5. S4 — Composer

```
┌────────────────────────────────────────────────────────────────────┐
│ [📎 doc.pdf ✕] [🖼 shot.png ✕]  [Quote: “…” ✕]                    │ chip hàng
│ ┌────────────────────────────────────────────────────────────────┐ │
│ │ Nhập tin nhắn… (Enter gửi · Shift+Enter xuống dòng)            │ │ 1–8 dòng, rồi scroll
│ └────────────────────────────────────────────────────────────────┘ │
│ [📎] [@]            Context: Unknown ⓘ   Model: <từ provider>  [➤] │
└────────────────────────────────────────────────────────────────────┘
                                                      (đang chạy: [■ Stop])
```
**Slice 1 hỗ trợ:** text nhiều dòng, **IME Việt (Telex/VNI) & Nhật (hiragana→kanji)**, đính kèm file (nút 📎, drag & drop, dán ảnh clipboard), quote một message, giữ draft. **Chưa làm:** rich text @bot/team/worker, #ref, slash commands (gõ `/` là text thường), parallel dispatch, schedule.
`@` nút là placeholder disabled (1 bot duy nhất = Leader).

**Quy tắc gửi:** Enter gửi, Shift+Enter xuống dòng; **khi đang IME composition (có vùng gạch chân/preedit) Enter chỉ xác nhận ký tự, KHÔNG gửi.** Tùy chọn Settings “Cmd+Enter để gửi” (placeholder). Không gửi khi rỗng/chỉ khoảng trắng và không có đính kèm. Giới hạn: tin nhắn > 100.000 ký tự → cảnh báo, không cắt âm thầm.

**Đính kèm:** từ Finder (drag/drop) = *import bản sao vào attachment của thread*; (workspace ref `#file` ngoài slice). Ảnh dán từ clipboard → chip có thumbnail. Chip hiện tên, kích thước, loại, ✕ xoá. Giới hạn mặc định (cấu hình, ghi rõ ở UI): 10 file, 20 MB/file — vượt → chip đỏ "Quá lớn (25 MB > 20 MB)" và chặn gửi tới khi bỏ. Loại không hỗ trợ → chip cảnh báo "Provider có thể không đọc được" (vì khả năng provider Unknown) nhưng vẫn cho gửi. File không đọc được/bị xoá/thiếu quyền → chip lỗi + lý do.

**Context preview ("Context: Unknown ⓘ")**: hiển thị mức dùng context chỉ khi provider báo giá trị đo được: `Context: 42.1k tokens (provider-reported)`. Không có → chữ **`Unknown`** (xám, không số, không thanh phần trăm). **Lô 15 (2026-12-03, owner):** ở composer là một dòng chữ mờ không nền, bằng tiếng Việt: **"Ngữ cảnh: chưa rõ"** (có giá trị: "Ngữ cảnh: 42.1k tokens (đo được)"); vẫn là chữ, không số, không "—", lý do ở tooltip. Footer run và Inspector còn viết `Unknown`; nhãn "(observed)" nay là "(đo được)" ở mọi nơi. Tooltip: "Provider này không báo mức dùng context." Tuyệt đối không ước lượng ẩn; nếu có ước tính từ client phải gắn nhãn `~ ước tính`.

**Trạng thái:** Idle (placeholder) · Focus (viền accent) · Composing IME (preedit hiển thị đúng vị trí con trỏ, cửa sổ ứng viên bám con trỏ) · Has draft (nút Gửi bật) · Sending (disabled ≤ 1 tick, rồi chuyển Stop) · Running (nút **Stop**, vẫn gõ được; Enter → hỏi "Dừng rồi gửi / Xếp hàng(nếu hỗ trợ) / Huỷ") · Disconnected (vẫn gõ được; nút Gửi disabled + tooltip "Chưa kết nối runtime"; draft giữ) · Error gửi (toast + tin giữ nguyên trong composer, không mất) · Attachment uploading (chip có progress; Gửi chờ xong) .

**Draft:** lưu theo thread, sống qua chuyển thread/resize/đóng app; xoá khi gửi thành công. Gửi thất bại → draft + đính kèm phục hồi nguyên vẹn.

**Acceptance S4**
- A-IME-1 Telex: gõ `Tiếng Việt` (`Tieesng Vieetj`) ra đúng "Tiếng Việt", không mất/nhân đôi ký tự, không nhảy con trỏ.
- A-IME-2 VNI: `Tie6ng Vie6t5` → "Tiếng Việt".
- A-IME-3 Nhật: hiragana → Space chuyển kanji → Enter xác nhận *không gửi tin*; Enter lần hai (sau khi hết preedit) mới gửi. Vùng ứng viên IME xuất hiện sát con trỏ, kể cả khi composer cao nhiều dòng và khi ở rìa dưới màn hình.
- A-IME-4 Backspace/xoá giữa preedit, chọn-và-thay-thế, undo/redo (⌘Z) không phá văn bản có dấu; dán văn bản Việt/Nhật/emoji hiển thị đúng; NFC/NFD không làm sai độ dài hay so khớp (chuẩn hoá NFC khi gửi).
- A-IME-5 Composer giữ preedit khi stream bot đến làm message list cập nhật (không mất focus/preedit).
- **Nếu A-IME-1..3 fail trên Rune → blocker, ghi ADR/POC; không thay stack âm thầm** (CLAUDE.md).
- S4-1 Enter gửi; Shift+Enter xuống dòng; rỗng không gửi.
- S4-2 Composer tự cao 1–8 dòng rồi scroll nội bộ; không đẩy message list ra ngoài màn hình.
- S4-3 Kéo thả 3 file + dán 1 ảnh → 4 chip đúng tên/kích thước; ✕ xoá từng chip; vượt giới hạn bị chặn có thông báo cụ thể.
- S4-4 Chuyển thread rồi quay lại → draft + chip còn nguyên; khởi động lại app → draft text còn (đính kèm file còn nếu file tồn tại, nếu không báo chip lỗi).
- S4-5 Mất kết nối: gõ được, Gửi bị khoá, draft không mất; nối lại → Gửi bật, không tự gửi.
- S4-6 Context hiển thị `Unknown` khi provider không trả số; test với provider giả không có usage phải ra đúng chữ Unknown, không "0" hay "—%".
- S4-7 Mọi control có nhãn a11y; Tab thứ tự: ô nhập → 📎 → @ → Gửi/Stop; vùng chạm ≥ 28×28 (desktop) .
- S4-8 Resize/chuyển view không làm mất draft, scroll, preedit, và không kích hoạt LLM call.

## 6. S5 — Inspector run (tối giản)

Mở bằng click footer message, hành động Inspect, hoặc ⌘⇧I (inspect run mới nhất của thread). Panel phải 360px. Tối giản = 4 tab trong 8 tab của spec đầy đủ; các tab còn lại (Requests, Context, Files, Tools chi tiết) ngoài slice.

```
┌ Run #a3f2 · Leader-A ─────────────────────── [✕] ┐
│ Status: ● Completed   Started 10:42:03            │
│ [Overview] [Timeline] [Tools] [Raw Events]        │
├───────────────────────────────────────────────────┤
│ OVERVIEW                                          │
│ Thread → Instance → Worker → Session → Run        │ breadcrumb
│ Provider/Model : claude / <id provider báo>       │
│ Queue wait     : 0.2 s                            │
│ TTFT           : 1.4 s                            │
│ Stream time    : 9.8 s                            │
│ Total          : 12.4 s                           │
│ ─ Usage (observed) ─                              │
│ Input tokens   : Unknown                          │
│ Output tokens  : Unknown                          │
│ Cost           : Unknown                          │
│ Quota          : Unknown                          │
│ ⓘ "Unknown = provider không báo. Emza không ước   │
│   tính ngầm."                                     │
│ Error          : —   (hoặc mã + thông điệp)       │
└───────────────────────────────────────────────────┘
```
- **Overview:** như trên. Mỗi số có nhãn nguồn: `observed` (provider/runtime báo), `estimated` (gắn `~`, chỉ khi có phương pháp được ghi tài liệu), `Unknown`. Slice 1 mặc định **không estimate**.
- **Timeline:** danh sách span theo thời gian (queued, starting, TTFT, streaming, tool X, end) với offset/độ dài; click span lọc Raw Events.
- **Tools:** danh sách tool call: tên, trạng thái (running/ok/error), thời lượng, input/output **thu gọn, cắt ở 2 KB** + "Xem toàn bộ" (đã redact).
- **Raw Events:** list event theo seq, JSON xem được, nút copy; **redaction bắt buộc** trước khi hiển thị (token/secret/header auth → `«redacted»`). Có chú thích "Đã redact N trường".
- Không có tab/nhãn nào ngụ ý "suy luận ẩn".

**Trạng thái:** Loading (skeleton) · Run đang chạy (cập nhật live, total hiển thị đồng hồ chạy, các trường chưa có = "…" chứ không phải Unknown) · Completed · Failed (hiện error ở đầu Overview, màu danger + chữ) · Interrupted · Disconnected (đóng băng, nhãn "Dữ liệu tới lúc mất kết nối" + giờ) · Run không tìm thấy/đã bị dọn ("Run không còn dữ liệu") · Raw rỗng ("Chưa có event").

**Acceptance S5**
- S5-1 Click footer của message → inspector mở đúng run (khớp id); đóng bằng ✕/Esc trả focus về message.
- S5-2 Provider giả không trả usage → Input/Output tokens, Cost, Quota đều hiển thị chữ `Unknown`; không có số 0, không có thanh tiến trình. Footer message cũng ghi `tokens: Unknown`.
- S5-3 Provider giả có trả usage → hiển thị số kèm nhãn `observed`.
- S5-4 Mốc thời gian: queue/TTFT/stream/total khớp timestamp event thô (sai lệch < 1 ms trong test đơn vị).
- S5-5 Raw Events: inject event chứa chuỗi `Bearer abc123…`/key giả → không xuất hiện ở UI hay copy; hiển thị `«redacted»`.
- S5-6 Run đang stream: Timeline/Raw cập nhật live không làm giật chat.
- S5-7 Run failed: lỗi hiển thị ở Overview + Raw có event lỗi tương ứng.
- S5-8 Tool output 1 MB không treo UI (cắt + "xem toàn bộ" tải lười).
- S5-9 <1100 px inspector là overlay, đóng không mất trạng thái chat.

## 7. S6 — Trạng thái kết nối & lỗi toàn cục

Banner mỏng (cao 32) dưới titlebar, không chiếm composer:

| Loại | Văn bản | Màu/icon | Hành động |
|---|---|---|---|
| reconnecting | "Mất kết nối runtime. Đang thử lại (lần 3)…" | warning + spinner | [Thử ngay] |
| disconnected | "Không kết nối được runtime. Run đang chạy có thể vẫn tiếp tục." | danger | [Thử lại] [Chi tiết] |
| runtime-down (local) | "Runtime cục bộ chưa chạy." | danger | [Khởi động] |
| restored | "Đã kết nối lại." (tự ẩn sau 3 s) | emerald | — |
| provider-error (toàn cục) | "Provider <tên> gặp lỗi xác thực/ quota" | danger | [Mở Settings] (placeholder) |
| quota-unknown | (không banner) — chỉ hiển thị `Unknown` ở S4/S5 | — | — |

Backoff: 1, 2, 4, 8, 15 s (cap 15 s), vô hạn lần nhưng hiển thị lần thử; nút "Thử ngay" reset backoff. Lỗi không bao giờ là modal chặn trừ xác nhận phá huỷ.

**Acceptance S6**
- S6-1 Kill runtime → banner ≤ 2 s; nút Gửi khoá; chat/draft vẫn dùng được.
- S6-2 Bật lại runtime → banner restored; trạng thái run đồng bộ (không trùng message); S2 làm mới.
- S6-3 Banner đọc được bằng screen reader (role=status); màu luôn đi kèm chữ/icon.

## 8. Quy ước hiển thị “Unknown”

1. `Unknown` = chữ nguyên văn, màu secondary, có ⓘ tooltip nêu lý do ("provider không báo", "chưa đo").
2. Không dùng 0, "—", "N/A", ước lượng hay thanh phần trăm thay cho Unknown.
3. Số `estimated` luôn có `~` và nhãn; số `observed` có nhãn nguồn.
4. Áp dụng cho: token (input/output/context), cost, quota, khả năng provider (steer, resume), kết quả run Lost.
5. Dùng chung 1 component `UnknownValue` (Rune) để test snapshot một chỗ.

## 9. Dữ liệu cần từ runtime/provider (hợp đồng UI ↔ core, để TL/Dev-2 xác nhận)

| UI cần | Event/field tối thiểu | Nếu thiếu |
|---|---|---|
| Streaming | `run.started`, `message.delta{seq,text}`, `run.completed`, `run.failed{code,message}` | Không dựng được slice → blocker |
| Interrupt | `run.interrupt` + ack `run.interrupted` | Ẩn Stop, ghi blocker |
| Tool activity | `tool.started/finished{name,duration,io}` | Không hiện hoạt động |
| Usage | `usage{input,output,source}` | `Unknown` |
| Timing | timestamp mỗi event | Timeline thiếu → "Unknown" |
| Reconnect | `since_seq` replay cho thread/run | Lost + Retry |
| Capabilities | `provider.capabilities{steer,queue,resume}` | coi là không hỗ trợ, ẩn |

## 10. Checklist bàn giao cho Dev-7/Dev-8

- [ ] Component dùng chung: `ThreadRow`, `MessageBubble`, `RunFooter`, `StreamText`, `ComposerInput`, `AttachmentChip`, `ConnectionBanner`, `UnknownValue`, `InspectorTab`.
- [ ] Tokens màu/khoảng cách lấy từ design system (không hardcode hex trong view).
- [ ] Mỗi màn có đủ: empty / loading / streaming / error / disconnected (bảng ở từng mục).
- [ ] Fixture provider giả: có-usage, không-usage, lỗi, chậm, ngắt giữa stream, không hỗ trợ interrupt — để chạy acceptance mà không cần provider thật/credential thật.
- [ ] A-IME chạy trên máy thật với bộ gõ macOS Telex, VNI, Nhật (Hiragana) và ghi kết quả vào `STATUS.md`.
- [ ] Không hardcode provider/model/bot trong UI; dữ liệu từ runtime.

## 11. Câu hỏi mở (chưa chốt, mặc định đã chọn)

| # | Câu hỏi | Mặc định dùng |
|---|---|---|
| Q1 | Provider có hỗ trợ steer/queue khi đang chạy? | Không; chỉ “Dừng rồi gửi” |
| Q2 | Giới hạn đính kèm 10 file / 20 MB | Dùng, cấu hình được |
| Q3 | Rune có IME đủ cho Telex/VNI/Nhật? | Chưa biết → A-IME là gate, fail = blocker |
| Q4 | Run còn sống sau khi đóng client có khả thi ở slice 1? | Hiển thị đúng nếu runtime có; không thì Lost/Unknown |
| Q5 | Markdown render trong chat: phạm vi | Cơ bản (đoạn, list, code, link, bảng) |
