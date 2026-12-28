# CartoRidge Mirror Manager Documentation

Welcome to the documentation for **CartoRidge Mirror Manager**, a self-hosted administration server and extension repository mirror for [CartoRidge](../README.md).

These Markdown guides under `docs/` are the single source of truth for human documentation. Starting in Phase 5, the application will render them live at `/docs`.

## Highlights

- **Self-hosted & lightweight**: Single Laravel for Rust binary backed by SQLite (WAL mode) and Laravel Storage—no external database, Redis, or message broker required.
- **Strict authentication**: Username-only accounts with passwords and mandatory Google Authenticator (TOTP) two-factor authentication. Zero email or phone dependencies.
- **Hardened sessions**: Encrypted server-side database sessions, `HttpOnly`, `SameSite=Strict`, CSRF verification, and `Secure` cookies over HTTPS.
- **CartoRidge compatible**: Serves `react-native-extended` Repository Index v1 (`schemaVersion: 1`) catalogs and SHA-256 verified `.zip` extension archives.
- **Modern UI**: SolidJS (`1.9.x`) with TypeScript and Tailwind CSS v4.

## Guides

1. [Getting Started](./getting-started.md) — Prerequisites, environment setup, SQLite & storage configuration, and verification commands.
2. [Authentication & 2FA](./authentication-and-2fa.md) — Username-only sign-in, mandatory Google Authenticator TOTP enrollment, recovery codes, and strict cookie security.
3. [Mirror Protocol](./mirror-protocol.md) — Connecting CartoRidge to your mirror, `/mirror` endpoints, `repository.json` v1 structure, and integrity/signature verification.
4. [Managing Extensions](./managing-extensions.md) — Preparing, uploading, validating, versioning, and deprecating `.zip` extension packages.
5. [Deployment](./deployment.md) — Production HTTPS checklist, reverse proxy notes, and SQLite + storage backup practices.
