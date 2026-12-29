# AGENTS.md — RN-Extended Mirror Manager

## WHAT

Self-hosted extension mirror and administration server for react-native-extended (`../react-native-extended`), built with **Laravel for Rust (`0.7`)**, **SQLite** (WAL mode), **Laravel Storage**, and a **SolidJS (`1.9.x`) + TypeScript + Tailwind CSS v4 + Vite Plus** SPA.

- `src/` — Routes (`web.rs`, `api.rs`, planned `mirror.rs`), resource handlers, models/policies/factories, actions, middleware, and typed config.
- `resources/js/` — SolidJS SPA mounted inside `resources/views/app.html` using `middleware.stateful_api()`.
- `docs/` — Human-readable guides (single source of truth, also served in-app at `/docs`).
- `agent_docs/` — Technical specs, multi-plan action system, memory, ADRs, open questions, and audit log.

## WHY

Manage, validate, version, and serve signed react-native-extended `.zip` map extensions over the `react-native-extended` Repository Index v1 protocol with strict cookie sessions and mandatory Google Authenticator (TOTP) 2FA—no email or phone dependencies.

## HOW

- Rust checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- Frontend checks: `npm run types:check`, `npm run check`, `npm run build`
- App CLI: `laravel route:list`, `laravel migrate` (or `cargo run -- <cmd>`)
- Installed framework docs: `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`

## Universal Rules

1. **English-only repository**: Write all code, comments, docs, plans, ADRs, README, and commits in English.
2. **Consult installed framework docs first**: Never guess `laravel-rust` APIs from PHP Laravel or other crates; read the exact guide in the installed `laravel-rust-0.7.0/docs/` directory.
3. **Deterministic CLI formatting & linting**: Always verify with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `npm run check`.
4. **Mandatory session cycle**: On start/handoff, read `agent_docs/memory/state.md`, the active plan, and `agent_docs/memory/open_questions.md`. Stop and ask the user if the next step is blocked by an `open` question. On close, update the active plan, `state.md`, `worklog.md`, and `audit_log.md`.
5. **Frequent small atomic Conventional Commits**: Commit each small verified unit as `<type>(<scope>): <imperative summary>` in English (see `agent_docs/git_workflow.md`).
6. **Respect confirmed ADRs**: Do not contradict `Accepted` ADRs in `agent_docs/memory/decisions.md` without explicit user approval.

<important if="you are working on authentication, 2FA, cookies, sessions, CSRF, or user management">
Read `agent_docs/security_and_auth.md` before writing code.
</important>

<important if="you are working on /mirror routes, repository.json, extension uploads, .zip validation, or Laravel Storage">
Read `agent_docs/mirror_protocol.md` and `agent_docs/architecture.md` before writing code.
</important>

<important if="you are building SolidJS UI pages or the /docs documentation portal">
Read `agent_docs/ui_and_docs.md` before writing code.
</important>

## Progressive Disclosure (`agent_docs/`)

- `agent_docs/memory/state.md` — Cold-start snapshot (read on every session start/handoff).
- `agent_docs/memory/decisions.md` — Global ADRs (`ADR-001`–`ADR-008`).
- `agent_docs/memory/open_questions.md` — Open blockers/authorizations (`Q-001`–`Q-006`) and resolved archive.
- `agent_docs/memory/worklog.md` — Chronological session and handoff log.
- `agent_docs/memory/audit_log.md` — Commit-level change and verification audit trail.
- `agent_docs/plans/README.md` — Multi-plan registry, workflow, and reusable plan template.
- `agent_docs/plans/0001-mirror-manager-mvp.md` — Active phased MVP plan.
- `agent_docs/planning_protocol.md` — Multi-plan, memory, blocker, verification, and audit protocol.
- `agent_docs/git_workflow.md` — Conventional Commits rules and allowed scopes.
- `agent_docs/architecture.md`, `agent_docs/mirror_protocol.md`, `agent_docs/security_and_auth.md`, `agent_docs/ui_and_docs.md` — Core engineering specs.
