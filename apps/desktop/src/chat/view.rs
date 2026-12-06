use std::borrow::Cow;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use emza_design_system::components::{
    AttachmentChip, AttachmentState, IconButton, MessageBubble, Reported, RunFooter, Sender,
};
use emza_design_system::kit::{Card, Collapsible, Markdown};
use emza_design_system::{Theme, icons, radius, size, space};
use rune::{El, GrowthSpec, LiveRegion, ScrollSpec, Tx, col, el, row, text};

use super::head;
use super::rows::{self, Row, Stamp};
use super::state::{Chat, Run, RunState, USAGE_INCOMPLETE, USAGE_NOT_REPORTED};
use crate::i18n::{t, t_args};
use crate::shell::state::State;
use crate::slice_ui::{button, icon_text_button};
use crate::workspace;

pub(crate) const TRANSCRIPT: &str = "message-list";
/// Fixture bubbles keep their recorded time; live bubbles carry the send time (UTC).
const FIXTURE_TIME: &str = "09:00";
/// The catalog key of the status bar's note while the chat is a fixture replay (the bar says it with `t`).
pub(crate) const FIXTURE_NOTE: &str = "chat.view.fixture_note";

/// S3 transcript + S4 composer. `connected` gates Send (typing is never gated). The thread
/// header (breadcrumb) lives in the content panel header since Lô 12; the transcript starts, from the
/// top, with the thread's title and line (`super::head`), then its rows; rows and composer share one
/// reading column, centred and capped at `size::THREAD_COLUMN` (640, Lô 21), and the composer stays at
/// the bottom of the window. The rows are the opening event, the runs and the cards of the thread's
/// child threads among them (`super::rows`).
pub(crate) fn view(s: &State, chat: &Chat, theme: Theme, width: f32, connected: bool) -> El {
    let content_width = (width - 2.0 * space::LG).clamp(1.0, size::THREAD_COLUMN);
    let thread = s.ws.open_thread_id().map(str::to_owned);
    let rows = Rc::new(rows_of(s, chat, thread.as_deref()));
    let version = {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        rows.as_slice().hash(&mut h);
        // The words of the rows are said in the current language: a change of it rebuilds them.
        crate::i18n::current().hash(&mut h);
        (chat.rows_epoch, h.finish())
    };
    let scroll = thread.as_deref().map(|id| s.ws.thread_scroll(id));
    let mut list = col()
        .key(TRANSCRIPT)
        .role("log")
        .label(t("chat.view.transcript_label"))
        .focusable(true)
        .focus_ring(theme.focus_width(), 2.0, theme.focus)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::stick_bottom())
        .on_at_bottom_if(|state: &mut State, bottom| {
            let Some(chat) = state.chat.as_mut() else {
                return false;
            };
            let changed = chat.at_bottom != bottom;
            chat.at_bottom = bottom;
            changed
        });
    // Lô 12: where the transcript is scrolled, for the way back to it.
    if let Some(cell) = scroll {
        list = list.on_scroll_offset(move |at: rune::ScrollPos| {
            cell.set(workspace::state::Scroll {
                offset: at.offset[1],
                max: at.max[1],
            });
        });
    }
    let mut list = list;
    // The title and its line, scrolling with the rows under them.
    if let Some(card) = thread.as_deref().and_then(|id| s.ws.card(id)) {
        list = list.child(head::head(&s.ws, card, &theme));
    }
    let list = list.child(
        col()
            .key("chat-rows")
            .growth(GrowthSpec::default())
            .w_full()
            .virtual_rows(
                rows.len(),
                112.0,
                {
                    let rows = Rc::clone(&rows);
                    move |state: &State, index| {
                        Cow::Owned(match &state.chat {
                            Some(chat) if index < rows.len() => rows::key(&rows, index, chat),
                            _ => "missing".to_owned(),
                        })
                    }
                },
                {
                    let rows = Rc::clone(&rows);
                    let thread = thread.clone();
                    move |state: &State, index| {
                        let mut cell = col().w_full().max_w(size::THREAD_COLUMN).gap(space::MD);
                        match (rows.get(index), &state.chat) {
                            (Some(Row::Opening), _) => {
                                let card = thread.as_deref().and_then(|id| state.ws.card(id));
                                cell = cell.child(head::opening(card, &state.ws, &theme));
                            }
                            (Some(Row::Leader), _) => {
                                cell = cell.child(head::leader(&theme, state.bot_name()));
                            }
                            (Some(Row::Run(at)), Some(chat)) => {
                                if let Some(run) = chat.runs.get(*at) {
                                    if let Some(prompt) = &run.prompt {
                                        cell = cell.child(user(run, prompt, &theme));
                                    }
                                    cell = cell.child(bot(
                                        run,
                                        &theme,
                                        content_width,
                                        *at + 1 == chat.runs.len(),
                                        state.bot_name(),
                                    ));
                                }
                            }
                            (Some(Row::Cards(ids)), _) => {
                                // Lô 21: the child threads that follow one another are a list, one
                                // line each (each its own button, in time order), packed close and
                                // lined up with the messages' text (the icon in its column).
                                let lines = ids
                                    .iter()
                                    .filter_map(|id| state.ws.card(id))
                                    .map(|card| {
                                        workspace::card::view_in_thread(
                                            card,
                                            &theme,
                                            state.ws.now(),
                                        )
                                    })
                                    .collect::<Vec<_>>();
                                if !lines.is_empty() {
                                    cell = cell.child(
                                        col()
                                            .key("child-links")
                                            .w_full()
                                            .pl(MessageBubble::INDENT - workspace::card::LINK_PAD)
                                            .gap(LINK_GAP)
                                            .children(lines.into_iter().map(|line| {
                                                // In a line of its own so it can give width
                                                // back on a narrow window (its title is cut).
                                                row().w_full().min_w(0.0).child(line)
                                            })),
                                    );
                                }
                            }
                            _ => {}
                        }
                        // The opening event and the child threads stand close to what they belong
                        // to (2 pt between lines); the messages have room around them.
                        let (top, bottom) = padding(&rows, index);
                        col()
                            .w_full()
                            .items_center()
                            .px(space::LG)
                            .pt(top)
                            .pb(bottom)
                            .child(cell)
                    }
                },
            )
            .virtual_rows_append_only()
            // T16c: runs loaded from history go in front of the list; a changed version
            // rekeys it (it keeps the rows on screen where they are by itself). The version
            // also covers the cards, which come in as the child pages and older history load.
            .virtual_rows_version(version)
            .on_visible_rows(|state: &mut State, rows: std::ops::Range<usize>| {
                // The first row is on screen: ask for older runs (once per load).
                match &mut state.chat {
                    Some(chat) if rows.start == 0 && chat.wants_older() && !chat.request_older => {
                        chat.request_older = true;
                        true
                    }
                    _ => false,
                }
            }),
    );
    let mut pane = col().key("chat").w_full().grow(1.0).min_h(0.0);
    pane = pane.child(list);
    if !chat.at_bottom {
        pane = pane.child(
            row()
                .w_full()
                .justify_center()
                .px(space::LG)
                .py(space::XS)
                .child(
                    icon_text_button(
                        "jump-latest",
                        t("chat.view.jump_latest"),
                        &icons::CHEVRON_DOWN,
                        &theme,
                    )
                    .on_press_tx(|_: &mut State, tx| tx.scroll_to_bottom_instant(TRANSCRIPT)),
                ),
        );
    }
    if chat.retry_error {
        pane = pane.child(
            text(t("chat.view.retry_unavailable"))
                .role("alert")
                .color(theme.danger),
        );
    }
    let title = thread
        .as_deref()
        .and_then(|id| s.ws.card(id))
        .map(|card| card.title.as_str());
    let placeholder = composer_placeholder(chat, title);
    let identity = composer_identity(s);
    // Files dropped anywhere on the thread's screen go to its composer.
    crate::attach::ui::drop_target(
        pane.child(super::composer::view(
            chat,
            &theme,
            connected,
            &placeholder,
            identity.as_deref(),
        )),
        &crate::attach::ui::Target::Thread,
    )
}

