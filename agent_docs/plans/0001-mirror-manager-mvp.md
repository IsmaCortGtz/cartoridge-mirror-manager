# Plan 0001 — CartoRidge Mirror Manager MVP

- **ID**: `0001`
- **Status**: `in_progress` (Phase 6 complete; ready to begin Phase 7)
- **Progress**: `29/33 steps`
- **Last updated**: `2026-12-28`
- **Related ADRs**: `ADR-001`–`ADR-013`
- **Open questions / blockers**: None (`Q-001`–`Q-006` resolved `2026-12-28`)

## Objective

Build a self-hosted Laravel for Rust (`0.7`) extension mirror and admin console for CartoRidge (`../CartoRidge`) backed solely by SQLite and Laravel Storage, featuring username-only auth with mandatory Google Authenticator (TOTP) 2FA, strict encrypted cookies, a SolidJS + TypeScript UI, CartoRidge-compatible `/mirror` endpoints, and live human-readable documentation served at `/docs`.

## Plan Memory

- **Key context & assumptions**:
  - Client app lives in `../CartoRidge` and consumes `react-native-extended` Repository Index v1 (`schemaVersion: 1`) with `CartoRidgeRepoPreview` v1.0 metadata.
  - `validateRepositoryIndex` rejects any unknown JSON property at root, `repository`, `extensionEntry`, or `releaseEntry` levels.
  - Local environment has `rustc 1.101.0`, `cargo 1.101.0`, `node v24.21.0`, `npm 12.2.0`, `pnpm`, `bun`, and `laravel` CLI installed.
  - `laravel-rust` `0.7` uses `database-sqlite`, `rusqlite` `0.43`, and `libsqlite3-sys` `0.40`.
- **Constraints**:
  - Zero email and zero phone fields, delivery channels, or recovery flows anywhere in the app.
  - All repository content (code, comments, docs, plans, ADRs, README, commits) MUST be in English.
  - Never expose uploaded archives via unvalidated filesystem paths; always route through Laravel Storage and validated slugs.
- **Current handoff note**: Phase 6 (`P6.1`–`P6.5`) is complete (`29/33` steps). The SolidJS + TypeScript Admin UI is live with CSRF-aware cookie sessions, auth/2FA onboarding guards, password confirmation modal, dashboard, multi-mirror/release/key management, user management, and searchable audit log backed by `/api/admin/dashboard` and `/api/admin/audit-events`. Ready to begin Phase 7 (`P7.1`–`P7.4` security hardening, E2E QA, and self-hosting polish).

## Plan Decisions

| ID | Date | Status | Decision | Rationale |
| --- | --- | --- | --- | --- |
| `PD-0001-01` | `2026-12-28` | `Accepted` | Use `RootApp.tsx` (not `App.tsx`) alongside entry `app.tsx` | Avoids TypeScript `TS1149` case-collision error with `resources/js/app.tsx` |
| `PD-0001-02` | `2026-12-28` | `Accepted` | Remove unused Inertia SSR scripts from `package.json` | App renders a SolidJS SPA root view via MiniJinja without Node SSR |

## Blockers & Pending Authorizations

| Ref | Type | Blocks | Status | Summary |
| --- | --- | --- | --- | --- |
| `Q-001` | `authorization` | `0001/P0.4` | `resolved` | `GPL-3.0-only` matching CartoRidge (`ADR-009`) |
| `Q-002` | `decision` | `0001/P1.2`, `0001/P4.1` | `resolved` | Configurable multi-mirror / channels + default mirror (`ADR-010`) |
| `Q-003` | `decision` | `0001/P1.2`, `0001/P4.1` | `resolved` | Configurable per-mirror access control: public or hashed token (`ADR-010`) |
| `Q-004` | `authorization` | `0001/P1.1`, `0001/P2.1` | `resolved` | CLI bootstrap `laravel admin:create`, zero signup, `admin`/`maintainer` (`ADR-011`) |
| `Q-005` | `decision` | `0001/P3.1` | `resolved` | Pre-signed verification + optional server-side Ed25519 keygen/signing (`ADR-012`) |
| `Q-006` | `decision` | `0001/P0.4`, `0001/P5.1` | `resolved` | Public `/docs`, keep `npm` + `vite-plus` (`ADR-013`) |

## Pending Verifications

