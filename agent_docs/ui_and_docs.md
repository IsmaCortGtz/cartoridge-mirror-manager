# SolidJS UI & In-App Documentation (`/docs`) Design

## Frontend Stack

- **SolidJS `1.9.x` (v1 LTS)** + **`@solidjs/router` `1.0.x`** + **TypeScript** + **Tailwind CSS v4** + **Vite Plus (`vp`)**.
- Mounted inside Laravel's MiniJinja root view (`resources/views/app.html`) with `<meta name="csrf-token" content="{{ csrf_token() }}">`.
- Uses Laravel's `middleware.stateful_api()` rather than bearer tokens or `localStorage`, keeping auth strictly inside encrypted `HttpOnly` + `SameSite=Strict` cookies.
- Pinned to Solid v1 LTS because `vite-plugin-solid` for Solid 2 is still pre-release and `inertia-adapter-solid` is a community beta.

## Visual Identity (Aligned with CartoRidge)

Follows CartoRidge's "Tactile Cartography" dark theme:
- Surfaces: `slate-950` / `#0B1117` canvas, `#0F1B29` elevated cards, `#1E3A5F` hairline borders.
- Primary accents: `#0EA5E9` (sky), `#14B8A6` / `#2DD4BF` (teal), `#67E8F9` (cyan highlights).
- Beacon / warning highlights: `#FBBF24` / `#F59E0B` (amber).
- Tailwind CSS v4 configured in `resources/css/app.css` via `@import 'tailwindcss';` (no `tailwind.config.js`).

## Typed API Client (Phase 6)

- Sends `credentials: 'same-origin'` and `Accept: application/json`.
- Reads the `XSRF-TOKEN` cookie (falling back to `<meta name="csrf-token">`) and attaches `X-XSRF-TOKEN` on `POST`, `PUT`, `PATCH`, and `DELETE`.
- Centralizes handling for:
  - `401` -> redirect to `/login`
  - `403` with `two_factor_enrollment_required` -> redirect to `/setup-2fa`
  - `422` -> typed per-field validation error map
  - `429` -> rate-limit feedback banner

## In-App Human Documentation (`/docs`) (Phase 5)

- **Single source of truth**: Human guides live in `docs/*.md` at the repository root. Never duplicate docs into hardcoded JSX or database rows.
- **Slug allowlist**: Map requested `/docs/{slug}` strictly against discovered `docs/*.md` filenames (`[a-z0-9-]+`). Reject unknown slugs with `404`; never join untrusted input onto filesystem paths.
- **Safe rendering**: Render Markdown to escaped/sanitized HTML on the server (or safe AST renderer on the client), extract headings for the table of contents, and support `Accept: text/markdown` content negotiation for CLI/agent readers.
- **UI features**: Sidebar navigation grouped by guide order, search filter across titles/content, copyable code blocks, GitHub-style alerts, prev/next links, and responsive mobile drawer.
