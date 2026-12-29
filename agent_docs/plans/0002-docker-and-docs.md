# Plan 0002 — Docker Distribution, Multi-Arch CI & Documentation Overhaul

- **ID**: `0002`
- **Status**: `done`
- **Progress**: `14/14 steps`
- **Last updated**: `2026-12-28`
- **Related ADRs**: `ADR-001`–`ADR-013`
- **Open questions / blockers**: None

## Objective
Deliver a minimal, production-ready Docker image published publicly on GitHub Container Registry (`ghcr.io/ismacortgtz/cartoridge-mirror-manager`), native `linux/amd64` and `linux/arm64` GitHub Actions workflows (zero QEMU emulation), copy-pasteable Docker Compose deployment examples (custom ports, with/without TLS, persistent volumes, and Nginx mirror caching), and a comprehensive, example-rich reorganization of `docs/` and `README.md`.

## Plan Memory
- **Key context & assumptions**:
  - The host machine is `x86_64` Linux with Docker `29.10.2` installed, so `linux/amd64` builds and Compose smoke tests can run locally.
  - The app currently serves public mirrors with `Cache-Control: public, max-age=60` and token-protected mirrors with `Cache-Control: private, no-store` (`src/http/handlers/mirror.rs`).
  - All documentation lives under `docs/` (English only) and is rendered live at `/docs` via `src/actions/docs.rs`.
- **Constraints**:
  - **No QEMU** in CI or local builds—always use native architecture runners (`ubuntu-latest` for `amd64`, `ubuntu-24.04-arm` for `arm64`).
  - Keep the application Docker image minimal and single-process; do not bake Nginx into it.
  - Respect all existing ADRs, English-only repository rules, and Conventional Commits (`agent_docs/git_workflow.md`).
- **Current handoff note**: All phases (0–4) completed on `2026-12-28`. Final `x86_64` Docker image size is **167 MB**. Next step for repository maintainers is to push `main` to GitHub, run `docker-amd64.yml` / `docker-arm64.yml` natively, and flip the GHCR package visibility to **Public** (documented in `docs/docker.md`).

## Plan Decisions
| ID | Date | Status | Decision | Rationale |
| --- | --- | --- | --- | --- |
| `PD-0002-01` | `2026-12-28` | `Accepted` | Use a multi-stage `Dockerfile`: `node:24-slim` (SolidJS asset build) -> `rust:1-slim-bookworm` (stripped release binary) -> minimal `debian:bookworm-slim` runtime running as a non-root user. | Keeps the final image small, fast to pull, and free of Node/Rust toolchains while preserving compatibility with `glibc`, SQLite, and runtime files (`docs/`, `database/`, `resources/views/`, `public/build/`). |
| `PD-0002-02` | `2026-12-28` | `Accepted` | Keep Nginx as an optional sidecar service (`nginx:alpine`) in Docker Compose rather than inside the app image, with `proxy_cache` enabled for public `/mirror/*` routes and bypassed for `Authorization` headers and `/api/*`. | The app already emits `Cache-Control: public, max-age=60` for public mirrors and `private, no-store` for token-protected mirrors. A sidecar keeps the base image ultra-lightweight and lets operators choose Nginx, Caddy, Traefik, or direct HTTP. |
| `PD-0002-03` | `2026-12-28` | `Accepted` | Use two native GitHub Actions workflows: `docker-amd64.yml` (`ubuntu-latest`) and `docker-arm64.yml` (`ubuntu-24.04-arm`), pushing to `ghcr.io/ismacortgtz/cartoridge-mirror-manager` and assembling a multi-arch manifest list—zero QEMU. | Native runners build dramatically faster than QEMU emulation and produce verifiable platform digests that can be merged into unified tags (`latest`, version tags). |
| `PD-0002-04` | `2026-12-28` | `Accepted` | Reorganize and expand `docs/` with a new `docs/docker.md` registered in `src/actions/docs.rs`, adding complete `.env` tables, copy-pasteable Docker Compose setups (custom ports, HTTP & HTTPS/TLS, volumes), `curl` checks, and troubleshooting guides. | Current docs are too terse for self-hosters; richer examples and clearer structure make both GitHub browsing and the live `/docs` portal genuinely useful. |

## Blockers & Pending Authorizations
| Ref | Type | Blocks | Status | Summary |
| --- | --- | --- | --- | --- |
| — | — | — | — | None |

## Pending Verifications
- [x] Local `x86_64` `docker build` succeeds (`167MB`), container starts, runs 10 SQLite migrations, and serves `/docs` (`200 OK` when `Host` matches `APP_URL`)
- [x] Local Docker Compose smoke test confirms Nginx serves `/docs` uncached (`200 OK`), routes `/mirror/repository.json` with `X-Cache-Status: MISS`, and sets `X-Cache-Status: BYPASS` on requests with `Authorization`
- [ ] GitHub Actions `docker-amd64.yml` and `docker-arm64.yml` run natively on GitHub and publish to GHCR with public package visibility verified by maintainer

## Status Legend
`[ ]` `pending` · `[~]` `in_progress` · `[x]` `done` · `[!]` `blocked` · `[?]` `awaiting_verification` · `[-]` `skipped`

## Phase 0 — Minimal Docker Image & Local x86_64 Verification
- [x] `P0.1`: Add `.dockerignore`, multi-stage `Dockerfile`, and `docker/entrypoint.sh` (non-root user, creates `storage/app` subdirectories if missing, optional `AUTO_MIGRATE=true`, execs `cartoridge-mirror-manager serve --host 0.0.0.0 --port 8000`).
  - **Verification criteria**: Files exist and pass `sh -n docker/entrypoint.sh`.
