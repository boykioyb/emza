use emza_design_system::components::{
    IconButton, MessageBubble, Reported, RunFooter, Sender, UnknownValue,
};
use emza_design_system::kit::{Card, Collapsible, Divider, SegmentedControl};
use emza_design_system::{Theme, icons, space};
use rune::{El, ScrollSpec, Tx, col, row};

use super::state::{Run, SafeEvent, Tab, Target};
use crate::i18n::{t, t_args};
use crate::safe_error::safe_error;
use crate::shell::state::{Connection, State};
use crate::slice_ui::{button, icon_text_button, label, muted};

/// The thread the fixture chat belongs to (fixture mode, `workspace::fixture`).
pub const FIXTURE_THREAD: &str = "t-fixture";
/// The inspector's tabs in order (S5): the tab and the key of the name shown.
const TAB_NAMES: [(Tab, &str); 4] = [
    (Tab::Overview, "inspector.tab.overview"),
    (Tab::Timeline, "inspector.tab.timeline"),
    (Tab::Tools, "inspector.tab.tools"),
    (Tab::Raw, "inspector.tab.raw"),
];
const FOOTER: &str = "fixture-run-footer";

pub fn open_latest(s: &mut State, tx: &mut Tx) {
    let mut target = Target::Sidebar;
    if crate::chat::shown(s)
        && let Some(id) = s.chat.as_ref().and_then(crate::chat::Chat::latest_attempt)
    {
        target = Target::Chat(id);
    }
    open(s, tx, target, tx.focused().map(str::to_owned));
}

pub fn open(s: &mut State, tx: &mut Tx, target: Target, trigger: Option<String>) {
    s.inspector.target = target;
    s.inspector.return_focus = trigger;
    s.inspector.tab = Tab::Overview;
    s.inspector.selected_seq = None;
    s.inspector.tool_details = None;
    s.set_inspector_open(true);
    s.save_prefs();
    tx.focus("inspector-close", true);
}

pub fn close(s: &mut State, tx: &mut Tx) {
    s.set_inspector_open(false);
    s.save_prefs();
    if let Some(key) = s.inspector.return_focus.take() {
        tx.return_focus(key, true);
    }
}

fn current(s: &State) -> Option<&Run> {
    match s.inspector.target {
        Target::Sidebar => fixture_run(s),
        Target::Chat(id) => s.chat.as_ref()?.inspection(id),
    }
}

fn fixture_run(s: &State) -> Option<&Run> {
    (s.ws.open_thread_id() == Some(FIXTURE_THREAD))
        .then_some(s.inspector.run.as_ref())
        .flatten()
}

fn duration(us: i64) -> String {
    format!("{}.{:03} ms", us / 1000, us % 1000)
}

pub fn fixture_message(s: &State, theme: &Theme) -> Option<El> {
    let run = fixture_run(s)?;
    if run.message.is_empty() {
        return None;
    }
    let tokens = run
        .input
        .zip(run.output)
        .and_then(|(a, b)| a.checked_add(b));
    let footer = RunFooter {
        duration: run.total_us().map(duration),
        tokens: run.usage(tokens),
        steps: Some(run.tools),
    };
    let inspect = footer
        .view(theme)
        .key(FOOTER)
        .on_press_tx(|s: &mut State, tx| open(s, tx, Target::Sidebar, Some(FOOTER.into())));
    Some(
        MessageBubble {
            sender: Sender::Bot {
                name: t("inspector.fixture.bot").into(),
            },
            time: String::new(),
        }
        .view(
            theme,
            col()
                .w_full()
                .gap(space::XS)
                .child(
                    label(run.message.clone(), theme)
                        .key("fixture-run-text")
                        .wrap_anywhere(),
                )
                .children(run.message_truncated.then(|| {
                    // T15-F04: the inspector keeps 64 KiB of the reply and says so.
                    muted(t("inspector.reply.truncated"), theme)
                        .key("message-truncated")
                        .role("status")
                        .wrap()
                })),
            Some(inspect),
        ),
    )
}

