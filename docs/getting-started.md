# Getting Started

This guide walks through setting up CartoRidge Mirror Manager locally for development or self-hosting.

## Prerequisites

- **Rust** (`>= 1.99`) and `cargo`
- **Node.js** (`>= 22.18` or `>= 24.11`) and `npm`
- **Laravel CLI** (`laravel`, optional—`cargo run -- <command>` works as a fallback)

No PostgreSQL, MySQL, Redis, or mail server is required.

## Installation

1. Copy the example environment file and generate an application key if needed:

   ```sh
   cp .env.example .env
   laravel key:generate
   ```

2. Install frontend dependencies:

   ```sh
   npm install
   ```

3. Run database migrations (creates `storage/app/database.sqlite` automatically in WAL mode):

   ```sh
   laravel migrate
   ```

## Key Environment Variables

| Variable | Default | Purpose |
| --- | --- | --- |
| `APP_NAME` | `CartoRidge Mirror Manager` | Display title and session cookie prefix |
| `APP_URL` | `http://localhost:8000` | Base URL; `https://` enables `Secure` cookies automatically |
| `DB_CONNECTION` | `sqlite` | Default database connection |
| `DATABASE_URL` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000` | SQLite database path and pragma tuning |
| `SESSION_DRIVER` | `database` | Server-side sessions stored in SQLite for immediate revocation |
| `SESSION_ENCRYPT` | `true` | Encrypts session payloads inside SQLite |
| `SESSION_HTTP_ONLY` | `true` | Prevents JavaScript access to session cookies |
| `SESSION_SAME_SITE` | `strict` | Blocks cross-site cookie transmission |
| `SESSION_SECURE_COOKIE` | *(auto from `APP_URL`)* | Set `true` explicitly in production behind HTTPS |
| `FILESYSTEM_DISK` | `local` | Root Laravel Storage disk (`storage/app/private`) |

## Development & Verification

```sh
# Start backend, queue worker, and Vite dev server
npm run dev

# Backend quality checks
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Frontend quality checks
npm run types:check
npm run check
npm run build
```

> [!NOTE]
> Feature routes for authentication, extension administration, `/mirror`, and `/docs` are planned in Phases 1–6. See `agent_docs/plans/0001-mirror-manager-mvp.md` for live status.
