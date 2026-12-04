//! Headless Rune runtime tests (no window, no GPU).

use rune::{Cx, El, Env, Runtime, col, row};

use super::*;
use crate::{Theme, space};

#[derive(Clone, Copy)]
enum Case {
    UnknownValue,
    Banner,
    LongBanner,
    Chip,
    ChipStates,
    ChipRow,
    ChipLong,
    Footer,
    Bubble,
    Composer,
    ComposerIdle,
    ContextChip,
    StatusBar,
    SendDisabled,
    SendEnabled,
    Attach,
    Toolbar,
    ToolbarWithContext,
}

struct State(Case);

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = Theme::new(cx.system_dark());
    let root = col().key("root").w_full().h_full().fill(t.window);
    match s.0 {
        Case::UnknownValue => {
            root.child(UnknownValue::new(Reported::unknown("provider không báo")).view(&t))
        }
        Case::Banner => root.child(
            ConnectionBanner {
                kind: BannerKind::Disconnected,
            }
            .view(&t),
        ),
        // T30: a provider id with no space in it, in a narrow column.
        Case::LongBanner => root.child(
            col().w(320.0).child(
                ConnectionBanner {
                    kind: BannerKind::ProviderError {
                        provider: "p".repeat(90),
                    },
                }
                .view_with_action(&t, "banner-action", |_: &mut State, _| {}),
            ),
        ),
        Case::Chip => root.child(
            AttachmentChip {
                name: "shot.png".into(),
                size: "30 MB".into(),
                state: AttachmentState::TooLarge {
                    detail: "30 MB, over 20 MB".into(),
                },
            }
            .view(&t),
        ),
        // Lô 18.1: the states a card in the composer shows, one under the other.
        Case::ChipStates => root.child(
            col()
                .child(
                    AttachmentChip {
                        name: "ready.pdf".into(),
                        size: "1,2 MB".into(),
                        state: AttachmentState::Ready,
                    }
                    .view(&t),
                )
                .child(
                    AttachmentChip {
                        name: "a.pdf".into(),
                        size: "1 MB".into(),
                        state: AttachmentState::Uploading { percent: 37 },
                    }
                    .view(&t),
                )
                .child(
                    AttachmentChip {
                        name: "big.zip".into(),
                        size: "25 MB".into(),
                        state: AttachmentState::TooLarge {
                            detail: "25 MB, over 20 MB".into(),
                        },
                    }
                    .view(&t),
                )
                .child(
                    AttachmentChip {
                        name: "c.pdf".into(),
                        size: String::new(),
                        state: AttachmentState::Error {
                            reason: "File not found".into(),
                        },
                    }
                    .view(&t),
                ),
        ),
        // Lô 18.1: five stored files in the composer's 640 pt column, wrapping as the app's row does.
        Case::ChipRow => root.child(col().w(640.0).child({
            let mut cards = row().key("cards").w_full().gap(space::SM).flex_wrap();
            for i in 0..5 {
                cards = cards.child(
                    AttachmentChip {
                        name: format!("file-{i}.pdf"),
                        size: "1,2 MB".into(),
                        state: AttachmentState::Ready,
                    }
                    .view(&t)
                    .key(format!("card-{i}")),
                );
            }
            cards
        })),
        // Lô 18.1: a name and a reason longer than the card.
        Case::ChipLong => root.child(
            col()
                .child(
                    AttachmentChip {
                        name: "bao-cao-quy-ba-nam-2026-ban-cuoi-cung-da-duyet.pdf".into(),
                        size: "1,2 MB".into(),
                        state: AttachmentState::Ready,
                    }
                    .view(&t),
                )
                .child(
                    AttachmentChip {
                        name: "x.pdf".into(),
                        size: String::new(),
                        state: AttachmentState::Error {
                            reason: "Too many files uploading at once".into(),
                        },
                    }
                    .view(&t),
                ),
        ),
        Case::Footer => root.child(
            RunFooter {
                duration: Some("12.4s".into()),
                tokens: Reported::unknown("provider không báo"),
                steps: Some(3),
            }
            .view(&t)
            .key("footer"),
        ),
        Case::Bubble => root.child(
            MessageBubble {
                sender: Sender::User,
                time: "10:42".into(),
            }
            .view(&t, rune::text("Xin chào"), None),
        ),
        Case::Composer => root.child(ComposerFrame { focused: true }.view(
            &t,
            None,
            rune::text("input"),
            rune::text("bar"),
        )),
        Case::ComposerIdle => root.child(ComposerFrame { focused: false }.view(
            &t,
            None,
            rune::text("input"),
            rune::text("bar"),
        )),
        Case::ContextChip => root.child(
            UnknownValue::new(Reported::unknown("provider không báo"))
                .caption_chip(&t, "Context")
                .key("chip"),
        ),
        Case::StatusBar => root.child(
            StatusBar {
                left: "Runtime cục bộ".into(),
                health: Health::Connected,
            }
            .view(&t, None),
        ),
        Case::Toolbar | Case::ToolbarWithContext => {
            let context = matches!(s.0, Case::ToolbarWithContext)
                .then(|| rune::text("Ngữ cảnh: chưa rõ").key("ctx"));
            root.child(ComposerToolbar::view(
                &t,
                context,
                ComposerToolbar::send(&t, "Send", Some("Type something to send")),
            ))
        }
        Case::SendDisabled => root.child(
            IconButton::new(&crate::icons::ARROW_UP, "Send")
                .style(IconButtonStyle::Primary)
                .disabled("Type something to send")
                .view(&t)
                .key("send"),
        ),
        Case::SendEnabled => root.child(
            IconButton::new(&crate::icons::ARROW_UP, "Send")
                .style(IconButtonStyle::Primary)
                .view(&t)
                .key("send"),
        ),
        Case::Attach => root.child(
            IconButton::new(&crate::icons::PAPERCLIP, "Attach")
                .disabled("Not in this version yet")
                .view(&t)
                .key("attach"),
        ),
    }
}

