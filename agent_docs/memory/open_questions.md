# Open Questions & Pending Authorizations

Items requiring user confirmation or authorization before executing blocked steps. Follow `agent_docs/planning_protocol.md` when resolving.

---

## Open Questions

*(None — all `Q-001`–`Q-006` resolved on `2026-12-28`.)*

---

## Resolved Questions

### Q-001: Project license
- **Type**: `authorization`
- **Status**: `resolved` (`2026-12-28`)
- **Unblocked**: `0001/P0.4`
- **Resolution**: Switched to **`GPL-3.0-only`** (verbatim `LICENSE` matching `../CartoRidge`, removed `LICENSE.md`). Recorded in `ADR-009`.

### Q-002: Mirror topology (single vs multi-mirror / channels)
- **Type**: `decision`
- **Status**: `resolved` (`2026-12-28`)
- **Unblocked**: `0001/P1.2`, `0001/P4.1`
- **Resolution**: Support **configurable multi-mirror / channels** (`/mirror/{slug}/repository.json` plus a configurable default mirror at `/mirror/repository.json`). Recorded in `ADR-010`.

### Q-003: Mirror access control (public vs optional read token)
- **Type**: `decision`
- **Status**: `resolved` (`2026-12-28`)
- **Unblocked**: `0001/P1.2`, `0001/P4.1`
- **Resolution**: **Configurable per mirror** (public read-only by default, or private requiring a hashed read token). Keep settings broadly configurable without overcomplicating the UI/UX. Recorded in `ADR-010`.

### Q-004: User onboarding, roles, and first-login flow
- **Type**: `authorization`
- **Status**: `resolved` (`2026-12-28`)
- **Unblocked**: `0001/P1.1`, `0001/P2.1`
- **Resolution**: Bootstrap initial admin via **CLI** (`laravel admin:create`), **zero public signup**, `admin` and `maintainer` roles, forced password change on admin-created accounts, and mandatory Google Authenticator TOTP 2FA on first login. Recorded in `ADR-011`.

### Q-005: Ed25519 package signing scope
- **Type**: `decision`
- **Status**: `resolved` (`2026-12-28`)
- **Unblocked**: `0001/P3.1`
- **Resolution**: Support **both** pre-signed `.zip` verification **and** optional server-side Ed25519 signing. For a new package with server-side signing enabled, the system securely generates an Ed25519 keypair, encrypts the private key at rest with Laravel `APP_KEY`, and publishes the public key in `repository.json`. Recorded in `ADR-012`.

### Q-006: Frontend package manager & `/docs` visibility
- **Type**: `decision`
- **Status**: `resolved` (`2026-12-28`)
- **Unblocked**: `0001/P0.4`, `0001/P5.1`
- **Resolution**: **`/docs` is public** (since the project itself is open source). Keep **`npm` + `vite-plus`**. Recorded in `ADR-013`.