/// The gap between two child threads' lines, and between such a line and the row above it (Lô 21).
const LINK_GAP: f32 = 2.0;

/// The room above and below a row of the transcript: the opening event and the lines of the child
/// threads are packed ([`LINK_GAP`]), the messages have room around them.
fn padding(rows: &[Row], index: usize) -> (f32, f32) {
    let after = rows.get(index + 1);
    let before = index.checked_sub(1).and_then(|prev| rows.get(prev));
    let cards = |row: Option<&Row>| matches!(row, Some(Row::Cards(_)));
    // Room below a row: the lines of child threads come at 2, anything else has the messages' room.
    let below = if cards(after) { LINK_GAP } else { space::MD };
    match rows.get(index) {
        // The opening event: close under the head, and 8 above the row that says who took the thread.
        Some(Row::Opening) => (space::XS / 2.0, space::SM),
        // That row hangs under the opening event (its 8 is the opening's bottom).
        Some(Row::Leader) => (0.0, below),
        // The lines hang under what they follow (the 2 is that row's bottom); the messages' room
        // follows them.
        Some(Row::Cards(_)) => (
            0.0,
            if matches!(after, Some(Row::Run(_))) {
                space::MD
            } else {
                LINK_GAP
            },
        ),
        _ => (if cards(before) { space::SM } else { space::MD }, below),
    }
}