fn runtime(case: Case, dark: bool) -> Runtime<State> {
    runtime_at(case, dark, (480.0, 320.0))
}

fn runtime_at(case: Case, dark: bool, size: (f32, f32)) -> Runtime<State> {
    let mut rt = Runtime::new(
        State(case),
        view,
        size,
        Env {
            system_dark: dark,
            scale: 1.0,
        },
    );
    rt.frame(0.0);
    rt
}

fn texts(rt: &Runtime<State>) -> Vec<String> {
    rt.elements().into_iter().filter_map(|e| e.text).collect()
}

fn by_key(rt: &Runtime<State>, key: &str) -> rune::ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .expect("keyed element must exist")
}

#[test]
fn unknown_value_renders_word_unknown_never_zero() {
    for dark in [true, false] {
        let rt = runtime(Case::UnknownValue, dark);
        let all = texts(&rt);
        assert!(all.iter().any(|t| t == "Unknown"), "texts: {all:?}");
        assert!(!all.iter().any(|t| t.trim() == "0" || t.contains("0%")));
    }
}

#[test]
fn footer_without_usage_says_tokens_unknown() {
    let rt = runtime(Case::Footer, true);
    let f = by_key(&rt, "footer");
    assert_eq!(f.role, "button");
    assert!(texts(&rt).iter().any(|t| t.contains("tokens: Unknown")));
}

// T31: `thread_row_has_a11y_label_and_long_title_does_not_overflow` went with the DS `ThreadRow` view:
// the accessible name is now tested in `apps/desktop/src/sidebar/row.rs`
// (`aria_label_names_title_status_unread`; in the app the row's accessible name is checked in
// `slice_tests` s2_1/s2_3, e.g. "日本語のテスト, lỗi, 1 trả lời") and a long title in the kit's `SidebarRow`
// in `s2_4_truncates_long_unicode_titles_inside_sidebar`.

/// Dark and light paint a component differently (T18, kept on the banner after the thread row went).
#[test]
fn dark_and_light_paint_differently_and_stay_readable() {
    let d = runtime(Case::Banner, true);
    let l = runtime(Case::Banner, false);
    assert_ne!(
        by_key(&d, "rule").fill,
        by_key(&l, "rule").fill,
        "the state colour differs between the schemes"
    );
}

#[test]
fn banner_is_status_role_with_text_and_action() {
    let rt = runtime(Case::Banner, true);
    let b = by_key(&rt, "banner");
    assert_eq!(b.role, "status");
    assert!(
        texts(&rt)
            .iter()
            .any(|t| t.contains("Cannot connect to the runtime"))
    );
    assert!(by_key(&rt, "banner-action").focusable);
}

