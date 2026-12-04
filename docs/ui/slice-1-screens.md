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
│ SIDEBAR    │ THREAD HEADER                            │ INSPECTOR     │
│ 260 (200–  │ ──────────────────────────────────────── │ (hidden)      │
│ 360)       │ MESSAGE LIST                             │ 360 (320–480) │
│            │                                          │               │
│            │ ──────────────────────────────────────── │               │
│            │ COMPOSER                                 │               │
└────────────┴──────────────────────────────────────────┴───────────────┘
```
- Default: sidebar + chat. Inspector closed (no clutter, per workspace.md). No terminal.
- Illustrative breakpoints 1440/1100/800/560: <1100 the inspector becomes a right overlay; <800 the sidebar becomes a 48px rail; <560 single pane (the sidebar is a drawer). The composer is never clipped; the message list scrolls internally.
- Shortcuts: ⌘K palette (slice 1 only: switch thread, new thread, open settings), ⌘N new thread, ⌘, settings (placeholder), ⌘⇧I toggle inspector, Esc stops the run (when the composer has focus and a stream is active).
- Dark theme by default `#141517/#1B1C1F/#202226`, accent `#10B981`; light per the workspace.md table. Follows the OS, can be changed.
- Titlebar connection badge: `Connected` (green) / `Reconnecting…` (yellow) / `Disconnected` (red) — with text, not colour alone.

**S1 states:**
| State | Display |
|---|---|
| Loading (startup) | Shell frame + sidebar skeleton; chat pane "Connecting to the runtime…" |
| Empty (0 projects) | Centre of the screen: "No projects yet" + **Create project** button; the sidebar has only Settings |
| Runtime not running | S6 banner of type `runtime-down`, button "Restart runtime" |
| Ready | as in the mockup |

**S1 acceptance**
- S1-1 Startup → shell shown ≤ 1 s (frame), skeleton until data arrives; no white screen.
- S1-2 Resize down to 560 px: the composer is not clipped, no page-wide horizontal scroll.
- S1-3 Inspector closed on first open; open/closed state and sidebar width are remembered per device.
- S1-4 Dark/light switch instantly, main text contrast ≥ 4.5:1 (also check secondary `#A1A4AE` on `#202226`).
- S1-5 Tab order: sidebar → header → message list → composer → inspector; visible focus ring.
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
```
Content rules (per workspace.md): by default only the Leader/bot answer is shown; internal activity (tool calls, provider-supplied thinking summaries) is collapsed under `▸` and can be expanded. **Do not show or promise “hidden reasoning”**; show only what the provider actively emits.

**A message has:** avatar/name, time, content (basic markdown: paragraphs, lists, code blocks with copy, links, tables scrolling horizontally inside their block), attachments (chips), a footer `duration · tokens · steps` (click opens S5). Hover actions (slice 1): Copy, Quote, Retry (only for failed/interrupted bot messages), Inspect. Forward/Fork/Reminder/Pin/Export/Delete: outside the slice (not rendered).

### State machine of a run (bot message)
```
queued → starting → streaming ⇄ tool-running → completed
                      │  └→ interrupting → interrupted
                      └→ failed(error)           ; disconnected → (reconnecting → resumed | lost)