/// What the empty composer field says: a thread with no message waits for its first one ("Send the first
/// message to <thread>…"), a thread with messages is replied to ("Reply in thread…").
pub(crate) fn composer_identity(s: &State) -> Option<String> {
    let live = s.live.as_ref()?;
    let project = s.ws.project.as_deref()?;
    let leader = live.leader_summary(project);
    let provider = leader.map(|leader| leader.bot.provider.as_str());
    let account = leader
        .and_then(|leader| leader.account_id.as_deref())
        .map(|account| {
            s.accounts
                .items
                .iter()
                .find(|item| item.id == account)
                .map(|item| item.label.as_str())
                .unwrap_or("Unknown")
        });
    let model = leader.and_then(|leader| leader.bot.default_model.as_deref());
    Some(format!(
        "{} · {} · {}",
        provider.unwrap_or("Unknown"),
        account.unwrap_or("Unknown"),
        model.unwrap_or("Unknown")
    ))
}

pub(super) fn composer_placeholder(chat: &Chat, title: Option<&str>) -> String {
    match (chat.runs.is_empty(), title) {
        (true, Some(title)) => t_args("chat.composer.placeholder.first_in", &[("title", title)]),
        (true, None) => t("chat.composer.placeholder.first").to_owned(),
        (false, _) => t("chat.composer.placeholder.reply").to_owned(),
    }
}

/// The rows of the thread's transcript: its runs and, for a root thread, its child threads.
fn rows_of(s: &State, chat: &Chat, thread: Option<&str>) -> Vec<Row> {
    let stamps: Vec<Stamp> = thread
        .filter(|id| s.ws.card(id).is_none_or(|card| card.parent_id.is_none()))
        .and_then(|id| s.ws.children_of(id))
        .map(|children| {
            children
                .ids
                .iter()
                .filter_map(|id| s.ws.card(id))
                .map(|card| Stamp {
                    id: card.id.clone(),
                    created_at: card.created_at.clone(),
                })
                .collect()
        })
        .unwrap_or_default();
    rows::rows(chat, &stamps)
}

fn time(run: &Run) -> String {
    run.time.clone().unwrap_or_else(|| FIXTURE_TIME.to_owned())
}