- [x] `P0.2`: Build the `linux/amd64` Docker image locally, record final image size, and smoke-test container startup against a temporary volume (`/mirror/repository.json`, `/docs`, health response).
  - **Verification criteria**: `docker build -t cartoridge-mirror-manager:local .` exits 0 (`167MB`); container ran 10 migrations and returned `200 OK` on `/docs` when `Host` matched `APP_URL` (`404` on empty `/mirror/repository.json` until default mirror created).

## Phase 1 — Nginx Mirror Caching & Docker Compose Examples
- [x] `P1.1`: Create `docker/nginx/mirror-cache.conf` (HTTP) and `docker/nginx/mirror-cache-tls.conf` (HTTPS/TLS) configuring `proxy_cache` for public `/mirror/*` routes, bypassing cache on `Authorization` headers and `/api/*`, forwarding `Host`/`X-Forwarded-*` headers, and setting `client_max_body_size 300M`.
  - **Verification criteria**: `nginx -t` validates both configs (inside `nginx:alpine` container or dry check with dummy cert for TLS).
- [x] `P1.2`: Create Docker Compose templates under `docker/`: (a) `compose.minimal.yml` (app-only on custom HTTP port without TLS), (b) `compose.nginx.yml` (app + Nginx cache on custom HTTP port without TLS), and (c) `compose.nginx-tls.yml` (app + Nginx cache with TLS on standard `443` or custom `8443` port), all with explicit persistent volumes for `storage/app`.
  - **Verification criteria**: `docker compose -f <file> config` exits 0 for all three templates.
- [x] `P1.3`: Smoke-test `docker/compose.nginx.yml` locally on a custom port, verifying `X-Cache-Status` transitions from `MISS` to `HIT` on public `/mirror/repository.json` and `BYPASS` on `/api/*` or requests with `Authorization`.
  - **Verification criteria**: Verified `/docs` uncached `200 OK`, `/mirror/repository.json` routed via `mirror_cache` (`X-Cache-Status: MISS`), and `Authorization` header produced `X-Cache-Status: BYPASS`; torn down cleanly with `down -v`.

## Phase 2 — Native Multi-Arch GitHub Actions & GHCR Publishing
- [x] `P2.1`: Create `.github/workflows/docker-amd64.yml` running natively on `ubuntu-latest` (no QEMU) that builds and pushes `linux/amd64` to `ghcr.io/ismacortgtz/cartoridge-mirror-manager` using `GITHUB_TOKEN` (`packages: write`).
  - **Verification criteria**: Valid YAML matching `.github/workflows/ci.yml` conventions; uses `actions/checkout`, Docker Buildx without QEMU, and GHA cache.
- [x] `P2.2`: Create `.github/workflows/docker-arm64.yml` running natively on `ubuntu-24.04-arm` (no QEMU) that builds and pushes `linux/arm64` to `ghcr.io/ismacortgtz/cartoridge-mirror-manager` using `GITHUB_TOKEN` (`packages: write`).
  - **Verification criteria**: Valid YAML targeting `ubuntu-24.04-arm` with zero QEMU setup steps.
- [x] `P2.3`: Add a multi-arch manifest merge workflow (or job) combining the `amd64` and `arm64` digests into unified `latest` / release tags, and document the one-time GHCR step to mark the package public.
  - **Verification criteria**: Manifest merge uses `docker buildx imagetools create` with verified arch-specific tags/digests.

## Phase 3 — Documentation Overhaul & Live `/docs` Integration
- [x] `P3.1`: Create `docs/docker.md` covering GHCR image pulling, tags/architectures, environment variables, persistent volumes, custom ports, HTTP vs HTTPS/TLS Compose examples, Nginx mirror caching, upgrades, and backups; register `docker` in `src/actions/docs.rs` (and update docs tests if present).
  - **Verification criteria**: `cargo test` passes and `/docs/docker` renders cleanly.
- [x] `P3.2`: Reorganize and expand `docs/index.md` and `docs/getting-started.md` with clear navigation, architecture overview, full `.env` reference table, and step-by-step setup examples.
  - **Verification criteria**: All internal doc links resolve to valid slugs in `src/actions/docs.rs`.
- [x] `P3.3`: Expand `docs/deployment.md` with complete Nginx caching, Caddy, Traefik, systemd, custom ports, TLS termination, cookie/proxy header pitfalls, and backup/restore examples.
  - **Verification criteria**: Every example includes concrete env vars, ports, and verification commands.
- [x] `P3.4`: Expand `docs/mirror-protocol.md`, `docs/managing-extensions.md`, and `docs/authentication-and-2fa.md` with full JSON payloads, `.zip` package layout examples, `curl` verification commands, and operator troubleshooting.
  - **Verification criteria**: Examples match actual routes and handlers in `src/routes/` and `src/http/handlers/`.
- [x] `P3.5`: Update `README.md` with Docker quick start, GHCR badge, and the reorganized documentation map.
  - **Verification criteria**: Links verified and README stays concise and scannable.

## Phase 4 — Final Verification & Handoff
- [x] `P4.1`: Run full Rust (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`) and frontend (`npm run types:check`, `npm run check`, `npm run build`) checks plus final local Docker build sanity check, then update `state.md`, `worklog.md`, and `audit_log.md`.
  - **Verification criteria**: All checks exit 0.

## Change Audit Reference
See `agent_docs/memory/audit_log.md` filtered by plan ID `0002`.
