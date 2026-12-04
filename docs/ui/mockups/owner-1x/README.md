# Thread screen mockup at the owner's real screen (2026-12-03)

The owner called the current version "really ugly… not modern" and said an empty thread "looks so empty". This mockup redraws the thread screen under the exact conditions the owner uses, before building it in Rune.

The owner approved:
- **One shared layout for every thread** ("use one shared form like this").
- **Top-anchored** ("I want it anchored to the top").
- **Composer pinned to the bottom** ("the composer must be at the bottom by default").
- **Drop child threads from the UI, groups per day instead of threads per day** (2026-12-03: "the child thread levels are a bit redundant since there is already a group -> thread level, I can create a group per day, right?"; settled with "Agree to both"). [ADR-0027](../../../adr/ADR-0027-no-child-threads-in-ui.md).
- **A Leader row at the top of the thread** (same message: "when I create a new thread there is essentially a bot lead taking the work right away, so why not show its avatar"). ADR-0027.
- **Attachments laid out horizontally, light grey border** (2026-12-03: the owner looked at the Lô 18 chip screenshot with one chip per line and state-coloured borders, and chose "Switch to horizontal layout"). Screen 3, "Attachments" section below.

Two earlier approvals now only apply to child threads that already exist in old data (section 3 below):
- child threads as a Slack-style reply indicator, without a border ("drop the border so it looks nice, do it like Slack");
- child threads stacked vertically as a list ("child threads on separate lines as a list look nicer").

## Files
| File | What it is |
|---|---|
| [emza-mau-1x.html](emza-mau-1x.html) | Dev-7's built mockup, opens directly in a browser. Fonts and images are embedded. Click "Actual size (1x)" to see it at true size. |
| [src.html](src.html) | The page source. Font and image slots are left empty (`__INTER__`, `__PLEX__`, `__BEFORE__`). |
| [build.py](build.py) | `python3 -I build.py [FONT_DIR]` rebuilds the page from the source. By default takes fonts from a Rune checkout at rev `71add23`. |
| [hien-tai.png](hien-tai.png) | The screenshot of the current screen the owner sent, placed next to the mockup for comparison. |

## Conditions
- A 1108×716 window, light theme, 1x display.
- Only uses what Rune has:
  - the light tokens of `rune-theme-opencode` (`themes/opencode/assets/theme.json`, MIT);
  - that theme's InterVariable and IBM Plex Mono (OFL) fonts.
- **Badge colours in the mockup are illustrative only;** the colours in code (`5bc7c22`, `v2-avatar-*` tokens) are authoritative.
- **Sample text** (group names, message content) is fake data, except screen 1, which copies the data in the owner's screenshot exactly.

## The shared thread screen layout
From top to bottom, the same for empty and long threads:

1. **Top bar, 44 tall:**
   - on the left a breadcrumb: the project badge and name, then the group badge and name;
   - on the right only the Inspector icon button. The "↳ Child thread" button is gone (ADR-0027).
2. **Thread header:**
   - title 22/28, weight 650;
   - subtitle 13 px in `text-base`:
     - empty thread: "In 03-12-2026 · no messages";
     - thread with messages: "In Shell design · 3 messages · updated 09:04";
     - child threads are not counted (ADR-0027).
