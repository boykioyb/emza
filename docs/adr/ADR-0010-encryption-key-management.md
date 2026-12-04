# ADR-0010: Encryption and key management

- **Status:** proposed · needs-POC — before M2-07: `P04`, `P14` (Emza's own secret test, 1 machine); remote portion (`ADR-0010.remote`) before M5: `P11.remote` (node per `dependency-graph.md` §2.4) · one question for the user (database encryption at rest)
- **Owner:** Security · Review: TL
- **Sources:** decisions.md (open ADR #10), R09, `security.md`, `vault-learning.md`, `security-observability.md`, `persistence.md`; audit CG-02 (`runs/M0/audit-requirements.md`)
- **Date:** 2026-12-01 (M0-T02)
- **Gate:** secrets/mTLS before M2-07 (vault ACL) and M5 (node enrollment), backup before M7-05, and E2EE sync before M11

## Context
The spec puts secrets in the OS store with sync disabled by default. It prohibits plaintext credentials in the DB, argv, logs, context, and fixtures. Nodes use mTLS, short-lived enrollment, and revocation. Backup encryption is separate from sync. Later sync uses E2EE (device keys, recovery, rotation, metadata/FTS encryption). R09 lists "encrypted sync", but `vault-learning.md` and the milestones schedule sync for M11 (audit CG-02).

Keys are managed in four areas: (1) provider/integration secrets, (2) node identity (mTLS), (3) backup keys, and (4) E2EE sync keys (post-MVP). One question is still open: whether the application should encrypt SQLite at rest.

Upstream: Rune's README lists `rune::credentials` (macOS Keychain, ADR-0001). SQLite encryption libraries (SQLCipher or equivalent) and the Keychain API for a headless daemon **have not been tested → UNKNOWN**.

## Alternatives (database encryption at rest)
| # | Option | Pros | Cons |
|---|---|---|---|
| A | Rely on OS disk encryption (FileVault/LUKS) and file permissions, with secrets kept out of the DB | Simple, no impact on performance or FTS5, easy backup | No protection while the machine is unlocked or when a process running as the same user copies the file |
| B | Encrypt the entire DB at the application layer (SQLCipher or equivalent) | Protects copies of the file | Extra dependency, affects builds/FTS/backup, and requires fetching the key from Keychain at headless daemon startup (P04/P11) |
| C | Encrypt sensitive fields individually | Selective encryption | Complex, easy to miss fields, difficult to search |

## Trade-offs
A is sufficient for MVP if secrets always stay in the OS store and logs/transcripts are redacted. B offers greater protection when the file is copied but adds operational risk (losing the key means losing the data) and depends on unverified headless Keychain access.

## Proposed decision
1. **Secrets:** Use the OS store (Keychain on macOS. A separate ADR will cover Secret Service/mode 0600 files on Linux). The DB stores only references. The credential broker injects secrets into authorized tools and keeps them out of argv, logs, and context.
2. **Node identity:** Use mTLS with a private control plane CA, short-lived single-use enrollment tokens, node private keys in the OS store, and a revocation list. ADR-0004 covers transport details.
3. **MVP database encryption at rest:** **A** by default, pending user confirmation (see below). If the user chooses B, P14 must verify the build, FTS5, and backup with the encryption library before M2-03.
4. **Backup:** Encrypt with a separate key from sync and verify restore (M7-05). Settle backup key storage in M7.
5. **E2EE sync:** post-MVP (M11), per audit CG-02. Write a separate ADR before M11 (device keys, recovery key, rotation, metadata/FTS encryption).

## Consequences
The MVP makes no promise of data protection while the machine is unlocked. Onboarding documentation must clearly state that FileVault should be enabled. Sync and public sharing are outside MVP scope.

## POCs required for closure
- **P04**: Keychain/OAuth separation by profile, and whether a headless daemon can read secrets (LaunchAgent vs SSH session). Closing the local portion before M2-07 only requires the Keychain test with **Emza's own** test secret, which can run on a dev machine without a provider account. Real account login (`P04.real`) serves ADR-0002/0003/0013 and does not gate this ADR (`dependency-graph.md` §2.1).
- **P11**: enrollment + mTLS between two physical nodes, and revocation. *This portion (`ADR-0010.remote`) gates only M5. P04 + P14 close the local secrets/Keychain portion before M2-07.*
- **P14**: if B is chosen, verify SQLite encryption with FTS5 and backup/restore.

## POC evidence / risks (M1, updated 2026-12-01)
Status remains **proposed · needs-POC**. The question for the user about database encryption at rest is still open.
- **P14** (Dev-4, `docs/poc/results/P14.md`):
  - Ran with default **A**: no application-layer encryption. `fdesetup status` on the dev machine reported FileVault On.
  - The dummy secret was present only in the mock keystore (mode 0600 file) and absent from `.db`, `-wal`, `-shm`, logs, and backup (grep exit 1 for all 5 files, positive control exit 0).
  - The mock keystore stands in for Keychain. P04 covers actual Keychain access.
  - Option B (SQLCipher) has not been tested. The POC backup was unencrypted (M7-05).
- **Related finding:** at-rest encryption, with either A or B, **does not** isolate vaults. Any process with an unlocked DB handle can run raw `MATCH` across all vaults (P14 negative control). Vault isolation relies on three layers:
  - gateway (ADR-0005);
  - keeping DB handles away from plugins (ADR-0008 #3);
  - sandbox denial of reads from the DB directory (ADR-0003/0008, unverified).

  Document this limitation of option A explicitly.
- **The FTS index stores plaintext in the database file.** This affects E2EE sync (#5, "metadata/FTS encryption") and is deferred to the M11 ADR.

## Question for the user
Does the MVP need application-layer database encryption (B)? **Default if there is no response:** A (FileVault + secrets in Keychain), with the limitations documented explicitly.

## Unknown
Keychain access from a headless daemon/SSH, SQLite encryption library compatibility with SQLx/FTS5, and key management on Linux nodes.