/// T30: a long provider id with no space in it breaks inside the banner instead of pushing the
/// button out of it (it was cut with an ellipsis before; `wrap_anywhere` lowers the min width).
#[test]
fn a_long_unbroken_provider_name_stays_inside_the_banner() {
    let rt = runtime(Case::LongBanner, true);
    let banner = by_key(&rt, "banner").rect;
    let action = by_key(&rt, "banner-action").rect;
    assert!(
        banner[2] <= 320.5,
        "banner {banner:?} is as wide as its column"
    );
    assert!(
        action[0] + action[2] <= banner[0] + banner[2] + 0.5,
        "the button {action:?} is inside the banner {banner:?}"
    );
    // The name itself is broken to fit: its box ends inside the banner and spans several lines.
    let text = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref().is_some_and(|t| t.contains("pppppp")))
        .expect("the message is drawn");
    assert!(
        text.rect[0] + text.rect[2] <= banner[0] + banner[2] + 0.5,
        "the text {:?} ends inside the banner {banner:?}",
        text.rect
    );
    assert!(
        text.rect[3] > 40.0,
        "broken onto several lines: {:?}",
        text.rect
    );
}

// T27: `disabled_tab_is_not_focusable` went with `InspectorTab` (the inspector's tabs are the kit's
// `SegmentedControl::as_tabs`); a disabled kit tab out of the Tab order is checked where it is used,
// in the app (`t20_flat_tabs_keep_tablist_semantics_and_wrap_on_narrow_panels`).

#[test]
fn too_large_chip_states_reason_in_text() {
    let rt = runtime(Case::Chip, true);
    assert!(texts(&rt).iter().any(|t| t == "30 MB, over 20 MB"));
    // T31: the ✕ is the design system's `IconButton` (kit): a named button, still a Tab stop.
    let remove = by_key(&rt, "chip-remove");
    assert!(remove.focusable);
    assert_eq!(remove.role, "button");
    assert_eq!(remove.label.as_deref(), Some("Remove shot.png"));
}

// T31: `stream_text_shows_cursor_and_is_live_region` and `stream_text::cursor_only_while_streaming` went
// with `StreamText` (the app streams the kit's `Markdown`: the caret while streaming and none once
// finished are `t26_streaming_markdown_draws_an_open_fence_and_a_caret`). Neither old test asserted
// the live region itself (only the caret text), so nothing recorded here covers it; the reply's live
// region is `chat/view.rs`.

#[test]
fn bubble_and_composer_frame_render() {
    let rt = runtime(Case::Bubble, true);
    assert!(texts(&rt).iter().any(|t| t == "Xin chào"));
    let rt = runtime(Case::Composer, true);
    assert!(rt.find("composer").is_some());
}

/// T21 (a): the composer is flat: field fill (lighter than the panel in dark, near the panel in
/// light), a 1 pt hairline lighter than the old `border` token, radius 16.
#[test]
fn t21_composer_frame_is_a_flat_field_with_a_hairline() {
    for dark in [true, false] {
        let t = Theme::new(dark);
        let rt = runtime(Case::ComposerIdle, dark);
        let c = by_key(&rt, "composer");
        assert_eq!(c.fill, t.field(), "dark={dark}");
        assert_eq!(c.border_color, Some(t.hairline().1), "dark={dark}");
        assert_eq!(c.radius, crate::radius::XXL);
        assert_ne!(
            t.hairline().1,
            t.border,
            "hairline is lighter than the old border"
        );
    }
    let hc = Theme::from_appearance(crate::Appearance::new(true).contrast(crate::Contrast::High));
    assert_eq!(
        hc.hairline(),
        (2.0, hc.border),
        "high contrast keeps its strong border"
    );
}

/// T21 (b), Lô 15: the composer's context is one dim caption line "Ngữ cảnh: chưa rõ": the same size
/// for name and value, secondary colour, no chip fill, the reason as tooltip, one accessible name,
/// and still in words: never a number, a dash or a percentage.
#[test]
fn t21_context_chip_is_one_dim_caption_line_saying_chua_ro() {
    let t = Theme::new(false);
    let rt = runtime(Case::ContextChip, false);
    let chip = by_key(&rt, "chip");
    assert_eq!(chip.label.as_deref(), Some("Context: unknown"));
    assert!(chip.help.is_some(), "the reason is the tooltip");
    let run = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some("Context: unknown") && e.text_style.is_some())
        .expect("the line's text");
    let style = run.text_style.as_ref().expect("style");
    assert!(style.size <= 12.0, "caption size, got {}", style.size);
    assert_eq!(run.text_color, Some(t.text_secondary));
    assert_eq!(chip.fill, rune::Color::TRANSPARENT, "no chip fill");
    assert!(
        texts(&rt).iter().all(|t| t != "ⓘ" && !t.contains('0')),
        "no off-baseline ⓘ glyph and no number"
    );
}