fn user(run: &Run, prompt: &str, theme: &Theme) -> El {
    let words = text(prompt)
        .font(theme.fonts().reading)
        .color(theme.text)
        .wrap();
    // Lô 18: the files of the message are cards under its words, 6 pt from them (Lô 18.1).
    let body = if run.files.is_empty() {
        words
    } else {
        col()
            .gap(SENT_FILES_GAP)
            .w_full()
            .child(words)
            .child(sent_files(run, theme))
    };
    MessageBubble {
        sender: Sender::User,
        time: time(run),
    }
    .view(theme, body, None)
    .key(format!("user-bubble-{}", run.id))
}

/// Space between a message's words and the cards of its files (Lô 18.1).
const SENT_FILES_GAP: f32 = 6.0;

/// The files a message was sent with: the composer's cards without the ✕ (a message is not edited) and
/// with the size alone on the second line, wrapping with 8 pt between them each way.
fn sent_files(run: &Run, theme: &Theme) -> El {
    let mut files = row()
        .key(format!("user-files-{}", run.id))
        .role("list")
        .label(t("chat.view.sent_files_label"))
        .w_full()
        .gap(space::SM)
        .flex_wrap();
    for (i, file) in run.files.iter().enumerate() {
        let chip = AttachmentChip {
            name: file.name.clone(),
            size: crate::attach::size_text(file.size),
            state: AttachmentState::Ready,
        };
        files = files.child(
            chip.view_sent(theme)
                .key(format!("user-file-{}-{i}", run.id)),
        );
    }
    files
}

/// Lô 7: a finished history run whose reply was not replayed says so and offers "Load content"
/// instead of an empty bubble; while its reply is on the way it says "Loading content…".
fn reply_note(run: &Run, theme: &Theme) -> Option<El> {
    let caption = theme.fonts().caption;
    if run.loading_reply() {
        return Some(
            text(t("chat.view.reply_loading"))
                .key(format!("run-loading-{}", run.id))
                .role("status")
                .live_region(LiveRegion::Polite)
                .font(caption)
                .color(theme.text_secondary),
        );
    }
    if !run.reply_unloaded() {
        return None;
    }
    let id = run.id;
    Some(
        row()
            .key(format!("run-unloaded-{id}"))
            .w_full()
            .gap(space::SM)
            .items_center()
            .child(
                text(t("chat.view.reply_unloaded"))
                    .font(caption)
                    .color(theme.text_secondary)
                    .wrap(),
            )
            .child(
                crate::slice_ui::button(
                    &format!("load-reply-{id}"),
                    t("chat.view.reply_load"),
                    theme,
                )
                .on_press(move |s: &mut State| {
                    if let Some(chat) = &mut s.chat {
                        chat.request_reply(id);
                    }
                }),
            ),
    )
}

/// How far the copy button stands from the block's top and right edges.
pub(crate) const COPY_INSET: f32 = 6.0;

/// A code block with its copy button in the top-right corner, inside it (Lô 21.1, the owner: "sao cái
/// nút copy lại nằm ở dưới kia, tôi tưởng nó phải ở góc trên phải").
///
/// The button is pinned to a frame that wraps the block and does not scroll: a block wider than the
/// bubble scrolls its code sideways inside the card, and the button stays where it can be seen. It
/// shows while the pointer is over the block or the keyboard is on the button (the frame is a hover
/// group, which keyboard focus inside also lights), and has the block's own fill behind it so it
/// covers the code under it. The block then has no row under it. The button keeps its name "Sao chép
/// mã", its key `copy-code-<run>-<index>` and its place in the Tab order (after its block).
fn copy_corner(card: El, index: usize, source: &str, run_id: usize, theme: &Theme) -> El {
    let source = source.to_owned();
    let button = IconButton::new(&icons::COPY, t("chat.view.copy_code"))
        .view(theme)
        .key(format!("copy-code-{run_id}-{index}"))
        .on_press_tx(move |_: &mut State, tx: &mut Tx| {
            crate::shell::toast::copy(tx, source.clone());
        });
    // The block's own fill (the kit's code card), so the button hides the code under it.
    let backing = row()
        .key(format!("copy-code-backing-{run_id}-{index}"))
        .fill(theme.kit().c.layer_01)
        .radius(radius::MD)
        .group_opacity(0.0, 1.0)
        .pin(None, Some(COPY_INSET), Some(COPY_INSET), None)
        .child(button);
    // (The kit keys this frame itself, `b<n>`: the tests find it as the button's grandparent.)
    col().w_full().hover_group().child(card).child(backing)
}

