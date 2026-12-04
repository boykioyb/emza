use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use rune::{AppSpec, FrameOutcome, Runtime, TextEdit, Tx, WindowGeometry, WindowHandle};
use rune::{WindowOptions, WindowSpec};

use crate::{MAX_SIZE, MIN_SIZE, State, Stream, TOKEN_COUNT, poll, view};

type NativeWindow = Rc<RefCell<Option<WindowHandle>>>;
const SMOKE_START: f64 = 0.8;
const SMOKE_STEP: f64 = 0.35;

#[derive(Clone, Copy)]
pub(crate) enum SmokeDrafts {
    ReadOnly,
    Editable,
}

pub(crate) struct Smoke {
    primary: NativeWindow,
    secondary: NativeWindow,
    step: usize,
    started: Option<f64>,
    finish_at: Option<f64>,
}

impl Smoke {
    pub(crate) fn poll(&mut self, clock: f64, tx: &mut Tx, stream: &mut Stream) -> bool {
        if self.step == 15 {
            if stream.count == TOKEN_COUNT {
                let finish_at = *self.finish_at.get_or_insert(clock + 0.4);
                if clock < finish_at {
                    tx.wake_at(finish_at);
                    return false;
                }
            } else if clock < 18.0 {
                tx.wake_at(18.0);
                return false;
            }
            println!("smoke_end tokens={}", stream.count);
            tx.close_window();
            self.step += 1;
            return false;
        }
        if self.step > 15 {
            return false;
        }
        if self.primary.borrow().is_none() || self.secondary.borrow().is_none() {
            // Both native windows must exist before the scenario clock starts.
            tx.wake_after(std::time::Duration::from_millis(100));
            return false;
        }
        let began = *self.started.get_or_insert(clock);
        let due = began + SMOKE_START + self.step as f64 * SMOKE_STEP;
        if clock < due {
            tx.wake_at(due);
            return false;
        }
        let mut changed = false;
        match self.step {
            0 => {
                request_focus(&self.primary, "A");
                tx.focus("draft-left", true);
            }
            1..=10 => {
                let size = if self.step % 2 == 1 {
                    MIN_SIZE
                } else {
                    MAX_SIZE
                };
                println!("resize_request step={} size={size:?}", self.step);
                tx.resize_window_instant(size);
            }
            11 => request_focus(&self.secondary, "B"),
            12 => {
                if let Some(window) = self.secondary.borrow().as_ref() {
                    println!("close_request id=B");
                    window.close();
                }
            }
            13 => {
                println!("after_close id=A");
                request_focus(&self.primary, "A");
                // Trigger a fresh A frame to record the retained A draft and field focus.
                tx.resize_window_instant((680.0, 440.0));
            }
            14 => {
                stream.start(clock);
                changed = true;
            }
            _ => return false,
        }
        self.step += 1;
        tx.wake_at(began + SMOKE_START + self.step as f64 * SMOKE_STEP);
        changed
    }
}

fn request_focus(window: &NativeWindow, id: &str) {
    if let Some(window) = window.borrow().as_ref() {
        println!("focus_request id={id}");
        window.focus();
    }
}

fn geometry(state: &mut State, geometry: WindowGeometry, _: &mut Tx) -> bool {
    println!(
        "geometry id={} pixels={:?} scale={} on_display={}",
        state.id, geometry.physical_size, geometry.scale_factor, geometry.has_output,
    );
    false
}

fn report_drawn(runtime: &Runtime<State>, last: &mut Option<DrawnState>) {
    let Some((root, _)) = runtime.presented("root") else {
        return;
    };
    let focus = runtime.presented_focus_key().map(str::to_owned);
    let marker = runtime.state.drafts[0].text == format!("Fixture {}", runtime.state.id);
    let state = DrawnState {
        width: root[2],
        height: root[3],
        focus,
        marker,
    };
    if last.as_ref() != Some(&state) {
        let controls_fit = [
            "title",
            "run",
            "close",
            "status",
            "pane-left",
            "pane-right",
            "divider",
            "draft-left",
            "draft-right",
            "scroll-left",
            "scroll-right",
        ]
        .iter()
        .all(|key| {
            runtime.presented(key).is_some_and(|(rect, _)| {
                rect[2] > 0.0
                    && rect[3] > 0.0
                    && rect[0] >= -0.5
                    && rect[1] >= -0.5
                    && rect[0] + rect[2] <= root[2] + 0.5
                    && rect[1] + rect[3] <= root[3] + 0.5
            })
        });
        println!(
            "drawn id={} size={}x{} field={:?} own_fixture={} controls_fit={controls_fit}",
            runtime.state.id, state.width, state.height, state.focus, state.marker,
        );
        *last = Some(state);
    }
}