- [x] Confirm `Q-001`–`Q-006` responses from user and unblock `P0.4`, `P1.1`, `P1.2`, `P2.1`, `P3.1`, `P4.1`, `P5.1`.
- [ ] Verify end-to-end download compatibility against a real `../CartoRidge` client or `react-native-extended`'s `validateRepositoryIndex` in Phase 4.
- [ ] Verify HTTPS cookie attributes (`Secure; HttpOnly; SameSite=Strict`) behind a reverse proxy in Phase 7.

## Status Legend

`[ ]` `pending` · `[~]` `in_progress` · `[x]` `done` · `[!]` `blocked` · `[?]` `awaiting_verification` · `[-]` `skipped`

---

## Phase 0 — Environment, Governance & Documentation Foundation (4 steps)

- [x] `P0.1`: Initialize Git repository, switch backend from Postgres/Redis/SQS to SQLite (WAL mode + in-memory test DB), enforce strict session cookie defaults, and update CI workflow.
  - **Verification criteria**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` exit 0.
- [x] `P0.2`: Switch frontend toolchain from React/Inertia to SolidJS v1 LTS + `@solidjs/router` + TypeScript + Tailwind CSS v4 + Vite Plus, wire MiniJinja root view with `stateful_api()`, and add baseline shell tests.
  - **Verification criteria**: `npm run types:check`, `npm run check`, `npm run build`, and `cargo test` exit 0.
- [x] `P0.3`: Create HumanLayer-aligned `AGENTS.md` (< 60 lines), `agent_docs/` core specs, multi-plan/memory/audit system, human-readable `docs/`, project logo (`assets/logo.svg`), and concise `README.md`.
  - **Verification criteria**: `wc -l AGENTS.md` < 60, all referenced paths exist, progress counts stay synchronized, and Git history uses atomic Conventional Commits.
- [x] `P0.4`: Resolve open architectural decisions & user authorizations (`Q-001`–`Q-006`) and apply confirmed choices (`GPL-3.0-only`, multi-mirror, configurable access, CLI bootstrap, dual Ed25519 signing, public `/docs`, `npm` + `vite-plus`).
  - **Verification criteria**: `Q-001`–`Q-006` moved to Resolved in `open_questions.md`; `ADR-009`–`ADR-013` recorded; `LICENSE` switched to `GPL-3.0-only`.

---

## Phase 1 — Database Schema, Models & Storage Disks (4 steps)

- [x] `P1.1`: Replace starter `users` migration & `User` model for username-only auth (`#[auth(username)]`, `role`, `two_factor`, `must_change_password`, `disabled_at`, zero email/phone columns) with `UserPolicy` and `UserFactory`.
  - **Verification criteria**: `cargo test` verifies migration, username auth lookup, `#[serde(skip)]` secret fields, and policy checks.
- [x] `P1.2`: Create migrations & models (`Mirror`, `Extension`, `ExtensionRelease`, `SigningKey`, `AuditEvent`) with SQLite indexes, foreign keys, policies, and factories (including `is_default`, `access_mode`, hashed read token on `mirrors`, and nullable `encrypted_private_key` on `signing_keys`).
  - **Verification criteria**: Migrations run cleanly on fresh SQLite and in-memory test DB; model tests pass.
- [x] `P1.3`: Configure dedicated Laravel Storage `mirror` disk in `src/config/filesystems.rs` for `.zip` archives and extracted icons/covers with traversal-safe path helpers.
  - **Verification criteria**: Storage tests confirm writes/reads stay confined to the configured disk and reject `..` / absolute paths.
- [x] `P1.4`: Implement `AuditEvent` recording action (`src/actions/audit.rs`) for security, user, key, mirror, and release mutations.
  - **Verification criteria**: Feature/unit tests verify persisted audit records capture actor, action, target, IP, and timestamp.

---

## Phase 2 — Strict Cookie Auth, Mandatory Google Authenticator 2FA & User Management (5 steps)

- [x] `P2.1`: Implement `laravel admin:create` CLI command to bootstrap the initial super-admin account (username + hashed password, zero email/phone) and confirm zero public signup routes.
  - **Verification criteria**: Command test creates an admin user, rejects duplicate usernames, and route list shows no public registration route.
