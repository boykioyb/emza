//! Desktop event source selection at the composition boundary (M2-T16a).
//! Live delivery uses T09's nonblocking transport and per-run cursors. Debug
//! builds can fall back to fixture playback if no daemon client is available.

use std::time::Duration;

use emza_client::{Client, ClientEvent, ConnectionState, Transport};
use emza_protocol::EventEnvelope;

#[cfg(debug_assertions)]
use crate::dev_source::Playback;

enum Backend<T: Transport> {
    Live(Client<T>),
    #[cfg(debug_assertions)]
    Dev(Playback),
}

/// S6 notifications from the last poll, in client delivery order.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Notice {
    State(ConnectionState),
    Resumed,
    RunLost { run_id: String },
}

pub(crate) struct EventSource<T: Transport> {
    backend: Backend<T>,
    notices: Vec<Notice>,
}

impl<T: Transport> EventSource<T> {
    pub(crate) fn live(client: Client<T>) -> Self {
        Self {
            backend: Backend::Live(client),
            notices: Vec::new(),
        }
    }

    /// Choose once at startup using the caller's flag or daemon availability.
    /// After startup, connection loss stays on the live path and reconnects.
    #[cfg(debug_assertions)]
    pub(crate) fn select(
        live: Option<Client<T>>,
        fallback: impl FnOnce() -> Result<Playback, String>,
    ) -> Result<Self, String> {
        if let Some(client) = live {
            return Ok(Self::live(client));
        }
        Ok(Self {
            backend: Backend::Dev(fallback()?),
            notices: Vec::new(),
        })
    }

    /// Same frame-loop signature as `Playback::poll`. Use elapsed time from
    /// a single monotonic origin. Only in-order envelopes reach live consumers.
    pub(crate) fn poll(&mut self, elapsed: Duration) -> Vec<EventEnvelope> {
        self.notices.clear();
        match &mut self.backend {
            Backend::Live(client) => {
                // Bound the driver timestamp while leaving room for its retry deadline.
                let now_ms = elapsed.as_millis().min(u128::from(u64::MAX / 2)) as u64;
                let mut envelopes = Vec::new();
                for output in client.poll(now_ms) {
                    match output {
                        ClientEvent::Applied(envelope) => envelopes.push(envelope),
                        ClientEvent::State(state) => self.notices.push(Notice::State(state)),
                        ClientEvent::Resumed => self.notices.push(Notice::Resumed),
                        ClientEvent::RunLost { run_id } => {
                            self.notices.push(Notice::RunLost { run_id });
                        }
                    }
                }
                envelopes
            }
            #[cfg(debug_assertions)]
            Backend::Dev(playback) => playback.poll(elapsed),
        }
    }

    /// State for the S6 banner. Dev playback has no daemon connection.
    pub(crate) fn state(&self) -> Option<ConnectionState> {
        match &self.backend {
            Backend::Live(client) => Some(client.state()),
            #[cfg(debug_assertions)]
            Backend::Dev(_) => None,
        }
    }

    pub(crate) fn notices(&self) -> &[Notice] {
        &self.notices
    }

    /// Use the same client for subscribe, retry and UI commands.
    pub(crate) fn live_client(&mut self) -> Option<&mut Client<T>> {
        match &mut self.backend {
            Backend::Live(client) => Some(client),
            #[cfg(debug_assertions)]
            Backend::Dev(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use emza_client::TransportError;
    use emza_protocol::Command;

    use super::*;

    #[derive(Default)]
    struct MockTransport {
        inbox: VecDeque<Result<EventEnvelope, TransportError>>,
        sent: Vec<Command>,
        reconnects: usize,
    }

    impl Transport for MockTransport {
        fn send(&mut self, command: Command) -> Result<(), TransportError> {
            self.sent.push(command);
            Ok(())
        }

        fn try_recv(&mut self) -> Result<Option<EventEnvelope>, TransportError> {
            self.inbox.pop_front().transpose()
        }

        fn reconnect(&mut self) -> Result<(), TransportError> {
            self.reconnects += 1;
            Ok(())
        }
    }

    #[test]
    fn live_source_delivers_ordered_events_and_drops_replayed_duplicates() {
        let events: Vec<EventEnvelope> = serde_json::from_str(include_str!(
            "../../../crates/protocol/tests/fixtures/normal-run.json"
        ))
        .unwrap();
        let mut mock = MockTransport::default();
        mock.inbox.extend([
            Ok(events[0].clone()),
            Ok(events[0].clone()),
            Ok(events[1].clone()),
            Err(TransportError),
        ]);
        let run_id = &events[0].run_id;
        let mut client = Client::new(mock);
        client.subscribe(run_id, None).unwrap();
        let mut source = EventSource::live(client);

        assert_eq!(source.state(), Some(ConnectionState::Connected));
        assert_eq!(source.poll(Duration::ZERO), events[..2]);
        let reconnecting = ConnectionState::Reconnecting {
            attempt: 1,
            retry_in_ms: 1_000,
        };
        assert_eq!(source.state(), Some(reconnecting));
        assert_eq!(
            source.notices(),
            &[
                Notice::State(ConnectionState::Disconnected),
                Notice::State(reconnecting),
            ]
        );
        assert!(source.poll(Duration::from_millis(999)).is_empty());
        assert!(source.notices().is_empty());
        assert_eq!(source.live_client().unwrap().transport_mut().reconnects, 0);

        assert!(source.poll(Duration::from_secs(1)).is_empty());
        assert_eq!(source.state(), Some(ConnectionState::Connected));
        assert_eq!(
            source.notices(),
            &[Notice::State(ConnectionState::Connected), Notice::Resumed]
        );
        let transport = source.live_client().unwrap().transport_mut();
        assert_eq!(transport.reconnects, 1);
        assert!(matches!(
            transport.sent.last(),
            Some(Command::RunSubscribe { run_id: id, since_seq: Some(2), .. }) if id == run_id
        ));
        transport.inbox.extend(events.iter().cloned().map(Ok));
        assert_eq!(source.poll(Duration::from_millis(1_001)), events[2..]);
        assert!(source.notices().is_empty());
    }

    #[cfg(debug_assertions)]
    #[test]
    fn debug_selector_uses_dev_only_when_no_live_client_is_available() {
        use crate::dev_source::Scenario;

        let elapsed = Duration::from_secs(60);
        let mut expected = Playback::new(Scenario::Normal, 1.0).unwrap();
        let mut dev =
            EventSource::<MockTransport>::select(None, || Playback::new(Scenario::Normal, 1.0))
                .unwrap();
        assert_eq!(dev.poll(elapsed), expected.poll(elapsed));
        assert_eq!(dev.state(), None);
        assert!(dev.notices().is_empty());

        let live = EventSource::select(Some(Client::new(MockTransport::default())), || {
            Err("must not build dev playback while live is available".into())
        })
        .unwrap();
        assert_eq!(live.state(), Some(ConnectionState::Connected));
    }
}
