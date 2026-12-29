# Authentication & Two-Factor Security

RN-Extended Mirror Manager uses strict, self-contained authentication designed for private self-hosted deployments with zero external dependencies.

## Design Principles

- **Username + Password only**: User accounts do **not** store email addresses or phone numbers.
- **No public signup**: Accounts are created via CLI bootstrap (`laravel admin:create`) or by an existing administrator.
- **Mandatory TOTP 2FA**: Every account must enroll a TOTP authenticator app compatible with **Google Authenticator** (or any RFC 6238 app such as Aegis, FreeOTP, or 1Password). Email and SMS codes are intentionally unsupported.
- **Recovery codes**: Confirming 2FA generates 8 single-use recovery codes for emergency access if a device is lost.
- **Roles**: `admin` (full control over mirrors, users, signing keys, and audit logs) and `maintainer` (extension and release management).

## Bootstrapping the First Admin

On bare-metal / local setups:

```sh
laravel admin:create
```

On Docker setups:

```sh
docker compose exec app /app/rn-extended-mirror-manager admin:create
```

## Login & Enrollment Flow

1. Sign in with `username` and `password` (`POST /api/auth/login`).
2. If the account was created by an admin with a temporary password, you are prompted to change it before continuing.
3. If 2FA is **not** enrolled yet, the server restricts your session to `/setup-2fa` until you scan the QR code (or enter the manual secret) and verify a 6-digit code.
4. Once enrolled, every subsequent login requires a valid 6-digit TOTP code or unused recovery code (`POST /api/auth/two-factor-challenge`).
5. Login and 2FA challenge endpoints are rate-limited to prevent brute-force guessing.

## Strict Cookie Policy

All browser sessions rely on encrypted, strict cookies rather than `localStorage` tokens:

| Attribute | Value | Purpose |
| --- | --- | --- |
| `HttpOnly` | Always enabled | Prevents browser JavaScript from reading session cookies |
| `SameSite` | `Strict` | Blocks cross-site cookie transmission |
| `Secure` | Auto from `APP_URL` (`true` on `https://`) | Prevents cookie leakage over plain HTTP |
| `SESSION_DRIVER` | `database` | Enables immediate server-side revocation on logout/disable |
| `SESSION_ENCRYPT` | `true` | Encrypts session payloads inside SQLite using `APP_KEY` |
| CSRF | `XSRF-TOKEN` / `X-XSRF-TOKEN` | Protects mutating API requests |

## Troubleshooting

- **6-digit TOTP code rejected**: Authenticator apps depend on accurate UTC system time. Verify NTP clock synchronization on both the server/container and your phone.
- **Lost authenticator device**: Sign in using one of your 8 single-use recovery codes, then re-enroll a new authenticator app. If all recovery codes are lost, ask another `admin` to reset your 2FA.
- **Stuck on login page after entering password**: Verify `APP_URL` matches your browser's scheme and port exactly. Over plain HTTP local testing, set `SESSION_SECURE_COOKIE=false`.
- **Rotated or lost `APP_KEY`**: Encrypted sessions and TOTP secrets cannot be decrypted without the original `APP_KEY`. Restore it from backup.
