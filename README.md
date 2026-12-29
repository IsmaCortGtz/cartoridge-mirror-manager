<div align="center">

<img src="./assets/logo.svg" width="120" height="120" alt="RN-Extended Mirror Manager logo" />

# RN-Extended Mirror Manager

**Self-hosted extension repository mirror and admin console for react-native-extended, powered by Laravel for Rust, SQLite, and SolidJS.**

[![Docker](https://img.shields.io/badge/GHCR-amd64%20%7C%20arm64-2496ED.svg?style=flat-square&logo=docker)](./docs/docker.md)
[![Rust](https://img.shields.io/badge/Rust-1.99%2B-orange.svg?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Laravel for Rust](https://img.shields.io/badge/Laravel%20for%20Rust-0.7-F53003.svg?style=flat-square)](https://laravel.com/rust/docs)
[![SolidJS](https://img.shields.io/badge/SolidJS-1.9%20%2B%20TS-2C4F7C.svg?style=flat-square&logo=solid)](https://www.solidjs.com/)
[![SQLite](https://img.shields.io/badge/SQLite-WAL%20mode-0EA5E9.svg?style=flat-square&logo=sqlite)](https://www.sqlite.org/)
[![2FA](https://img.shields.io/badge/2FA-TOTP%20Mandatory-14B8A6.svg?style=flat-square)](./docs/authentication-and-2fa.md)
[![Mirror Protocol](https://img.shields.io/badge/mirror-rnx%20index%20v1-6366F1.svg?style=flat-square)](./docs/mirror-protocol.md)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg?style=flat-square)](./LICENSE)

[Features](#features) · [Quick Start (Docker)](#quick-start-docker) · [Quick Start (Source)](#quick-start-source) · [Documentation](#documentation) · [Contributing](#contributing) · [License](#license)

</div>

## Features

- **Minimal Multi-Arch Docker Image**: Native `linux/amd64` and `linux/arm64` images on GHCR with optional Nginx mirror caching sidecar ([docs/docker.md](./docs/docker.md)).
- **Self-hosted SQLite & Laravel Storage**: Single binary using SQLite (WAL mode) for data, sessions, cache, and queues plus Laravel Storage for `.zip` archives and assets.
- **Username + Mandatory TOTP 2FA**: Username-only accounts protected by passwords, Google Authenticator-compatible TOTP 2FA, and single-use recovery codes—zero email or phone dependencies.
- **Strict Cookie Authentication**: Encrypted server-side database sessions, `HttpOnly`, `SameSite=Strict`, CSRF verification, and `Secure` cookies over HTTPS.
- **react-native-extended Mirror Compatibility**: Serves `react-native-extended` Repository Index v1 (`schemaVersion: 1`) catalogs and SHA-256 verified `.zip` extension streams under `/mirror` (public or token-protected per mirror).
- **SolidJS + TypeScript Console**: Modern, fast admin SPA built with SolidJS v1 LTS, `@solidjs/router`, Tailwind CSS v4, and Vite Plus.
- **Live Human Documentation**: Guides in [`docs/`](./docs/) serve as the single source of truth and render live inside the app at `/docs`.

## Architecture

```mermaid
flowchart LR
    App["react-native-extended Mobile App"] -->|"/mirror/..."| Nginx["Nginx Cache (Optional)"]
    Admin["Operator Browser"] -->|"/ , /docs , /api/*"| Nginx
    Nginx --> Server["Laravel for Rust (0.7)"]
    Server --> SQLite["SQLite (WAL)"]
    Server --> Storage["Laravel Storage"]
    Server --> Docs["docs/*.md"]
```

## Quick Start (Docker)

```sh
export APP_KEY="base64:$(openssl rand -base64 32)"
export PORT=8080
export APP_URL="http://localhost:8080"

docker compose -f docker/compose.nginx.yml up -d
docker compose -f docker/compose.nginx.yml exec app /app/rn-extended-mirror-manager admin:create
```

See [docs/docker.md](./docs/docker.md) for direct HTTP on custom ports, HTTPS/TLS (`443` / `8443`), Nginx cache verification, volumes, and backups.

## Quick Start (Source)

```sh
cp .env.example .env
laravel key:generate
npm install
laravel migrate
laravel admin:create
npm run dev
```

Verify both stacks:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run types:check && npm run check && npm run build
```

## Documentation

All human-readable guides live in [`docs/`](./docs/) and are served live at `/docs`:

| Guide | Topics |
| --- | --- |
| [Overview](./docs/index.md) | Deployment comparison, architecture, and guide map |
| [Getting Started](./docs/getting-started.md) | Source setup, full `.env` reference table, and troubleshooting |
| [Docker & Compose](./docs/docker.md) | GHCR image, custom ports, HTTP/TLS Compose setups, Nginx caching, backups |
| [Authentication & 2FA](./docs/authentication-and-2fa.md) | Username-only login, mandatory TOTP 2FA, recovery codes, cookie policy |
| [Mirror Protocol](./docs/mirror-protocol.md) | `/mirror` routes, `repository.json` v1 example, token access, `curl` checks |
| [Managing Extensions](./docs/managing-extensions.md) | `.zip` archive layout, Ed25519 signing, validation rules, release lifecycle |
| [Deployment](./docs/deployment.md) | Nginx caching, Caddy, Traefik, systemd, TLS pitfalls, SQLite backups |

Agent rules, technical specs, plans, and audit logs live under [`AGENTS.md`](./AGENTS.md) and [`agent_docs/`](./agent_docs/).

## Contributing

1. Write **all repository content in English** (code, comments, docs, plans, and commits).
2. Follow **small, atomic Conventional Commits** (`<type>(<scope>): <imperative summary>`). See [`agent_docs/git_workflow.md`](./agent_docs/git_workflow.md).
3. Respect confirmed ADRs in [`agent_docs/memory/decisions.md`](./agent_docs/memory/decisions.md).

## License

RN-Extended Mirror Manager is free software licensed under the **GNU General Public License v3.0** (`GPL-3.0-only`). See [LICENSE](./LICENSE) for the full text.
