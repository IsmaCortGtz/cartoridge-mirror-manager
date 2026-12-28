# Open Questions & Pending Authorizations

Items requiring user confirmation or authorization before executing blocked steps. Follow `agent_docs/planning_protocol.md` when resolving.

---

## Open Questions

### Q-001: Project license
- **Type**: `authorization`
- **Status**: `open`
- **Plan / Blocks**: `0001/P0.4`
- **Context**: The Laravel for Rust starter ships `LICENSE.md` under `MIT`. The sibling app `../CartoRidge` is licensed under `GPL-3.0-only`.
- **Options**:
  1. Keep `MIT` (starter default).
  2. Switch to `GPL-3.0-only` to match `../CartoRidge`.
  3. Another license specified by the user.
- **Recommendation**: Switch to `GPL-3.0-only` if you want unified copyleft licensing with CartoRidge, or confirm `MIT` for a permissive self-hosted server.

### Q-002: Mirror topology (single vs multi-mirror / channels)
- **Type**: `decision`
- **Status**: `open`
- **Plan / Blocks**: `0001/P1.2`, `0001/P4.1`
- **Context**: CartoRidge can point to one or more `repository.json` URLs (e.g., official, beta, community).
- **Options**:
  1. Single mirror only (`/mirror/repository.json`).
  2. Multi-mirror/channels (`/mirror/{slug}/repository.json` plus a default mirror at `/mirror/repository.json`).
- **Recommendation**: Support multi-mirror/channels with a default mirror at `/mirror/repository.json` (minimal schema overhead via `mirrors` table and cleanly supports `stable`/`beta` channels).

### Q-003: Mirror access control (public vs optional read token)
- **Type**: `decision`
- **Status**: `open`
- **Plan / Blocks**: `0001/P1.2`, `0001/P4.1`
- **Context**: `react-native-extended`'s `RepositoryConfig` supports custom HTTP `headers`, allowing private mirrors if desired, while public community mirrors require no auth.
- **Options**:
  1. Always public read-only `/mirror/...` endpoints.
  2. Per-mirror toggle: public read-only by default, or private requiring a hashed bearer/header token.
- **Recommendation**: Per-mirror toggle defaulting to public read-only with optional read token support for private self-hosted instances.

### Q-004: User onboarding, roles, and first-login flow
- **Type**: `authorization`
- **Status**: `open`
- **Plan / Blocks**: `0001/P1.1`, `0001/P2.1`
- **Context**: Self-hosted admin servers with no email/phone should avoid public signup.
- **Options**:
  1. CLI bootstrap (`laravel admin:create`), zero public signup, `admin` and `maintainer` roles, forced password change on admin-created accounts, and mandatory Google Authenticator 2FA enrollment on first login.
  2. Single `admin` role only (all users have full privileges).
- **Recommendation**: Option 1 (`laravel admin:create`, zero public signup, `admin` + `maintainer` roles, forced password change + forced TOTP enrollment on first login).

### Q-005: Ed25519 package signing scope
- **Type**: `decision`
- **Status**: `open`
- **Plan / Blocks**: `0001/P3.1`
- **Context**: Extensions may already be signed with `rnx pack --key` (`manifest.sig`).
- **Options**:
  1. Verify pre-signed `.zip` archives only (store/pin trusted public keys in DB; never hold private signing keys on the server).
  2. Also support optional server-side Ed25519 signing using an encrypted key stored on the server.
- **Recommendation**: Option 1 (verify-only) for MVP so compromise of the mirror server never exposes author signing private keys.

### Q-006: Frontend package manager & `/docs` visibility
- **Type**: `decision`
- **Status**: `open`
- **Plan / Blocks**: `0001/P0.4`, `0001/P5.1`
- **Context**: The starter uses `npm` + `package-lock.json` (`../CartoRidge` uses `pnpm`). Also, human docs at `/docs` can be public or restricted behind login.
- **Options**:
  1. Keep `npm` + `vite-plus` (already working cleanly) and make `/docs` **public** (anyone can read setup and mirror docs).
  2. Migrate to `pnpm` and/or gate `/docs` behind login + 2FA.
- **Recommendation**: Keep `npm` + `vite-plus` (matches Laravel Rust CI starter with zero churn) and make `/docs` **public** so CartoRidge users and operators can read mirror docs without signing in.

---

## Resolved Questions

*(None yet.)*