fn bot(run: &Run, theme: &Theme, content_width: f32, can_retry: bool, bot_name: &str) -> El {
    let status = run.state.status();
    let caption = theme.fonts().caption;
    // T20: a finished reply carries no visible "Completed" over its text (the footer already
    // says it ended). The status element stays, zero-size, so screen readers still hear it.
    let status_el = text(status)
        .key(format!("run-status-{}", run.id))
        .role("status")
        .label(status)
        .live_region(LiveRegion::Polite)
        .font(caption)
        .color(theme.text_secondary);
    let status_el = if matches!(run.state, RunState::Completed) {
        // Zero-size, and pulled up by the body's gap so it does not leave a blank line between the
        // sender's name and the reply (Lô 20).
        el().key(format!("run-status-{}", run.id))
            .role("status")
            .label(status)
            .live_region(LiveRegion::Polite)
            .w(0.0)
            .h(0.0)
            .mb(-space::SM)
    } else {
        status_el
    };
    let mut body = col()
        .w_full()
        .min_w(0.0)
        .max_w(content_width)
        .gap(space::SM)
        .child(status_el);
    if !run.text.is_empty() {
        // T26: the kit's `Markdown`, for the streaming reply and the finished one alike. It parses
        // the growing text from its last block, keeps earlier blocks' keys, and draws a table, a
        // code block (its own copy button) or an unclosed fence as it arrives. Selectable, copy as
        // drawn. No `on_link`: a link is styled text, not a Tab stop, and nothing opens by itself
        // (an external-open policy is a later decision, Security).
        let streaming = !run.state.terminal();
        let (run_id, th) = (run.id, *theme);
        let mut markdown = Markdown::new(run.text.clone())
            .streaming(streaming)
            .selectable(true)
            .wrap_anywhere(true)
            // A table wider than the bubble scrolls sideways inside it (S3-9) instead of clipping.
            .scroll_wide(true)
            // Each code block has a copy button in its top-right corner (S3-9, Lô 21.1): the source as
            // written. It is not a line of its own under the block.
            .code_frame(move |card, code| copy_corner(card, code.index, code.source, run_id, &th));
        if streaming {
            // S3: the stream's caret, at the end of the last line (the kit's streaming reveal has
            // none of its own).
            markdown = markdown.trailing_on_last_line(
                space::XS,
                text("▍")
                    .key(format!("stream-caret-{}", run.id))
                    .font(theme.fonts().reading)
                    .color(theme.text_secondary)
                    .a11y_hidden(),
            );
        }
        body = body.child(
            markdown
                .build(&theme.kit())
                .key(format!("run-text-{}", run.id)),
        );
        if run.truncated {
            body = body.child(
                text(t("chat.view.truncated"))
                    .key(format!("run-truncated-{}", run.id))
                    .role("status")
                    .font(caption)
                    .color(theme.text_secondary)
                    .wrap(),
            );
        }
    }
    if let Some(note) = reply_note(run, theme) {
        body = body.child(note);
    }
    if let Some(tools) = tools(run, theme) {
        body = body.child(tools);
    }
    if let RunState::Failed(error) = &run.state {
        let (code, message) = crate::safe_error::safe_error(&error.code);
        // T26: the kit's `Card` with the danger accent. Only the mapped code and sentence are
        // drawn (`safe_error`); nothing from the wire reaches the screen or the a11y label.
        let mut card = Card::new()
            .accent(theme.danger)
            .child(text(code).font(theme.fonts().mono).color(theme.text).wrap())
            .child(
                text(message)
                    .font(theme.fonts().ui)
                    .color(theme.text)
                    .wrap(),
            );
        if code == emza_protocol::error_code::AUTH_REQUIRED {
            card = card.child(
                button(
                    &format!("run-error-sign-in-{}", run.id),
                    t("error.action.sign_in_again"),
                    theme,
                )
                .on_press_tx(crate::shell::actions::open_settings_tx),
            );
        }
        if code == "no_leader" {
            card = card.child(
                button(
                    &format!("run-error-configure-assistant-{}", run.id),
                    t("error.action.configure_assistant"),
                    theme,
                )
                .on_press_tx(crate::shell::actions::open_settings_tx),
            );
        }
        if code == "session_not_found" && run.can_start_new_session() {
            let id = run.id;
            card = card.child(
                button(
                    &format!("run-error-new-session-{id}"),
                    t("error.action.start_new_session"),
                    theme,
                )
                .on_press_tx(move |s: &mut State, tx| {
                    if let Some(chat) = &mut s.chat {
                        chat.retry(id, tx.clock());
                        tx.request_poll();
                    }
                }),
            );
        }
        body = body.child(
            card.build(&theme.kit())
                .key(format!("run-error-{}", run.id))
                .role("alert")
                .label(format!("{code} · {message}")),
        );
    }
    let footer = RunFooter {
        duration: run
            .duration
            .map(|time| format!("{:.1} s", time.as_secs_f64()).replace('.', ",")),
        tokens: footer_tokens(&run.tokens),
        steps: Some(run.steps),
    };
    MessageBubble {
        sender: super::bot::sender(bot_name),
        time: time(run),
    }
    .view(
        theme,
        body,
        Some({
            let id = run.id;
            let key = format!("chat-run-footer-{id}");
            // Footer line: run metrics (open the inspector) and, at its end, the hover actions,
            // so revealing them never moves the transcript.
            row()
                .w_full()
                .min_w(0.0)
                .gap(space::SM)
                .items_center()
                .child(
                    footer
                        .view(theme)
                        // Lined up with the message above it: the button's own padding is taken
                        // off its left, so its text starts where the text does.
                        .ml(-footer_outdent(theme))
                        .key(key.clone())
                        .on_press_tx(move |s: &mut State, tx| {
                            crate::inspector::view::open(
                                s,
                                tx,
                                crate::inspector::state::Target::Chat(id),
                                Some(key.clone()),
                            );
                        }),
                )
                .child(bot_actions(run, theme, can_retry && run.can_retry()))
        }),
    )
    .key(format!("bot-bubble-{}", run.id))
    .hover_group()
}