- [x] `P2.2`: Implement cookie-authenticated login (`POST /api/auth/login`), logout (`POST /api/auth/logout`), current-session (`GET /api/auth/me`), CSRF cookie endpoint (`GET /csrf-cookie`), and password confirmation (`POST /api/auth/confirm-password`) with strict cookies and throttling.
  - **Verification criteria**: Feature tests verify login, session regeneration, logout invalidation, `SameSite=Strict`, `HttpOnly`, and 5/min throttling.
- [x] `P2.3`: Implement mandatory Google Authenticator TOTP 2FA lifecycle (challenge, setup QR SVG + manual secret, confirmation + 8 recovery codes, regeneration) and `RequireTwoFactorEnrolled` middleware blocking `/api/admin/*` until enrolled.
  - **Verification criteria**: Feature tests verify un-enrolled users get blocked from admin routes, enrolled users must pass TOTP challenge, and recovery codes burn once.
- [x] `P2.4`: Implement admin User Management API (`/api/admin/users` CRUD, disable/enable, password reset, admin-forced 2FA reset guarded by `RequirePassword`, self-lockout protection, audit events).
  - **Verification criteria**: Feature tests confirm RBAC (`403` for non-admin), self-disable/delete guard, and forced 2FA reset audit trail.
- [x] `P2.5`: Add strict security response headers middleware (`Content-Security-Policy`, `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`) and strict-cookie/2FA regression tests.
  - **Verification criteria**: Feature tests assert every security header on web and API responses.

---

## Phase 3 — Extension Package Ingestion, Validation & Release Lifecycle (4 steps)

- [x] `P3.1`: Implement Rust `.zip` streaming package inspector (`src/actions/packages/`) & optional server-side Ed25519 signing: anti-zip-bomb limits, path-traversal/symlink rejection, `manifest.json` (`react-native-extended` v1) + `metadata.cartoridge` v1.0 validation, SHA-256 verification, `manifest.sig` Ed25519 verification, and secure keypair generation/encryption at rest (`APP_KEY`) when signing new/unsigned packages.
  - **Verification criteria**: Unit tests pass valid fixtures and reject zip-slip, bombs, bad hashes, bad manifests, and forged signatures.
- [x] `P3.2`: Implement Extension & Release storage pipeline: atomic write to Laravel Storage, cover/icon extraction, SemVer ordering, duplicate version rejection, and rollback cleanup on failed ingest.
  - **Verification criteria**: Tests confirm failed uploads leave zero orphan files or partial DB rows.
- [x] `P3.3`: Implement Admin Mirror, Extension, Release, and Signing Key APIs (`/api/admin/mirrors`, `/api/admin/extensions`, `/api/admin/extensions/{extension}/releases`, `/api/admin/signing-keys`) with deprecation toggles and storage garbage collection.
  - **Verification criteria**: Feature tests cover CRUD, deprecation, key pinning, authorization, and audit logging.
- [x] `P3.4`: Write comprehensive ingestion test suite using CartoRidge-compatible test archives (valid, corrupted, zip-slip, SHA-256 mismatch, invalid `metadata.cartoridge`, Ed25519 verified vs untrusted).
  - **Verification criteria**: `cargo test` passes with zero false accepts.

---

## Phase 4 — CartoRidge Mirror Serving Routes (`/mirror/...`) (4 steps)

- [x] `P4.1`: Implement stateless multi-mirror routes (`src/routes/mirror.rs`): `GET /mirror/repository.json` (default mirror) and `GET /mirror/{slug}/repository.json` with configurable per-mirror access control (public or hashed read token), emitting strict `RepositoryIndex` v1 JSON and `CartoRidgeRepoPreview` v1.0 metadata with zero extra keys.
  - **Verification criteria**: Feature tests verify exact allowed key sets, `schemaVersion: 1`, SemVer ordering, and optional auth gate.
- [x] `P4.2`: Implement streaming archive download (`GET /mirror/.../packages/{extension}/{version}.zip`) and asset routes (`cover`, `icon`) from Laravel Storage with exact `Content-Length`, `ETag`, `X-Content-SHA256`, `Cache-Control`, and `HEAD` support.
  - **Verification criteria**: Tests assert downloaded byte count and SHA-256 match `repository.json` identically.
- [x] `P4.3`: Implement mirror index caching with automatic invalidation on release publish, deprecate, delete, or signing key changes.
  - **Verification criteria**: Tests verify cache hits and immediate invalidation after mutations.
