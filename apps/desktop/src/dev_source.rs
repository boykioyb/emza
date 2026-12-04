//! M2-T10a: dev event source. Replays `emza.v1` fixtures (M2-T02) on a timeline so the UI can be
//! built before a backend exists. Compiled only in debug builds (`cfg(debug_assertions)`), so it
//! never ships in release. It is a replay of the contract, not a second event model: items are
//! `emza_protocol::EventEnvelope`.
//!
//! Two ways to consume:
//! - frame loop / headless tests: [`Playback::poll`] with the elapsed time (no sleeping);
//! - background thread: [`Playback::spawn`] sends events on an `mpsc` channel.
//!
//! Delivery is at-least-once like the real wire: duplicates in the fixture are kept in the
//! timeline; consumers drop them via [`Dedupe`] (key `(run_id, seq)`).

use std::collections::HashSet;
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;
use std::time::Duration;

use emza_protocol::EventEnvelope;

/// Fixture scenarios from `crates/protocol/tests/fixtures/` (stable; only added to).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    Normal,
    MissingUsage,
    Failed,
    Interrupted,
    NoInterruptSupport,
    Duplicates,
    Unknown,
}

impl Scenario {
    pub const ALL: [Scenario; 7] = [
        Scenario::Normal,
        Scenario::MissingUsage,
        Scenario::Failed,
        Scenario::Interrupted,
        Scenario::NoInterruptSupport,
        Scenario::Duplicates,
        Scenario::Unknown,
    ];

    fn json(self) -> &'static str {
        match self {
            Scenario::Normal => {
                include_str!("../../../crates/protocol/tests/fixtures/normal-run.json")
            }
            Scenario::MissingUsage => {
                include_str!("../../../crates/protocol/tests/fixtures/missing-usage.json")
            }
            Scenario::Failed => {
                include_str!("../../../crates/protocol/tests/fixtures/failed-run.json")
            }
            Scenario::Interrupted => {
                include_str!("../../../crates/protocol/tests/fixtures/interrupted-run.json")
            }
            Scenario::NoInterruptSupport => {
                include_str!("../../../crates/protocol/tests/fixtures/no-interrupt-support.json")
            }
            Scenario::Duplicates => {
                include_str!("../../../crates/protocol/tests/fixtures/duplicate-events.json")
            }
            Scenario::Unknown => {
                include_str!("../../../crates/protocol/tests/fixtures/unknown-event.json")
            }
        }
    }

    /// Parses the fixture into envelopes (in wire order, duplicates included).
    pub fn events(self) -> Result<Vec<EventEnvelope>, String> {
        serde_json::from_str(self.json()).map_err(|e| format!("fixture {self:?}: {e}"))
    }
}

fn millis(ts: &str) -> Option<i64> {
    crate::inspector::state::timestamp_us(ts).map(|us| us / 1_000)
}

/// Timeline of `(offset from first event, envelope)`, offsets non-decreasing.
#[derive(Debug, Clone)]
pub struct Playback {
    items: Vec<(Duration, EventEnvelope)>,
    next: usize,
}

impl Playback {
    /// `speed` scales time (2.0 = twice as fast); non-positive or NaN is treated as 1.0.
    pub fn new(scenario: Scenario, speed: f64) -> Result<Self, String> {
        let speed = if speed.is_finite() && speed > 0.0 {
            speed
        } else {
            1.0
        };
        let events = scenario.events()?;
        let t0 = events
            .first()
            .and_then(|e| millis(&e.occurred_at))
            .unwrap_or(0);
        let mut last = Duration::ZERO;
        let items = events
            .into_iter()
            .map(|e| {
                let ms = millis(&e.occurred_at).map_or(0, |t| (t - t0).max(0)) as f64 / speed;
                last = last.max(Duration::from_secs_f64(ms / 1000.0));
                (last, e)
            })
            .collect();
        Ok(Self { items, next: 0 })
    }

    /// A timeline with nothing in it (a fixture chat that has no run yet, Lô 21 snaps).
    #[cfg(debug_assertions)]
    pub fn empty() -> Self {
        Self {
            items: Vec::new(),
            next: 0,
        }
    }

    pub fn total(&self) -> Duration {
        self.items.last().map_or(Duration::ZERO, |(d, _)| *d)
    }

    pub fn is_done(&self) -> bool {
        self.next >= self.items.len()
    }

    /// Events whose offset is `<= elapsed` and not yet delivered, in order.
    pub fn poll(&mut self, elapsed: Duration) -> Vec<EventEnvelope> {
        let mut out = Vec::new();
        while let Some((at, ev)) = self.items.get(self.next) {
            if *at > elapsed {
                break;
            }
            out.push(ev.clone());
            self.next += 1;
        }
        out
    }

