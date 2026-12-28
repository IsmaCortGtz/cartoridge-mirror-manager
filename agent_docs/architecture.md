# Architecture

## System Overview

CartoRidge Mirror Manager is a single self-hosted Laravel for Rust (`0.7`) binary serving three distinct surfaces backed by **SQLite** (WAL mode) and **Laravel Storage**.

```mermaid
flowchart TD
    Mobile["CartoRidge App (../CartoRidge)"]
    Browser["Operator Browser"]
    MirrorRoutes["Stateless Mirror Routes (/mirror/...)"]
    WebRoutes["Web Routes (/ , /docs , /docs/{slug})"]
    SpaApi["Stateful Cookie API (/api/auth/* , /api/admin/*)"]
    SPA["SolidJS + TypeScript SPA"]
    DocsSvc["Markdown Docs Loader (docs/*.md)"]
    SQLite["SQLite (storage/app/database.sqlite, WAL)"]
    Storage["Laravel Storage (local / mirror disk)"]

    Mobile --> MirrorRoutes
    Browser --> WebRoutes
    WebRoutes --> SPA
    SPA --> SpaApi
    WebRoutes --> DocsSvc
    MirrorRoutes --> SQLite
    MirrorRoutes --> Storage
    SpaApi --> SQLite
    SpaApi --> Storage
```

## Route Groups (`src/app.rs`)

- **`web` (`src/routes/web.rs`)**: Serves the SolidJS SPA root view (`resources/views/app.html`), `/csrf-cookie`, and (in Phase 5) `/docs` and `/docs/{slug}` with encrypted cookies, sessions, and CSRF protection.
- **`api` (`src/routes/api.rs`)**: Runs with `middleware.stateful_api()` so the SolidJS SPA authenticates with strict `HttpOnly`, `SameSite=Strict`, encrypted session cookies and `X-XSRF-TOKEN`.
- **Stateless mirror routes (planned `src/routes/mirror.rs`)**: Registered via `routing.routes(...)` without session or CSRF overhead so CartoRidge mobile clients can fetch `repository.json`, stream `.zip` archives, and load cover/icon images efficiently.

## Persistence Layer

### SQLite (`storage/app/database.sqlite`)
Configured in `src/config/database.rs` with `mode=rwc`, `journal_mode=wal`, `synchronous=normal`, and `busy_timeout=5000`. Tests run in isolated in-memory SQLite (`sqlite::memory:` in `src/testing.rs`).

Planned domain tables (Phases 1–3):
- Framework tables: `sessions`, `cache`, `cache_locks`, `jobs`, `failed_jobs`
- `users`: username-only auth (`username`, `display_name`, `role`, `password`, `remember_token`, `two_factor`, `must_change_password`, `disabled_at`, timestamps) — **zero email or phone columns**
- `mirrors`: repository metadata (`id`, `slug`, `name`, `description`, `public_url`, `is_default`, `access_mode`, optional hashed read token, timestamps)
- `extensions`: extension catalog entry (`id`, `mirror_id`, `extension_id`, `name`, `author`, `description`, `license`, `keywords_json`, `cover_path`, `icon_path`, `metadata_json`, timestamps)
- `extension_releases`: versioned `.zip` releases (`id`, `extension_id`, `version`, `archive_path`, `sha256`, `size`, `required_library_version`, `required_app_version`, `platforms_json`, `permissions_json`, `signed`, `signer_fingerprint`, `changelog`, `deprecated`, `published_at`, timestamps)
- `signing_keys`: Ed25519 keys (`id`, `mirror_id`, `extension_id` nullable, `label`, `public_key`, `encrypted_private_key` nullable encrypted at rest with `APP_KEY`, `fingerprint`, `enabled`, timestamps)
- `audit_events`: immutable admin/security event trail (`id`, `actor_user_id`, `action`, `target_type`, `target_id`, `metadata_json`, `ip_address`, `created_at`)

### Laravel Storage
- Uses `laravel::storage` disks configured in `src/config/filesystems.rs` (default `local` at `storage/app/private`, plus planned dedicated `mirror` disk).
- Stores uploaded `.zip` archives and extracted cover/icon assets under deterministic, traversal-safe relative paths.
- Never accepts client-supplied filesystem paths; serves files only through authorized admin handlers or validated mirror routes.

## Backend Conventions
- Keep resource handlers lean under `src/http/handlers/` with standard CRUD actions (`index`, `create`, `store`, `show`, `edit`, `update`, `destroy`).
- Extract non-CRUD verbs into focused sub-resource modules (e.g., `published_releases`, `deprecated_releases`, `two_factor_confirmations`).
- Keep models, enums, authorization policies (`#[policy]`), and factories in the same file under `src/models/`.
- Put multi-step domain logic (zip inspection, audit recording, docs parsing) in plain async functions under `src/actions/`.
