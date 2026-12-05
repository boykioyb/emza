# emza-scheduler

Deterministic workforce scheduling contracts (M4). This crate owns task/worker state transitions, DAG readiness and local placement policy. It does not spawn providers, access SQLite, talk to transport, or let an LLM mutate state directly.
