# Current Project State

Compact cold-start snapshot for session starts and handoffs. Update at the start and end of every session.

- **Last updated**: `2026-12-28`
- **Primary active plan**: [`0001-mirror-manager-mvp.md`](../plans/0001-mirror-manager-mvp.md) (`blocked`, `3/33` steps)
- **Secondary active plans**: None
- **Current phase**: `Phase 0 — Environment, Governance & Documentation Foundation` (`P0.1`–`P0.3` done, `P0.4` blocked)
- **In progress (`in_progress`)**: None
- **Blockers / open questions**: `Q-001`, `Q-002`, `Q-003`, `Q-004`, `Q-005`, `Q-006` (see [`open_questions.md`](./open_questions.md))

## Recommended Next Actions

1. Review and answer `Q-001`–`Q-006` in `agent_docs/memory/open_questions.md`.
2. Resolve `0001/P0.4` (apply license/tooling decisions if changed) and unblock Phase 1 (`P1.1` username-only `User` model & migration, `P1.2` mirror/extension/release/key/audit schema).

## Verified Local Toolchain (`2026-12-28`)

- **OS**: Linux
- **Rust**: `rustc 1.101.0`, `cargo 1.101.0` | **Framework**: `laravel-rust 0.7.0` (`features = ["database-sqlite"]`)
- **Node**: `v24.21.0` | **npm**: `12.2.0` | **pnpm**: installed | **laravel CLI**: installed
- **Frontend**: `solid-js ^1.9.21`, `@solidjs/router ^1.0.3`, `vite-plugin-solid ^2.11.17`, `tailwindcss ^4.3.3`, `typescript ^5.9.3`, `vite-plus 1.8.0`
- **Database**: SQLite (WAL mode in `storage/app/database.sqlite`; `sqlite::memory:` in tests)
- **Session defaults**: `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `SESSION_HTTP_ONLY=true`, `SESSION_SAME_SITE=strict`
- **Latest checks**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (`3/3` passed), `npm run types:check`, `npm run check`, `npm run build` — all exit 0
