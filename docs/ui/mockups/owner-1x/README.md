# Thread screen mockup at the owner's display settings (2026-12-03)

The owner described the current design as "terrible-looking … not modern" and said the empty thread "looks too empty". This mockup redesigns the thread screen under the owner's actual display settings before implementation in Rune.

The owner approved:
- **One common layout for every thread** ("use 1 shared layout like this").
- **Top alignment** ("I want it anchored to the top").
- **Composer pinned to the bottom** ("the composer should be at the bottom by default").
- **Remove child threads from the UI and organize by date at the group level** (2026-12-03: "Child thread levels seem redundant since we already have group -> thread. I can create groups by date, right?"; decision: "I agree to both"). [ADR-0027](../../../adr/ADR-0027-no-child-threads-in-ui.md).
- **Leader row at the start of the thread** (same message: "When I create a new thread, the bot lead takes it on right away, so why not show its avatar?"). ADR-0027.
- **Horizontal attachment cards with light gray borders** (2026-12-03: after seeing the Batch 18 screenshot with one chip per row and borders colored by status, the owner chose "Switch to a horizontal layout"). Screen 3, "Attachments" below.

Two earlier approvals now apply only to child threads in legacy data (item 3 below):
- child threads look like Slack reply indicators, with no border ("remove the border to make it look better, like Slack");
- child threads stack vertically as a list ("child threads look better on separate lines in a list").

## Files
| File | Description |
|---|---|
| [emza-mau-1x.html](emza-mau-1x.html) | Dev-7's built mockup. Open it directly in a browser. Fonts and images are embedded. Click "Kích thước thật (1x)" (Actual size) to see it at the intended size. |
| [src.html](src.html) | Page source with placeholders for fonts and images (`__INTER__`, `__PLEX__`, `__BEFORE__`). |
| [build.py](build.py) | `python3 -I build.py [FONT_DIR]` rebuilds the page from source. By default it takes fonts from a Rune checkout at rev `71add23`. |
| [hien-tai.png](hien-tai.png) | Screenshot of the current UI supplied by the owner, shown beside the mockup for comparison. |

## Display conditions
- 1108×716 window, light UI, 1x display.
- Use only assets Rune provides:
  - light tokens from `rune-theme-opencode` (`themes/opencode/assets/theme.json`, MIT);
  - InterVariable and IBM Plex Mono fonts (OFL) from that theme.
- **Badge colors in the mockup are illustrative.** The code's colors (`5bc7c22`, `v2-avatar-*` tokens) are authoritative.
- **Sample copy** (group names and messages) is fake data except in screen 1, which reproduces the data in the owner's screenshot exactly.

## Shared thread screen layout
From top to bottom, the layout is the same for empty and long threads:

1. **Top bar, height 44:**
   - left: breadcrumb with project badge and name, then group badge and name;
   - right: only the Inspector icon button. The "↳ Child thread" button was removed (ADR-0027).
2. **Thread header:**
   - title 22/28, weight 650;
   - 13 px subtitle in `text-base`:
     - empty thread: "In 03-12-2026 · no messages yet";
     - thread with messages: "In Shell design · 3 messages · updated 09:04";
     - exclude child threads from the count (ADR-0027).
