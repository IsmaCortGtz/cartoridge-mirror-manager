<div align="center">

<img src="./assets/logo.svg" width="120" height="120" alt="CartoRidge Mirror Manager logo" />

# CartoRidge Mirror Manager

**Self-hosted extension repository mirror and admin console for CartoRidge, powered by Laravel for Rust, SQLite, and SolidJS.**

[![Rust](https://img.shields.io/badge/Rust-1.99%2B-orange.svg?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Laravel for Rust](https://img.shields.io/badge/Laravel%20for%20Rust-0.7-F53003.svg?style=flat-square)](https://laravel.com/rust/docs)
[![SolidJS](https://img.shields.io/badge/SolidJS-1.9%20%2B%20TS-2C4F7C.svg?style=flat-square&logo=solid)](https://www.solidjs.com/)
[![SQLite](https://img.shields.io/badge/SQLite-WAL%20mode-0EA5E9.svg?style=flat-square&logo=sqlite)](https://www.sqlite.org/)
[![2FA](https://img.shields.io/badge/2FA-TOTP%20Mandatory-14B8A6.svg?style=flat-square)](./docs/authentication-and-2fa.md)
[![Mirror Protocol](https://img.shields.io/badge/mirror-rnx%20index%20v1-6366F1.svg?style=flat-square)](./docs/mirror-protocol.md)
[![License](https://img.shields.io/badge/license-MIT%20(pending%20Q--001)-64748B.svg?style=flat-square)](./LICENSE.md)
[![Status](https://img.shields.io/badge/status-Phase%200%20Complete-F59E0B.svg?style=flat-square)](./agent_docs/plans/0001-mirror-manager-mvp.md)

[Features](#features) · [Architecture](#architecture) · [Quick Start](#quick-start) · [Documentation](#documentation) · [Contributing](#contributing) · [License](#license)

</div>

> [!NOTE]
> Environment setup, governance, and documentation are complete (`Plan 0001 / Phase 0`). Feature implementation is paused pending answers to `Q-001`–`Q-006` in [`agent_docs/memory/open_questions.md`](./agent_docs/memory/open_questions.md).

## Features

- **Self-hosted SQLite & Laravel Storage**: Single binary using SQLite (WAL mode) for data, sessions, cache, and queues plus Laravel Storage for `.zip` archives and assets.
- **Username + Mandatory TOTP 2FA**: Username-only user accounts protected by passwords, Google Authenticator-compatible TOTP 2FA, and single-use recovery codes—zero email or phone dependencies.
- **Strict Cookie Authentication**: Encrypted server-side database sessions, `HttpOnly`, `SameSite=Strict`, CSRF verification, and `Secure` cookies over HTTPS.
- **CartoRidge Mirror Compatibility**: Serves `react-native-extended` Repository Index v1 (`schemaVersion: 1`) catalogs and SHA-256 verified `.zip` extension streams under `/mirror`.
- **SolidJS + TypeScript Console**: Modern, fast admin SPA built with SolidJS v1 LTS, `@solidjs/router`, Tailwind CSS v4, and Vite Plus.
- **Live Human Documentation**: Guides in [`docs/`](./docs/) serve as the single source of truth and will render inside the app at `/docs`.

## Architecture

```mermaid
flowchart LR
    App["CartoRidge Mobile App"] -->|"/mirror/..."| Server["Laravel for Rust (0.7)"]
    Admin["Operator Browser"] -->|"/ , /docs , /api/*"| Server
    Server --> SQLite["SQLite (WAL)"]
    Server --> Storage["Laravel Storage"]
    Server --> Docs["docs/*.md"]
```

## Quick Start

```sh
cp .env.example .env
laravel key:generate
npm install
laravel migrate
npm run dev
```

Verify both stacks:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run types:check && npm run check && npm run build
```

## Documentation

- **Human-readable guides** (will also be served at `/docs` in Phase 5): [`docs/index.md`](./docs/index.md)
  - [Getting Started](./docs/getting-started.md)
  - [Authentication & 2FA](./docs/authentication-and-2fa.md)
  - [Mirror Protocol](./docs/mirror-protocol.md)
  - [Managing Extensions](./docs/managing-extensions.md)
  - [Self-Hosted Deployment](./docs/deployment.md)
- **Agent rules, specs, plans & audit trail**: [`AGENTS.md`](./AGENTS.md) · [`agent_docs/plans/README.md`](./agent_docs/plans/README.md) · [`agent_docs/memory/audit_log.md`](./agent_docs/memory/audit_log.md)

## Contributing

1. Write **all repository content in English** (code, comments, docs, plans, and commits).
2. Follow **small, atomic Conventional Commits** (`<type>(<scope>): <imperative summary>`). See [`agent_docs/git_workflow.md`](./agent_docs/git_workflow.md).
3. Respect confirmed ADRs in [`agent_docs/memory/decisions.md`](./agent_docs/memory/decisions.md).

## License

Currently ships with the starter [MIT License](./LICENSE.md) pending confirmation of [`Q-001`](./agent_docs/memory/open_questions.md) (keeping `MIT` vs switching to `GPL-3.0-only` to match CartoRidge).