/// The run's tokens as its footer says them. The reason a count is unknown is kept as a catalog key
/// (`state::USAGE_*`), so it is said here, in the language of the screen now; any other text stays.
fn footer_tokens(tokens: &Reported<String>) -> Reported<String> {
    match tokens {
        Reported::Unknown { reason } => Reported::unknown(match reason.as_str() {
            USAGE_NOT_REPORTED => t(USAGE_NOT_REPORTED),
            USAGE_INCOMPLETE => t(USAGE_INCOMPLETE),
            other => other,
        }),
        counted => counted.clone(),
    }
}

/// How far the run's meta line is pulled left: the horizontal padding of the kit's small button it
/// is, so its text starts where the reply's text does (read from the kit, not copied).
fn footer_outdent(theme: &Theme) -> f32 {
    emza_design_system::kit::ButtonMetrics::kit(&theme.kit())
        .small
        .padding_x
}

/// T20: tool use folds into one secondary line, "Used N tools ›", that expands to the
/// last tool and its outcome. While a tool runs the line names it instead.
fn tools(run: &Run, theme: &Theme) -> Option<El> {
    let (name, outcome) = run.last_tool.as_ref()?;
    let id = run.id;
    let caption = theme.fonts().caption;
    // T14-F04: "running" only while the run says a tool runs; a tool that never reported its end
    // (the run moved on) reads "unknown result", not running for ever.
    let running = outcome.is_none() && run.state == RunState::ToolRunning;
    let outcome = t(match outcome {
        Some(true) => "chat.tools.outcome.ok",
        Some(false) => "chat.tools.outcome.failed",
        None if running => "chat.tools.outcome.running",
        None => "chat.tools.outcome.unknown",
    });
    let summary = if running {
        t_args("chat.tools.summary.running", &[("name", name)])
    } else {
        t_args(
            "chat.tools.summary.used",
            &[("count", &run.steps.max(1).to_string())],
        )
    };
    let open = run.tools_open;
    // T26: the kit's ghost `Collapsible` (its trigger is the disclosure button; the content is the
    // last tool and its outcome).
    let mut tools = Collapsible::new(summary.clone(), open)
        .ghost()
        // Lô 15: a dim line with a chevron that always shows, "Used 1 tool ›", as in the
        // demo (the kit's own is dark text and an arrow only on hover).
        .arrow_always()
        .on_toggle(move |s: &mut State| {
            if let Some(run) = s
                .chat
                .as_mut()
                .and_then(|chat| chat.runs.iter_mut().find(|run| run.id == id))
            {
                run.tools_open = !run.tools_open;
            }
        });
    if open {
        tools = tools.child(
            text(t_args(
                "chat.tools.detail",
                &[("name", name), ("outcome", outcome)],
            ))
            .key(format!("run-tools-detail-{id}"))
            .font(caption)
            .color(theme.text_secondary)
            .wrap(),
        );
    }
    let mut kit = theme.kit();
    kit.c.std_text = theme.text_secondary;
    kit.glyph.triangle_right = &icons::CHEVRON_RIGHT;
    kit.glyph.triangle_down = &icons::CHEVRON_DOWN;
    Some(tools.build(&kit).key(format!("run-tools-{id}")))
}

