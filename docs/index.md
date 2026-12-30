# RN-Extended Mirror Manager Documentation

Welcome to the operator handbook for **RN-Extended Mirror Manager**—a lightweight, self-hosted extension repository mirror and admin console for [react-native-extended](https://github.com/IsmaCortGtz/react-native-extended).

These Markdown files under `docs/` are the single source of truth and are rendered **live inside the app** at `/docs` (with `Accept: text/markdown` content negotiation).

## Choose Your Deployment Method

| Method | Best For | Reverse Proxy / Cache | Guide |
| --- | --- | --- | --- |
| **Docker (Minimal)** | Local tests, homelabs, or existing Caddy/Traefik | External (optional) | [Docker & Compose](./docker.md) |
| **Docker + Nginx Cache** | Public mirrors serving many react-native-extended clients | Built-in `proxy_cache` sidecar | [Docker & Compose](./docker.md) |
| **Portainer Stacks** | Web-UI stack management with split ports or Let's Encrypt TLS | Nginx sidecar (HTTP or HTTPS) | [Portainer Deployment](./portainer.md) |
| **Bare-Metal / systemd** | Direct Linux VPS deployment without containers | Caddy, Nginx, or Traefik | [Deployment](./deployment.md) |
| **Local Source Build** | Development and contributing | Vite dev server + `cargo run` | [Getting Started](./getting-started.md) |

## Architecture at a Glance

- **Single Rust binary**: Powered by Laravel for Rust (`0.7`) with embedded routing, SQLite WAL storage, Laravel Storage, queues, and Markdown rendering.
- **Zero external dependencies**: No PostgreSQL, MySQL, Redis, email server, or SMS gateway required.
- **Strict security model**: Username-only accounts, mandatory Google Authenticator (TOTP) 2FA, single-use recovery codes, encrypted database sessions (`HttpOnly`, `SameSite=Strict`, `Secure` over HTTPS), and CSRF protection.
- **Protocol compatibility**: Serves `react-native-extended` Repository Index v1 (`schemaVersion: 1`) catalogs and SHA-256 verified `.zip` extension archives under `/mirror`.
- **Multi-mirror & access control**: Default mirror at `/mirror/repository.json` plus named channels at `/mirror/{slug}/repository.json`, each configurable as public or read-token protected.

## Guide Map

1. **[Getting Started](./getting-started.md)** — Prerequisites, full `.env` reference table, local installation, first admin bootstrap, and verification checks.
2. **[Docker & Compose](./docker.md)** — Minimal multi-arch GHCR image, HTTP vs HTTPS/TLS Compose templates, split ports, Nginx mirror caching, upgrades, and backups.
3. **[Portainer Deployment](./portainer.md)** — Stack environment variables, inline `configs:` single-YAML setup, split-port TLS, and Let's Encrypt (`/etc/letsencrypt`) mounts.
4. **[Authentication & 2FA](./authentication-and-2fa.md)** — Username-only login, mandatory TOTP enrollment, recovery codes, forced password change, and cookie security.
5. **[Mirror Protocol](./mirror-protocol.md)** — Endpoints, complete `repository.json` v1 example, public vs token-protected mirrors, `curl` verification, and connecting react-native-extended.
6. **[Managing Extensions](./managing-extensions.md)** — Packaging `.zip` extensions, Ed25519 signing (pre-signed vs server-managed), validation checks, and release lifecycle.
7. **[Deployment](./deployment.md)** — Production checklist, Nginx caching, Caddy, Traefik, systemd service, custom ports, TLS pitfalls, and SQLite backup/restore.

## Quick Verification Commands

```sh
# Check public default mirror catalog
curl -fsS http://localhost:8000/mirror/repository.json

# Check live docs Markdown negotiation
curl -fsS -H "Accept: text/markdown" http://localhost:8000/docs | head -n 10
```