    /// Sends the whole timeline on `tx` from a background thread, sleeping between events.
    /// Stops early if the receiver is dropped. Join the handle to wait for the end.
    pub fn spawn(self, tx: Sender<EventEnvelope>) -> JoinHandle<()> {
        std::thread::spawn(move || {
            let mut prev = Duration::ZERO;
            for (at, ev) in self.items {
                std::thread::sleep(at.saturating_sub(prev));
                prev = at;
                if tx.send(ev).is_err() {
                    return;
                }
            }
        })
    }
}

/// Drops duplicates under at-least-once delivery, key `(run_id, seq)`.
#[derive(Debug, Default)]
pub struct Dedupe(HashSet<(String, u64)>);

impl Dedupe {
    /// `true` if the event is new (first time this key is seen).
    pub fn accept(&mut self, e: &EventEnvelope) -> bool {
        self.0.insert((e.run_id.clone(), e.seq))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use emza_protocol::Event;
    use std::sync::mpsc;

    #[test]
    fn every_scenario_parses_with_valid_timestamps() {
        for s in Scenario::ALL {
            let ev = s.events().unwrap();
            assert!(!ev.is_empty(), "{s:?}");
            for e in &ev {
                assert!(millis(&e.occurred_at).is_some(), "{s:?}: {}", e.occurred_at);
            }
        }
    }

    #[test]
    fn poll_releases_events_by_elapsed_time_in_order() {
        let mut p = Playback::new(Scenario::Normal, 1.0).unwrap();
        let first = p.poll(Duration::ZERO);
        assert_eq!(first.first().map(|e| e.seq), Some(1));
        assert!(!p.is_done());
        let mid = p.poll(Duration::from_millis(300));
        assert!(mid.iter().all(|e| e.seq > 1));
        let rest = p.poll(p.total());
        assert!(p.is_done());
        let all: Vec<u64> = first
            .iter()
            .chain(&mid)
            .chain(&rest)
            .map(|e| e.seq)
            .collect();
        assert_eq!(all, (1..=8).collect::<Vec<_>>());
        assert!(p.poll(Duration::from_secs(99)).is_empty());
    }

    #[test]
    fn speed_scales_total_and_bad_speed_falls_back() {
        let base = Playback::new(Scenario::Normal, 1.0).unwrap().total();
        assert_eq!(base, Duration::from_millis(910));
        assert_eq!(
            Playback::new(Scenario::Normal, 2.0).unwrap().total(),
            base / 2
        );
        assert_eq!(Playback::new(Scenario::Normal, 0.0).unwrap().total(), base);
        assert_eq!(
            Playback::new(Scenario::Normal, f64::NAN).unwrap().total(),
            base
        );
    }

    #[test]
    fn missing_usage_stays_none_not_zero() {
        let ev = Scenario::MissingUsage.events().unwrap();
        let u = ev.iter().find_map(|e| match &e.event {
            Event::Usage { input, output, .. } => Some((*input, *output)),
            _ => None,
        });
        assert_eq!(u, Some((None, None)));
    }

    #[test]
    fn duplicates_are_replayed_but_dedupe_drops_them() {
        let mut p = Playback::new(Scenario::Duplicates, 1.0).unwrap();
        let all = p.poll(Duration::from_secs(60));
        let mut d = Dedupe::default();
        let kept: Vec<u64> = all.iter().filter(|e| d.accept(e)).map(|e| e.seq).collect();
        assert!(all.len() > kept.len(), "fixture should contain duplicates");
        assert_eq!(kept, (1..=5).collect::<Vec<_>>());
    }

    #[test]
    fn unknown_event_keeps_seq() {
        let ev = Scenario::Unknown.events().unwrap();
        let u = ev
            .iter()
            .find(|e| e.event == Event::Unknown)
            .expect("unknown event");
        assert!(u.seq >= 1);
    }

    #[test]
    fn spawn_delivers_all_and_stops_when_receiver_dropped() {
        let (tx, rx) = mpsc::channel();
        let h = Playback::new(Scenario::Normal, 100.0).unwrap().spawn(tx);
        let got: Vec<u64> = rx.iter().map(|e| e.seq).collect();
        h.join().unwrap();
        assert_eq!(got, (1..=8).collect::<Vec<_>>());

        let (tx, rx) = mpsc::channel();
        drop(rx);
        Playback::new(Scenario::Normal, 100.0)
            .unwrap()
            .spawn(tx)
            .join()
            .unwrap();
    }
}
