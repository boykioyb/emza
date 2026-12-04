# M0-T06 — Mapping chuẩn engineering (MUST/SHOULD) sang backlog/milestone

Ngày: 2026-12-01
Phạm vi: Map từng mục MUST/SHOULD trong `docs/engineering/*.md` (bao gồm `review-checklist.md`) sang backlog item trong `docs/delivery/backlog.md` hoặc milestone/"Engineering gates" trong `docs/delivery/milestones.md`. Bỏ qua MAY/optional. Không sửa backlog gốc, milestones.md, review-checklist.md hay bất kỳ chuẩn MUST nào — mọi đề xuất nằm trong file này.

Ghi chú phương pháp: các chuẩn engineering viết dạng văn xuôi, không gắn nhãn MUST/SHOULD từng câu. Theo quy ước ở `docs/engineering/README.md` ("MUST là bắt buộc; SHOULD được phép ngoại lệ có ADR"), câu mệnh lệnh/cấm tuyệt đối ("never", "no X", "must", "bắt buộc") được xếp MUST; câu khuyến nghị/ưu tiên ("prefer", "avoid", "candidate", "validate") được xếp SHOULD. Acceptance của backlog.md hiện rất khái quát (copy nguyên theo exit-gate milestone), nên nhiều dòng MUST map ở mức milestone/nhóm work package chứ không có test case riêng — điều này là hạn chế có thật của backlog hiện tại, không phải lỗi mapping.

## Bảng mapping

### README.md (RM)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| RM-1 | MUST | Không tạo crate rỗng chỉ để khớp sơ đồ target tree | M2-01 (Rust workspace) | Review theo milestone, không scaffold hàng loạt. |
| RM-2 | MUST | Thay đổi ranh giới/chuẩn MUST cần ADR + review | M0-01 (Review all requirements; ADR) | Quy trình thay đổi chuẩn. |
| RM-3 | MUST | Thay đổi mục tiêu/stack chính/quyền/chi phí cần user approval | M0-01 | Process guard, không có test case riêng; theo dõi qua CLAUDE.md workflow. |
| RM-4 | MUST | Adaptive Execution mặc định, không bắt buộc ngân sách token cứng mỗi task | M4-08 (quota) | Khớp trực tiếp acceptance M4 "no mandatory per-task token cap". |

### architecture-rules.md (AR)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| AR-1 | MUST | Modular monolith ports/adapters; domain không phụ thuộc SQLx/Tokio/Rune/HTTP/CLI/OS | M2-02 (domain) | |
| AR-2 | MUST | Application định nghĩa port; không import concrete storage/transport/UI | M2-02 | |
| AR-3 | MUST | Protocol DTO ≠ domain entity, map tại boundary | M2-04 (event store) | Crate `protocol` chưa có ID backlog riêng, dựa vào M2-02/M2-04. |
| AR-4 | MUST | Plugin chỉ phụ thuộc public SDK/protocol, không DB/domain nội bộ | M6-05 (local packages), M6-07 (artifact contract) | |
| AR-5 | MUST | Telemetry adapter không được tạo dependency cycle | M7-06 (diagnostics) | |
| AR-6 | MUST | UI gọi service, không tự ghi DB | M3-01 (Native shell) | |
| AR-7 | MUST | Mọi path local/remote enforce cùng authorization | M5-01 (Server/node enrollment) | |
| AR-8 | SHOULD | Tránh generic repository, service locator, singleton, god object, premature abstraction; ưu tiên composition/narrow trait | M2 Engineering gate (qua review-checklist RV-2) | Enforce qua code review, không có test tự động riêng. |
| AR-9 | MUST | Không bắt buộc Node/Electron/web runtime; JS runtime optional cần ADR riêng | M9-04 (optional web runtime decision) | |
| AR-10 | MUST | M2: sinh dependency allowlist từ `cargo metadata`, xtask `check-architecture` reject forbidden edges/cycle trong CI | M2-01 — item con M2-01a (đề xuất, chờ PO đưa vào backlog) | Đối chiếu ADR-0014: trùng phạm vi M2-01 (Rust workspace); không phải ID ngang hàng mới mà là item con, yêu cầu xtask tồn tại trước crate thứ ba. |
| AR-11 | MUST | Document exception (owner, rationale, expiry/review date) cho vi phạm ranh giới | M2-01 — item con M2-01a (đề xuất, chờ PO đưa vào backlog) | Gắn cùng item con với AR-10 (M2-01a). |
| AR-12 | MUST | Không tạo microservice suy đoán (no speculative microservices) | M2-01 | |
| AR-13 | MUST | Không trùng lặp business logic giữa local/remote adapter | M5-01, M6-01 | |