3. **Timeline, in chronological order:**
   - **The opening event line** "You created this thread today at 14:02":
     - text 13/20 in `text-base`, no avatar;
     - a 14 icon inside the 28 avatar column.
   - **The Leader row** right after the event line, in every thread, empty or not (ADR-0027):
     - the bot's 28 avatar (same badge, colour and letter as bot messages) in the avatar column;
     - "**Leader** picked up this thread": name 14/600 `text-strong`, the rest 14 `text-base`, line 20; 8 below the event line;
     - no time of its own (the time is on the event line just above); not focusable; accessible label "Leader picked up this thread";
     - a display convention: M2 has one bot answering every thread; the DB stores no pickup event. Name and avatar come from one place shared with bot messages.
   - **Slack-style messages** (Lô 20):
     - 28 avatar;
     - name 14/600 and time 12;
     - content 14/22;
     - markdown, code blocks in Plex Mono 12.5;
     - the code block copy button sits in the block's top right corner, inside the block, not as a separate line below it. It shows on hover over the block or when tabbed to; it has a background covering the code text below; it stays in the visible corner when the block scrolls horizontally (the owner asked 2026-12-03: "I thought it should be in the top right corner?");
     - "Used N tools ›" and the run's metrics line.
   - **Existing child threads (old data)** are flat links like Slack's reply indicator, in their place in the timeline, like the existing `Row::Card`. The UI no longer creates child threads (ADR-0027); this part only keeps existing child threads openable from their parent. The mockup does not draw this case:
     - no border, no background; 26 tall, text 13;
     - a 14 ↳ icon and the thread name at weight 600, in the link colour (`--interactive`, 6:1 on white);
     - secondary text in `text-weak`: "no messages", or "2 replies · last 09:03" (the time from the child thread's `last_activity_at`);
     - no › arrow;
     - hover or focus: a light `hover` background with radius 6, plus "View thread ›" in `text-base`;
     - the icon aligns with message text (indent 40); the hit area extends 6 on each side for the hover background;
     - one line per child thread; consecutive child threads stack tightly as a list, step 28 (line 26, gap 2), not 56 like message rows.
     - **No replier avatars yet** like Slack: the child thread card (contract 10) has no list of who replied.
   - The separate "Child threads" frame and the centred "No messages yet" block are removed.
4. **Composer, always at the bottom of the frame:**
   - `border-weak` border, radius 12, `shadow-xs`;
   - toolbar with attach, "Context: unknown" and the Send button.
   - Placeholder text:
     - empty thread: "Send the first message to <thread name>…";
     - thread with messages: "Reply in thread…".
5. **Status bar, 28 tall:** "Simulated data" on the left, "● Connected" on the right.

**Top-anchored, composer pinned to the bottom:**
- The thread header and timeline start at the top.
- The composer is always at the bottom of the frame, as in the existing layout (the composer is outside the scroll area).
- For short or empty threads, the empty space sits between the last row and the composer.
- Content taller than the frame scrolls above the composer.

The outer frame stays as in the mockup:
- a 248 wide sidebar, with:
  - the project row;
  - "Search ⌘K" and "New group";
  - the "GROUPS" section label;
  - group rows with badges;
  - "Settings ⌘," at the bottom;
- the content panel inset 8 with radius 10, a border and `shadow-xs`, on a `bg-base` background;
- a 640 wide reading column.

## Attachments (Lô 18.1, screen 3)
Replaces Lô 18's chip drawing; accepting, uploading and sending files stay the same.
- **Card:**
  - fixed 196 wide, 44 tall, radius 8; `surface` background;
  - 1 pt `border-weak` border, the same in every state. Dark mode alone uses `border`: in dark mode `border-weak` (`#282828`) almost matches the composer background (`#242424`) so cards lose their edge. Approved by the parent session at integration 19 (ADR-0025 item 34, `Theme::card_edge`);
  - padding 8 left, 4 right, parts 8 apart.
- **Icon cell** 28, radius 6, `surface-inset` background:
  - a 14 file icon (`FILE_TEXT`) in `icon`;
  - files that cannot be sent (too large, error): a warning icon (`TRIANGLE_ALERT`) in `danger`.
- **Line 1:** the file name 13/600 `text-strong`; truncated with "…" when long.
- **Line 2,** 12/16, in `text-base` (`#6f6f6f`, meets AA); truncated with "…" when long:
  - stored: the file size, "1.2 MB";
  - uploading: "Uploading 37%";
  - too large: "25 MB, over 20 MB", in `danger`;
  - error: the reason, without a leading "Error:" ("File not found"), in `danger`.
- **Hovering the card:** a tooltip (Rune's `El::help`) with the full name and full state. The accessible label stays as in Lô 18: name, size, full state.
- **✕ button:** a 24 `IconButton`, always shown, reachable by Tab, named "Remove <file name>".
- **Layout:** a horizontal row wrapping when out of room, 8 apart in both directions. The 640 composer fits 3 cards per row.
- **Provider warning:**
  - one line under the cards, no longer on each card;
  - a 13 warning icon and "The provider may not be able to read attachments", 12 px in `warning`;
  - only shown when at least one file is stored and the provider has not said whether it accepts files.
  - Provider says it does not accept files: as in Lô 18.
- **Under a sent message:** the same card, without ✕; line 2 only has the file size; 6 from the message content.
- **Kept from Lô 18:** dragging files over the screen ("Drop files to attach"), at most 32 cards per composer.
- **Not done:** thumbnails for image files, progress bars, opening files from history.
- **Colours** `--warning` and `--danger` in the mockup come from the app's Lô 18 screenshot (the theme's text colours after adjusting for AA); the colours in code are authoritative.

## Create dialogs
- "New group" is prefilled with today's date `dd-mm-yyyy`, preselected so typing replaces it (ADR-0027).
- "New thread" is empty.

## Data
- **Creation time** comes from `ThreadSummary.created_at` (contract 10). The field is an `Option`: when absent the event line only says "You created this thread", without guessing a time.
- **Message count** comes from `run_count`. Also an `Option`: when absent that part is dropped from the subtitle, never shown as 0. `child_count` is no longer shown anywhere (ADR-0027).
- **The Leader row** reads no thread data; the bot name and avatar live in one place in `apps/desktop` until M3 has a project Leader.
- **The event line is a new row kind;** `Row` currently only has `Run` and `Card`.

## Pending
- Lô 22 (ADR-0027): remove child threads and add the Leader row in Rune, then compare side by side with the mockup at 1x light 1108×716.
- The thread screen's scroll area must place short content at the top, even when `stick_bottom` is on. Not checked in the app.
