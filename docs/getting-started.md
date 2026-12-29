# Getting Started

This guide walks through setting up RN-Extended Mirror Manager from source for development or bare-metal self-hosting. If you prefer containers, jump straight to [Docker & Compose](./docker.md).

## Prerequisites

- **Rust** (`>= 1.99`) and `cargo`
- **Node.js** (`>= 22.18` or `>= 24.11`) and `npm`
- **Laravel CLI** (`laravel`, optional—`cargo run -- <command>` works as a direct equivalent)

No PostgreSQL, MySQL, Redis, or mail server is required.

## Step-by-Step Local Setup

1. **Copy the example environment file and generate `APP_KEY`:**

   ```sh
   cp .env.example .env
   laravel key:generate
   ```

2. **Install frontend dependencies:**

   ```sh
   npm install
   ```

3. **Run SQLite migrations:**

   This creates `storage/app/database.sqlite` automatically in WAL mode:

   ```sh
   laravel migrate
   ```

4. **Bootstrap your first administrator account:**

   There is no public signup route—create the initial admin from the CLI:

   ```sh
   laravel admin:create
   ```

5. **Start the development stack:**

   ```sh
   npm run dev
   ```

   This launches the Rust backend (`http://localhost:8000`), queue worker, and Vite dev server.

6. **Sign in and enroll TOTP 2FA:**

   Open `http://localhost:8000` in your browser, sign in with the admin username and password you just created, and scan the QR code with Google Authenticator (or any RFC 6238 app such as Aegis, FreeOTP, or 1Password).

## Environment Variable Reference

| Variable | Default | Purpose |
| --- | --- | --- |
| `APP_NAME` | `RN-Extended Mirror Manager` | Display title and session cookie prefix |
| `APP_ENV` | `local` | Set to `production` when self-hosting |
| `APP_KEY` | *(generated)* | Encryption key (`base64:...`) for sessions, 2FA secrets, and server-managed Ed25519 keys |
| `APP_DEBUG` | `true` | Always set `false` in production |
| `APP_URL` | `http://localhost:8000` | Base URL including custom port if any; `https://` enables `Secure` cookies automatically |
| `LOG_CHANNEL` | `stderr` | Log output target |
| `LOG_LEVEL` | `info` | `debug`, `info`, `warn`, or `error` |
| `DB_CONNECTION` | `sqlite` | Default database driver |
| `DATABASE_URL` | `sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000` | SQLite file path and pragma tuning |
| `SESSION_DRIVER` | `database` | Server-side sessions stored in SQLite for immediate revocation |
| `SESSION_LIFETIME` | `120` | Session lifetime in minutes |
| `SESSION_ENCRYPT` | `true` | Encrypts session payloads inside SQLite with `APP_KEY` |
| `SESSION_HTTP_ONLY` | `true` | Prevents JavaScript access to session cookies |
| `SESSION_SAME_SITE` | `strict` | Blocks cross-site cookie transmission |
| `SESSION_SECURE_COOKIE` | *(auto from `APP_URL`)* | Set `true` explicitly in production behind HTTPS |
| `CACHE_STORE` | `database` | SQLite-backed cache for mirror index caching |
| `QUEUE_CONNECTION` | `database` | SQLite-backed job queue |
| `BCRYPT_ROUNDS` | `12` | Password hashing cost factor |
| `FILESYSTEM_DISK` | `local` | Root Laravel Storage disk |
| `MIRROR_STORAGE_ROOT` | `storage/app/mirror` | Directory for `.zip` archives and extracted cover/icon assets |

## Verification Commands

Run these checks before submitting changes or cutting a release:

```sh
# Backend checks
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Frontend checks
npm run types:check
npm run check
npm run build
```

## Troubleshooting

- **Missing `APP_KEY`**: Sessions and encrypted 2FA secrets fail to decrypt. Run `laravel key:generate` once and back up the value.
- **Port `8000` already in use**: Start the server on a custom port with `cargo run -- serve --host 127.0.0.1 --port 9000` and update `APP_URL=http://127.0.0.1:9000`.
- **Login redirects back to login on HTTP**: If `APP_URL` starts with `https://` or `SESSION_SECURE_COOKIE=true`, browsers will drop cookies over plain `http://`. Match `SESSION_SECURE_COOKIE` to your actual scheme.
