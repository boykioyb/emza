# emza-transport

- **Purpose:** server-side IPC adapter (P10: JSON lines over UDS, 64 KiB frames, replay by cursor).
- **Public API (M2-T08a):** `bind(path, Arc<dyn Backend>, Arc<dyn Log>) -> Server` (`serve`, `stop_handle`), `Backend` (seam to T08b), `Log`/`NullLog`, `ThreadCommand`, `MemoryBackend` (scripted, tests/dev), `check_frame_len`. `Backend::health` (no default: every backend states what it knows, ADR-0019); `HEALTH_RESERVED_CONNECTIONS` (2 health-only connections kept when the 64 ordinary ones are taken); `wire::SystemCommand`.
- **Wire:** UDS JSON lines, frame ≤ 64 KiB (oversize/unterminated → error frame + close; bad JSON/unknown type → error, connection kept). Replies: `EventEnvelope`, `{type:ack}`, `{type:error}`. `run.start` auto-subscribes from seq 0; `run.subscribe since_seq` is an exclusive cursor, a cursor beyond `last_seq` → `invalid_request`.
- **Security:** parent dir 0700 (refused if group/other bits set), socket 0600, stale socket replaced only when connect fails, non-socket file never deleted. **Peer-uid check NOT implemented** (needs libc/unsafe); isolation relies on dir/socket modes. Limits: 64 connections, write timeout 5 s. No signal handling.
- **Known gaps:** `thread.list/create` are defined here (`ThreadCommand`), not in `emza-protocol`; polling tick 10 ms.
- **Paging (contract 9):** `Backend::thread_list(group, before, limit)` returns entries that each carry the cursor continuing after them; `server/paging.rs` keeps the longest prefix whose real `ack` fits 64 KiB (same method as `server/history.rs`) and answers that entry's cursor as `result.next_before`. `limit` defaults to and is capped at 256; the cursor is opaque here.
- **Groups and feeds (contract 10):** `Backend::group_list`, `group_create` and `thread_feed` (roots of a group, children of a parent) have defaults that answer "unknown command type", as a daemon older than the command does; `thread.list` `kind` is checked for shape here (one `invalid list request` sentence for every wrong combination) and answered with `list_kind`. `server/paging.rs` is the one frame-budget fit for all three lists.
- **Allowed deps:** internal: application, domain, protocol (F4); external: no tonic until ADR-0004 decides (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** frames over `MAX_FRAME_BYTES` are rejected before parsing; principal comes from the connection, never from the payload.
- **Tests:** `cargo test -p emza-transport`.
- **Filled by:** M2-T08a (`docs/delivery/runs/M2/break-task.md`).
