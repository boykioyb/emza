# emza-tests-harness

Cross-crate contract/E2E tests (M2). Real Unix sockets, in-memory backend, no network, no credentials.

- `tests/uds_client.rs`: real T09 `Client` ↔ T08a `emza_transport` server: ordered events; daemon stopped and restarted on the same path → `Disconnected → Reconnecting → Resumed`, resubscribe with `since_seq`, each seq exactly once.

Run: `cargo test -p emza-tests-harness`. No public API.
