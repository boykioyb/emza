# Repository layout
## Target tree (created milestone by milestone, no bulk scaffolding)
```text
emza/
├── Cargo.toml                 # workspace, shared dependencies/lints
├── Cargo.lock                 # committed for the application workspace
├── rust-toolchain.toml         # pin sau POC
├── rustfmt.toml
├── clippy.toml
├── deny.toml
├── .cargo/config.toml          # portable aliases, no secrets
├── .editorconfig
├── .gitignore
├── .github/workflows/          # check, test, security, release
├── README.md
├── CLAUDE.md
├── AGENTS.md
├── STATUS.md
├── apps/
│   ├── desktop/src/            # Rune composition root, shell, navigation
│   ├── server/src/             # control plane composition root
│   ├── node/src/               # execution node composition root
│   ├── cli/src/                # admin commands
│   └── supervisor/src/         # lifecycle/update/rollback
├── crates/
│   ├── domain/src/             # pure entities, value objects, invariants
│   ├── application/src/        # use cases, ports, authorization orchestration
│   ├── protocol/              # DTO, proto, versioned wire contracts
│   ├── transport/             # local IPC, remote RPC adapters
│   ├── runtime/               # provider sessions, workers, process execution
│   ├── scheduler/             # durable jobs, DAG, placement
│   ├── cluster/               # node registry, leases, heartbeat
│   ├── governance/            # goals, adaptive execution, quota, quality gates
│   ├── vault/                 # scoped knowledge, memory, artifacts
│   ├── storage/               # SQLx repositories, blobs, migrations
│   │   ├── migrations/sqlite/
│   │   └── migrations/postgres/
│   ├── security/              # policy, credentials, sandbox ports
│   ├── settings/              # schema, resolver, validation
│   ├── plugin-host/           # package lifecycle, capabilities, isolation
│   ├── learning/              # proposals, evaluation, versions
│   ├── maintenance/           # GC, health, recovery, retention
│   ├── workbench/             # file/editor/PTY/layout service abstractions
│   ├── design-system/         # Rune tokens and reusable components
│   └── telemetry/             # tracing, metrics, redaction adapters
├── packages/
│   ├── providers/{claude-code,codex}/
│   ├── integrations/
│   ├── infrastructure/
│   └── resources/             # optional skill/bot/team/workflow bundles
├── sdk/                       # public extension contract, examples
├── deploy/{macos,linux,docker}/
├── scripts/                   # thin wrappers, no business logic
├── xtask/                     # Rust automation/check architecture/package
├── tests/                     # cross-crate harness (workspace member if needed)
│   ├── fixtures/
│   ├── contract/
│   ├── e2e/
│   ├── security/
│   └── recovery/
├── docs/{product,architecture,engineering,ui,adr,poc,delivery}/
└── assets/                    # licensed icons/images, no runtime data
```
## Feature-oriented modules
Domain groups project, goal, task, bot, thread, account, vault by capability; no giant models.rs. Example:
```text
crates/domain/src/goal/{mod.rs,entity.rs,id.rs,acceptance.rs,error.rs}
crates/application/src/goal/{mod.rs,create.rs,complete.rs,ports.rs}
crates/storage/src/goal/{mod.rs,repository.rs,row.rs}
crates/protocol/src/goal/{mod.rs,dto.rs}
apps/desktop/src/features/goal/{mod.rs,view.rs,state.rs,actions.rs}
```
Small feature can start in one file. Split when responsibilities diverge, not arbitrary line count. Prefer private modules and explicit re-exports. Each crate README documents purpose, public API, allowed dependencies, invariants and tests. `main.rs` wires dependencies, no business logic. Crate package names `emza-*`, Rust imports `emza_*`. Avoid `common`, `utils`, `helpers` dumping grounds; name by responsibility.
## Runtime data (outside repository)
Resolve platform application data/config/cache/log directories; macOS Application Support and Caches, Linux XDG. Separate vault IDs, node IDs and account IDs. Workspace root configurable. Example logical layout `data/vaults/<id>/`, `data/checkpoints/`, `data/blobs/`, `workspaces/<project>/<task>/`, `cache/<owner>/`, `logs/`, `config/`. Credentials OS secret store, never plain config. No absolute developer paths. Stable and Dev use separate directories, IPC endpoints and credentials. Do not commit target, local DB/WAL, logs, worktrees, tokens or user data.
