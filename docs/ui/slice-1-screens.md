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
- A-IME-1 Telex: typing `Tiếng Việt` (`Tieesng Vieetj`) yields exactly "Tiếng Việt", with no lost/duplicated characters and no caret jumps.
- A-IME-2 VNI: `Tie6ng Vie6t5` → "Tiếng Việt".
- A-IME-3 Japanese: hiragana → Space converts to kanji → Enter confirms *without sending*; only a second Enter (after the preedit ends) sends. The IME candidate area appears right next to the caret, including when the composer is several lines tall and at the bottom edge of the screen.
- A-IME-4 Backspace/delete inside the preedit, select-and-replace, undo/redo (⌘Z) do not corrupt diacritics; pasted Vietnamese/Japanese/emoji text renders correctly; NFC/NFD does not break length or matching (NFC normalisation on send).
- A-IME-5 The composer keeps the preedit when an incoming bot stream updates the message list (no lost focus/preedit).
- **If A-IME-1..3 fail on Rune → blocker, record an ADR/POC; never swap the stack silently** (CLAUDE.md).
- S4-1 Enter sends; Shift+Enter inserts a new line; empty input is not sent.
- S4-2 The composer grows 1–8 lines and then scrolls internally; it never pushes the message list off screen.
- S4-3 Drag and drop 3 files + paste 1 image → 4 chips with the right names/sizes; ✕ removes each chip; exceeding a limit is blocked with a specific message.
- S4-4 Switch thread and come back → draft + chips intact; restart the app → the draft text remains (file attachments remain if the file still exists, otherwise an error chip).
- S4-5 Disconnected: typing works, Send is locked, the draft is not lost; on reconnect → Send enabled, nothing is sent automatically.
- S4-6 Context shows `Unknown` when the provider returns no number; a test with a fake provider without usage must show exactly the text Unknown, not "0" or "—%".
- S4-7 Every control has an a11y label; Tab order: input → 📎 → @ → Send/Stop; hit areas ≥ 28×28 (desktop).
- S4-8 Resizing/switching views does not lose the draft, scroll or preedit, and triggers no LLM call.

## 6. S5 — Run inspector (minimal)