```
| State | Display | Controls |
|---|---|---|
| Empty thread | "Start with Leader-A" + 3 prompt suggestions (static) + ⌘N hint | Composer enabled |
| Loading history | 4 skeleton messages; composer enabled | — |
| Queued/starting | Bot bubble "Starting…" (spinner), shown within ≤ 100 ms | **Stop** button |
| Streaming | Text appended per delta, ▍ cursor, header ● Running; auto-scrolls if the user is at the bottom | **Stop** (replaces Send) |
| Tool-running | Line `▸ Tool: <name> …` spinner + run time | Stop |
| Completed | ▍ removed, footer shown; header ● Idle | — |
| Interrupting | "Stopping…" (≤ 5 s; past the timeout → "Stop not confirmed" + Retry/ Dismiss) | Stop disabled |
| Interrupted | Keeps the received text + label "Stopped by you" + Retry button. Tools that already finished are **not** rolled back; note "Side effects that already happened are not rolled back" if a writing tool ran | Retry |
| Failed | Error block in the bubble: error code + a plain sentence (e.g. "Provider refused: quota" / "Timed out") + [Retry] [View details → S5 Raw]. Partial text is kept | Retry |
| Disconnected mid-stream | Bubble tagged "Connection lost — the run may still be running on the runtime" (does not say it stopped); S6 shown; on reconnect → resync from the log: Streaming continues / Completed / Lost | — |
| Lost (cannot be recovered) | "The run result could not be determined" + partial kept + Retry; never fakes Completed | Retry |

**Interrupt:** Stop (the button, or Esc while the composer has focus) sends an interrupt command; the UI switches to Interrupting immediately (optimistic) and settles on Interrupted only when the runtime confirms. Sending a new message while running: slice 1 offers only **“Stop and send”** (interrupt & send) — or queueing if the runtime supports a queue; **steer** is hidden unless the provider reports support (Unknown → not shown).

**S3 acceptance**
- S3-1 Sending a message → the user bubble appears immediately (≤ 50 ms), the bot "starting" bubble ≤ 100 ms, the first delta is shown when received (no buffering of the whole answer).
- S3-2 Streaming 5,000 characters without stutter; the UI thread never blocks > 16 ms/frame on the reference machine (measured with the Rune POC).
- S3-3 The user scrolls up while streaming → not pulled down; a "↓ New messages" button appears; clicking it returns to the bottom and turns auto-follow on.
- S3-4 Stop while streaming: "Stopping…" shown within ≤ 300 ms; when the runtime confirms → Interrupted, the partial text stays intact; no further delta is appended.
- S3-5 Stop without runtime confirmation within 5 s → shows "Stop not confirmed", never assumes it stopped.
- S3-6 Provider error (injected fake error) → error block with code + Retry; Retry creates a new run and does not overwrite the failed message.
- S3-7 Runtime disconnect mid-stream: S6 shown within ≤ 2 s; the composer draft is not lost; after reconnect the state matches the runtime (Streaming/Completed/Lost), with no duplicated text.
- S3-8 Closing the window and reopening while a run is active → the run is seen continuing (R02), if the runtime supports it; if not → shows Lost/Unknown, never silent.
- S3-9 Code block copy works; wide tables scroll horizontally inside their block; Vietnamese/Japanese messages wrap correctly, without clipping.
- S3-10 An empty thread, a 2,000-message thread (virtualised, smooth scrolling) and a loading thread all have the right state.
- S3-11 Screen reader: the stream region is `aria-live=polite`, read in blocks (not character by character); run states are announced ("Replying", "Stopped", "Error").
- S3-12 No UI suggests hidden chain-of-thought; "Thinking" is shown only if the provider emits it as displayable content.

## 5. S4 — Composer

```
┌────────────────────────────────────────────────────────────────────┐
│ [📎 doc.pdf ✕] [🖼 shot.png ✕]  [Quote: “…” ✕]                    │ chip row
│ ┌────────────────────────────────────────────────────────────────┐ │
│ │ Type a message… (Enter sends · Shift+Enter new line)           │ │ 1–8 lines, then scrolls
│ └────────────────────────────────────────────────────────────────┘ │
│ [📎] [@]            Context: Unknown ⓘ   Model: <provider>     [➤] │
└────────────────────────────────────────────────────────────────────┘
                                                      (running: [■ Stop])
```
**Slice 1 supports:** multi-line text, **Vietnamese (Telex/VNI) & Japanese (hiragana→kanji) IME**, file attachments (📎 button, drag & drop, pasting clipboard images), quoting a message, keeping drafts. **Not done:** rich text @bot/team/worker, #ref, slash commands (typing `/` is plain text), parallel dispatch, schedule.
The `@` button is a disabled placeholder (a single bot = Leader).

**Send rules:** Enter sends, Shift+Enter inserts a new line; **during IME composition (an underlined/preedit region is present) Enter only confirms the characters and does NOT send.** Settings option “Cmd+Enter to send” (placeholder). Nothing is sent when empty/whitespace-only without attachments. Limit: a message > 100,000 characters → warning, never silently truncated.

**Attachments:** from Finder (drag/drop) = *import a copy into the thread's attachments*; (workspace ref `#file` is outside the slice). Images pasted from the clipboard → a chip with a thumbnail. Chips show name, size, type, ✕ to remove. Default limits (configurable, stated in the UI): 10 files, 20 MB/file — exceeding → red chip "Too large (25 MB > 20 MB)" and sending is blocked until it is removed. Unsupported type → warning chip "The provider may not be able to read this" (because provider capability is Unknown) but sending is still allowed. File unreadable/deleted/no permission → error chip + reason.

**Context preview ("Context: Unknown ⓘ")**: shows context usage only when the provider reports a measured value: `Context: 42.1k tokens (provider-reported)`. Otherwise → the text **`Unknown`** (grey, no number, no percentage bar). **Lô 15 (2026-12-03, owner):** in the composer it is a dim text line with no background, in Vietnamese at the time: **"Ngữ cảnh: chưa rõ"** (with a value: "Ngữ cảnh: 42.1k tokens (đo được)"); since the English source migration (ADR-0033) the English source reads "Context: unknown" / "Context: 42.1k tokens (observed)". It is still text, no number, no "—", reason in the tooltip. The run footer and Inspector still say `Unknown`. Tooltip: "This provider does not report context usage." Never estimate silently; any client-side estimate must be labelled `~ estimate`.

**States:** Idle (placeholder) · Focus (accent border) · Composing IME (preedit shown at the caret, candidate window follows the caret) · Has draft (Send enabled) · Sending (disabled ≤ 1 tick, then switches to Stop) · Running (**Stop** button, typing still allowed; Enter → asks "Stop and send / Queue (if supported) / Cancel") · Disconnected (typing still allowed; Send disabled + tooltip "Not connected to the runtime"; draft kept) · Send error (toast + the message stays in the composer, not lost) · Attachment uploading (chip with progress; Send waits until done).

**Draft:** saved per thread, survives thread switches/resizes/closing the app; cleared on successful send. A failed send → draft + attachments restored intact.

**S4 acceptance**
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
