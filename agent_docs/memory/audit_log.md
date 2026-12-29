# Change Audit Log

Commit-level audit trail linking changes to plans, steps, verification results, and authorization status. Keep newest entries at the bottom.

| Date | Plan / Step | Commit | Scope | Summary | Verification | Status / Auth |
| --- | --- | --- | --- | --- | --- | --- |
| `2026-12-28` | `0001/P0.1` | `9ccab24` | `repo` | Initialized Git repo on `main` with unmodified Laravel for Rust starter | `git status` clean; `.env` ignored | `done` |
| `2026-12-28` | `0001/P0.1` | `9e6a428` | `db` | Switched to `database-sqlite` (WAL + `:memory:` tests), added strict session defaults, updated `.env.example` and CI | `cargo fmt --check`, `clippy -D warnings`, `cargo test` (3/3) | `done` |
| `2026-12-28` | `0001/P0.2` | `e14239f` | `ui` | Switched frontend from React/Inertia to SolidJS v1 LTS + TypeScript + `stateful_api()` + MiniJinja root view | `types:check`, `npm run check`, `npm run build`, `cargo test` (3/3) | `done` |
| `2026-12-28` | `0001/P0.3` | `9786f94` | `agents` | Added HumanLayer-aligned `AGENTS.md` (55 lines) and core `agent_docs/` specs | `wc -l AGENTS.md` = 55 | `done` |
| `2026-12-28` | `0001/P0.3` | `96a66c0` | `plans` | Added multi-plan index/template, Plan `0001` (8 phases, 33 steps), ADRs, open questions, state, worklog, and audit log | Counts verified (`3/33`) | `done` |
| `2026-12-28` | `0001/P0.3` | `4fede05` | `guides` | Added 6 human-readable English documentation guides under `docs/` | Reviewed structure and links | `done` |
| `2026-12-28` | `0001/P0.3` | `8e8e69a` | `readme` | Added `assets/logo.svg` and concise English `README.md` with badges and diagram | Verified SVG and links | `done` |
| `2026-12-28` | `0001/P0.3` | `1b84e2d` | `agents` | Recorded bootstrap verification and commit audit trail | Synced worklog and audit log | `done` |
| `2026-12-28` | `0001/P0.3` | `41b30c6` | `repo` | Applied `rustfmt` to empty `middleware/mod.rs` and corrected Plan `0001` counter (`3/33`) | All Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P0.4` | `252e74a` | `repo` | Switched project license to `GPL-3.0-only` (`LICENSE`, `Cargo.toml`, `package.json`, `README.md`) | Verified license text and badges | `done` |
| `2026-12-28` | `0001/P0.4` | `3eb10cc` | `plans` | Resolved `Q-001`–`Q-006`, recorded `ADR-009`–`ADR-013`, unblocked Phase 1 | All Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P1.1` | `3cfbe0c` | `users` | Replaced `users` schema/model with username-only auth, `UserRole`, `two_factor`, `UserPolicy`, `UserFactory` | `fmt`, `clippy -D warnings`, `cargo test` (`users_model` 3/3) | `done` |
| `2026-12-28` | `0001/P1.2` | `4d20a02` | `db` | Added `mirrors`, `extensions`, `extension_releases`, `signing_keys`, `audit_events` migrations/models/policies/factories | `fmt`, `clippy -D warnings`, `domain_models` (4/4) | `done` |
| `2026-12-28` | `0001/P1.3` | `3891ac1` | `storage` | Configured `mirror` Laravel Storage disk and traversal-safe path helpers | `fmt`, `clippy -D warnings`, `mirror_storage` (3/3) | `done` |
| `2026-12-28` | `0001/P1.4` | `2c1aa2d` | `core` | Added `actions::audit::record` helper and tests | `fmt`, `clippy -D warnings`, `audit_action` (2/2) | `done` |
| `2026-12-28` | `0001/P1.4` | `b1f7f24` | `agents` | Marked Phase 1 complete and synced memory/audit log | Full Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P2.1` | `d2f1e92` | `auth` | Added `laravel admin:create` CLI bootstrap command and tests | `fmt`, `clippy -D warnings`, `admin_create_command` (2/2) | `done` |
| `2026-12-28` | `0001/P2.2` | `b551aad` | `auth` | Added `/csrf-cookie`, `/two-factor-challenge`, and strict cookie `/api/auth/*` endpoints | `fmt`, `clippy -D warnings`, `auth_session` (4/4) | `done` |
| `2026-12-28` | `0001/P2.3` | `6eb059d` | `2fa` | Added TOTP 2FA lifecycle endpoints and `require_active_user`/`require_two_factor_enrolled` middleware | `fmt`, `clippy -D warnings`, `two_factor_auth` (3/3) | `done` |
| `2026-12-28` | `0001/P2.4` | `a15d870` | `users` | Added `/api/admin/users*` management API with RBAC, self-lockout, last-admin guard, and 2FA reset | `fmt`, `clippy -D warnings`, `admin_users_api` (2/2) | `done` |
| `2026-12-28` | `0001/P2.5` | `8b2fc79` | `core` | Added global `security_headers` middleware and regression test | `fmt`, `clippy -D warnings`, `security_headers` (1/1) | `done` |
| `2026-12-28` | `0001/P2.5` | `6f7a12a` | `agents` | Marked Phase 2 complete and synced memory/audit log | Full Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P3.1` | `f3934e3` | `releases` | Added `.zip` inspector and Ed25519 verification/keygen/signing | `fmt`, `clippy -D warnings` | `done` |
| `2026-12-28` | `0001/P3.2` | `17fb9f7` | `releases` | Added atomic release ingestion pipeline with storage rollback | `fmt`, `clippy -D warnings` | `done` |
| `2026-12-28` | `0001/P3.3` | `4e611c5` | `extensions` | Added admin CRUD APIs for mirrors, extensions, releases, and signing keys | `fmt`, `clippy -D warnings` | `done` |
| `2026-12-28` | `0001/P3.4` | `c275af2` | `releases` | Added ingestion and admin mirror API tests (incl. real `sample-realm.zip`) and fixed route binding | `package_ingestion` (4/4), `admin_mirror_api` (1/1) | `done` |
| `2026-12-28` | `0001/P3.4` | `d36c2e4` | `agents` | Marked Phase 3 complete and synced memory/audit log | Full Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P4.1` | `fcf307a` | `mirror` | Added strict `RepositoryIndex` v1 generator and cache invalidation hooks | `fmt`, `clippy -D warnings` | `done` |
| `2026-12-28` | `0001/P4.2` | `f742b87` | `mirror` | Added stateless `/mirror` and `/mirror/{slug}` index, download, and asset routes | `fmt`, `clippy -D warnings` | `done` |
| `2026-12-28` | `0001/P4.4` | `97601bd` | `mirror` | Added `RepositoryIndex` v1 contract, download, token, and cache invalidation tests | `mirror_endpoints` (2/2) | `done` |
| `2026-12-28` | `0001/P4.4` | `c8c7a23` | `agents` | Marked Phase 4 complete and synced memory/audit log | Full Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P5.1` | `74980dd` | `docs-app` | Added `pulldown-cmark` safe Markdown loader, TOC extractor, and link rewriter | `fmt`, `clippy -D warnings` | `done` |
| `2026-12-28` | `0001/P5.2` | `71b05eb` | `docs-app` | Added public `/docs` and `/api/docs` routes with Markdown negotiation and tests | `docs_portal` (4/4) | `done` |
| `2026-12-28` | `0001/P5.3` | `15b87f5` | `ui` | Built SolidJS `/docs` documentation viewer and `@solidjs/router` routes | `types:check`, `npm run check`, `npm run build` | `done` |
| `2026-12-28` | `0001/P5.3` | `2818161` | `agents` | Marked Phase 5 complete and synced memory/audit log | Full Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P6.3` | `8029519` | `core` | Added SPA admin routes, `/api/admin/dashboard`, and `/api/admin/audit-events` | `fmt`, `clippy -D warnings`, `cargo test` (38/38) | `done` |
| `2026-12-28` | `0001/P6.1` | `60c2ad8` | `ui` | Added CSRF-aware API client, `AuthProvider`, `AdminLayout`, and `PasswordConfirmModal` | `types:check`, `npm run check` | `done` |
| `2026-12-28` | `0001/P6.2` | `e631134` | `ui` | Added `LoginPage`, `TwoFactorChallengePage`, and `SetupTwoFactorPage` | `types:check`, `npm run check` | `done` |
| `2026-12-28` | `0001/P6.5` | `30f347d` | `ui` | Added `DashboardPage`, `MirrorsPage`, `UsersPage`, `AuditLogPage`, and router wiring | `types:check`, `npm run check`, `npm run build` | `done` |
| `2026-12-28` | `0001/P6.5` | `05a13ee` | `agents` | Marked Phase 6 complete and synced memory/audit log | Full Rust & frontend checks exit 0 | `done` |
| `2026-12-28` | `0001/P7.2` | `41a93dd` | `core` | Added `tests/e2e_security_flow.rs` end-to-end mirror lifecycle & security regression test | `fmt`, `clippy -D warnings`, `e2e_security_flow` (1/1) | `done` |
| `2026-12-28` | `0001/P7.3` | `1a086d7` | `guides` | Expanded `docs/deployment.md` with Nginx, `systemd`, `admin:create`, and `storage/app/mirror/` backups | `cargo test --test docs_portal` (4/4) | `done` |
| `2026-12-28` | `0002/plan` | `986ed46` | `plans` | Created and registered Plan `0002` (Docker, native multi-arch CI, docs overhaul) | `git status` clean | `done` |
| `2026-12-28` | `0002/P0.1` | `e5a7755` | `docker` | Added `.dockerignore`, multi-stage `Dockerfile`, and `docker/entrypoint.sh` | `sh -n docker/entrypoint.sh` | `done` |
| `2026-12-28` | `0002/P1.1` | `0b8dc32` | `docker` | Added HTTP and TLS Nginx mirror caching configs (`proxy_cache` + `Authorization` bypass) | `nginx:1.27-alpine nginx -t` | `done` |
| `2026-12-28` | `0002/P1.2` | `6cc3a3f` | `docker` | Added `compose.minimal.yml`, `compose.nginx.yml`, `compose.nginx-tls.yml` templates | `docker compose config` (3/3) | `done` |
| `2026-12-28` | `0002/P2.1` | `b851fc8` | `ci` | Added native `linux/amd64` GHCR workflow (`ubuntu-latest`, no QEMU) | YAML reviewed | `done` |
| `2026-12-28` | `0002/P2.2` | `d5f07fd` | `ci` | Added native `linux/arm64` GHCR workflow (`ubuntu-24.04-arm`, no QEMU) | YAML reviewed | `done` |
| `2026-12-28` | `0002/P2.3` | `0df0814` | `ci` | Added multi-arch manifest merge workflow (`docker buildx imagetools create`) | YAML reviewed | `done` |
| `2026-12-28` | `0002/P3.1` | `c6dc301` | `docs` | Added `docs/docker.md` and registered `docker` in `src/actions/docs.rs` + `tests/docs_portal.rs` | `cargo test` (`docs_portal` 4/4) | `done` |
| `2026-12-28` | `0002/P3.2` | `78772f9` | `guides` | Expanded `docs/index.md` and `docs/getting-started.md` with tables and examples | `cargo test` (`39/39`) | `done` |
| `2026-12-28` | `0002/P3.3` | `f7e6874` | `deployment` | Expanded `docs/deployment.md` with Nginx cache, Caddy, Traefik, systemd, TLS, backups | Reviewed | `done` |
| `2026-12-28` | `0002/P3.4` | `6c7e07c` | `guides` | Expanded `mirror-protocol.md`, `managing-extensions.md`, `authentication-and-2fa.md` | `cargo test` (`39/39`) | `done` |
| `2026-12-28` | `0002/P3.5` | `35c4bb7` | `readme` | Added Docker quick start, GHCR badge, and documentation table to `README.md` | Reviewed | `done` |
| `2026-12-29` | `0003/P0.1` | `36e87b9` | `docker` | Set default `APP_NAME` in `Dockerfile`/`.env.example` and added split-ports + `docs/portainer.md` | `docker compose config`, `cargo test --test docs_portal` | `done` |
| `2026-12-29` | `0003/pre` | `6a68de8` | `ui` | Added per-mirror `public_url` form and VitePress-style `/docs` UX (table scroll, copy buttons, callouts) | `types:check`, `npm run check`, `npm run build` | `done` |
| `2026-12-29` | `0003/plan` | `fa7eb91` | `plans` | Created and registered Plan `0003` (RN-Extended generic rebrand & JSON Schema) | `git status` clean | `done` |
| `2026-12-29` | `0003/P1.1–P1.5` | `4dbb4ba` | `packages` | Added `jsonschema`, `manifest_schema` migration/validation, removed CartoRidge preset & `/cover`, added admin icon route | `fmt`, `clippy -D warnings`, `cargo test` (40/40) | `done` |
| `2026-12-29` | `0003/P2.1–P2.4` | `b28e5e7` | `ui` | Added `manifest_schema` editor, extension icons, new `logo.svg`, and RN-Extended branding | `types:check`, `npm run check`, `npm run build` | `done` |
| `2026-12-29` | `0003/P3.1–P3.3` | `2e68fd2` | `rebrand` | Renamed package, binary, Docker images, workflows, and docs to `rn-extended-mirror-manager` | `docker compose config` (4/4), Rust & frontend checks exit 0 | `done` |
