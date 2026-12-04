# Slice 1 — Screen specification (first vertical UI slice)

Sources: `docs/ui/workspace.md`, `docs/ui/composer-workbench.md`, `docs/product/requirements.md` (R03, R05, R08, R13), `docs/product/mvp-scope.md`, `glossary.md`.
Audience: Dev-7/Dev-8 implementing in Rune. ASCII mockups. Color and spacing tokens follow `workspace.md` (4px grid, radius 4/6/8/12, Lucide).

## 0. Scope

**In slice 1:** S1 Shell · S2 Group/thread sidebar · S3 Chat with 1 bot · S4 Composer · S5 Minimal run inspector · S6 Connection/error banner.
**Outside slice 1 (non-goals):** Tasks/Changes/Artifacts/Members tabs (disabled), terminal, workbench/file viewer, My Work/Calendar (disabled sidebar items), team/multi-bot, fork/compact/schedule, @mention for multiple bots, marketplace, docking, and multi-window support. Quota, token, and cost values are never fabricated.

**Assumptions (unverified):** The provider emits an event stream through a plugin (delta/tool/usage/end/error). Which providers report usage, support steer, or support native resume is unknown. Dependent features show `Unknown` or hide their controls (see §7). No POC has verified IME in Rune. It has separate acceptance criteria (A-IME), and failure is a blocker.

## 1. Main flow

```
Open app → S1 Shell
  ├─ No project → Empty: "Create project" (choose a folder + 1 Leader bot)
  └─ Project exists → S2 choose Group → choose Thread (or Cmd N to create a thread)
        → S3 Chat: type (S4) → Enter to send → Streaming
              ├─ Stop/Esc → Interrupted (retain received text)
              ├─ Provider error → Error + Retry
              ├─ Runtime disconnect → S6 Banner, retain draft, reconnect automatically
              └─ Click message footer → S5 Run inspector
```
Closing the client does not stop the runtime (R02). On reopening, the user must see the correct state for a running or finished run.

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
- By default, show the sidebar and chat. The Inspector starts closed to reduce clutter (per workspace.md). No terminal.
- Illustrative breakpoints 1440/1100/800/560: below 1100 the inspector becomes a right overlay, below 800 the sidebar becomes a 48px rail, and below 560 the UI has a single pane with the sidebar in a drawer. The composer is never clipped. The message list scrolls internally.
- Shortcuts: ⌘K opens the palette (slice 1 only: switch thread, new thread, open settings), ⌘N creates a thread, ⌘, opens settings (placeholder), ⌘⇧I toggles the inspector, and Esc stops the run (while the composer is focused and the run is streaming).
- Default dark theme `#141517/#1B1C1F/#202226`, accent `#10B981`. The light theme follows the workspace.md table. Follow the OS theme with a user override.
- Titlebar connection badge: `Connected` (green) / `Reconnecting…` (yellow) / `Disconnected` (red). Always include text with color.

**S1 states:**
| State | Display |
|---|---|
| Loading (startup) | Shell frame and sidebar skeleton. Chat pane shows "Connecting to runtime…" |
| Empty (0 projects) | Center: "No projects yet" and a **Create project** button. The sidebar contains only Settings |
| Runtime down | S6 banner type `runtime-down`, with a "Restart runtime" button |
| Ready | As shown in the mockup |

**Acceptance S1**
- S1-1 On startup, the shell frame appears within 1 s and displays a skeleton until data arrives. No blank screen.
- S1-2 Resize to 560 px without clipping the composer or causing horizontal page scrolling.
- S1-3 The inspector starts closed on first launch. Remember its open/closed state and the sidebar width per device.
- S1-4 Dark/light switching is immediate. Main text contrast is ≥ 4.5:1 (also check secondary `#A1A4AE` on `#202226`).
- S1-5 Tab order: sidebar → header → message list → composer → inspector. Focus ring is visible.
- S1-6 Reduced motion disables the streaming animation and skeleton shimmer.

## 3. S2 — Sidebar (group / thread)

