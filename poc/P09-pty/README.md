# Emza P09 — Native PTY

POC M1-T05 tests PTYs on macOS. The daemon owns the child process, VT screen state, and per-tab lease. The headless client in `tests/p09.rs` opens a separate socket, sends input and resize requests, and reads snapshots over a Unix domain socket. See [P09.md](../../docs/poc/results/P09.md) for the criteria and results.

## Run

Requires Rust 1.99.1, the `en_US.UTF-8` locale, and the system Vim and less binaries in `/usr/bin`. The tests create a separate fixture directory in `/tmp`, start a dedicated daemon, and clean up after each case.

```sh
cd poc/P09-pty
cargo test --locked -- --nocapture
```

`src/lib.rs` defines the POC's requests and responses. Each frame contains a 4-byte big-endian length followed by JSON. `Open` selects a fixed fixture. The client can observe the state with `Snapshot`. `Input`, `Resize`, and `Release` require the token of the connection that holds the tab's lease. If `Written.bytes` is less than the requested length, the client can send the remainder. A release or socket disconnection revokes the lease as soon as the daemon handles that event.

The daemon allows up to 4 tabs and 4 connections being handled, with 100 scrollback rows per tab, a grid limit of 60×160, and limits of 256 bytes for input, 4 KiB for requests, and 512 KiB for responses. The deadline for reading or writing a frame is 5 seconds. On SIGTERM or after 20 seconds, the daemon closes the socket and PTY, then reaps the direct child process. The protocol serves local fixtures, uses a directory with mode 0700 and a socket with mode 0600, and verifies the peer UID. These limits apply to the POC.