#[derive(PartialEq)]
struct DrawnState {
    width: f32,
    height: f32,
    focus: Option<String>,
    marker: bool,
}

fn window(
    id: &'static str,
    position: Option<(i32, i32)>,
    native_window: NativeWindow,
    smoke: Option<Smoke>,
    smoke_drafts: Option<SmokeDrafts>,
) -> WindowSpec<State> {
    let mut state = State::new();
    state.id = id;
    state.smoke = smoke;
    state.smoke_drafts = smoke_drafts;
    if smoke_drafts.is_some() {
        state.drafts[0] = TextEdit::new(format!("Fixture {id}"));
    }

    let spec = AppSpec {
        poll: Some(poll),
        ..AppSpec::new(
            if id == "A" {
                "Emza P01 — A"
            } else {
                "Emza P01 — B"
            },
            if id == "A" { (680.0, 440.0) } else { MIN_SIZE },
            State::new,
            view::view,
        )
    };
    let stamp = state.stamp.clone();
    let pending = Rc::new(RefCell::new(BTreeMap::new()));
    let sent = pending.clone();
    let last_sent = Cell::new((0, 0));
    let mut last_drawn = None;

    WindowSpec::new(id, spec)
        .state(state)
        .options(WindowOptions {
            position,
            min_size: Some(MIN_SIZE),
            max_size: Some(MAX_SIZE),
            ..Default::default()
        })
        .on_created(move |handle| {
            println!("created id={id} mac_window={:?}", handle.window_number());
            *native_window.borrow_mut() = Some(handle);
        })
        .map_app(|app| {
            app.on_window_geometry(geometry)
                .on_close(|state, _| println!("closed id={}", state.id))
                .on_focus(move |state, focused, tx| {
                    println!("native_focus id={} focused={focused}", state.id);
                    if state.smoke_drafts.is_some() && focused {
                        tx.focus(
                            if state.id == "A" {
                                "draft-left"
                            } else {
                                "draft-right"
                            },
                            true,
                        );
                    }
                })
                .on_frame_drawn(move |runtime| report_drawn(runtime, &mut last_drawn))
                .on_frame_encoded(move |frame| {
                    if frame.outcome() != FrameOutcome::Drawn {
                        return;
                    }
                    if let Some((run, token, at)) = stamp.get()
                        && last_sent.get() != (run, token)
                    {
                        last_sent.set((run, token));
                        // Also bound the diagnostic map on platforms without presentation feedback.
                        let mut sent = sent.borrow_mut();
                        if sent.len() == TOKEN_COUNT {
                            sent.pop_first();
                        }
                        sent.insert(frame.seq(), (run, token, at));
                    }
                })
                .on_frame_presented(move |frame| {
                    let Some((run, token, at)) = pending.borrow_mut().remove(&frame.seq()) else {
                        return;
                    };
                    match frame
                        .presented_at()
                        .and_then(|presented| presented.checked_duration_since(at))
                    {
                        Some(latency) => println!(
                            "present id={id} run={run} token={token} frame={} latency_ms={:.3}",
                            frame.seq(),
                            latency.as_secs_f64() * 1_000.0,
                        ),
                        None => println!("present_missing id={id} run={run} token={token}"),
                    }
                })
        })
}

pub(crate) fn run() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let smoke_drafts = args.iter().find_map(|arg| match arg.as_str() {
        "--native-smoke" => Some(SmokeDrafts::ReadOnly),
        "--native-smoke-editable" => Some(SmokeDrafts::Editable),
        _ => None,
    });
    if smoke_drafts.is_some() && args.len() != 1 {
        eprintln!("Run a native smoke flag by itself.");
        std::process::exit(2);
    }
    if smoke_drafts.is_some() {
        args.clear();
    }
    rune::run_windows_with_args(rune::RunOptions::default(), args, move |displays| {
        let primary = NativeWindow::default();
        let secondary = NativeWindow::default();
        let smoke = smoke_drafts.map(|_| Smoke {
            primary: primary.clone(),
            secondary: secondary.clone(),
            step: 0,
            started: None,
            finish_at: None,
        });
        let display = displays
            .iter()
            .find(|d| d.primary)
            .or_else(|| displays.first());
        let position = |x: f64| {
            display.map(|d| {
                (
                    d.position.0 + (x * d.scale) as i32,
                    d.position.1 + (64.0 * d.scale) as i32,
                )
            })
        };
        [
            window("A", position(24.0), primary, smoke, smoke_drafts),
            window("B", position(900.0), secondary, None, smoke_drafts),
        ]
    });
}