### repository-layout.md (RL)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| RL-1 | MUST | Target tree tạo theo milestone, không scaffold hàng loạt | M2-01 | |
| RL-2 | MUST | Module feature-oriented, domain theo capability, không giant models.rs | M2-02 | |
| RL-3 | MUST | Mỗi crate có README: mục đích/API/deps/invariants/tests | M2-01 | Không có acceptance test riêng; theo dõi qua review-checklist (RV-11 Documentation). |
| RL-4 | MUST | Tên crate `emza-*`; tránh `common/utils/helpers` | M2-01 | |
| RL-5 | MUST | Runtime data ngoài repo; credential ở OS secret store, không plain config | M2-06 (settings schema), M5-02 (qua SO-4) | Trùng với SO-4; test thực tế theo dõi ở M5-02. |
| RL-6 | MUST | Stable và Dev tách thư mục/IPC endpoint/credential riêng | M8-06 (upgrade/rollback) | |
| RL-7 | MUST | Không commit target/local DB-WAL/logs/worktrees/tokens/user data | M2-01 | Thực thi qua `.gitignore`/git-delivery, không test riêng. |

### rust-conventions.md (RC)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| RC-1 | MUST | Pin stable toolchain/MSRV sau M1 (phần M1); commit Cargo.lock, không wildcard/unpinned git dep, review license/advisories (phần M2 CI) | M1-07 (đề xuất, phần pin toolchain + evidence POC) + M2-01 — item con M2-01b (đề xuất, phần Cargo.lock/`cargo deny`) | Đối chiếu ADR-0014: tách làm hai theo đúng milestone — pin toolchain/MSRV và evidence POC thuộc M1 (M1-07); lockfile commit + `cargo deny` CI thuộc M2 (M2-01b, cùng nhóm CI pipeline). |
| RC-2 | MUST | Naming convention (snake_case/PascalCase/SCREAMING_SNAKE_CASE), tên theo domain intent | M2-01 — item con M2-01b (đề xuất, chờ PO đưa vào backlog) | Chỉ enforce được qua CI lint (clippy/rustfmt); gắn M2-01 theo đối chiếu ADR-0014. |
| RC-3 | MUST | rustfmt mặc định; rustdoc public API; không TODO không gắn backlog ID | M2-01 — item con M2-01b (đề xuất, chờ PO đưa vào backlog) | Cùng nhóm CI pipeline với RC-2 (M2-01b). |
| RC-4 | MUST | Strong ID/newtype, exhaustive match, validate constructor, forbid `unsafe` mặc định | M2-02 | |
| RC-5 | MUST | Không `unwrap/expect/panic!/todo!/unimplemented!` trên reachable path; checked arithmetic; UTC/monotonic clock; inject clock/ID generator cho test | M2-02 | |
| RC-6 | MUST | Typed error (thiserror), error code ổn định, không leak secret/raw payload, map NotFound/Conflict/... | M2-02 | Trùng với SO phần error handling. |
| RC-7 | MUST | Clippy warning fail CI; không broad `allow`; không mock fallback âm thầm dùng trong production | M2-01 — item con M2-01b (đề xuất, chờ PO đưa vào backlog) | Cùng nhóm CI pipeline với RC-2/RC-3 (M2-01b). |

### persistence.md (PS)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| PS-1 | MUST | SQLite single authoritative writer, không NAS DB chia sẻ; Postgres adapter khi cần | M2-03 (SQLite migrations) | |
| PS-2 | MUST | SQLx migration tách dialect, cùng contract test | M2-03 | |
| PS-3 | MUST | Naming convention bảng/cột, PK/FK, created_at/updated_at/version/deleted_at | M2-03 | |
| PS-4 | MUST | Scope cột vault/project; composite FK chặn cross-vault reference | M2-07 (vault ACL) | |
| PS-5 | MUST | Không SELECT không giới hạn/SELECT *; parameterized SQL; allowlist sort field; pagination ổn định, cap page size | M2-03 | Acceptance hiện tại chưa nêu rõ test "query safety" — partial. |
| PS-6 | MUST | Migration immutable sau release; test fresh/upgrade/failure/recovery; expand-contract; không hứa down-migration khi mất dữ liệu | M2-03 | |
| PS-7 | MUST | FK enabled, WAL/busy timeout, bounded pool, short transaction; không await LLM/network trong DB transaction | M2-03, M2-05 (daemon) | |
| PS-8 | MUST | Transactional outbox; publish sau commit; consumer dedup; CAS version/lease epoch | M2-04 (event store) | |
| PS-9 | MUST | Không credential plaintext; redact field nhạy cảm; scope FTS index | M2-06, M5-02 (qua SO-4) | |
| PS-10 | MUST | Blob content hash, atomic write/verify, refcount/reachability GC lease-aware; deletion tôn trọng retention/tombstone/legal hold | M7-04 (health/cleanup/archive) | Crate `vault`/`storage` blob chưa có ID M2 riêng; test GC chính nằm ở M7-04. |