/// T21 (e): the footer starts with a folder glyph and a caption, inset by the panel padding.
#[test]
fn t21_status_bar_has_folder_glyph_and_panel_padding() {
    let t = Theme::new(true);
    let rt = runtime(Case::StatusBar, true);
    let bar = by_key(&rt, "status-bar");
    let glyph = by_key(&rt, "status-folder");
    assert!(
        (glyph.rect[0] - bar.rect[0] - t.metrics().pad_x).abs() < 0.5,
        "folder at the panel padding: {:?} in {:?}",
        glyph.rect,
        bar.rect
    );
    let left = rt
        .elements()
        .into_iter()
        .find(|e| e.text.as_deref() == Some("Runtime cục bộ"))
        .expect("left caption");
    assert!(left.rect[0] > glyph.rect[0] + glyph.rect[2]);
    assert_eq!(left.text_color, Some(t.text_secondary));
    assert!(left.text_style.unwrap().size <= 12.0);
}

/// Lô 19: the connected state dot is the success colour (its own token: the accent is blue now), not
/// the accent's text colour.
#[test]
fn lo19_the_connected_dot_is_the_success_colour() {
    for dark in [false, true] {
        let t = Theme::new(dark);
        let rt = runtime(Case::StatusBar, dark);
        let dot = rt
            .elements()
            .into_iter()
            .find(|e| e.path.contains("status-health/") && e.rect[2] == 6.0 && e.rect[3] == 6.0)
            .expect("the state dot");
        assert_eq!(dot.fill, t.success, "dark {dark}");
        assert_ne!(
            t.success, t.accent_text,
            "dark {dark}: not the accent's colour"
        );
    }
}

/// M2-T10 acceptance: no color hex literals in `apps/desktop`.
#[test]
fn no_hex_color_literals_in_apps_desktop() {
    fn walk(dir: &std::path::Path, hits: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, hits);
            } else if p.extension().is_some_and(|x| x == "rs")
                && let Ok(src) = std::fs::read_to_string(&p)
            {
                for (i, line) in src.lines().enumerate() {
                    if has_hex_color(line) {
                        hits.push(format!("{}:{}: {line}", p.display(), i + 1));
                    }
                }
            }
        }
    }
    fn has_hex_color(line: &str) -> bool {
        let b = line.as_bytes();
        (0..b.len()).any(|i| {
            let marker = b[i] == b'#' || (b[i] == b'0' && b.get(i + 1) == Some(&b'x'));
            let start = i + if b[i] == b'#' { 1 } else { 2 };
            marker
                && b.get(start..start + 6)
                    .is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit))
                && !b.get(start + 6).is_some_and(u8::is_ascii_alphanumeric)
        })
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop/src");
    let mut hits = Vec::new();
    walk(&root, &mut hits);
    assert!(hits.is_empty(), "hex literals: {hits:#?}");
}

/// T21 (c), changed by Lô 13 and again by Lô 16: Send is the accent when it works; off it is a faint
/// neutral tile with a faint arrow (`kit::quiet_primary`, as `session-bottom.png`), not the accent
/// faded (that stays a dialog's disabled primary, `the_disabled_primary_is_the_accent_faded`). It is
/// not focusable and keeps the 28 pt kit Large size.
#[test]
fn lo16_send_is_a_faint_tile_when_disabled_and_the_accent_when_enabled() {
    for dark in [true, false] {
        let t = Theme::new(dark);
        let mut rt = runtime(Case::SendDisabled, dark);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        let off = by_key(&rt, "send");
        assert_eq!(
            off.fill,
            t.kit()
                .alpha(t.text_secondary, crate::kit::SEND_OFF_TILE_ALPHA),
            "a faint neutral tile, dark {dark}"
        );
        assert_ne!(off.fill, t.accent, "not the accent");
        assert_ne!(
            off.fill,
            t.kit().alpha(t.accent, crate::kit::PRIMARY_DISABLED_ALPHA),
            "and not the accent faded"
        );
        assert_eq!(
            off.layer_opacity, 1.0,
            "faint by its fill and ink, not by dimming the control"
        );
        assert!(!off.focusable);
        assert_eq!((off.rect[2], off.rect[3]), (28.0, 28.0));
        let mut rt = runtime(Case::SendEnabled, dark);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        let on = by_key(&rt, "send");
        assert_eq!(on.fill, t.accent, "accent when enabled");
        assert!(on.focusable);
        assert_eq!((on.rect[2], on.rect[3]), (28.0, 28.0));
    }
}

