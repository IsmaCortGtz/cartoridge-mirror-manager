# Authentication & Two-Factor Security

CartoRidge Mirror Manager uses strict, self-contained authentication designed for private self-hosted deployments.

## Design Principles

- **Username + Password only**: User accounts do **not** store email addresses or phone numbers.
- **No public signup**: Accounts are created via CLI bootstrap (`laravel admin:create`, planned Phase 2) or by an existing administrator.
- **Mandatory TOTP 2FA**: Every account must enroll a TOTP authenticator app compatible with **Google Authenticator** (or any RFC 6238 app such as Aegis, FreeOTP, or 1Password). Email and SMS codes are intentionally unsupported.
- **Recovery codes**: Confirming 2FA generates 8 single-use recovery codes for emergency access if a device is lost.

## Login & Enrollment Flow (Planned Phase 2 & 6)

1. Sign in with `username` and `password` (`POST /api/auth/login`).
2. If 2FA is **not** enrolled yet, the server keeps the user restricted to the onboarding flow (`/setup-2fa`) until they scan the QR code (or copy the manual secret) and verify a 6-digit code.
3. Once enrolled, every subsequent login requires a valid 6-digit TOTP code or unused recovery code (`POST /api/auth/two-factor-challenge`).
4. Login and 2FA challenge endpoints are rate-limited to prevent brute-force guessing.

## Strict Cookie Policy

All browser sessions rely on encrypted, strict cookies rather than `localStorage` tokens:

- **`HttpOnly`**: Scripts in the browser cannot read session cookies.
- **`SameSite=Strict`**: Browsers never send session cookies on cross-site requests.
- **`Secure`**: Enabled automatically when `APP_URL` starts with `https://` (set `SESSION_SECURE_COOKIE=true` explicitly behind a TLS proxy).
- **Server-side storage (`SESSION_DRIVER=database`)**: Logging out, disabling a user, or resetting 2FA immediately invalidates the active session in SQLite.
- **Encrypted payloads (`SESSION_ENCRYPT=true`)**: Session data written to SQLite is encrypted with `APP_KEY`.
- **CSRF protection**: Mutating requests to stateful API routes require Laravel's `XSRF-TOKEN` / `X-XSRF-TOKEN` header or same-origin `Sec-Fetch-Site`.