### protocol-events.md (PE)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| PE-1 | MUST | IPC/RPC chung contract; version `emza.v1`, additive, reserve field, không reuse tag | M1-05 (IPC/remote two nodes), M5-05 (remote events) | |
| PE-2 | MUST | DTO optional field rõ ràng, bounded payload, không serialize domain thô làm wire contract | M2-04 | |
| PE-3 | MUST | Mọi request authenticated; principal từ connection đã verify, không trust actor do caller khai | M5-01, M3-03 (account login/discovery) | |
| PE-4 | MUST | Request ID/correlation ID/deadline/idempotency key cho mutation | M2-04, M5-05 | |
| PE-5 | MUST | Error code ổn định + message an toàn + retryable flag; không stack trace cho client | M2-02 (qua RC-6) | |
| PE-6 | MUST | Stream reconnect qua cursor/gap detection/snapshot resync; backpressure & cancellation bắt buộc; giới hạn size/rate | M3-06 (streaming/resume/inspector) | |
| PE-7 | MUST | Remote file chunked, integrity check, path canonicalized; không coi remote path như local | M6-01 (remote/local file/editor/diff/preview) | |
| PE-8 | MUST | Event envelope đủ field (event_id, type, schema_version, aggregate_id/version, vault/project, occurred_at, actor, correlation/causation, payload) | M2-04 | |
| PE-9 | MUST | At-least-once delivery, idempotent consumer, ordering theo từng aggregate | M2-04 | |
| PE-10 | MUST | Tách domain event bền vững khỏi UI telemetry tạm thời | M2-04 | |
| PE-11 | MUST | Transactional outbox, bounded replay, dead-letter/quarantine, redaction trước khi lưu | M2-04, SO | |
| PE-12 | MUST | Không dùng event bus cho authorization đồng bộ | M2-04 | |
| PE-13 | MUST | External effect cần idempotency/reconciliation; kết quả unknown không blind retry | M5-08 (failover) | |
| PE-14 | MUST | Contract fixture cover old/new version, duplicate, reconnect, invalid scope, stale lease | M0-05 (test hardware/POC fixtures), M1-05 | |

### runtime-concurrency.md (RN)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| RN-1 | MUST | Structured concurrency, owned task handle, cancellation token, join khi shutdown; không detached spawn; bounded channel/semaphore | M2-05 (daemon/supervisor) | |
| RN-2 | MUST | Blocking IO trên bounded blocking pool; không giữ sync lock qua await | M2-05 | |
| RN-3 | MUST | Timeout IO/heartbeat; watchdog theo tiến độ, không fix thời lượng tuỳ ý | M5-03 (heartbeat) | |
| RN-4 | MUST | Retry chỉ với transient failure đã phân loại, backoff+jitter, giới hạn theo fingerprint+goal lineage; worker/model/node mới không reset lịch sử retry | M4-06 (adaptive recovery) | |
| RN-5 | MUST | Không hard token budget bắt buộc; soft adaptive estimate; quota/spend central enforce; unknown quota fail closed | M4-08 (quota) | |
| RN-6 | MUST | Leader trigger theo sự kiện có ý nghĩa, không mỗi tool call | M4-03 (leader delegation) | |
| RN-7 | MUST | State transition persisted/validated; worker attempt tách khỏi task identity | M4-02 (goal/task DAG) | |
| RN-8 | MUST | Lease acquisition atomic; epoch/fencing token tăng đơn điệu; chỉ owner hiện tại được renew | M1-06 (checkpoint/lease), M5-06 (checkpoints) | |
| RN-9 | MUST | Node partition dừng hành động nhạy cảm; reconcile external effect trước khi reschedule; fencing chỉ hiệu lực nơi sink enforce | M5-08 (failover) | |
| RN-10 | MUST | Checkpoint đủ goal/task/version/workspace revision/evidence/remaining/provider capability; không claim live process migration | M1-06 | |
| RN-11 | MUST | Process group do supervisor sở hữu; validate identity trước khi kill; graceful rồi bounded terminate; reap children | M2-05 | |
| RN-12 | MUST | PTY một writer lease, nhiều observer; detach UI không terminate; UI reconnect replay; scrollback bounded | M1-03 (PTY), M6-02 (multi-tab PTY) | |
| RN-13 | MUST | Áp lực tài nguyên throttle scheduling, không destructive cleanup | M7-04 (health/cleanup/archive) | |
| RN-14 | MUST | Shutdown theo thứ tự drain→checkpoint→cancel→join→persist | M2-05 | |
| RN-15 | MUST | Test mô phỏng clock/node loss/duplicate dispatch/cancellation/stale writes | M5 tests (M5-01..08), testing-ci | |