/// T21 (d): the paperclip glyph is 16 pt inside the 28 pt toolbar button.
#[test]
fn t21_attach_glyph_is_16() {
    let rt = runtime(Case::Attach, true);
    let button = by_key(&rt, "attach");
    let glyph = rt
        .elements()
        .into_iter()
        .find(|e| e.path.starts_with(&format!("{}/", button.path)))
        .expect("glyph");
    assert_eq!((glyph.rect[2], glyph.rect[3]), (16.0, 16.0));
    assert_eq!(button.rect[3], 28.0);
    let mid = |r: [f32; 4]| r[1] + r[3] / 2.0;
    assert!(
        (mid(glyph.rect) - mid(button.rect)).abs() < 0.5,
        "glyph centred"
    );
}

/// T21 (d): the disabled paperclip is the secondary ink at full opacity (no 50 % kit dim), and
/// it stays inert: not focusable, no hover fill under the pointer.
#[test]
fn t21_disabled_attach_is_secondary_ink_and_inert() {
    for dark in [true, false] {
        let t = Theme::new(dark);
        let mut rt = runtime(Case::Attach, dark);
        let button = by_key(&rt, "attach");
        assert_eq!(button.layer_opacity, 1.0, "no kit dim");
        assert!(!button.focusable, "disabled leaves the Tab order");
        let glyph = rt
            .elements()
            .into_iter()
            .find(|e| e.path.starts_with(&format!("{}/", button.path)))
            .expect("glyph");
        assert_eq!(glyph.text_color, Some(t.text_secondary), "secondary ink");
        let r = button.rect;
        rt.pointer_move(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0);
        for _ in 0..30 {
            rt.frame(16.0);
        }
        let after = by_key(&rt, "attach");
        assert_eq!(after.hover, 0.0, "no hover overlay");
        assert_eq!(after.fill, rune::Color::TRANSPARENT, "no fill");
    }
}

/// Lô 16: one toolbar for both composers: its keys are fixed, "Attach" is disabled with its reason
/// and out of the Tab order, a context line goes between attach and the action when given, and the
/// action ends the row. No picker of mode, model or effort is in it.
#[test]
fn lo16_the_composer_toolbar_has_attach_an_optional_context_and_the_action_last() {
    for case in [Case::Toolbar, Case::ToolbarWithContext] {
        let with_context = matches!(case, Case::ToolbarWithContext);
        let mut rt = runtime(case, false);
        for _ in 0..5 {
            rt.frame(1.0 / 60.0);
        }
        let toolbar = by_key(&rt, ComposerToolbar::KEY);
        let attach = by_key(&rt, ComposerToolbar::ATTACH);
        let send = by_key(&rt, ComposerToolbar::SEND);
        assert_eq!(attach.label.as_deref(), Some("Attach"));
        assert!(!attach.focusable);
        assert!(
            attach
                .help
                .as_deref()
                .is_some_and(|h| h.contains(attach_soon()))
        );
        assert_eq!(send.label.as_deref(), Some("Send"));
        assert!(attach.rect[0] < send.rect[0]);
        assert!(
            (toolbar.rect[0] + toolbar.rect[2] - (send.rect[0] + send.rect[2])).abs() < 1.0,
            "the action ends the row"
        );
        assert_eq!(rt.find("ctx").is_some(), with_context);
        if with_context {
            let ctx = by_key(&rt, "ctx");
            assert!(
                attach.rect[0] + attach.rect[2] <= ctx.rect[0]
                    && ctx.rect[0] + ctx.rect[2] <= send.rect[0]
            );
        }
        // Nothing here names a mode, a model or an effort.
        let words: Vec<String> = rt.elements().into_iter().filter_map(|e| e.text).collect();
        for banned in ["Build", "Opus", "Sonnet", "High", "Model", "Mode"] {
            assert!(
                words.iter().all(|w| !w.contains(banned)),
                "{banned}: {words:?}"
            );
        }
    }
}