/// Hover actions under a reply (S3): Copy (when there is text), Retry (only a failed or
/// interrupted run that may be retried), Inspect (opens the run in the inspector). They show on
/// pointer hover or keyboard focus inside the bubble; Retry keeps the row visible on its own,
/// because a failed run must offer it without hunting for it.
fn bot_actions(run: &Run, theme: &Theme, retry: bool) -> El {
    let id = run.id;
    let mut actions = row()
        .key(format!("bot-actions-{id}"))
        .role("toolbar")
        .label(t("chat.actions.label"))
        .gap(space::XS)
        .items_center();
    if !run.text.is_empty() {
        let text = run.text.clone();
        actions = actions.child(
            IconButton::new(&icons::COPY, t("chat.actions.copy"))
                .view(theme)
                .key(format!("copy-{id}"))
                .on_press_tx(move |_: &mut State, tx| {
                    crate::shell::toast::copy(tx, text.clone());
                }),
        );
    }
    if retry {
        actions = actions.child(
            IconButton::new(&icons::ROTATE_CCW, t("chat.actions.retry"))
                .view(theme)
                .key(format!("retry-{id}"))
                .on_press_tx(move |s: &mut State, tx| {
                    if let Some(chat) = &mut s.chat {
                        chat.retry(id, tx.clock());
                        tx.request_poll();
                    }
                }),
        );
    }
    let key = format!("inspect-{id}");
    actions
        .child(
            IconButton::new(&icons::SCAN_SEARCH, t("chat.actions.inspect"))
                .view(theme)
                .key(key.clone())
                .on_press_tx(move |s: &mut State, tx| {
                    crate::inspector::view::open(
                        s,
                        tx,
                        crate::inspector::state::Target::Chat(id),
                        Some(key.clone()),
                    );
                }),
        )
        .group_opacity(if retry { 1.0 } else { 0.0 }, 1.0)
}