### ui-conventions.md (UI)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| UI-1 | MUST | Rune native first; verify API/IME/rendering/docking trong POC | M1-01 (Rune resize/IME/stream) | |
| UI-2 | MUST | Feature view compose design-system, không gọi DB/provider trực tiếp | M3-01 (Native shell) | |
| UI-3 | MUST | Tách view state/persisted layout/runtime state; dispatch command có kiểu; async response tag theo request/view generation | M3-01 | |
| UI-4 | MUST | Không blocking IO trên UI thread | M3-01 | |
| UI-5 | MUST | Reconnect hiển thị rõ stale/connecting/error; giữ draft/scroll/selection/unsaved state | M3-06 (streaming/resume/inspector) | |
| UI-6 | MUST | Virtualize danh sách dài, batch streaming delta, bounded history; không fake success/fabricated telemetry | M3-06 | |
| UI-7 | MUST | Design token semantic, không hardcode hex; dark/light/high-contrast; accessible name, không color-only status | M3-05 (group/thread/chat/composer) | Crate `design-system` chưa có ID riêng; dùng chung acceptance M3-05/M6. |
| UI-8 | MUST | Localize qua resource key; test Unicode tiếng Việt/Nhật + IME | M3-07 (đề xuất, chờ PO đưa vào backlog) | Không có backlog item nào cho localization/IME testing ngoài UI-1 (chỉ cover IME ở mức POC kỹ thuật của Rune, không cover nội dung đa ngôn ngữ của Emza). Scope riêng với M1-01/P01 theo đối chiếu ADR-0014. |
| UI-9 | MUST | Không fixed window width; panel resize/dock/hide không restart runtime | M6-03 (layout) | |
| UI-10 | MUST | Settings schema registry/scope inspector; không hardcode trang plugin | M2-06 (settings schema), M6-06 (plugin settings) | |
| UI-11 | MUST | Trạng thái chuẩn loading/empty/error/permission-denied/offline | M3-01 | |
| UI-12 | MUST | UI snapshot là evidence, không thay thế test tương tác | M1/M2 Engineering gate (qua review-checklist RV-9) | |

### plugin-conventions.md (PC)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| PC-1 | MUST | Manifest `emza.toml` đủ field (id, version, SDK compat, deps, entrypoint, capabilities, settings schema, checksum/signature) | M6-05 (local packages) | |
| PC-2 | MUST | Installed ≠ assigned ≠ authorized; default deny; grant = giao policy user/vault/project/bot/node | M2-08 (package registry) | |
| PC-3 | MUST | Không DB trực tiếp/secret export/native lib load tuỳ ý/unrestricted shell | M6-07 (artifact contract) | |
| PC-4 | MUST | Public SDK versioned DTO ổn định; capability discovery; lifecycle đầy đủ (install/enable/disable/update/uninstall/health/migration/cleanup) | M6-05 | |
| PC-5 | MUST | Crash/timeout quarantine, bounded IPC | M6-05 | |
| PC-6 | MUST | First-party plugin tuân cùng contract; không hardcode provider/model/role/integration trong core | M2-08, M10-01/M10-03 | |
| PC-7 | MUST | Package layout chuẩn; lockfile theo scope; pin version cho active run; update permission cần reapprove | M6-05 | |
| PC-8 | MUST | Resource publication sanitize project data/secret | M7-06 (diagnostics, qua security-observability SO-9) | |
| PC-9 | MUST | Settings namespace theo package ID; uninstall không âm thầm xoá user data | M6-06 (plugin settings) | |
| PC-10 | MUST | Plugin GC chỉ trong namespace riêng, cần host authorization | M7-04 (health/cleanup/archive) | |
| PC-11 | MUST | Test SDK không tương thích, manifest lỗi, thiếu dependency, permission bị revoke, crash isolation | M6 tests (M6-01..07) | |