fn card_of<'a>(cards: &'a [rune::ElementInfo], name: &str) -> &'a rune::ElementInfo {
    cards
        .iter()
        .find(|e| e.role == "group" && e.label.as_deref().is_some_and(|l| l.starts_with(name)))
        .unwrap_or_else(|| panic!("no card of {name}"))
}

/// Lô 18.1: a card is 196 x 44 with a radius of 8 on the card's own fill and ONE thin neutral edge
/// (the kit's `border_weak`) whatever the state: what is wrong is said by the icon and the words, not
/// by the line around it.
#[test]
fn a_card_is_196_by_44_with_the_same_neutral_edge_in_every_state() {
    for dark in [false, true] {
        let t = Theme::new(dark);
        let rt = runtime(Case::ChipStates, dark);
        let all = rt.elements();
        for name in ["ready.pdf", "a.pdf", "big.zip", "c.pdf"] {
            let card = card_of(&all, name);
            assert_eq!(
                (card.rect[2], card.rect[3]),
                (
                    crate::components::CARD_WIDTH,
                    crate::components::CARD_HEIGHT
                ),
                "dark {dark}: {name}"
            );
            assert_eq!(
                (card.rect[2], card.rect[3]),
                (196.0, 44.0),
                "dark {dark}: {name}"
            );
            assert_eq!(card.radius, 8.0, "dark {dark}: {name}");
            assert_eq!(card.fill, t.field(), "dark {dark}: {name}");
            if !dark {
                // As the owner's mockup draws it: white on the white panel, set off by its edge; not the
                // grey first layer (`surface`) the cards were drawn on before.
                assert_eq!(card.fill, t.window, "light: {name}");
                assert_ne!(card.fill, t.surface, "light: {name}: not the grey layer");
            }
            assert_eq!(
                card.border_color,
                Some(t.card_edge().1),
                "dark {dark}: {name}: the same edge in every state"
            );
        }
    }
}

/// Lô 18.1: the card's edge is the kit's `border_weak` in light (the owner's mockup) and the theme's own
/// border in dark and high contrast, where `border_weak` is a hair off the composer's fill and the card
/// would have no edge at all; it is always one line, 2 pt in high contrast.
#[test]
fn the_cards_edge_is_weak_in_light_and_visible_in_dark_and_high_contrast() {
    use crate::{Appearance, Contrast};
    let rgb = crate::opencode::rgb;
    let light = Theme::new(false);
    assert_eq!(light.card_edge(), (1.0, light.kit().c.border_weak));
    let dark = Theme::new(true);
    assert_eq!(dark.card_edge(), (1.0, dark.border));
    // The field the cards sit on in dark is `field()`: the edge must differ from it by more than the
    // theme's weak edge does.
    let field = rgb(dark.field());
    assert!(
        rgb(dark.border).contrast(field) > rgb(dark.kit().c.border_weak).contrast(field),
        "dark: {:.2} vs weak {:.2}",
        rgb(dark.border).contrast(field),
        rgb(dark.kit().c.border_weak).contrast(field)
    );
    for dark in [false, true] {
        let hc = Theme::from_appearance(Appearance {
            dark,
            contrast: Contrast::High,
            ..Appearance::new(dark)
        });
        assert_eq!(
            hc.card_edge(),
            (2.0, hc.border),
            "high contrast, dark {dark}"
        );
    }
}

/// Lô 18.1: the icon cell is 28 pt, 6 round, sunk (`surface-inset-base`) and darker than the card; it
/// holds the file glyph, and the red warning for a file that cannot be sent.
#[test]
fn the_icon_cell_is_sunk_and_shows_the_file_or_the_warning() {
    for dark in [false, true] {
        let t = Theme::new(dark);
        let rt = runtime(Case::ChipStates, dark);
        let all = rt.elements();
        let cells: Vec<_> = all
            .iter()
            .filter(|e| e.key.as_deref() == Some("chip-icon"))
            .collect();
        assert_eq!(cells.len(), 4, "one cell to a card");
        for cell in &cells {
            assert_eq!((cell.rect[2], cell.rect[3]), (28.0, 28.0));
            assert_eq!(cell.radius, 6.0);
            assert_eq!(cell.fill, t.inset());
            assert_ne!(
                cell.fill,
                t.field(),
                "dark {dark}: the cell is not the card"
            );
        }
        let glyphs = |key: &str| all.iter().filter(|e| e.key.as_deref() == Some(key)).count();
        assert_eq!(
            glyphs("chip-glyph-file"),
            2,
            "stored and going up: the file"
        );
        assert_eq!(
            glyphs("chip-glyph-alert"),
            2,
            "too large and refused: the warning"
        );
    }
}