pub fn view(s: &State, theme: &Theme) -> El {
    let run = current(s);
    let title = run.map_or_else(
        || t("inspector.title").to_owned(),
        |run| t_args("inspector.run.title", &[("id", &run.id)]),
    );
    let mut pane = col()
        .key("inspector-slot")
        .label(t("inspector.content_label"))
        .focusable(true)
        .focus_ring(theme.focus_width(), 2.0, theme.focus)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(space::SM)
        .child(
            row()
                .gap(space::SM)
                .items_center()
                .child(
                    label(title, theme)
                        .font(theme.fonts().ui_medium)
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    IconButton::new(&icons::X, t("inspector.close"))
                        .shortcut("⌘⇧I")
                        .view(theme)
                        .key("inspector-close")
                        .on_press_tx(close),
                ),
        );
    let Some(run) = run else {
        return pane.child(muted(t("inspector.run.gone"), theme));
    };
    pane = pane.child(
        label(run.status.label(), theme)
            .key("inspector-status")
            .role("status"),
    );
    if let Some(started) = &run.started_at {
        pane = pane.child(
            muted(
                t_args("inspector.run.started", &[("started", started)]),
                theme,
            )
            .wrap_anywhere(),
        );
    }
    if matches!(
        s.connection,
        Some(Connection::Disconnected | Connection::Reconnecting)
    ) {
        pane = pane.child(muted(t("inspector.run.stale"), theme).role("status"));
    }
    // T27: the tab strip is the kit's `SegmentedControl::as_tabs` (role `tablist`, roving ←/→, one
    // Tab stop), keyed `inspector-tabs`; its segments are `segment0…3` inside it.
    let tabs = SegmentedControl::new(
        &[
            t(TAB_NAMES[0].1),
            t(TAB_NAMES[1].1),
            t(TAB_NAMES[2].1),
            t(TAB_NAMES[3].1),
        ],
        Some(
            TAB_NAMES
                .iter()
                .position(|(tab, _)| *tab == s.inspector.tab)
                .unwrap_or(0),
        ),
    )
    .label(t("inspector.content_label"))
    .as_tabs()
    // "Raw Events" truncated to "Raw Ev…" at the 360 pt pane; the short label keeps the full
    // name as the tooltip (T27, review.md).
    .help(3, t("inspector.tab.raw_help"))
    .width(None)
    .on_pick(|s: &mut State, i, _| {
        s.inspector.tab = TAB_NAMES[i.min(TAB_NAMES.len() - 1)].0;
        s.inspector.selected_seq = None;
        s.inspector.tool_details = None;
    })
    .build(&theme.kit())
    .key("inspector-tabs");
    let content = match s.inspector.tab {
        Tab::Overview => overview(s, run, theme),
        Tab::Timeline => timeline(run, theme),
        Tab::Tools => tools(run, s.inspector.tool_details, theme),
        Tab::Raw => raw(run, s.inspector.selected_seq, theme),
    };
    pane.child(tabs).child(
        col()
            .key(format!("inspector-content-{:?}", s.inspector.tab))
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(content),
    )
}

