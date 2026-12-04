# emza-sdk

- **Purpose:** public provider/plugin SDK: capabilities and stdio protocol types.
- **Public API (M2 skeleton):** `SDK_PROTOCOL_VERSION`, `Support`, `Capabilities`, `Hello`.
- **Allowed deps:** internal: none (F1); external: serde; no Tokio, no anyhow (`docs/architecture/dependency-graph.md` §1.3–1.5, checked by `cargo xtask check-architecture`).
- **Invariants:** `Support::Unknown` stays unknown end to end (also for `Capabilities.attachments`: a provider that never said is `Unknown`, not `Unsupported`).
- **Attachments (contract 12, ADR-0025):** `AttachmentInfo` on `HostCommand::Start`; the provider pulls bytes with `ProviderEvent::ReadAttachment{attachment_id, offset, len}` and the host answers `HostCommand::AttachmentData{data}` (base64, at most `ATTACHMENT_READ_MAX_BYTES` = 32 KiB) or `AttachmentUnavailable`. There is no path to open. `encode_bytes`/`decode_bytes` are the base64 codec of those lines.
- **Tests:** `cargo test -p emza-sdk`.
- **Filled by:** M2-T04, M2-T05 (`docs/delivery/runs/M2/break-task.md`).