/// Lô 18.1: the name is the strong ink and the second line the body grey (`text-base`, AA on the
/// card), red for a file that cannot be sent: all of them 4.5:1 on the card's own fill, in light and
/// dark. The old progress words were drawn in the border's colour and could hardly be seen.
#[test]
fn chip_status_words_are_readable_text_in_every_state() {
    for dark in [false, true] {
        let t = Theme::new(dark);
        let c = t.kit().c;
        let rt = runtime(Case::ChipStates, dark);
        let rgb = crate::opencode::rgb;
        let all = rt.elements();
        for (needle, want) in [
            ("ready.pdf", c.text_strong),
            ("1,2 MB", c.std_text),
            ("Uploading 37%", c.std_text),
            ("25 MB, over 20 MB", t.danger),
            ("File not found", t.danger),
        ] {
            let word = all
                .iter()
                .find(|e| e.text.as_deref() == Some(needle))
                .unwrap_or_else(|| panic!("no {needle:?}"));
            let colour = word.text_color.expect("text colour");
            assert_eq!(colour, want, "dark {dark}: {needle}");
            // On the card's fill, and on the panel under a sent message's card.
            for (layer, on) in [(t.field(), "the card"), (t.window, "the panel")] {
                assert!(
                    rgb(colour).contrast(rgb(layer)) >= 4.5,
                    "dark {dark}: {needle} on {on}: {:.2}:1",
                    rgb(colour).contrast(rgb(layer))
                );
            }
        }
        // The sizes: 13 / 600 and 12 / 16.
        let name = all
            .iter()
            .find(|e| e.text.as_deref() == Some("ready.pdf"))
            .and_then(|e| e.text_style.clone())
            .expect("style");
        assert_eq!((name.size, name.weight), (13.0, 600.0), "dark {dark}");
        let second = all
            .iter()
            .find(|e| e.text.as_deref() == Some("Uploading 37%"))
            .and_then(|e| e.text_style.clone())
            .expect("style");
        assert_eq!(
            (second.size, second.line_height),
            (12.0, 16.0),
            "dark {dark}"
        );
    }
}

/// Lô 18.1: the second line of a stored file is its size, of one going up the progress, of one
/// that cannot go the reason with no "Lỗi:" in front; the accessible name keeps the name, the size
/// and the whole state, saying the size once.
#[test]
fn the_second_line_and_the_accessible_name_say_the_state() {
    let chip = |state, size: &str| AttachmentChip {
        name: "a.pdf".into(),
        size: size.into(),
        state,
    };
    let ready = chip(AttachmentState::Ready, "1,2 MB");
    assert_eq!(
        (ready.detail().as_str(), ready.aria_label().as_str()),
        ("1,2 MB", "a.pdf, 1,2 MB")
    );
    assert_eq!(ready.status_text(), None);
    let up = chip(AttachmentState::Uploading { percent: 37 }, "1,2 MB");
    assert_eq!(up.detail(), "Uploading 37%");
    assert_eq!(up.aria_label(), "a.pdf, 1,2 MB, Uploading 37%");
    let big = chip(
        AttachmentState::TooLarge {
            detail: "25 MB, over 20 MB".into(),
        },
        "25 MB",
    );
    assert_eq!(big.detail(), "25 MB, over 20 MB");
    assert_eq!(
        big.aria_label(),
        "a.pdf, 25 MB, over 20 MB",
        "the size once"
    );
    let count = chip(
        AttachmentState::TooLarge {
            detail: "Over the maximum number of files per message".into(),
        },
        "2 MB",
    );
    assert_eq!(
        count.aria_label(),
        "a.pdf, 2 MB, Over the maximum number of files per message"
    );
    let gone = chip(
        AttachmentState::Error {
            reason: "File not found".into(),
        },
        "",
    );
    assert_eq!(gone.detail(), "File not found");
    assert_eq!(
        gone.aria_label(),
        "a.pdf, File not found",
        "no size: no stray comma, and no \"Lỗi:\""
    );
    assert_eq!(gone.tooltip(), "a.pdf\nFile not found");
    assert_eq!(chip(AttachmentState::Ready, "").tooltip(), "a.pdf");
}