3. **Timeline in chronological order:**
   - **Opening event row** "You created this thread today at 14:02":
     - 13/20 text in `text-base`, without an avatar;
     - 14 icon in the 28-wide avatar column.
   - **Leader row** immediately after the event in every thread, empty or with messages (ADR-0027):
     - 28 bot avatar (same badge, color, and letter as the bot's messages) in the avatar column;
     - "**Leader** took this thread": name at 14/600 in `text-strong`, rest at 14 in `text-base`, 20 line height, and 8 gap from the event row;
     - shares the timestamp shown on the event row above, is not focusable, and has the accessibility label "Leader took this thread";
     - a display convention: M2 has one bot answering every thread, and the DB stores no assignment event. The name and avatar come from the same source as the bot's messages.
   - **Slack-style messages** (Batch 20):
     - 28 avatar;
     - name 14/600 and timestamp 12;
     - content 14/22;
     - Markdown, with Plex Mono 12.5 for code blocks;
     - the code block's copy button is inside its upper-right corner. It appears on hover or when reached with Tab, has a background to cover the code beneath, and stays visible at the corner when the block scrolls horizontally (owner, 2026-12-03: "I thought it should be in the upper-right corner?");
     - "Used N tools ›" and the run metrics row.
   - **Existing child threads (legacy data)** are flat links styled like Slack reply indicators and placed at their chronological position, like the existing `Row::Card`. The UI no longer creates child threads (ADR-0027). This treatment lets users open existing children from their parent. The mockup does not depict this case:
     - no border or background, height 26, text 13;
     - 14 ↳ icon and thread name at weight 600, both using the link color (`--interactive`, 6:1 on white);
     - secondary text in `text-weak`: "No messages yet" or "2 replies · last at 09:03" (time from the child thread's `last_activity_at`);
     - no trailing › arrow;
     - hover or focus: light `hover` background with a radius of 6, plus "View thread ›" in `text-base`;
     - align the icon with message text (40 indent). Extend the hit area by 6 on each side for the hover background;
     - one line per child thread. Consecutive children form a tight list with a 28 pitch (26 row, 2 gap), compared with 56 for message rows.
     - **No reply avatars yet** as in Slack. The child thread card (contract 10) has no list of participants who replied.
   - Remove the separate "Child threads" box and the centered "No messages yet" block.
4. **Composer, always at the bottom of the panel:**
   - `border-weak` border, radius 12, `shadow-xs`;
   - toolbar with attachments, "Context: unknown", and a Send button.
   - Placeholder copy:
     - empty thread: "Send the first message to <thread name>…";
     - thread with messages: "Reply in thread…".
5. **Status bar, height 28:** "Simulated data" on the left, "● Connected" on the right.

**Top alignment and bottom-pinned composer:**
- The thread header and timeline start at the top.
- The composer stays at the bottom of the panel as in the existing layout (outside the scroll area).
- In short or empty threads, the gap sits between the last row and the composer.
- Content taller than the panel scrolls above the composer.

The outer shell follows the mockup:
- sidebar width 248, containing:
  - project row;
  - "Search ⌘K" and "New group";
  - "GROUP" section label;
  - group rows with badges;
  - "Settings ⌘," at the bottom;
- content panel inset by 8 with a radius of 10, a border, and `shadow-xs` on a `bg-base` background;
- reading column width 640.

## Attachments (Batch 18.1, screen 3)
Replaces the Batch 18 chip styling. Receiving, uploading, and sending files work as before.
- **Card:**
  - fixed width 196, height 44, radius 8, `surface` background;
  - 1 `border-weak` border, the same in every state. Dark mode uses `border`: dark `border-weak` (`#282828`) is almost indistinguishable from the composer background (`#242424`), so the card loses its outline. The parent session approved this in integration 19 (ADR-0025 section 34, `Theme::card_edge`);
  - left padding 8, right padding 4, and 8 between elements.
- **Icon tile** 28, radius 6, `surface-inset` background:
  - 14 file icon (`FILE_TEXT`) in `icon`;
  - files that cannot be sent (too large or failed) show the warning icon (`TRIANGLE_ALERT`) in `danger`.
- **Line 1:** filename at 13/600 in `text-strong`. Truncate long names with "…".
- **Line 2,** 12/16 in `text-base` (`#6f6f6f`, meets AA). Truncate long text with "…":
  - saved: file size, "1,2 MB";
  - uploading: "Uploading 37%";
  - too large: "25 MB, over 20 MB", in `danger`;
  - failed: reason alone without an "Error:" prefix ("File not found"), in `danger`.
- **Hover the card:** tooltip (Rune's `El::help`) includes the full filename and status. The accessibility label follows Batch 18: name, size, and full status.
- **✕ button:** 24 `IconButton`, always visible, keyboard-focusable, labeled "Remove <filename>".
- **Arrangement:** horizontal with wrapping and 8 gaps in both directions. A 640-wide composer fits 3 cards per row.
- **Provider warning:**
  - one line below the cards replaces individual warnings;
  - 13 warning icon and "The provider may not be able to read attachments", 12 px in `warning`;
  - show only if at least one file is saved and the provider has not indicated attachment support.
  - If the provider says it does not accept attachments, use the Batch 18 behavior.
- **Below a sent message:** same card without ✕. Line 2 shows only the file size. Gap of 6 below the message content.
- **As in Batch 18:** drag files over the window ("Drop files to attach"), up to 32 cards per composer.
- **Out of scope:** image thumbnails, progress bars, and opening files from history.
- **Colors** `--warning` and `--danger` in the mockup come from the app's Batch 18 screenshot (theme text colors after changes to meet AA). The code's colors are authoritative.

## Creation dialogs
- "New group" prefills today's date in `dd-mm-yyyy` and selects it so typing replaces it (ADR-0027).
- "New thread" starts empty.

## Data
- **Creation time** comes from `ThreadSummary.created_at` (contract 10). The field is an `Option`. If absent, the event row displays only "You created this thread", without guessing a time.
- **Message count** comes from `run_count`. It is also an `Option`. If absent, omit the count from the subtitle. Do not display 0. `child_count` is no longer displayed (ADR-0027).
- **Leader row** reads no thread data. The bot's name and avatar live in one place in `apps/desktop` until M3 has per-project Leaders.
- **The event row is a new row type.** `Row` currently has only `Run` and `Card`.

## Pending
- Batch 22 (ADR-0027): remove child threads and add the Leader row in Rune, then compare side by side with the mockup at 1x in a light 1108×716 window.
- The thread screen's scroll area must place short content at the top even when `stick_bottom` is enabled. This has not been checked in the app.