- [x] `P4.4`: Write cross-compatibility contract tests checking generated `repository.json` against `react-native-extended`'s `validateRepositoryIndex` rules and `../CartoRidge/docs/schemas/cartoridge-repo-preview.v1.schema.json`.
  - **Verification criteria**: Contract tests exit 0 with zero schema violations.

---

## Phase 5 — In-App Human Documentation Portal (`/docs`) (3 steps)

- [x] `P5.1`: Build backend Markdown docs service (`src/actions/docs.rs`) reading `docs/*.md` as single source of truth, extracting titles/nav order/headings/TOC, rendering sanitized HTML, and supporting `Accept: text/markdown` publicly without authentication.
  - **Verification criteria**: Unit tests verify all guides under `docs/` parse cleanly with safe HTML escaping.
- [x] `P5.2`: Register `/docs`, `/docs/{slug}`, and `/api/docs` routes with strict slug allowlisting (zero path traversal) and caching.
  - **Verification criteria**: Feature tests confirm valid slugs return `200`, traversal attempts (`../`) return `404`, and `Accept: text/markdown` returns raw Markdown.
- [x] `P5.3`: Build SolidJS `/docs` documentation viewer (sidebar navigation, TOC, search filter, code blocks, alerts, responsive drawer) and feature tests covering all guides.
  - **Verification criteria**: `npm run types:check`, `npm run check`, `npm run build`, and `cargo test` exit 0.

---

## Phase 6 — SolidJS + TypeScript Admin UI (5 steps)

- [x] `P6.1`: Build SolidJS design system primitives, app shell layout, `@solidjs/router` route tree, CSRF-aware typed API client, and auth/2FA route guards.
  - **Verification criteria**: Frontend checks and build pass; unauthenticated visits redirect to `/login`.
- [x] `P6.2`: Build Auth screens: Username + Password Login, 2FA Challenge (6-digit TOTP or recovery code), Mandatory 2FA Onboarding wizard (QR SVG + manual secret + confirmation + one-time recovery codes), and Password Confirmation modal.
  - **Verification criteria**: Typecheck/lint/build pass and flows work against live backend endpoints.
- [x] `P6.3`: Build Admin Dashboard (CartoRidge mirror URL copy widget, storage usage, extension/release counts, recent audit events).
  - **Verification criteria**: Renders live SQLite/storage metrics with clean empty states.
- [x] `P6.4`: Build Extensions & Releases Manager (create/edit extension, drag-and-drop `.zip` upload with manifest/SHA-256/Ed25519 preview, release history, deprecate/delete controls) and Mirror & Trusted Keys Settings UI.
  - **Verification criteria**: Upload, inspect, deprecate, and delete flows update `/mirror/repository.json` live.
- [x] `P6.5`: Build Users & Roles Management UI (create user, disable/enable, reset password, force 2FA reset) and Change/Security Audit Log viewer.
  - **Verification criteria**: RBAC controls reflect server policies and show audit trail entries accurately.

---

## Phase 7 — Security Hardening, E2E QA & Self-Hosting Polish (4 steps)

- [ ] `P7.1`: Execute full security test suite (strict cookie attributes, CSRF rejection, 2FA bypass attempts, one-time recovery burn, rate limits, RBAC, zip-slip and malformed uploads).
  - **Verification criteria**: All security tests pass with zero warnings or bypasses.
- [ ] `P7.2`: Perform end-to-end verification: bootstrap admin -> enroll TOTP -> upload signed CartoRidge `.zip` -> fetch `/mirror/repository.json` -> verify CartoRidge compatibility -> browse `/docs`.
  - **Verification criteria**: E2E checklist recorded in `worklog.md` and `audit_log.md`.
- [ ] `P7.3`: Add self-hosted deployment assets (production checklist, reverse-proxy configs, SQLite + storage backup guide; optional container setup if requested).
  - **Verification criteria**: Deployment docs verified against actual env vars and CLI commands.
- [ ] `P7.4`: Final sync of `docs/`, `README.md`, `agent_docs/memory/state.md`, `worklog.md`, and `audit_log.md`.
  - **Verification criteria**: Zero broken links, clean `git status`, all progress counters accurate.

---

## Change Audit Reference

All commit-level entries for Plan `0001` are recorded in [`agent_docs/memory/audit_log.md`](../memory/audit_log.md).