/// Lô 18.1: a name or a reason longer than the card is cut with "…" (the card keeps its 196 x 44) and
/// the tooltip gives the whole name and the whole line.
#[test]
fn a_long_name_or_reason_is_cut_and_the_tooltip_says_it_whole() {
    let rt = runtime(Case::ChipLong, false);
    let all = rt.elements();
    let long = "bao-cao-quy-ba-nam-2026-ban-cuoi-cung-da-duyet.pdf";
    let card = card_of(&all, long);
    assert_eq!((card.rect[2], card.rect[3]), (196.0, 44.0));
    assert_eq!(card.help.as_deref(), Some(&*format!("{long}\n1,2 MB")));
    let name = all
        .iter()
        .find(|e| e.text.as_deref() == Some(long))
        .expect("the name");
    assert!(
        name.truncate && name.text_cut,
        "the name is cut with an ellipsis"
    );
    assert!(
        name.rect[0] + name.rect[2] <= card.rect[0] + card.rect[2] - 24.0 - 8.0,
        "the name stops before the ✕"
    );
    let card = card_of(&all, "x.pdf");
    assert_eq!((card.rect[2], card.rect[3]), (196.0, 44.0));
    assert_eq!(
        card.help.as_deref(),
        Some("x.pdf\nToo many files uploading at once")
    );
    let reason = all
        .iter()
        .find(|e| e.text.as_deref() == Some("Too many files uploading at once"))
        .expect("the reason");
    assert!(reason.truncate && reason.text_cut, "the reason is cut too");
}

/// Lô 18.1: the ✕ is the 24 pt `IconButton`, always shown, in the Tab order and named for its file,
/// at the card's right with 4 pt of padding and the text before it.
#[test]
fn the_remove_button_is_24_points_always_shown_and_named() {
    let rt = runtime(Case::ChipStates, false);
    let all = rt.elements();
    let removes: Vec<_> = all
        .iter()
        .filter(|e| e.key.as_deref() == Some("chip-remove"))
        .collect();
    assert_eq!(removes.len(), 4);
    for remove in removes {
        assert_eq!((remove.rect[2], remove.rect[3]), (24.0, 24.0));
        assert!(remove.focusable && remove.opacity == 1.0);
        assert_eq!(remove.role, "button");
    }
    assert_eq!(
        by_key(&rt, "chip-remove").label.as_deref(),
        Some("Remove ready.pdf")
    );
}

/// Lô 18.1: the composer's 640 pt column holds three cards to a row, with 8 pt between them each way,
/// and five files make two rows of three and two.
#[test]
fn five_cards_make_two_rows_of_three_and_two_with_eight_points_between() {
    let rt = runtime_at(Case::ChipRow, false, (700.0, 400.0));
    let at = |i: usize| by_key(&rt, &format!("card-{i}")).rect;
    let (a, b, c, d, e) = (at(0), at(1), at(2), at(3), at(4));
    assert_eq!(a[1], b[1]);
    assert_eq!(b[1], c[1], "three to a row");
    assert!(
        d[1] > c[1] && d[1] == e[1],
        "the rest on the next row: {d:?} {e:?}"
    );
    assert_eq!(b[0] - (a[0] + a[2]), 8.0, "8 pt across");
    assert_eq!(c[0] - (b[0] + b[2]), 8.0);
    assert_eq!(d[1] - (a[1] + a[3]), 8.0, "8 pt down");
    assert_eq!(d[0], a[0]);
    assert_eq!(e[0], b[0]);
}

/// Lô 21.1: the copy button sits on the code block's own fill (the kit's `layer_01`), and its glyph is
/// the secondary ink: it reads at 3:1 (a non-text mark) there, in light and dark.
#[test]
fn the_copy_glyph_reads_on_the_code_blocks_fill() {
    for dark in [false, true] {
        let t = Theme::new(dark);
        let fill = crate::opencode::rgb(t.kit().c.layer_01);
        let ink = crate::opencode::rgb(t.text_secondary);
        assert!(
            ink.contrast(fill) >= 3.0,
            "dark {dark}: {:.2}:1",
            ink.contrast(fill)
        );
    }
}
