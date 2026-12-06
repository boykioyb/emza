//! The six slice-1 scenarios (`docs/ui/slice-1-screens.md` §10) and `demo` (contract 12 lane,
//! Lô 17.2). Each is a fixed script of (due time, step); nothing random, nothing read from the
//! network.

use crate::fixture::{self, Item};
use emza_sdk::{Capabilities, Support};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    /// Streams, runs a tool, reports provider usage, completes.
    Usage,
    /// Same stream, no usage event; capabilities declare usage `unknown`.
    NoUsage,
    /// Streams a little, then fails with a provider error.
    Error,
    /// Long stream after a late first delta; time to interrupt it.
    Slow,
    /// Streams, then the process dies without a terminal event.
    Disconnect,
    /// Provider cannot interrupt: interrupt is answered `interrupt_unsupported`, run completes.
    NoInterrupt,
    /// Rich content for a person looking at the app (Markdown, several tools, three turns that
    /// repeat; see `demo.rs`). Like `Usage` otherwise: interrupt and usage are supported.
    Demo,
    /// Accepts and requires deterministic native resume handles after the first turn.
    Resume,
}

impl Scenario {
    pub const ALL: [Scenario; 8] = [
        Scenario::Usage,
        Scenario::NoUsage,
        Scenario::Error,
        Scenario::Slow,
        Scenario::Disconnect,
        Scenario::NoInterrupt,
        Scenario::Demo,
        Scenario::Resume,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Scenario::Usage => "usage",
            Scenario::NoUsage => "no_usage",
            Scenario::Error => "error",
            Scenario::Slow => "slow",
            Scenario::Disconnect => "disconnect",
            Scenario::NoInterrupt => "no_interrupt",
            Scenario::Demo => "demo",
            Scenario::Resume => "resume",
        }
    }

    pub fn parse(s: &str) -> Option<Scenario> {
        Scenario::ALL.into_iter().find(|c| c.name() == s)
    }

    /// Capabilities for the `hello` line. Resume is never claimed (stays `unknown`).
    pub fn capabilities(self) -> Capabilities {
        Capabilities {
            interrupt: if self == Scenario::NoInterrupt {
                Support::Unsupported
            } else {
                Support::Supported
            },
            steer: Support::Unsupported,
            queue: Support::Unsupported,
            resume: if self == Scenario::Resume {
                Support::Supported
            } else {
                Support::Unknown
            },
            usage: if self == Scenario::NoUsage {
                Support::Unknown
            } else {
                Support::Supported
            },
            // Every scenario reads the files of a message (the engine does it whatever the
            // scenario), but only `demo` says so: the others keep the answer of a provider that
            // never said, which is how the UI's "may not read it" chip is seen with the mock.
            attachments: if self == Scenario::Demo {
                Support::Supported
            } else {
                Support::Unknown
            },
        }
    }

    pub fn can_interrupt(self) -> bool {
        self.capabilities().interrupt == Support::Supported
    }

    /// The script of the first run (`demo` plays a different one each run: see
    /// [`Scenario::script_for_turn`]).
    pub fn script(self) -> Vec<(u64, Step)> {
        self.script_for_turn(0)
    }

    /// The script of the `turn`-th run (0-based) this process is asked to start. Every scenario
    /// but `demo` plays the same script every time.
    pub fn script_for_turn(self, turn: usize) -> Vec<(u64, Step)> {
        match self {
            Scenario::Demo => crate::demo::script(turn),
            Scenario::Resume => stream_script(true),
            Scenario::Usage => stream_script(true),
            Scenario::NoUsage => stream_script(false),
            Scenario::Error => {
                let mut s = vec![(0, Step::Started)];
                s.extend(
                    deltas(
                        &fixture::from_claude_stream(fixture::P02_STREAM).items,
                        20,
                        20,
                    )
                    .0,
                );
                s.push((
                    80,
                    Step::Failed {
                        code: "provider_quota".to_owned(),
                        message: "Provider từ chối: quota".to_owned(),
                        retryable: false,
                    },
                ));
                s
            }
            Scenario::Slow => {
                let mut s = vec![(0, Step::Started)];
                // First delta after 1.5 s, then one per 50 ms: ~15 s for the 300 recorded deltas.
                s.extend(
                    deltas(
                        &fixture::from_claude_stream(fixture::P02_LONG).items,
                        1500,
                        50,
                    )
                    .0,
                );
                s.push((1500 + 50 * 300 + 50, Step::Completed));
                s
            }
            Scenario::Disconnect => {
                let mut s = vec![(0, Step::Started)];
                let (d, end) = deltas(
                    &fixture::from_claude_stream(fixture::P02_STREAM).items,
                    20,
                    20,
                );
                s.extend(d);
                s.push((end + 20, Step::Exit(3)));
                s
            }
            Scenario::NoInterrupt => {
                let mut s = vec![(0, Step::Started)];
                let (d, end) = deltas(
                    &fixture::from_codex_jsonl(fixture::P03_STREAM_INTERRUPT).items,
                    100,
                    100,
                );
                s.extend(d);
                s.push((end + 100, Step::Completed));
                s
            }
        }
    }
}

/// One action in a script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Started,
    Delta(String),
    ToolStarted(String),
    ToolFinished {
        tool: String,
        duration_ms: u64,
    },
    Usage {
        input: u64,
        output: u64,
    },
    Completed,
    Failed {
        code: String,
        message: String,
        retryable: bool,
    },
    /// Process exits with this code, no terminal event (simulates a crash/disconnect).
    Exit(u8),
}

/// Delta steps from fixture items, first at `first_ms`, then every `gap_ms`.
/// Returns the steps and the due time of the last one.
fn deltas(items: &[Item], first_ms: u64, gap_ms: u64) -> (Vec<(u64, Step)>, u64) {
    let mut out = Vec::new();
    let mut at = first_ms;
    let mut last = first_ms;
    for it in items {
        if let Item::Delta(t) = it {
            out.push((at, Step::Delta(t.clone())));
            last = at;
            at += gap_ms;
        }
    }
    (out, last)
}

fn stream_script(with_usage: bool) -> Vec<(u64, Step)> {
    let mut s = vec![
        (0, Step::Started),
        (10, Step::ToolStarted("Read".to_owned())),
        (
            50,
            Step::ToolFinished {
                tool: "Read".to_owned(),
                duration_ms: 40,
            },
        ),
    ];
    let (d, end) = deltas(
        &fixture::from_claude_stream(fixture::P02_STREAM).items,
        60,
        20,
    );
    s.extend(d);
    let mut t = end + 20;
    if with_usage {
        s.push((
            t,
            Step::Usage {
                input: 12,
                output: 2,
            },
        ));
        t += 10;
    }
    s.push((t, Step::Completed));
    s
}
