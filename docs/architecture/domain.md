# Domain and persistence
| Entity | Identity / relation |
|---|---|
| Vault | tenant/data boundary |
| Project | vault_id, primary_leader_membership_id; **M2 chỉ có bản tối giản** (id, tên, giờ tạo, hoạt động cuối, ADR-0024); vault, leader, membership ở M3 |
| BotDefinition | resource id/version |
| TeamDefinition | resource refs |
| TeamInstance | project_id, definition/version, overrides |
| Membership | project_id, bot definition, role, optional team association |
| Group / Thread | project_id (NOT NULL từ M2, ADR-0024), parent group, fork origin; parent thread (≤ 2 cấp, ADR-0022; giao diện M2 không tạo thread con, ADR-0027) |
| BotInstance | thread_id + membership_id unique |
| Goal | project/thread, original request, versioned contract |
| Task | goal_id, DAG dependencies, assignee membership |
| Worker | task attempt, node, worktree, lease epoch |
| Session | worker, provider/account/model, native id |
| Run / Span / Event | session, correlation, sequence |
| ResourceVersion | package, hash, version, scope |
| Artifact / Checkpoint | immutable blob refs, owner, revision |
| Attachment | **M2** (ADR-0025): file attached to a message (a message is identified by its run); id `a-<32 hex>`, name (a name only), size, media type hint, SHA-256; the bytes are a blob under the hash, on no message until a run starts with it (`run_id` and `position` NULL together), expires after 24 h if never attached |
| WorkItem / Job | user action or durable scheduled job |

Primary Leader must reference active project membership; solo has one membership, zero teams. Team membership identity explicit when same definition appears twice. Leader handoff preserves goal/tasks/risks. Live definition references resolved to immutable run snapshot. Project overrides never mutate global definition. All IDs stable; timestamps UTC; optimistic version; foreign keys and scoped queries. Index project/thread/time, task status/dependency, events run/seq, FTS5 scoped search. Deletion tombstones and reference checks. Secrets stored by reference only. Schema migrations tested forward/rollback compatibility; exact SQL designed in M0/M2.
