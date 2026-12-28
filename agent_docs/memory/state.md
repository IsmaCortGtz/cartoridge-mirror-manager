# Current Project State

Compact cold-start snapshot for session starts and handoffs. Update at the start and end of every session.

- **Last updated**: `2026-12-28`
- **Primary active plan**: [`0001-mirror-manager-mvp.md`](../plans/0001-mirror-manager-mvp.md) (`in_progress`, `17/33` steps)
- **Secondary active plans**: None
- **Current phase**: `Phase 3 complete — Ready for Phase 4 (CartoRidge Mirror Serving Routes)`
- **In progress (`in_progress`)**: None
- **Blockers / open questions**: None (`Q-001`–`Q-006` resolved `2026-12-28`; see [`open_questions.md`](./open_questions.md))

## Recommended Next Actions

1. Begin Phase 4 with `0001/P4.1` (stateless `/mirror/repository.json` and `/mirror/{slug}/repository.json` routes with per-mirror access control).

## Verified Local Toolchain (`2026-12-28`)

- **OS**: Linux
- **Rust**: `rustc 1.101.0`, `cargo 1.101.0` | **Framework**: `laravel-rust 0.7.0` (`features = ["database-sqlite"]`)
- **Node**: `v24.21.0` | **npm**: `12.2.0` | **pnpm**: installed | **laravel CLI**: installed
- **Frontend**: `solid-js ^1.9.21`, `@solidjs/router ^1.0.3`, `vite-plugin-solid ^2.11.17`, `tailwindcss ^4.3.3`, `typescript ^5.9.3`, `vite-plus 1.8.0`
- **Database**: SQLite (WAL mode in `storage/app/database.sqlite`; `sqlite::memory:` in tests)
- **Session defaults**: `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `SESSION_HTTP_ONLY=true`, `SESSION_SAME_SITE=strict`
- **Latest checks**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (`32/32` passed), `npm run types:check`, `npm run check`, `npm run build` — all exit 0
