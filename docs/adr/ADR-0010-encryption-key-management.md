# ADR-0010: Encryption and key management

- **Status:** proposed · needs-POC — before M2-07: `P04`, `P14` (Emza test secret, 1 machine); remote part (`ADR-0010.remote`) before M5: `P11.remote` (node per `dependency-graph.md` §2.4) · one question needs a user decision (DB encryption at rest)
- **Owner:** Security · Review: TL
- **Sources:** decisions.md (open ADR #10), R09, `security.md`, `vault-learning.md`, `security-observability.md`, `persistence.md`; audit CG-02 (`runs/M0/audit-requirements.md`)
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** secret/mTLS part before M2-07 (vault ACL) and M5 (node enrollment); backup part before M7-05; E2EE sync part before M11

## Context
Spec: secrets in the OS store, not synced by default; no plaintext credentials in DB/argv/logs/context/fixtures; nodes use mTLS, short-lived enrollment, revocation; encrypted backups separate from sync; E2EE (device keys, recovery, rotation, metadata/FTS encryption) for later sync. R09 lists "encrypted sync" but `vault-learning.md` and the milestones put sync in M11 (audit CG-02).

Keys are managed in four places: (1) provider/integration secrets; (2) node identity (mTLS); (3) backup keys; (4) E2EE sync keys (post-MVP). One open question remains: whether to encrypt SQLite at rest at the application layer.

Upstream: `rune::credentials` (macOS Keychain) is in the Rune README (ADR-0001). An SQLite encryption library (SQLCipher or equivalent) and the Keychain API for a headless daemon: **not checked → UNKNOWN**.

## Alternatives (DB encryption at rest)
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Rely on OS disk encryption (FileVault/LUKS) + file permissions; secrets never live in the DB | Simple, no impact on performance/FTS5, easy backups | No protection while the machine is unlocked or when the file is copied by a same-user process |
| B | Encrypt the whole DB at the application layer (SQLCipher or equivalent) | Protects a file copied elsewhere | Extra dependency, affects build/FTS/backup; the key must come from the Keychain when the daemon starts headless (P04/P11) |
| C | Encrypt sensitive fields | Selective | Complex, easy to miss fields, hard to search |

## Trade-offs
A is enough for the MVP if secrets always stay in the OS store and logs/transcripts are redacted. B improves safety when the file is copied but adds operational risk (lost key = lost data) and depends on a headless Keychain, which is not verified.

## Proposed decision
1. **Secrets:** OS store (Keychain on macOS; Linux uses Secret Service/0600 files, with its own ADR). The DB only holds references. A credential broker injects them into authorised tools; never into argv/logs/context.
2. **Node identity:** mTLS with the control plane's own CA; short-lived, single-use enrollment tokens; the node's private key in the OS store; a revocation list. Transport details in ADR-0004.
3. **DB at rest in the MVP:** **A** (default), awaiting user confirmation (see below). If the user chooses B → P14 must check build + FTS5 + backup with the encryption library before M2-03.
4. **Backup:** encrypted with its own key, not the sync key; restores must be verified (M7-05). How the backup key is stored is settled in M7.
5. **E2EE sync:** post-MVP (M11), per audit CG-02; its own ADR before M11 (device keys, recovery keys, rotation, metadata/FTS encryption).

## Consequences
The MVP does not promise data protection while the machine is unlocked; onboarding docs must say FileVault must be on. Sync and public sharing are not in the MVP.

## POC to close
- **P04**: Keychain/OAuth separated per profile; can a headless daemon read secrets (LaunchAgent vs SSH session). Closing the local part before M2-07 only needs the Keychain part with an **Emza** test secret, runnable on a dev machine without a provider account. Real account login (`P04.real`) serves ADR-0002/0003/0013 and does not block this ADR (`dependency-graph.md` §2.1).
- **P11**: enrollment + mTLS between two real nodes, revocation. *This part (`ADR-0010.remote`) only blocks M5; the local secret/Keychain part closes with P04 + P14 before M2-07.*
- **P14**: if B is chosen, check SQLite encryption together with FTS5 and backup/restore.

## POC evidence / risks (M1, updated 2026-12-01)
Status stays **proposed · needs-POC**; the user question on DB at rest is unchanged.
- **P14** (Dev-4, `docs/poc/results/P14.md`):
  - Ran with default **A**: no application-layer encryption; `fdesetup status` on the dev machine shows FileVault On.
  - The fake secret lives only in a fake keystore (0600 file); it is not in the `.db`, `-wal`, `-shm`, logs or backups (grep exit 1 on all 5 files, positive control exit 0).
  - The fake keystore is not the real Keychain; the real Keychain part is P04's job.
  - Option B (SQLCipher) not tried. Backups in the POC are not encrypted (M7-05).
- **Related finding:** encryption at rest, whether A or B, does **not** isolate vaults. Any process with an unlocked DB handle can run a raw `MATCH` across every vault (P14's negative control). Vault isolation relies on three layers:
  - the gateway (ADR-0005);
  - no DB handle for plugins (ADR-0008 #3);
  - a sandbox blocking reads of the DB directory (ADR-0003/0008, not verified).

  The documented limits of option A must state this point.
- **The FTS index stores plaintext in the DB file.** This affects the E2EE sync item (#5, "metadata/FTS encryption"); left for the M11 ADR.

## Question for the user
Is application-layer DB encryption (B) needed in the MVP? **Default if unanswered:** A (FileVault + secrets in the Keychain), with the limits stated in the docs.

## Unknown
Keychain access from a headless/SSH daemon; an SQLite encryption library compatible with SQLx/FTS5; key management on Linux nodes.