```
┌─ SIDEBAR ───────────────┐
│ [▾ Project: emza     ]  │ project switcher
│ [🔍 Find thread…  ⌘K ]  │
│ ─ Personal ──────────── │
│  ✉ Inbox        (soon)  │  disabled + tooltip "Unavailable in this version"
│  ☑ My Work      (soon)  │
│  📅 Calendar    (soon)  │
│ ─ Groups ──────[+ new]─ │
│ ▾ # general             │
│   📌 Shell design    ●  │  pin, ● = unread
│   Fix login bug  2 ◐    │  ◐ = running, 2 = replies
│   Weekly report   ✓     │  ✓ = done
│   Build error     ⚠     │  ⚠ = error
│ ▸ # research            │
│ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ │
│ ⚙ Settings              │
└─────────────────────────┘
```
Thread row (height 32, 2 lines at roomier density): title (1 line, ellipsis) · relative time · status (idle / running / done / error) · unread dot · reply count · mention badge (`@` — slice 1 shows it only if data is available). Pinned threads appear at the top of the group. Sort by pin status, then by most recent activity.

**Behavior:** Click to select a thread (opens S3 and keeps the previous thread's draft). Right-click actions: Pin/Unpin, Rename, Archive (with confirmation). Remember whether a group is collapsed. Search filters titles on the client in slice 1. Accented Vietnamese and Japanese input must match correctly, and matching is case-insensitive. Accent-insensitive matching is optional.

**States:** Loading = 5 skeleton rows · Empty group = "No threads yet. Press ⌘N to start" · Empty search = "No threads match “{q}”" · Load error = "Couldn't load the list" and Retry · Runtime disconnected = keep the slightly dimmed cached list with a "Stale data" badge.

**Acceptance S2**
- S2-1 Selecting a thread shows the correct title and history in S3. A running thread shows ◐ and updates without reloading.
- S2-2 The unread dot disappears when the thread is opened and scrolled to the bottom. Reply count is accurate.
- S2-3 Keyboard navigation: ↑/↓ selects, Enter opens, → / ← expands/collapses the group. Each row's aria-label includes its name, status, and unread state.
- S2-4 A 200-character Vietnamese/Japanese title truncates with an ellipsis without shifting the layout.
- S2-5 Scroll through 1.000 threads smoothly (virtualized). Switching threads does not trigger an LLM call.
- S2-6 Inbox/My Work/Calendar cannot be clicked and do not report an error.

## 4. S3 — Chat with 1 bot

```
┌ Thread header ─────────────────────────────────────────────────────┐
│ Shell design          Bot: Leader-A (claude)  ● Running   [ⓘ] [⋯] │
│ [Chat] [Tasks·] [Changes·] [Artifacts·] [Members·]   (· = disabled)│
├────────────────────────────────────────────────────────────────────┤
│                                    ┌───────────────────────────┐   │
│                                    │ Build the sidebar…     U │   │ user, right
│                                    └───────────────────────────┘   │
│ ┌──────────────────────────────────────────────────────────┐       │
│ │ ◆ Leader-A                                       10:42   │       │ bot, left
│ │ Read workspace.md. Plan: …▍                              │       │ ▍ = streaming
│ │ ▸ Tool: read_file docs/ui/workspace.md  ✓ 0.3s           │       │ collapsed activity
│ │ ─ 12.4s · tokens: Unknown · 3 steps ────────────────    │       │ footer, click → S5
│ └──────────────────────────────────────────────────────────┘       │
│                              [↓ New messages]                     │
├────────────────────────────────────────────────────────────────────┤
│ COMPOSER (S4)                                                      │
└────────────────────────────────────────────────────────────────────┘
```
Content rules (per workspace.md): By default, show only the Leader/bot's reply. Internal activity (tool calls, provider-supplied thinking summaries) is collapsed under `▸` and can be expanded. **Never display or promise "hidden reasoning".** Show only content that the provider deliberately emits.

**Message contents:** Avatar/name, time, content (basic Markdown: paragraphs, lists, code blocks with copy, links, and tables that scroll horizontally within their block), attachments (chips), and a `duration · tokens · step count` footer (click to open S5). Hover actions (slice 1): Copy, Quote, Retry (failed or interrupted bot messages only), Inspect. Forward/Fork/Reminder/Pin/Export/Delete are outside the slice and do not render.

### Run state machine (bot message)
```
queued → starting → streaming ⇄ tool-running → completed
                      │  └→ interrupting → interrupted
                      └→ failed(error)           ; disconnected → (reconnecting → resumed | lost)
```
| State | Display | Controls |
|---|---|---|
| Empty thread | "Start with Leader-A" + 3 static prompt suggestions + ⌘N hint | Composer enabled |
| Loading history | 4 skeleton messages. Composer enabled | — |
| Queued/starting | Bot bubble shows "Starting…" (spinner) in ≤ 100 ms | **Stop** button |
| Streaming | Append delta text, show cursor ▍ and ● Running in the header. Auto-scroll if the user is at the bottom | **Stop** (replaces Send) |
| Tool-running | `▸ Tool: <name> …` row with a spinner and elapsed time | Stop |
| Completed | Remove ▍, show the footer, and set the header to ● Idle | — |
| Interrupting | "Stopping…" (≤ 5 s, then "Stop unconfirmed" and Retry/Ignore on timeout) | Stop disabled |
| Interrupted | Keep received text with a "Stopped by you" label and a Retry button. Completed tools **are not** rolled back. If a tool wrote data, show "Side effects that already occurred are not undone" | Retry |
| Failed | Error section in the bubble with an error code and plain-language message (e.g. "Provider rejected the request: quota" / "Timed out"), plus [Retry] [View details → S5 Raw]. Keep partial text | Retry |
| Disconnected mid-stream | Bubble shows "Disconnected — the run may still be running on the runtime" without claiming it stopped. Show S6. On reconnect, resync from the log: Streaming resumes / Completed / Lost | — |
| Lost (unrecoverable) | "The run outcome is unknown", retained partial text, and Retry. Never report Completed | Retry |

**Interrupt:** Stop (button or Esc when the composer is focused) sends the interrupt command. The UI switches immediately to Interrupting (optimistically), and marks Interrupted only when the runtime confirms it. For a new message during a run, slice 1 offers **"Stop and send"** (interrupt & send), or queueing if the runtime supports a queue. Hide **steer** unless the provider reports support (Unknown → hidden).

**Acceptance S3**
- S3-1 On sending, show the user bubble in ≤ 50 ms, the bot's "starting" bubble in ≤ 100 ms, and the first delta when received without buffering the entire response.
- S3-2 Stream 5.000 characters smoothly. The UI thread does not block for > 16 ms/frame on the reference machine (measured by the Rune POC).
- S3-3 If the user scrolls up during streaming, keep their position and show "↓ New messages". Clicking it returns to the bottom and enables auto-follow.
- S3-4 Stop during streaming shows "Stopping…" in ≤ 300 ms. After runtime confirmation, switch to Interrupted, retain partial text, and append no more deltas.
- S3-5 If the runtime does not confirm a stop within 5 s, show "Stop unconfirmed" and keep the stop status unresolved.
- S3-6 A provider error (using an injected mock error) shows an error code and Retry. Retry creates a new run and preserves the failed message.
- S3-7 A runtime disconnect mid-stream shows S6 in ≤ 2 s without losing the composer draft. After reconnect, state matches the runtime (Streaming/Completed/Lost) and text is not duplicated.
- S3-8 Close and reopen the window during a run. The run continues (R02) if supported by the runtime. Otherwise show Lost/Unknown explicitly.
- S3-9 Code block copying works, wide tables scroll horizontally within their blocks, and Vietnamese/Japanese messages wrap without clipping.
- S3-10 Empty threads, threads with 2.000 messages (virtualized, smooth scrolling), and loading threads all display the correct state.
- S3-11 Screen reader: the stream region uses `aria-live=polite` and is read in chunks rather than character by character. Run states are announced ("Responding", "Stopped", "Error").
- S3-12 The UI never implies hidden chain of thought. "Thinking" appears only when the provider emits it as displayable content.

## 5. S4 — Composer

```
┌────────────────────────────────────────────────────────────────────┐
│ [📎 doc.pdf ✕] [🖼 shot.png ✕]  [Quote: “…” ✕]                    │ chip row
│ ┌────────────────────────────────────────────────────────────────┐ │
│ │ Enter a message… (Enter sends · Shift+Enter adds a line)       │ │ 1–8 lines, then scrolls
│ └────────────────────────────────────────────────────────────────┘ │
│ [📎] [@]            Context: Unknown ⓘ   Model: <from provider> [➤] │
└────────────────────────────────────────────────────────────────────┘
                                                      (running: [■ Stop])
```
**Slice 1 supports:** Multiline text, **Vietnamese IME (Telex/VNI) & Japanese IME (hiragana→kanji)**, file attachments (📎 button, drag & drop, paste image from clipboard), quoting one message, and draft retention. **Pending:** Rich-text @bot/team/worker, #ref, slash commands (`/` is plain text), parallel dispatch, and scheduling.
The `@` button is a disabled placeholder because there is only 1 bot, the Leader.

**Sending rules:** Enter sends and Shift+Enter adds a line. **During IME composition (underlined text/preedit), Enter confirms characters and DOES NOT send.** Settings option "Cmd+Enter to send" (placeholder). Block sending if the message is empty or whitespace-only and has no attachment. Warn for messages > 100.000 characters without silently truncating them.

**Attachments:** Dragging a file from Finder *imports a copy into the thread's attachments* (workspace reference `#file` is outside the slice). Pasting a clipboard image creates a chip with a thumbnail. Chips show name, size, type, and ✕ to remove. The configurable default limits are shown in the UI: 10 files, 20 MB/file. Exceeding a limit displays a red chip such as "Too large (25 MB > 20 MB)" and blocks sending until it is removed. An unsupported type shows "The provider may be unable to read this file" because provider capability is Unknown, while still allowing send. Unreadable, deleted, or inaccessible files show an error chip with the reason.

**Context preview ("Context: Unknown ⓘ")**: Show context usage only when the provider reports a measured value: `Context: 42.1k tokens (provider-reported)`. If absent, show **`Unknown`** in gray, without a number or percentage bar. **Batch 15 (2026-12-03, owner):** In the composer, use a single muted line without a background and show the exact Vietnamese copy **"Ngữ cảnh: chưa rõ"** (when a value is available: "Ngữ cảnh: 42.1k tokens (đo được)"). The unknown state remains text without a number or "—", and the tooltip gives the reason. The run footer and Inspector still show `Unknown`. Replace "(observed)" with "(đo được)" everywhere. Tooltip: "Provider này không báo mức dùng context." Never estimate silently. Label any client-side estimate `~ ước tính`.

**States:** Idle (placeholder) · Focus (accent border) · IME composition (preedit at the correct caret position, candidate window anchored to the caret) · Has draft (Send enabled) · Sending (disabled for ≤ 1 tick, then switches to Stop) · Running (**Stop** button, typing remains available, Enter asks "Stop and send / Queue (if supported) / Cancel") · Disconnected (typing remains available, Send disabled with "Runtime not connected" tooltip, draft retained) · Send error (toast, message stays intact in the composer) · Attachment uploading (chip with progress, Send waits for completion).

**Draft:** Save per thread and retain it across thread switches, resizing, and app closure. Clear it on successful send. A failed send restores the draft and attachments intact.

**Acceptance S4**
- A-IME-1 Telex: typing `Tiếng Việt` (`Tieesng Vieetj`) produces exactly "Tiếng Việt", with no missing or duplicated characters and no caret jump.
- A-IME-2 VNI: `Tie6ng Vie6t5` → "Tiếng Việt".
- A-IME-3 Japanese: hiragana → Space converts to kanji → Enter confirms *without sending*. A second Enter (once preedit ends) sends. The IME candidate window appears beside the caret, including in a multiline composer and at the bottom edge of the screen.
- A-IME-4 Backspace/delete during preedit, select-and-replace, and undo/redo (⌘Z) preserve accented text. Pasted Vietnamese/Japanese text and emoji display correctly. NFC/NFD do not cause incorrect length calculations or matches (normalize to NFC on send).
- A-IME-5 The composer retains focus and preedit when an incoming bot stream updates the message list.
- **If A-IME-1..3 fail on Rune → blocker. Record the result in the ADR/POC and do not silently change the stack** (CLAUDE.md).
- S4-1 Enter sends. Shift+Enter adds a line. Empty messages are not sent.
- S4-2 The composer grows automatically to 1–8 lines, then scrolls internally without pushing the message list offscreen.
- S4-3 Drag and drop 3 files and paste 1 image → 4 chips with the correct names and sizes. ✕ removes individual chips. Exceeding the limit is blocked with a specific message.
- S4-4 Switch threads and return → the draft and chips remain intact. Restart the app → the draft text persists, and attached files remain if they exist. Missing files display an error chip.
- S4-5 On disconnect, typing still works, Send is disabled, and the draft is kept. Reconnecting enables Send without automatically sending the draft.
- S4-6 Context shows `Unknown` when the provider reports no number. The mock provider test with no usage must show the exact word Unknown, never "0" or "—%".
- S4-7 Every control has an a11y label. Tab order: input → 📎 → @ → Send/Stop. Hit area is ≥ 28×28 (desktop).
- S4-8 Resizing or switching views preserves the draft, scroll position, and preedit, and triggers no LLM call.

## 6. S5 — Minimal run inspector

Open by clicking the message footer, invoking Inspect, or pressing ⌘⇧I (inspects the thread's most recent run). The right panel is 360px. The minimal inspector includes 4 of the full spec's 8 tabs. The other tabs (Requests, Context, Files, detailed Tools) are outside the slice.

```
┌ Run #a3f2 · Leader-A ─────────────────────── [✕] ┐
│ Status: ● Completed   Started 10:42:03            │
│ [Overview] [Timeline] [Tools] [Raw Events]        │
├───────────────────────────────────────────────────┤
│ OVERVIEW                                          │
│ Thread → Instance → Worker → Session → Run        │ breadcrumb
│ Provider/Model : claude / <provider-reported id>   │
│ Queue wait     : 0.2 s                            │
│ TTFT           : 1.4 s                            │
│ Stream time    : 9.8 s                            │
│ Total          : 12.4 s                           │
│ ─ Usage (observed) ─                              │
│ Input tokens   : Unknown                          │
│ Output tokens  : Unknown                          │
│ Cost           : Unknown                          │
│ Quota          : Unknown                          │
│ ⓘ "Unknown = the provider did not report it.      │
│   Emza does not estimate silently."               │
│ Error          : —   (or code + message)          │
└───────────────────────────────────────────────────┘
```
- **Overview:** As above. Each number has a source label: `observed` (reported by provider/runtime), `estimated` (marked `~`, only with a documented method), or `Unknown`. Slice 1 **does not estimate** by default.
- **Timeline:** Chronological spans (queued, starting, TTFT, streaming, tool X, end) with offset and duration. Click a span to filter Raw Events.
- **Tools:** Tool calls with name, status (running/ok/error), duration, and input/output **collapsed and truncated at 2 KB**, with a redacted "View full output" option.
- **Raw Events:** List events by sequence, with a JSON viewer and a copy button. **Redaction is mandatory** before display (token/secret/auth header → `«redacted»`). Show "Redacted N fields".
- No tab or label implies "hidden reasoning".

**States:** Loading (skeleton) · Run in progress (live updates, an elapsed timer for total, and "…" for fields still pending rather than Unknown) · Completed · Failed (error at the top of Overview, with danger color and text) · Interrupted · Disconnected (frozen, labeled "Data as of disconnect" with time) · Run missing or cleaned up ("Run data is no longer available") · Empty Raw Events ("No events yet").

**Acceptance S5**
- S5-1 Clicking the message footer opens the inspector for the correct run (matching ID). Closing with ✕/Esc returns focus to the message.
- S5-2 If a mock provider reports no usage, Input/Output tokens, Cost, and Quota all display `Unknown` with no 0 values or progress bars. The message footer also displays `tokens: Unknown`.
- S5-3 If a mock provider reports usage, display the number with an `observed` label.
- S5-4 Queue/TTFT/stream/total timings match raw event timestamps (error < 1 ms in unit tests).
- S5-5 Raw Events: Inject an event containing `Bearer abc123…`/a fake key. It appears neither in the UI nor in copied text. Show `«redacted»`.
- S5-6 During streaming, Timeline/Raw update live without causing chat to stutter.
- S5-7 A failed run shows the error in Overview and the matching error event in Raw.
- S5-8 A 1 MB tool output does not freeze the UI (truncate and load "View full output" on demand).
- S5-9 Below 1100 px, the inspector is an overlay. Closing it preserves chat state.

## 7. Global connection and error states

A thin banner (height 32) below the titlebar leaves the composer unobstructed:

| Type | Text | Color/icon | Action |
|---|---|---|---|
| reconnecting | "Disconnected from runtime. Retrying (attempt 3)…" | warning + spinner | [Try now] |
| disconnected | "Couldn't connect to the runtime. Active runs may still be going." | danger | [Retry] [Details] |
| runtime-down (local) | "The local runtime is not running." | danger | [Start] |
| restored | "Reconnected." (automatically hides after 3 s) | emerald | — |
| provider-error (global) | "Provider <name> has an authentication/quota error" | danger | [Open Settings] (placeholder) |
| quota-unknown | (no banner) — only show `Unknown` in S4/S5 | — | — |

Backoff: 1, 2, 4, 8, 15 s (cap 15 s), with unlimited retries and a visible attempt number. "Try now" resets backoff. Errors never use a blocking modal except for destructive-action confirmation.

**Acceptance S6**
- S6-1 Killing the runtime shows a banner in ≤ 2 s and disables Send. Chat and drafts remain usable.
- S6-2 Restarting the runtime shows the restored banner, synchronizes run state without duplicate messages, and refreshes S2.
- S6-3 A screen reader can read the banner (role=status). Color is always accompanied by text or an icon.

## 8. Rules for displaying “Unknown”

1. `Unknown` = exact display text, in the secondary color with an ⓘ tooltip explaining the reason ("provider didn't report it", "not measured").
2. Never substitute 0, "—", "N/A", an estimate, or a percentage bar for Unknown.
3. `estimated` values always include `~` and a label. `observed` values carry a source label.
4. Applies to token usage (input/output/context), cost, quota, provider capabilities (steer, resume), and the outcome of a Lost run.
5. Share 1 `UnknownValue` component (Rune) so snapshot tests cover it in one place.

## 9. Data required from the runtime/provider (UI ↔ core contract for TL/Dev-2 to confirm)

| UI requirement | Minimum event/field | If absent |
|---|---|---|
| Streaming | `run.started`, `message.delta{seq,text}`, `run.completed`, `run.failed{code,message}` | Slice cannot be built → blocker |
| Interrupt | `run.interrupt` + ack `run.interrupted` | Hide Stop and record a blocker |
| Tool activity | `tool.started/finished{name,duration,io}` | Hide tool activity |
| Usage | `usage{input,output,source}` | `Unknown` |
| Timing | Timestamp on each event | Missing timeline → "Unknown" |
| Reconnect | `since_seq` replay for thread/run | Lost + Retry |
| Capabilities | `provider.capabilities{steer,queue,resume}` | Treat as unsupported and hide controls |

## 10. Handoff checklist for Dev-7/Dev-8

- [ ] Shared components: `ThreadRow`, `MessageBubble`, `RunFooter`, `StreamText`, `ComposerInput`, `AttachmentChip`, `ConnectionBanner`, `UnknownValue`, `InspectorTab`.
- [ ] Use the design system's color/spacing tokens. Avoid hardcoded hex values in views.
- [ ] Each screen covers empty / loading / streaming / error / disconnected states (see each section's table).
- [ ] Mock provider fixtures: with usage, without usage, error, slow response, mid-stream disconnect, and no interrupt support. Run acceptance checks without a real provider or real credentials.
- [ ] Run A-IME on a physical machine with macOS Telex, VNI, and Japanese (Hiragana) input methods and record the results in `STATUS.md`.
- [ ] Get provider/model/bot data from the runtime without hardcoding it in the UI.

## 11. Open questions (pending decisions, with defaults selected)

| # | Question | Default |
|---|---|---|
| Q1 | Does the provider support steer/queue during a run? | No. Only “Stop and send” |
| Q2 | Attachment limit of 10 files / 20 MB | Use this limit and make it configurable |
| Q3 | Does Rune provide sufficient IME support for Telex/VNI/Japanese? | Unknown → A-IME is a gate, failure = blocker |
| Q4 | Can a run survive closing the client in slice 1? | Show the actual state if the runtime provides it. Otherwise show Lost/Unknown |
| Q5 | Scope of Markdown rendering in chat | Basic (paragraphs, lists, code, links, tables) |
