# Architectural Decision Records (ADRs)

Global repository decisions. Do not contradict an `Accepted` ADR without explicit user approval. Plan-specific decisions live inside each plan file under `agent_docs/plans/`.

---

## ADR-001: English-only repository content
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: All source code, comments, documentation (`docs/`, `agent_docs/`, `README.md`), plans, ADRs, and Git commit messages are written exclusively in English.
- **Reason**: Keeps tooling, searches, multi-agent handoffs, and commit history uniform and consistent with `../CartoRidge`.
- **Consequences**: User-facing conversations may happen in the user's preferred language, while repository artifacts remain strictly in English.

## ADR-002: SolidJS v1 LTS + TypeScript SPA with Laravel `stateful_api()`
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Build the frontend with **SolidJS `1.9.x` (v1 LTS)**, **`@solidjs/router` `1.0.x`**, **TypeScript**, **Tailwind CSS v4**, and **Vite Plus**, mounted inside Laravel's MiniJinja root view (`resources/views/app.html`) and authenticated via `middleware.stateful_api()`. Avoid `solid-js@2.x` (`vite-plugin-solid@3` is pre-release) and `inertia-adapter-solid` (community beta).
- **Reason**: Guarantees production-stable tooling on Vite 8 (`vite-plus`) with zero experimental adapter risk while preserving Laravel's encrypted cookie session and CSRF protections.
- **Consequences**: React/Inertia packages and SSR scripts were removed; SPA routes communicate with `/api/*` using `credentials: 'same-origin'` and `X-XSRF-TOKEN`.

## ADR-003: Self-hosted SQLite (WAL) and Laravel Storage
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Use **SQLite** (`journal_mode=wal`, `synchronous=normal`, `busy_timeout=5000`) for all relational data, sessions, cache, and queues, and **Laravel Storage** for extension archives and extracted assets. Tests use isolated `sqlite::memory:`.
- **Reason**: Eliminates external database/broker dependencies (Postgres/Redis/SQS) so instances stay truly self-hosted and easy to back up.
- **Consequences**: Removed `database-postgres`, `redis`, and `sqs` Cargo features and CI Postgres service container.

## ADR-004: Username-only authentication with mandatory Google Authenticator TOTP 2FA
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Authenticate users strictly with `username` (`#[auth(username)]`) and `password`, plus mandatory TOTP 2FA (Google Authenticator compatible) via Laravel's `TwoFactor<User>` and recovery codes. No email or phone fields, notifications, or 2FA channels are permitted.
- **Reason**: Matches explicit self-hosted security requirements and eliminates SMTP/SMS dependencies.
- **Consequences**: Phase 1 removes `email`/`email_verified_at` from `users`; Phase 2 enforces `RequireTwoFactorEnrolled` middleware across all admin routes.

## ADR-005: Strict cookie and session security policy
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Enforce `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `SESSION_HTTP_ONLY=true`, `SESSION_SAME_SITE=strict`, cookie encryption (`EncryptCookies`), CSRF verification (`PreventRequestForgery`), and `Secure` cookies over HTTPS (`APP_URL=https://...` or `SESSION_SECURE_COOKIE=true`).
- **Reason**: Protects operator sessions against XSS, CSRF, session fixation, and stale-cookie replay after logout or revocation.
- **Consequences**: Server-side session revocation takes effect immediately; SolidJS never stores credentials in `localStorage` or `sessionStorage`.

## ADR-006: Strict `react-native-extended` Repository Index v1 wire compatibility
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Mirror endpoints under `/mirror/...` emit strictly schema-compliant `RepositoryIndex` v1 JSON (exact allowed key sets, zero extra properties) and `CartoRidgeRepoPreview` v1.0 metadata, with exact `Content-Length` and SHA-256 verification headers on `.zip` streams.
- **Reason**: `../CartoRidge` validates repository indexes with strict allowlists and exact byte/hash ceilings.
- **Consequences**: Phase 4 requires automated contract tests against `validateRepositoryIndex` and the CartoRidge JSON schema.