### security-observability.md (SO)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| SO-1 | MUST | Threat model cover prompt độc hại/skill/plugin, shell bypass, path traversal, node giả mạo, replay, cross-project leak, credential theft, external side effect, spend | M0-03 (threat model) | |
| SO-2 | MUST | Authorize tại execution boundary mỗi lần; ẩn UI không phải là security | M5-01, M3-03 | |
| SO-3 | MUST | OS sandbox/network/FS restriction verify trên platform thật; deny capability nếu isolation không khả dụng | M1-04 (OS isolation) | |
| SO-4 | MUST | Short-lived enrollment, mTLS, node revocation, scoped secret từ OS store; không credential trong argv/log/context/fixture; TLS kể cả qua VPN | M5-02 (mTLS) | |
| SO-5 | MUST | Validate archive extraction chống zip slip/symlink/size bomb | M6-05, M8-03 (security regression) | |
| SO-6 | MUST | Không HTML/script không tin cậy trong UI có đặc quyền | M3-01, M9-03 (Artifact Studio/Mini Apps) | |
| SO-7 | MUST | Human approval cho mở rộng policy/external write nhạy cảm/chi phí chưa authorize | M4-07 (quality gates), M12-01 (spend authorization) | |
| SO-8 | MUST | Audit log trước/sau + actor; bot không được xoá audit hay tự duyệt leo quyền của chính nó | M4-03a (đề xuất, chờ PO đưa vào backlog) — phải PASS trước khi bật delegation M4; chạy lại/mở rộng ở M7-07 (đề xuất, chờ PO đưa vào backlog) | Quyết định PO (STATUS.md): tách TC-T09-01 — phần chặn tự duyệt/tự leo quyền + audit append-only cho hành động phê duyệt/ủy quyền gắn **M4-03a** (item con M4-03 leader delegation), phải PASS trước khi bật delegation ở M4; phần chạy lại TC-T09-01 khi mở rộng sang Leader approve project changes/learning gắn **M7-07**. Mốc gate khớp `threat-model.md` dòng ~60, §5 ~89 (T09 = M4-03a chính + M7-07 chạy lại). |
| SO-9 | MUST | Structured tracing field chuẩn; không log full prompt/tool args/env/header mặc định; redact tại nguồn | M7-06 (diagnostics) | |
| SO-10 | MUST | Log level chuẩn (ERROR/WARN/INFO/DEBUG/TRACE); không println cho service log; metric label bounded | M7-06 | |
| SO-11 | MUST | Report usage measured/estimated/unknown rõ ràng, không lẫn lộn | M4-08 (quota) | |
| SO-12 | MUST | Audit retention tách diagnostic log; diagnostics export preview/redact, không auto-upload | M7-06, M7-05 (backup) | |
| SO-13 | MUST | Test redaction/ACL/revocation trong lúc chạy/sandbox bypass/log pressure | M8-03 (security regression) | |

### testing-ci.md (TC)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| TC-1 | MUST | Unit test colocated, integration per-crate, E2E harness riêng; naming convention; arrange-act-assert; deterministic fake clock/provider/transport; không credential/network thật trong default suite | M2-01 | |
| TC-2 | MUST | Test invariant/failure path, không test internal; tránh sleep-based flaky, dùng barrier/controlled time | M2-01 | |
| TC-3 | MUST | Property test cho state transition/scope/serialization; fuzz parser nơi rủi ro cao | M2-02 | Chưa có item cụ thể cho property/fuzz testing — partial. |
| TC-4 | MUST | Test provider thật/macOS hardware opt-in, account được authorize, không mở rộng spend | M1-02 (CLI adapters/auth/model/usage), M3-01 | |
| TC-5 | MUST | Fixture sanitize/versioned | M0-05 (test hardware/POC fixtures) | |
| TC-6 | MUST | CI gates: `cargo fmt/check/clippy/test/doc`, `xtask check-architecture`, `cargo deny` thiết lập ở M2 | M2-01 — item con M2-01b (đề xuất, chờ PO đưa vào backlog) | Engineering gate M2 nêu "CI fmt/check/clippy/test/architecture/security gates" nhưng backlog M2 không có item nào đại diện việc dựng pipeline CI; gắn M2-01 theo đối chiếu ADR-0014, dùng kết quả M2-01a (architecture gate) làm một phần gate. |
| TC-7 | MUST | Feature matrix rõ ràng; job riêng macOS native UI và Linux headless | M2-01 — item con M2-01b (đề xuất, chờ PO đưa vào backlog) | Cùng nhóm với TC-6 (M2-01b). |
| TC-8 | MUST | Security/dependency/license scan pinned tool, exception có expiry | M8-03 (security regression), cùng nhóm CI pipeline | |
| TC-9 | MUST | Build reproducible, signed package/checksum, migration smoke test, rollback evidence | M8-04 (packaging), M8-06 (upgrade/rollback) | |
| TC-10 | MUST | Test remote two-node/partition/stale fencing/duplicate event/quota unknown/loop recovery/UI reconnect/PTY/cleanup safety | M5 tests, M1-05 | |
| TC-11 | MUST | M8 soak/stress target định nghĩa sau baseline, ghi hardware/workload | M8-02 (soak/stress) | |
| TC-12 | MUST | Gate fail chặn merge; flaky test tracked không bị bỏ qua; evidence đủ format (command/commit/env/exit/report/limitation) | M2-01 — item con M2-01b (đề xuất, chờ PO đưa vào backlog) | Cùng nhóm CI pipeline với TC-6/TC-7 (M2-01b). |

