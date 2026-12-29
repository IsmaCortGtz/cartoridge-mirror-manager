# Current Project State

Compact cold-start snapshot for session starts and handoffs. Update at the start and end of every session.

- **Last updated**: `2026-12-29`
- **Primary active plan**: [`0003-rn-extended-generic-rebrand.md`](../plans/0003-rn-extended-generic-rebrand.md) (`done`, `16/16` steps)
- **Secondary active plans**: None (completed: [`0001-mirror-manager-mvp.md`](../plans/0001-mirror-manager-mvp.md) `33/33`, [`0002-docker-and-docs.md`](../plans/0002-docker-and-docs.md) `14/14`)
- **Current phase**: `Plan 0003 complete (generic react-native-extended validation, JSON Schema, UI refresh, full rebrand, GitHub repo renamed to rn-extended-mirror-manager)`
- **In progress (`in_progress`)**: None
- **Blockers / open questions**: None (`Q-001`–`Q-006` resolved `2026-12-28`; see [`open_questions.md`](./open_questions.md))

## Recommended Next Actions

1. Once GitHub Actions finishes building `ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest`, set the new GHCR package visibility to **Public** under GitHub Packages settings (see `docs/docker.md`).
2. Update the VPS/Portainer stack image to `ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest` and ensure port `4433/tcp` is allowed in Oracle Cloud Security List + `ufw`.

## Verified Local Toolchain (`2026-12-28`)

- **OS**: Linux
- **Rust**: `rustc 1.101.0`, `cargo 1.101.0` | **Framework**: `laravel-rust 0.7.0` (`features = ["database-sqlite"]`)
- **Node**: `v24.21.0` | **npm**: `12.2.0` | **pnpm**: installed | **laravel CLI**: installed
- **Frontend**: `solid-js ^1.9.21`, `@solidjs/router ^1.0.3`, `vite-plugin-solid ^2.11.17`, `tailwindcss ^4.3.3`, `typescript ^5.9.3`, `vite-plus 1.8.0`
- **Database**: SQLite (WAL mode in `storage/app/database.sqlite`; `sqlite::memory:` in tests)
- **Session defaults**: `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `SESSION_HTTP_ONLY=true`, `SESSION_SAME_SITE=strict`
- **Latest checks**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (`39/39` passed), `npm run types:check`, `npm run check`, `npm run build` — all exit 0