fn overview(s: &State, run: &Run, theme: &Theme) -> El {
    let mut content = col().w_full().gap(space::SM);
    if let Some((code, _)) = run.error {
        // The words are asked for again at every frame: `run.error` kept them in the language of the
        // moment the run failed.
        let (_, message) = safe_error(code);
        content = content.child(
            label(format!("{code} · {message}"), theme)
                .color(theme.danger)
                .role("alert")
                .key("inspector-error")
                .wrap_anywhere(),
        );
    }
    if let Some(card) = s.ws.open_thread_id().and_then(|id| s.ws.card(id)) {
        content = content.child(
            muted(
                t_args(
                    "inspector.overview.run_of",
                    &[("title", &card.title), ("id", &run.id)],
                ),
                theme,
            )
            .truncate(),
        );
    }
    // T27: two kit `Card`s, timing and usage, with the same keyed metric rows as before. The Card's
    // own title draws a faint dash placeholder and its accent rule defaults to a dark `icon_base`,
    // so the heading is a plain label above the Card and the rule is the neutral border colour.
    let mut timing_card = Card::new().accent(theme.border);
    let provider_model = run.snapshot.as_ref().map_or_else(
        || Reported::unknown(t("inspector.reason.provider_model")),
        |snapshot| match snapshot.model_id.as_deref() {
            Some(model) => Reported::Observed(format!("{} · {model}", snapshot.package_id)),
            None => Reported::unknown(t("inspector.reason.provider_model")),
        },
    );
    let account = run
        .snapshot
        .as_ref()
        .and_then(|snapshot| snapshot.account_id.as_ref())
        .and_then(|id| {
            s.accounts
                .items
                .iter()
                .find(|account| &account.id == id)
                .map(|account| Reported::Observed(account.label.clone()))
        })
        .unwrap_or_else(|| Reported::unknown(t("inspector.reason.account")));
    // The first of each pair is the row's key (it does not change with the language), the second the
    // words of its name.
    for (key, name, value) in [
        (
            "Provider / Model",
            t("inspector.metric.provider_model"),
            provider_model,
        ),
        ("Account", t("inspector.metric.account"), account),
        (
            "Native session",
            t("inspector.metric.native_session"),
            Reported::unknown(t("inspector.reason.native_session")),
        ),
        (
            "Resume",
            t("inspector.metric.resume"),
            Reported::unknown(t("inspector.reason.resume")),
        ),
        (
            "Queue wait",
            t("inspector.metric.queue_wait"),
            Reported::unknown(t("inspector.reason.queue_wait")),
        ),
        ("TTFT", t("inspector.metric.ttft"), timing(run.ttft_us())),
        (
            "Stream time",
            t("inspector.metric.stream_time"),
            timing(run.stream_us()),
        ),
        (
            "Total time",
            t("inspector.metric.total_time"),
            timing(run.total_us()),
        ),
    ] {
        timing_card = timing_card.child(metric(key, name, value, theme));
    }
    let mut usage_card = Card::new().accent(theme.border);
    for (key, name, value) in [
        (
            "Input tokens",
            t("inspector.metric.input_tokens"),
            run.usage(run.input),
        ),
        (
            "Output tokens",
            t("inspector.metric.output_tokens"),
            run.usage(run.output),
        ),
        (
            "Cost",
            t("inspector.metric.cost"),
            Reported::unknown(t("inspector.reason.cost")),
        ),
        (
            "Quota",
            t("inspector.metric.quota"),
            Reported::unknown(t("inspector.reason.quota")),
        ),
    ] {
        usage_card = usage_card.child(metric(key, name, value, theme));
    }
    let kit = theme.kit();
    content
        .child(label(t("inspector.section.timing"), theme))
        .child(timing_card.build(&kit))
        .child(Divider::horizontal().build(&kit))
        .child(label(t("inspector.section.usage"), theme))
        .child(usage_card.build(&kit))
}

fn timing(value: Option<i64>) -> Reported<String> {
    value.map_or_else(
        || Reported::unknown(t("inspector.reason.no_timestamp")),
        |us| Reported::Observed(duration(us)),
    )
}

/// A row of a card: `key` is its element key (the same in every language), `name` its words.
fn metric(key: &str, name: &str, value: Reported<String>, theme: &Theme) -> El {
    row()
        .key(key)
        .items_center()
        .gap(space::SM)
        .w_full()
        .child(label(name, theme).grow(1.0).min_w(0.0).wrap_anywhere())
        .child(UnknownValue::new(value).view(theme))
}

/// T15-F03: the list keeps the last 256 events; when older ones were dropped the Timeline and Raw
/// tabs say how many, so a missing `run.started` is not mistaken for a missing event.
fn dropped_note(run: &Run, theme: &Theme) -> Option<El> {
    (run.dropped_events > 0).then(|| {
        muted(
            t_args(
                "inspector.events.dropped",
                &[
                    ("dropped", &run.dropped_events.to_string()),
                    ("kept", &run.events.len().to_string()),
                ],
            ),
            theme,
        )
        .key("events-dropped")
        .role("status")
        .wrap()
    })
}

fn timeline(run: &Run, theme: &Theme) -> El {
    let mut content = col().w_full().gap(space::XS);
    if run.events.is_empty() {
        return content.child(muted(t("inspector.events.none"), theme));
    }
    content = content.children(dropped_note(run, theme));
    for event in &run.events {
        let seq = event.seq;
        let offset = event.offset_us.map_or_else(|| "Unknown".into(), duration);
        content = content.child(
            button(
                &format!("timeline-{seq}"),
                &format!("{offset} · {}", event.kind),
                theme,
            )
            .on_press_tx(move |s: &mut State, tx| {
                s.inspector.tab = Tab::Raw;
                s.inspector.selected_seq = Some(seq);
                tx.focus("raw-clear", true);
            }),
        );
    }
    content
}