### git-delivery.md (GD)
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| GD-1 | MUST | Protected main; branch ngắn hạn đặt tên chuẩn; worktree riêng mỗi task song song | M0-01 | Process-level, không test tự động. |
| GD-2 | MUST | Không force-push branch chung/reset việc người khác/commit secret hay runtime data | M0-01 | |
| GD-3 | MUST | Conventional Commits; PR link requirement/task/milestone, nêu why/scope/tests/risk/migration/screenshot; không refactor ngoài phạm vi | Tất cả milestone (DoD mọi PR) + M8 Engineering gate (qua review-checklist RV-1, RV-12) | |
| GD-4 | MUST | Mỗi milestone có `docs/delivery/runs/Mx/{plan,break-task,test-checklist,review}.md` | M0-01 | Đây chính là định dạng output của M0-T06/run hiện tại. |
| GD-5 | MUST | Task state pending/ready/running/blocked/submitted/verifying/accepted; evidence thay vì % tự báo cáo; update STATUS.md sau checkpoint verified | M0-01 | |
| GD-6 | MUST | ADR filename `NNNN-short-title.md` đủ section (context/decision/alternatives/trade-offs/consequences/evidence/status) | M0-01 | |
| GD-7 | MUST | Không bịa deadline trước khi có POC | milestones.md (preamble) | |
| GD-8 | MUST | Release SemVer, changelog, compatibility matrix, checksum/signature, backup/migration/rollback | M8-06 (upgrade/rollback) | |
| GD-9 | MUST | Stable/Dev isolate; cần user approval khi update stable | M8-06, M11-03 | |
| GD-10 | MUST | Blocker chỉ dừng task bị ảnh hưởng, việc độc lập tiếp tục trong phạm vi được phép | M0-01 | |

### review-checklist.md (RV) — Definition of Done áp dụng mọi PR
| ID | Mức | Nội dung tóm tắt | Backlog/Milestone hiện có | Ghi chú |
|---|---|---|---|---|
| RV-1 | MUST | Goal/task ID/acceptance/non-goals liên kết; không mở rộng scope trái phép | Tất cả milestone (DoD áp dụng mọi PR) | |
| RV-2 | MUST | Đúng crate/module, dependency graph hợp lệ, không trùng logic local/remote | M2 Engineering gate | |
| RV-3 | MUST | Typed invariant, error mapping, cancellation, bounded resource, retry | M2/M4 Engineering gate | |
| RV-4 | MUST | Authorization tại boundary; cách ly cross-vault/node; không leak secret/log; external effect reconciled | M3/M5 Engineering gate | |
| RV-5 | MUST | Ràng buộc DB/index/transaction/migration/rollback review khi liên quan | M2 Engineering gate | |
| RV-6 | MUST | Protocol compatibility, idempotency, replay, stale lease test khi liên quan | M5 Engineering gate | |
| RV-7 | MUST | UI token, responsive layout, accessibility, loading/error/offline khi liên quan | M3 Engineering gate | |
| RV-8 | MUST | Plugin contract, capability, version, uninstall behavior khi liên quan | M6 Engineering gate | |
| RV-9 | MUST | Unit/integration/negative test + CI gate pass; evidence POC thật cho capability claim | M1/M2 Engineering gate | |
| RV-10 | MUST | Performance đo ở hot path; không unbounded queue/cache/process; cleanup bảo vệ reference đang dùng | M7 Engineering gate | |
| RV-11 | MUST | Documentation/ADR/STATUS/changelog/evidence cập nhật; known limitation rõ ràng | M0-01 | |
| RV-12 | MUST | Reviewer check requirement coverage + regression; không bỏ qua critical issue | M8 Engineering gate | |

## Đề xuất backlog item mới

Đã đối chiếu các đề xuất với `ADR-0014` (rework theo F08/T07) và với quyết định PO ghi cuối `STATUS.md` (re-review 2, T09/F02). Hai đề xuất CI/architecture ban đầu (M2-10, M2-11) trùng phạm vi backlog item **M2-01 (Rust workspace)** nên không giữ làm ID ngang hàng mới — ghi lại thành **item con** của M2-01 (M2-01a, M2-01b). M1-07 tách phần pin toolchain (M1) khỏi phần lockfile/`cargo deny` CI (chuyển sang M2-01b). Theo quyết định PO, TC-T09-01 (SO-8) tách làm hai: phần chặn tự duyệt/tự leo quyền + audit append-only cho hành động phê duyệt/ủy quyền gắn **M4-03a** (item con M4-03 leader delegation, phải PASS trước khi bật delegation M4); phần chạy lại khi mở rộng sang Leader approve project changes/learning gắn **M7-07**. Tất cả các dòng dưới đây có trạng thái **đề xuất, chờ PO đưa vào backlog** — chưa được ghi vào `backlog.md`.

