#![forbid(unsafe_code)]

mod native;
mod view;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use rune::{TextEdit, Tx};

const MIN_SIZE: (f32, f32) = (480.0, 360.0);
const MAX_SIZE: (f32, f32) = (880.0, 600.0);
const TOKEN_INTERVAL: f64 = 1.0 / 30.0;
const TOKEN_COUNT: usize = 120;
const TOKENS: [&str; 8] = [
    "Xin ",
    "chào. ",
    "Đây ",
    "là ",
    "dữ ",
    "liệu ",
    "giả. ",
    "テスト。 ",
];

#[derive(Default)]
struct Stream {
    output: String,
    count: usize,
    run: usize,
    started_at: Option<Instant>,
    next_token: Option<f64>,
    latest_update: Option<Instant>,
}

impl Stream {
    fn start(&mut self, clock: f64) {
        *self = Self {
            run: self.run + 1,
            started_at: Some(Instant::now()),
            next_token: Some(clock + TOKEN_INTERVAL),
            ..Self::default()
        };
    }

    fn poll(&mut self, id: &str, clock: f64, tx: &mut Tx) -> bool {
        let Some(due) = self.next_token else {
            return false;
        };
        if clock + 0.000_001 < due {
            tx.wake_at(due);
            return false;
        }

        self.latest_update = Some(Instant::now());
        self.output.push_str(TOKENS[self.count % TOKENS.len()]);
        self.count += 1;

        if self.count == TOKEN_COUNT {
            self.next_token = None;
            let elapsed = self.started_at.map_or(0.0, |at| at.elapsed().as_secs_f64());
            println!(
                "stream id={id} run={} tokens={} seconds={elapsed:.4} tokens_per_sec={:.2}",
                self.run,
                self.count,
                self.count as f64 / elapsed
            );
        } else {
            let next = due + TOKEN_INTERVAL;
            self.next_token = Some(next);
            tx.wake_at(next);
        }
        true
    }
}

type ViewStamp = Rc<Cell<Option<(usize, usize, Instant)>>>;

struct State {
    id: &'static str,
    drafts: [TextEdit; 2],
    split: f32,
    stream: Stream,
    stamp: ViewStamp,
    smoke: Option<native::Smoke>,
    smoke_drafts: Option<native::SmokeDrafts>,
}

impl State {
    fn new() -> Self {
        Self {
            id: "A",
            drafts: std::array::from_fn(|_| TextEdit::default()),
            split: 0.5,
            stream: Stream::default(),
            stamp: Rc::default(),
            smoke: None,
            smoke_drafts: None,
        }
    }
}

fn poll(state: &mut State, clock: f64, tx: &mut Tx) -> bool {
    let smoke_changed = state
        .smoke
        .as_mut()
        .is_some_and(|smoke| smoke.poll(clock, tx, &mut state.stream));
    let stream_changed = state.stream.poll(state.id, clock, tx);
    smoke_changed || stream_changed
}

fn main() {
    native::run();
}