## ADR-007: Single-source-of-truth human docs rendered at `/docs`
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Store all human-readable documentation in `docs/*.md` and render those exact files live in-app at `/docs` and `/docs/{slug}` using a strict slug allowlist and safe Markdown rendering.
- **Reason**: Prevents documentation drift between repository guides and the self-hosted web portal.
- **Consequences**: Phase 5 builds a loader over `docs/*.md` with optional `Accept: text/markdown` negotiation and zero path traversal.

## ADR-008: HumanLayer-aligned `AGENTS.md` and multi-plan governance
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Keep root `AGENTS.md` concise (< 60 lines) with conditional `<important if="...">` cues, pointing to `agent_docs/` for specs, multi-plan files (each carrying its own memory, decisions, blockers, and verifications), global ADRs, open questions, worklog, and commit audit log.
- **Reason**: Maximizes instruction adherence across agent sessions while maintaining full traceability across multiple plans.
- **Consequences**: Every session follows Cold-Start -> Execute -> Verify -> Audit -> Handoff (`agent_docs/planning_protocol.md`).

## ADR-009: GNU GPL v3.0 licensing (`GPL-3.0-only`)
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: License CartoRidge Mirror Manager under **`GPL-3.0-only`** matching `../CartoRidge`.
- **Reason**: Keeps licensing consistent across the CartoRidge ecosystem (`Q-001`).
- **Consequences**: Replaced starter MIT `LICENSE.md` with verbatim GPL-3.0 `LICENSE` and set `GPL-3.0-only` in `Cargo.toml` and `package.json`.

## ADR-010: Configurable multi-mirror topology and per-mirror access control
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Support multiple configurable mirrors/channels (`/mirror/{slug}/repository.json`) with a configurable default mirror served at `/mirror/repository.json`. Each mirror configures its own access mode (public read-only by default, or private requiring a hashed read token). Keep mirror and app settings broadly configurable using sensible defaults and clean, uncluttered UI/UX.
- **Reason**: Confirmed in `Q-002` and `Q-003`.
- **Consequences**: Phase 1 adds `mirrors` with `slug`, `is_default`, `access_mode`, and hashed token fields; Phase 4 routes both default and slugged mirror endpoints.

## ADR-011: CLI admin bootstrap, zero public signup, and role separation
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Bootstrap the initial administrator via CLI (`laravel admin:create`), disallow public registration routes, support `admin` and `maintainer` roles, require password change on admin-created accounts, and enforce mandatory Google Authenticator TOTP 2FA enrollment on first login.
- **Reason**: Confirmed in `Q-004`.
- **Consequences**: Phase 1 adds `role`, `must_change_password`, and `disabled_at` on `users`; Phase 2 builds `laravel admin:create` and enforces `RequireTwoFactorEnrolled`.

## ADR-012: Dual Ed25519 verification and encrypted server-side signing
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Support both verifying pre-signed `.zip` archives (`manifest.sig`) and optional server-side Ed25519 signing. When creating/uploading a new package with server-side signing enabled, securely generate an Ed25519 keypair, store the private key encrypted at rest using Laravel's `APP_KEY` (`Encrypted<T>`), never serialize private keys in API responses, and publish the public key in `repository.json` `publicKeys`.
- **Reason**: Confirmed in `Q-005`.
- **Consequences**: `signing_keys` includes a nullable encrypted private key column (`encrypted_private_key`) alongside public key metadata and fingerprint; rotation/backup docs must emphasize protecting `APP_KEY`.

## ADR-013: Public `/docs` portal and `npm` + `vite-plus` toolchain
- **Date**: `2026-12-28`
- **Plan**: `0001`
- **Status**: `Accepted`
- **Decision**: Serve `/docs` and `/docs/{slug}` publicly without authentication (matching the open-source repository), and keep `npm` + `vite-plus` as the frontend package manager and checker.
- **Reason**: Confirmed in `Q-006`.
- **Consequences**: Phase 5 mounts `/docs` outside auth middleware with strict slug allowlisting; CI and scripts continue using `npm`.