| ID đề xuất | Milestone | Quan hệ backlog | Acceptance | Lý do (các MUST liên quan) |
|---|---|---|---|---|
| M1-07 | M1 | Item ngang hàng mới (không trùng M1-01..06) | Rust/Rune toolchain version pinned trong `rust-toolchain.toml` (Rust) và manifest git rev (Rune); evidence POC ghi lệnh/kết quả thực tế cho lint/test/platform matrix. Không bao gồm `Cargo.lock` workspace hay `cargo deny` (xem M2-01b). | RC-1 — phần pin toolchain/MSRV + evidence POC, khớp Engineering gate M1 "Pin supported Rust/Rune/toolchain" nhưng chưa có backlog item. |
| M2-01a | M2 | Item con của M2-01 (Rust workspace) | `xtask check-architecture` tồn tại và chạy được trước khi workspace có crate thứ ba; sinh dependency allowlist từ `cargo metadata --format-version 1`, chạy trong CI, reject forbidden edge/cycle; mọi ngoại lệ ghi owner/rationale/ngày hết hạn trong file allowlist, tách rule được review khỏi dữ liệu quan sát từ `cargo metadata`. | AR-10, AR-11 (dependency allowlist + exception documentation) — đối chiếu ADR-0014: trùng phạm vi M2-01, không tách ID mới. |
| M2-01b | M2 | Item con của M2-01 (Rust workspace) | CI pipeline thiết lập đủ: `cargo fmt --all -- --check`, `cargo check --workspace --all-targets --locked`, `cargo clippy ... -D warnings`, `cargo test --workspace --locked` (+ `--doc`), `cargo deny` (license/advisory) với `Cargo.lock` workspace committed, job tách macOS native UI / Linux headless; dùng kết quả M2-01a cho architecture gate; gate fail chặn merge, flaky test được track không bị ẩn, evidence đủ command/commit/env/exit/report. | RC-1 (phần lockfile + `cargo deny`), RC-2, RC-3, RC-7, TC-6, TC-7, TC-12 — CI quality gate chưa có work package riêng trong backlog M2, dù Engineering gate M2 yêu cầu; gắn với M2-01 để CI và xtask có một mốc bàn giao rõ ownership. |
| M3-07 | M3 | Item ngang hàng mới, scope riêng với M1-01 (P01 chỉ kiểm năng lực IME của Rune) | Resource-key localization cho tiếng Việt/tiếng Nhật; test IME nhập tiếng Việt có dấu và tiếng Nhật (kanji/kana) trên các input chính (composer, settings); Unicode hiển thị đúng không vỡ font; tên kỹ thuật (ID, code) không bị dịch. | UI-8 (localize + test Unicode VN/JP + IME) — UI-1/M1-01 chỉ cover IME ở mức POC kỹ thuật của Rune (nhập liệu), không cover nội dung đa ngôn ngữ của Emza. |
| M4-03a | M4 | Item con của M4-03 (leader delegation); PASS bắt buộc trước khi bật delegation ở M4 | Bot không thể tự duyệt (self-approve)/tự leo quyền cho chính yêu cầu delegation của nó; audit log append-only ghi before/after state + actor cho mọi hành động phê duyệt/ủy quyền; test xác nhận không xoá/sửa được audit log của các hành động này. | SO-8 (phần anti-self-approval + audit append-only cho approval/delegation) — quyết định PO (STATUS.md, re-review T09/F02): gate phải có trước khi M4 bật delegation, không chờ tới M7. Khớp `threat-model.md` T09 phần chính. |
| M7-07 | M7 | Item ngang hàng mới, bổ sung coverage threat T09 khi mở rộng phạm vi | Chạy lại TC-T09-01 khi quyền approve/duyệt mở rộng sang Leader approve project changes và learning (M7); audit log append-only + chặn tự duyệt áp dụng cho các hành động phê duyệt mở rộng này, cùng cơ chế với M4-03a. | SO-8 (phần chạy lại/mở rộng sang Leader approve project changes/learning) — quyết định PO: M7-07 giữ phần chạy lại, không còn là nơi chốt gate anti-self-approval lần đầu (đã chuyển sang M4-03a). Khớp `threat-model.md` T09 phần chạy lại/mở rộng. |

## Tổng kết

Lệnh đếm (chạy từ root Emza, trên chính file này sau khi sửa):

```sh
FILE=docs/delivery/runs/M0/engineering-backlog-map.md
grep -cE '^\| [A-Z]{2,3}-[0-9]+ \| MUST \|' "$FILE"              # số dòng MUST trong bảng mapping
grep -cE '^\| [A-Z]{2,3}-[0-9]+ \| SHOULD \|' "$FILE"            # số dòng SHOULD trong bảng mapping
grep -cE '^\| [A-Z]{2,3}-[0-9]+ \|.*KHÔNG CÓ' "$FILE"            # số dòng mapping còn chưa gắn gate/ID nào
```

