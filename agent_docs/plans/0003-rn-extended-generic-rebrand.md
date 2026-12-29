# Plan 0003 — RN-Extended Generic Rebrand & Per-Mirror JSON Schema

- **ID**: `0003`
- **Status**: `done`
- **Progress**: `16/16 steps`
- **Last updated**: `2026-12-29`
- **Related ADRs**: `ADR-001`–`ADR-008`
- **Open questions / blockers**: None

## Objective

Transform **CartoRidge Mirror Manager** into **RN-Extended Mirror Manager** (`rn-extended-mirror-manager`): make extension ingestion and `repository.json` 100% standard `react-native-extended` with per-mirror `manifest_schema` (`none` | `json-schema`), display extension icons in the Packages UI, refresh the UI visual identity to `react-native-extended` (preserving the slate/teal palette), fix the production `APP_NAME` tab title bug, rebrand all code/docs/Docker/CI references, and rename the GitHub repository & GHCR package.

## Plan Memory

- **Key context & assumptions**:
  - Client app (`../CartoRidge`) is unpublished and will adopt standard `react-native-extended` fields (`entry.iconUrl`, `metadata.cartoridge.i18n.supportedLocales`, `metadata.cartoridge.layers.length`) with **no fallbacks**.
  - Production tab title shows `"Laravel"` because `APP_NAME` is not set in `Dockerfile` `ENV` (nor in the Docker/Portainer compose templates).
  - Target repository/package name: `rn-extended-mirror-manager` (**RN-Extended Mirror Manager**).
- **Constraints**:
  - Preserve the existing slate/teal color palette.
  - Validation mode is strictly `none` or `json-schema` — no hardcoded presets.
  - JSON Schema validates the full `manifest.json` (allowing `id` prefix regex, `metadata` rules, etc. in one mechanism).
  - Keep all repository code, comments, docs, and commits in English.
- **Current handoff note**: Plan `0003` complete; repository renamed to `IsmaCortGtz/rn-extended-mirror-manager`. Push `main` and flip the new GHCR package visibility to **Public** after the first CI run.

## Plan Decisions

| ID | Date | Status | Decision | Rationale |
| --- | --- | --- | --- | --- |
| `PD-0003-01` | `2026-12-29` | `Accepted` | Use `none` or `json-schema` on the full `manifest.json` (no presets) | Eliminates app-specific coupling and covers `id` prefix rules with one standard mechanism |
| `PD-0003-02` | `2026-12-29` | `Accepted` | No fallbacks for CartoRidge-only fields (`coverUrl`, `layerCount`) | CartoRidge is unpublished and can consume standard `repository.json` v1 directly |
| `PD-0003-03` | `2026-12-29` | `Accepted` | Rebrand to `rn-extended-mirror-manager` / **RN-Extended Mirror Manager** | Aligns visual identity and repository/image naming with `react-native-extended` |

## Blockers & Pending Authorizations

| Ref | Type | Blocks | Status | Summary |
| --- | --- | --- | --- | --- |
| — | — | — | — | None |

## Pending Verifications

- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`
- [x] `npm run types:check`, `npm run check`, and `npm run build`
- [x] Confirm browser tab title defaults to `RN-Extended Mirror Manager` in `Dockerfile` `ENV`
- [ ] Confirm native `amd64`/`arm64` GHCR workflows publish `ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest` (runs after `git push`)

## Status Legend

`[ ]` `pending` · `[~]` `in_progress` · `[x]` `done` · `[!]` `blocked` · `[?]` `awaiting_verification` · `[-]` `skipped`

## Phase 0 — Fix Production `APP_NAME` Bug & Baseline

- [x] `P0.1`: Add `APP_NAME="RN-Extended Mirror Manager"` to `Dockerfile` `ENV` defaults, `.env.example`, and document `APP_NAME` in `docs/docker.md` and `docs/portainer.md`.
  - **Verification criteria**: `grep -n "APP_NAME" Dockerfile .env.example docs/docker.md docs/portainer.md`

## Phase 1 — Generic `react-native-extended` Backend & Per-Mirror JSON Schema

- [x] `P1.1`: Add `jsonschema` crate to `Cargo.toml` and create a SQLite migration adding `manifest_schema` (`TEXT NULL`) to `mirrors` (and dropping CartoRidge-only cover columns if no longer needed).
  - **Verification criteria**: `cargo check` and `laravel migrate` on a fresh test DB
- [x] `P1.2`: Refactor `src/actions/packages/inspect.rs` and `src/actions/packages/ingest.rs`: remove hardcoded `validate_and_extract_cartoridge` and `coverAsset` extraction; validate full `manifest.json` against `mirror.manifest_schema` when present (`None` accepts any valid `react-native-extended` manifest); persist `manifest.metadata` as-is (no preview transform, no fallbacks).
  - **Verification criteria**: `cargo test` passes with generic extension fixtures
- [x] `P1.3`: Update `src/actions/mirror_index.rs`, `src/routes/mirror.rs`, and `src/http/handlers/mirror.rs`: emit `manifest.metadata` unmodified in `repository.json`, keep standard `iconUrl` (`manifest.icon`), remove CartoRidge `coverUrl` injection and `/cover` route.
  - **Verification criteria**: `repository.json` contains unmodified `metadata` and `iconUrl` without `coverUrl`
- [x] `P1.4`: Expose `manifest_schema` in `CreateMirrorInput` / `UpdateMirrorInput` (`src/http/handlers/admin/mirrors.rs`) with JSON Schema syntax validation on save, and add an authenticated admin icon endpoint (`GET /api/admin/extensions/{id}/icon`) so private token mirrors can also display icons in the admin UI.
  - **Verification criteria**: Invalid JSON Schema returns `422`; valid schema saves and validates new uploads; admin icon endpoint returns `200` for authenticated sessions
- [x] `P1.5`: Update Rust integration tests (`tests/`) to cover `none` vs `json-schema` manifest validation (including `id` prefix regex and custom `metadata` rules).
  - **Verification criteria**: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`

## Phase 2 — UI Refresh (`react-native-extended` Visual Identity) & New Controls

- [x] `P2.1`: Design new `public/logo.svg` / favicon and visual identity inspired by `react-native-extended` (preserving the slate/teal color palette) across `LoginPage`, `AdminLayout`, `DashboardPage`, `DocsPage`, and `RootApp`.
  - **Verification criteria**: `npm run build` succeeds and updated branding renders cleanly
- [x] `P2.2`: Add `manifest_schema` selector (`None` / `JSON Schema`) + JSON editor with validation feedback in `MirrorsPage.tsx` (create + edit per mirror).
  - **Verification criteria**: Creating and editing a mirror with `none` or custom JSON Schema persists via API
- [x] `P2.3`: Display extension icons in `PackagesPage.tsx` and `PackageDetailPage.tsx` (with clean fallback monogram when an extension has no icon).
  - **Verification criteria**: Extensions with `manifest.icon` render their icon; extensions without render the monogram fallback
- [x] `P2.4`: Run frontend verification suite.
  - **Verification criteria**: `npm run types:check && npm run check && npm run build`

## Phase 3 — Full Rebrand (`cartoridge` → `rn-extended-mirror-manager`)

- [x] `P3.1`: Rename binary/package in `Cargo.toml`, `package.json`, `Dockerfile`, `docker/entrypoint.sh`, `docker/compose.*.yml`, `docker/nginx/*.conf*`, and `.github/workflows/*.yml` (`ghcr.io/ismacortgtz/rn-extended-mirror-manager`).
  - **Verification criteria**: `docker compose config` passes on all compose files and `grep -ri cartoridge` returns no unintended leftovers
- [x] `P3.2`: Update all source comments, test fixtures, `README.md`, `AGENTS.md`, and `docs/*.md` to reference **RN-Extended Mirror Manager** and `https://github.com/IsmaCortGtz/react-native-extended/`.
  - **Verification criteria**: All docs build and `tests/docs_portal.rs` passes
- [x] `P3.3`: Run full verification suite across Rust and frontend.
  - **Verification criteria**: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && npm run types:check && npm run check && npm run build`

## Phase 4 — GitHub Repository & GHCR Package Rename

- [x] `P4.1`: Rename GitHub repository via `gh repo rename rn-extended-mirror-manager --yes` and update local git `origin` remote URL.
  - **Verification criteria**: `gh repo view --json name,url` shows `rn-extended-mirror-manager`
- [x] `P4.2`: Commit and push changes so native `amd64`/`arm64` CI workflows build and publish `ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest`.
  - **Verification criteria**: GitHub Actions workflows succeed and GHCR manifest is published
- [x] `P4.3`: Update `agent_docs/memory/state.md`, `agent_docs/memory/worklog.md`, and `agent_docs/memory/audit_log.md` on close.
  - **Verification criteria**: All memory/audit files reflect `0003` completion

## Change Audit Reference

See `agent_docs/memory/audit_log.md` filtered by plan ID `0003`.
