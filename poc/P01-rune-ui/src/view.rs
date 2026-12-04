use rune::tok::{self, Theme, type_};
use rune::{Cx, Drag, El, Phase, ScrollSpec, Tx, col, el, row, text, text_input};

use crate::{State, TOKEN_COUNT};

const PANE_GAP: f32 = 8.0;
const DIVIDER_WIDTH: f32 = 16.0;
const PAD: f32 = 16.0;
const CONTROL_HEIGHT: f32 = 32.0;
const PANE_KEYS: [(&str, &str, &str); 2] = [
    ("pane-left", "draft-left", "scroll-left"),
    ("pane-right", "draft-right", "scroll-right"),
];

pub(crate) fn view(state: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    let accent = tok::accent(0, cx.system_dark());
    let available =
        cx.window_layout("split").map_or(448.0, |rect| rect[2]) - DIVIDER_WIDTH - 2.0 * PANE_GAP;
    state.stamp.set(
        state
            .stream
            .latest_update
            .map(|at| (state.stream.run, state.stream.count, at)),
    );

    let status = format!("Token giả: {}/{TOKEN_COUNT}", state.stream.count);
    let controls = row()
        .h(CONTROL_HEIGHT)
        .gap(PANE_GAP)
        .child(
            button("run", "Chạy luồng giả", &t).on_press_tx(|s: &mut State, tx| {
                s.stream.start(tx.clock());
            }),
        )
        .child(
            button("close", "Đóng cửa sổ", &t).on_press_tx(|_: &mut State, tx| {
                tx.close_window();
            }),
        );

    col()
        .key("root")
        .w_full()
        .h_full()
        .padding(PAD)
        .gap(PANE_GAP)
        .fill(t.bg)
        .child(
            text(format!("P01 · Cửa sổ {}", state.id))
                .key("title")
                .font(type_::TITLE)
                .color(t.text),
        )
        .child(controls)
        .child(text(status).key("status").font(type_::BODY).color(t.text))
        .child(
            row()
                .key("split")
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .gap(PANE_GAP)
                .child(pane(state, &t, 0, state.split))
                .child(divider(&t, accent, available))
                .child(pane(state, &t, 1, 1.0 - state.split)),
        )
}

fn button(key: &str, label: &str, theme: &Theme) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, 1.0, theme.text)
        .px(12.0)
        .h(CONTROL_HEIGHT)
        .radius(6.0)
        .fill(theme.control_off)
        .center()
        .child(text(label).font(type_::BODY).color(theme.text))
}

fn divider(theme: &Theme, accent: rune::Color, available: f32) -> El {
    el().key("divider")
        .label("Chỉnh độ rộng hai khung")
        .role("button")
        .focusable(true)
        .press_on_return()
        .focus_ring(2.0, 1.0, accent)
        .w(DIVIDER_WIDTH)
        .h_full()
        .center()
        .child(el().w(2.0).h_full().fill(theme.text))
        .on_press(|s: &mut State| s.split = 0.5)
        .on_drag(
            move |s: &mut State, d: &mut Drag, _: &mut Tx| match d.phase {
                Phase::Down => d.data = s.split,
                Phase::Move => s.split = (d.data + d.dx / available.max(1.0)).clamp(0.38, 0.62),
                Phase::Up if d.cancelled() => s.split = d.data,
                Phase::Up => {}
            },
        )
}