Kết quả (chạy lại sau khi sửa): `139` MUST, `1` SHOULD, `0` dòng mapping còn chưa gắn gate/ID nào. Mọi dòng từng ghi "KHÔNG CÓ — đề xuất mới" (AR-10, AR-11, RC-1, RC-2, RC-3, RC-7, TC-6, TC-7, TC-12, UI-8, SO-8) nay đã gắn vào một gate/backlog ID hiện có hoặc một ID đề xuất cụ thể trong cột "Backlog/Milestone hiện có" — pattern đếm neo theo đầu dòng bảng (`| <ID> |`) nên không tự khớp nhầm vào câu văn xuôi/ lệnh grep trong chính mục này.

- Tổng số mục MUST đã liệt kê: **139**
- Số mục SHOULD đã liệt kê: **1** (AR-8; các khuyến nghị "prefer/avoid" khác được gộp vào câu MUST đi kèm vì không tách được thành quy tắc độc lập có thể kiểm chứng riêng)
- Tổng cộng 140 dòng có nhãn mức (139 MUST + 1 SHOULD) — khớp số dòng thực tế trong bảng theo lệnh đếm trên.
- Số mục MUST đã có backlog item/milestone **hiện có sẵn trong backlog.md/milestones.md** (không cần đề xuất mới): **128**.
- Số mục MUST **gắn vào gate/ID hiện có nhưng trước đó dừng ở một chuẩn khác thay vì gate/ID cuối cùng** (nay đã resolve trực tiếp): AR-8 (SHOULD, không tính vào MUST) → M2 Engineering gate; PS-9/RL-5 → thêm M5-02; PE-5 → M2-02; UI-12 → M1/M2 Engineering gate; PC-8 → M7-06; GD-3 → DoD mọi milestone + M8 Engineering gate.
- **Số mục MUST ban đầu không có backlog item nào (11 dòng): AR-10, AR-11, RC-1, RC-2, RC-3, RC-7, TC-6, TC-7, TC-12, UI-8, SO-8.** Sau đối chiếu ADR-0014 và quyết định PO (re-review T09/F02), cả 11 mục này đã được gắn vào:
  - **M2-01a** (item con của M2-01): AR-10, AR-11 — xtask `check-architecture` + dependency allowlist, phải có trước crate thứ ba.
  - **M2-01b** (item con của M2-01): RC-1 (phần lockfile/`cargo deny`), RC-2, RC-3, RC-7, TC-6, TC-7, TC-12 — CI pipeline fmt/clippy/test/doc/deny.
  - **M1-07** (item ngang hàng mới): RC-1 (phần pin toolchain/MSRV + evidence POC).
  - **M3-07** (item ngang hàng mới): UI-8 — localization + IME content test.
  - **M4-03a** (item con của M4-03 leader delegation, PASS bắt buộc trước khi bật delegation M4): SO-8 — phần anti-self-approval + audit append-only cho hành động phê duyệt/ủy quyền.
  - **M7-07** (item ngang hàng mới, phần chạy lại/mở rộng sang Leader approve project changes và learning): SO-8 — phần chạy lại TC-T09-01 khi mở rộng phạm vi quyền.
- Tất cả 6 ID trên (M1-07, M2-01a, M2-01b, M3-07, M4-03a, M7-07) có trạng thái **đề xuất, chờ PO đưa vào backlog** — `backlog.md` gốc chưa được sửa theo đúng phạm vi M0-T06/F08.
- **Số mục MUST hiện còn hoàn toàn không gắn gate/ID nào kể cả đề xuất: 0.**

### Hạn chế cần lưu ý
Acceptance criteria trong `docs/delivery/backlog.md` hiện tại copy nguyên theo exit-gate của từng milestone (rất khái quát, ví dụ toàn bộ 9 item M2 dùng chung một câu acceptance). Vì vậy phần lớn mapping "có backlog item" ở bảng trên xác nhận mục MUST *thuộc phạm vi* milestone/work package nào, chứ chưa chứng minh milestone đó có test case cụ thể kiểm chứng đúng mục MUST ấy. Việc viết acceptance chi tiết hơn theo từng MUST nên thực hiện khi break-task cho từng milestone (M1 `break-task.md` trở đi), không thuộc phạm vi sửa backlog gốc của M0-T06 này. Mốc gate "bot không được tự duyệt leo quyền" (SO-8) đã chốt theo quyết định PO: M4-03a là gate chính (trước khi bật delegation M4), M7-07 là phần chạy lại khi mở rộng (Leader approve project changes/learning), khớp `threat-model.md` T09 do Security cập nhật song song — không còn "ứng viên" hay gate chưa xác định.