fn tools(run: &Run, expanded: Option<u64>, theme: &Theme) -> El {
    let mut content = col().w_full().gap(space::SM);
    for event in run.events.iter().filter(|event| event.tool.is_some()) {
        if let Some(tool) = &event.tool {
            let seq = event.seq;
            let heading = format!("{} · {}", tool.name, t(tool.status));
            content = content.child(label(heading, theme).wrap_anywhere());
            if let Some(ms) = tool.duration_ms {
                content = content.child(muted(
                    t_args("inspector.tool.duration", &[("ms", &ms.to_string())]),
                    theme,
                ));
            }
            if let Some(bytes) = tool.summary_bytes {
                // T27: the detail is a kit ghost `Collapsible` (it was a button that toggled a
                // line). Only a redaction notice and a size are inside: never the content.
                let open = expanded == Some(seq);
                content = content.child(muted("«redacted»", theme)).child(
                    Collapsible::new(
                        if open {
                            t("inspector.tool.collapse")
                        } else {
                            t("inspector.tool.expand")
                        },
                        open,
                    )
                    .ghost()
                    .on_toggle(move |s: &mut State| {
                        s.inspector.tool_details =
                            (s.inspector.tool_details != Some(seq)).then_some(seq);
                    })
                    .child(
                        muted(
                            t_args("inspector.tool.hidden", &[("bytes", &bytes.to_string())]),
                            theme,
                        )
                        .wrap_anywhere(),
                    )
                    .build(&theme.kit())
                    .key(format!("tool-details-{seq}")),
                );
            }
        }
    }
    if run.tools == 0 {
        content = content.child(muted(t("inspector.tool.none"), theme));
    }
    content
}

fn raw(run: &Run, selected: Option<u64>, theme: &Theme) -> El {
    let mut content = col().w_full().gap(space::SM);
    if run.events.is_empty() {
        return content.child(muted(t("inspector.events.none"), theme));
    }
    content = content.children(dropped_note(run, theme));
    if selected.is_some() {
        content = content.child(
            button("raw-clear", t("inspector.raw.all"), theme)
                .on_press(|s: &mut State| s.inspector.selected_seq = None),
        );
    }
    for event in run
        .events
        .iter()
        .filter(|e| selected.is_none_or(|seq| e.seq == seq))
    {
        if selected.is_some() {
            content = content.child(raw_event(event, theme));
        } else {
            let seq = event.seq;
            content = content.child(
                button(
                    &format!("raw-select-{seq}"),
                    &format!("#{seq} · {}", event.kind),
                    theme,
                )
                .on_press_tx(move |s: &mut State, tx| {
                    s.inspector.selected_seq = Some(seq);
                    tx.focus("raw-clear", true);
                }),
            );
        }
    }
    if selected.is_some_and(|seq| !run.events.iter().any(|e| e.seq == seq)) {
        content = content.child(muted(t("inspector.raw.gone"), theme));
    }
    content
}

fn raw_event(event: &SafeEvent, theme: &Theme) -> El {
    let seq = event.seq;
    col()
        .key(format!("raw-{seq}"))
        .w_full()
        .gap(space::XS)
        .child(label(format!("#{seq} · {}", event.kind), theme))
        .child(muted(
            t_args(
                "inspector.raw.redacted",
                &[("count", &event.redactions.to_string())],
            ),
            theme,
        ))
        .child(
            muted(event.json.clone(), theme)
                .wrap_anywhere()
                .w_full()
                .min_w(0.0),
        )
        .child(
            icon_text_button(
                &format!("copy-event-{seq}"),
                t("inspector.raw.copy_json"),
                &icons::COPY,
                theme,
            )
            .on_press_tx(move |s: &mut State, tx| {
                if let Some(event) =
                    current(s).and_then(|run| run.events.iter().find(|event| event.seq == seq))
                {
                    let json = event.json.clone();
                    crate::shell::toast::copy(tx, json);
                }
            }),
        )
}