Opened by clicking a message footer, the Inspect action, or ⌘⇧I (inspects the thread's latest run). 360px right panel. Minimal = 4 of the 8 tabs in the full spec; the remaining tabs (Requests, Context, Files, detailed Tools) are outside the slice.

```
┌ Run #a3f2 · Leader-A ─────────────────────── [✕] ┐
│ Status: ● Completed   Started 10:42:03            │
│ [Overview] [Timeline] [Tools] [Raw Events]        │
├───────────────────────────────────────────────────┤
│ OVERVIEW                                          │
│ Thread → Instance → Worker → Session → Run        │ breadcrumb
│ Provider/Model : claude / <provider-reported id>  │
│ Queue wait     : 0.2 s                            │
│ TTFT           : 1.4 s                            │
│ Stream time    : 9.8 s                            │
│ Total          : 12.4 s                           │
│ ─ Usage (observed) ─                              │
│ Input tokens   : Unknown                          │
│ Output tokens  : Unknown                          │
│ Cost           : Unknown                          │
│ Quota          : Unknown                          │
│ ⓘ "Unknown = not reported by the provider. Emza   │
│   never estimates silently."                      │
│ Error          : —   (or code + message)          │
└───────────────────────────────────────────────────┘
```
- **Overview:** as above. Every number has a source label: `observed` (reported by the provider/runtime), `estimated` (marked `~`, only when a documented method exists), `Unknown`. Slice 1 does **not estimate** by default.
- **Timeline:** a time-ordered list of spans (queued, starting, TTFT, streaming, tool X, end) with offset/duration; clicking a span filters Raw Events.
- **Tools:** list of tool calls: name, status (running/ok/error), duration, input/output **collapsed, truncated at 2 KB** + "View all" (redacted).
- **Raw Events:** events listed by seq, viewable JSON, a copy button; **redaction is mandatory** before display (tokens/secrets/auth headers → `«redacted»`). With a note "Redacted N fields".
- No tab/label implies "hidden reasoning".

**States:** Loading (skeleton) · Run in progress (live updates, total shows a running clock, fields not yet available = "…" rather than Unknown) · Completed · Failed (error shown at the top of Overview, danger colour + text) · Interrupted · Disconnected (frozen, label "Data as of the disconnect" + time) · Run not found/already cleaned up ("This run has no data any more") · Empty Raw ("No events yet").

**S5 acceptance**
- S5-1 Clicking a message footer → the inspector opens the right run (matching id); closing with ✕/Esc returns focus to the message.
- S5-2 A fake provider without usage → Input/Output tokens, Cost and Quota all show the text `Unknown`; no 0, no progress bar. The message footer also says `tokens: Unknown`.
- S5-3 A fake provider with usage → numbers shown with the `observed` label.
- S5-4 Timestamps: queue/TTFT/stream/total match the raw event timestamps (deviation < 1 ms in unit tests).
- S5-5 Raw Events: inject an event containing `Bearer abc123…`/a fake key → it never appears in the UI or in copies; `«redacted»` is shown.
- S5-6 Streaming run: live Timeline/Raw updates do not make the chat stutter.
- S5-7 Failed run: the error is shown in Overview + Raw has the matching error event.
- S5-8 A 1 MB tool output does not hang the UI (truncated + lazily loaded "view all").
- S5-9 <1100 px the inspector is an overlay; closing it does not lose chat state.

## 7. S6 — Connection status & global errors

Thin banner (32 tall) under the titlebar, never covering the composer:

| Type | Text | Colour/icon | Action |
|---|---|---|---|
| reconnecting | "Lost connection to the runtime. Retrying (attempt 3)…" | warning + spinner | [Retry now] |
| disconnected | "Cannot connect to the runtime. Running runs may still continue." | danger | [Retry] [Details] |
| runtime-down (local) | "The local runtime is not running." | danger | [Start] |
| restored | "Reconnected." (hides itself after 3 s) | emerald | — |
| provider-error (global) | "Provider <name> has an authentication/ quota error" | danger | [Open Settings] (placeholder) |
| quota-unknown | (no banner) — only shows `Unknown` in S4/S5 | — | — |

Backoff: 1, 2, 4, 8, 15 s (capped at 15 s), unlimited attempts but the attempt number is shown; the "Retry now" button resets the backoff. Errors are never blocking modals, except destructive confirmations.

**S6 acceptance**
- S6-1 Kill the runtime → banner within ≤ 2 s; Send locked; chat/draft still usable.
- S6-2 Restart the runtime → restored banner; run state resynchronised (no duplicate messages); S2 refreshes.
- S6-3 The banner is readable by a screen reader (role=status); colour always comes with text/an icon.

## 8. “Unknown” display convention

1. `Unknown` = the literal word, secondary colour, with an ⓘ tooltip stating the reason ("not reported by the provider", "not measured yet").
2. Never use 0, "—", "N/A", an estimate or a percentage bar in place of Unknown.
3. `estimated` numbers always carry `~` and a label; `observed` numbers carry a source label.
4. Applies to: tokens (input/output/context), cost, quota, provider capabilities (steer, resume), Lost run results.
5. A single shared `UnknownValue` component (Rune) so snapshot tests live in one place.

## 9. Data needed from the runtime/provider (UI ↔ core contract, for TL/Dev-2 to confirm)

| UI needs | Minimum event/field | If missing |
|---|---|---|
| Streaming | `run.started`, `message.delta{seq,text}`, `run.completed`, `run.failed{code,message}` | The slice cannot be built → blocker |
| Interrupt | `run.interrupt` + ack `run.interrupted` | Hide Stop, record a blocker |
| Tool activity | `tool.started/finished{name,duration,io}` | No activity shown |
| Usage | `usage{input,output,source}` | `Unknown` |
| Timing | a timestamp on every event | Timeline missing → "Unknown" |
| Reconnect | `since_seq` replay for thread/run | Lost + Retry |
| Capabilities | `provider.capabilities{steer,queue,resume}` | treated as unsupported, hidden |

## 10. Handover checklist for Dev-7/Dev-8

- [ ] Shared components: `ThreadRow`, `MessageBubble`, `RunFooter`, `StreamText`, `ComposerInput`, `AttachmentChip`, `ConnectionBanner`, `UnknownValue`, `InspectorTab`.
- [ ] Colour/spacing tokens come from the design system (no hardcoded hex in views).
- [ ] Every screen has: empty / loading / streaming / error / disconnected (tables in each section).
- [ ] Fake provider fixtures: with usage, without usage, error, slow, mid-stream disconnect, no interrupt support — so acceptance runs without a real provider/real credentials.
- [ ] A-IME runs on a real machine with the macOS Telex, VNI and Japanese (Hiragana) input methods and records the results in `STATUS.md`.
- [ ] No hardcoded provider/model/bot in the UI; data comes from the runtime.

## 11. Open questions (not settled, defaults chosen)

| # | Question | Default used |
|---|---|---|
| Q1 | Do providers support steer/queue while running? | No; only “Stop and send” |
| Q2 | Attachment limit 10 files / 20 MB | Used, configurable |
| Q3 | Does Rune have adequate IME for Telex/VNI/Japanese? | Unknown → A-IME is a gate, fail = blocker |
| Q4 | Is a run surviving client close feasible in slice 1? | Shown correctly if the runtime supports it; otherwise Lost/Unknown |
| Q5 | Markdown rendering in chat: scope | Basic (paragraphs, lists, code, links, tables) |
