# Git Workflow & Commit Convention

All commit messages, branch names, and PR descriptions MUST be written in **English**.

## Conventional Commits Format

```text
<type>(<scope>): <short imperative summary>
```

Keep subject lines under 72 characters, lowercase after the colon, and without a trailing period.

### Allowed Types

| Type | Usage |
| --- | --- |
| `feat` | New user-facing or API feature |
| `fix` | Bug fix or security/validation patch |
| `docs` | Documentation, `AGENTS.md`, `agent_docs/*`, `docs/*`, or `README.md` |
| `refactor` | Code restructuring with no behavior change |
| `test` | Feature, unit, contract, or security tests |
| `perf` | Query, caching, or streaming optimization |
| `build` | Dependencies, toolchain, or config changes |
| `ci` | CI/CD workflow changes |
| `chore` | Repository housekeeping with no app behavior change |

### Allowed Scopes

| Scope | Area |
| --- | --- |
| `core` | App bootstrap, config, middleware wiring |
| `auth` | Session login/logout, CSRF, cookies, password confirmation |
| `2fa` | Mandatory Google Authenticator (TOTP) enrollment and challenge |
| `users` | Admin user management and roles |
| `extensions` | Extension metadata and CRUD |
| `releases` | `.zip` upload, inspection, SemVer lifecycle, deprecation |
| `mirror` | Stateless `/mirror/...` endpoints and `repository.json` generation |
| `storage` | Laravel Storage disks, asset extraction, garbage collection |
| `docs-app` | In-app `/docs` portal backend and Markdown renderer |
| `ui` | SolidJS SPA shell, components, routes, and screens |
| `db` | SQLite configuration, migrations, models, factories |
| `ci` | GitHub Actions workflows |
| `docs` | Human-readable docs under `docs/` |
| `guides` | Markdown guides batch updates under `docs/` |
| `agents` | `AGENTS.md`, `agent_docs/memory/*`, core specs |
| `plans` | `agent_docs/plans/*` multi-plan system |
| `readme` | `README.md` and `assets/logo.svg` |
| `repo` | Repository initialization and baseline config |

## Atomic Commit Rules

1. **Commit frequently in small units**: One logical change per commit so history stays easy to inspect and revert.
2. **Never commit secrets**: Confirm `.env`, SQLite database files, and uploaded packages are ignored.
3. **Verify before committing**: Run relevant Rust and/or frontend checks before every code commit.
4. **Audit every commit**: Record each commit SHA and verification result in `agent_docs/memory/audit_log.md`.