fn pane(state: &State, theme: &Theme, index: usize, weight: f32) -> El {
    let (pane_key, draft_key, scroll_key) = PANE_KEYS[index];
    let heading = ["Khung trái", "Khung phải"][index];
    let input = text_input(&state.drafts[index], type_::BODY)
        .key(draft_key)
        .label(format!("{heading} · Bản nháp"))
        .padding(8.0)
        .h(44.0)
        .w_full()
        .single_line()
        .read_only(matches!(
            state.smoke_drafts,
            Some(crate::native::SmokeDrafts::ReadOnly)
        ))
        .fill(theme.bg)
        .color(theme.text)
        .focus_ring(2.0, 1.0, theme.text)
        .on_edit(move |s: &mut State| &mut s.drafts[index])
        .on_focus_change(move |s: &mut State, focused, _| {
            println!("field id={} key={draft_key} focused={focused}", s.id);
        });
    let mut content = col().w_full().gap(4.0);
    for n in 1..=18 {
        let label = if index == 0 { "Dòng" } else { "Mẫu" };
        content = content.child(
            text(format!("{label} {n:02}"))
                .key(format!("line-{index}-{n}"))
                .font(type_::BODY)
                .color(theme.text),
        );
    }

    let body = if index == 1 {
        text(if state.stream.output.is_empty() {
            "Chưa có dữ liệu mẫu."
        } else {
            &state.stream.output
        })
        .key("mock-text")
        .w_full()
        .wrap()
        .font(type_::BODY)
        .color(theme.text)
    } else {
        text("Tiếng Việt / 日本語")
            .font(type_::BODY)
            .color(theme.text)
    };

    col()
        .key(pane_key)
        .grow(weight)
        .h_full()
        .min_h(0.0)
        .min_w(0.0)
        .padding(8.0)
        .gap(PANE_GAP)
        .radius(6.0)
        .fill(theme.control_off)
        .child(text(heading).font(type_::BODY).color(theme.text))
        .child(input)
        .child(
            col()
                .key(scroll_key)
                .label(format!("{heading} · Nội dung"))
                .grow(1.0)
                .min_h(0.0)
                .w_full()
                .gap(PANE_GAP)
                .scroll(ScrollSpec::default())
                .child(body)
                .child(content),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{ElementInfo, Env, Ime, Runtime};

    const VI: &str = "Xin chào, đây là bài kiểm tra IME";
    const JA: &str = "こんにちは、これはテストです";

    fn runtime() -> Runtime<State> {
        let mut rt = Runtime::new(State::new(), view, crate::MIN_SIZE, Env::new(false, 1.0));
        rt.frame(0.0);
        rt
    }

    fn click(rt: &mut Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).expect("fixture element must have a hit point");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
    }

    fn element(rt: &Runtime<State>, key: &str) -> ElementInfo {
        rt.elements()
            .into_iter()
            .find(|entry| entry.key.as_deref() == Some(key))
            .expect("fixture element must exist")
    }

    #[test]
    fn commits_synthetic_ime_to_the_focused_draft_only() {
        let mut rt = runtime();
        for (index, draft_key, preedit, committed) in [
            (0, "draft-left", "chaof", VI),
            (1, "draft-right", "こんにちは", JA),
        ] {
            click(&mut rt, draft_key);
            assert_eq!(rt.presented_focus_key(), Some(draft_key));
            rt.ime(Ime::Preedit(
                preedit.into(),
                Some((preedit.len(), preedit.len())),
                vec![],
            ));
            rt.frame(1.0 / 60.0);
            assert!(rt.state.drafts[index].is_composing());
            assert_eq!(rt.state.drafts[index].text, "");
            let field = element(&rt, draft_key);
            let caret = field.caret.expect("composing field must have a caret");
            assert!(caret[0] >= field.rect[0] && caret[0] <= field.rect[0] + field.rect[2]);
            rt.ime(Ime::Commit(committed.into()));
            rt.frame(1.0 / 60.0);
            assert!(!rt.state.drafts[index].is_composing());
            assert_eq!(rt.state.drafts[index].text, committed);
        }
        assert_eq!(rt.state.drafts[0].text, VI);
        assert_eq!(rt.state.drafts[1].text, JA);
    }

    #[test]
    fn split_panes_scroll_and_focus_independently() {
        let mut rt = runtime();
        click(&mut rt, "draft-left");
        assert_eq!(rt.presented_focus_key(), Some("draft-left"));
        let (x, y) = rt.find("scroll-left").expect("left scroll viewport");
        rt.wheel(x, y, -112.0);
        for _ in 0..90 {
            rt.frame(1.0 / 60.0);
        }
        let left_offset = element(&rt, "line-0-1").scrolled[1];
        assert!(left_offset > 0.0);
        assert_eq!(element(&rt, "line-1-1").scrolled[1], 0.0);
        assert_eq!(rt.presented_focus_key(), Some("draft-left"));

        click(&mut rt, "draft-right");
        assert_eq!(rt.presented_focus_key(), Some("draft-right"));
        let (x, y) = rt.find("scroll-right").expect("right scroll viewport");
        rt.wheel(x, y, -96.0);
        for _ in 0..90 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(element(&rt, "line-0-1").scrolled[1], left_offset);
        assert!(element(&rt, "line-1-1").scrolled[1] > 0.0);
        assert_eq!(rt.presented_focus_key(), Some("draft-right"));

        let old_width = element(&rt, "pane-left").rect[2];
        let (x, y) = rt.find("divider").expect("split divider");
        rt.pointer_down(x, y);
        rt.pointer_move(x + 40.0, y);
        rt.pointer_up(x + 40.0, y);
        rt.frame(1.0 / 60.0);
        assert!(element(&rt, "pane-left").rect[2] > old_width);
    }
}
