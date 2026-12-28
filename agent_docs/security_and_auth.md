# Security & Authentication Design

## Username-Only Authentication

- No email addresses and no phone numbers exist on `User`, migrations, forms, or recovery flows.
- Mark `username` with `#[auth(username)]` on `User` and normalize with `#[transform(lowercase)]` on login and user-creation inputs.
- No public self-registration routes exist. Bootstrap the initial administrator via CLI (`laravel admin:create`, Phase 2).
- Store roles on `User` (e.g., `admin`, `maintainer`) and authorize every admin endpoint with `#[policy]` checks; prevent admins from disabling/deleting themselves or removing the last active admin.

## Mandatory Google Authenticator (TOTP) 2FA

- Add nullable `two_factor` text column to `users` and `#[serde(skip)] pub two_factor: Option<Encrypted<TwoFactorCredentials>>` on `User`.
- Use Laravel for Rust's built-in `TwoFactor<User>` authenticator flow (TOTP QR SVG + manual secret + 8 one-time recovery codes).
- Zero email or SMS 2FA channels.
- Enforce enrollment globally via `RequireTwoFactorEnrolled` middleware (Phase 2): any authenticated user with `!user.has_two_factor()` is blocked from all `/api/admin/*` endpoints and may only access:
  - `/api/auth/me`
  - `/api/auth/logout`
  - `/api/auth/two-factor/setup`
  - `/api/auth/two-factor/confirm`
- Type password and TOTP/recovery `code` fields as `laravel::hash::Password` so secrets never leak into logs or old input.
- Keep `auth.attempt` and `two_factor.challenge` throttled (5 attempts/minute default).

## Strict Cookie & Session Policy

Configured in `src/config/session.rs` and `.env.example`:
- `SESSION_DRIVER=database` — Server-side session table so logout, disable, and 2FA reset revoke sessions immediately.
- `SESSION_ENCRYPT=true` — Encrypts session payloads stored in SQLite.
- `SESSION_HTTP_ONLY=true` — Hides session cookies from JavaScript.
- `SESSION_SAME_SITE=strict` — Blocks cross-site cookie transmission completely.
- `SESSION_SECURE_COOKIE` — Automatically `true` whenever `APP_URL` starts with `https://`; set explicitly to `true` in production behind TLS termination.
- `EncryptCookies` encrypts and signs all `web` cookies (and stateful API cookies).
- Regenerate session ID and CSRF token on login, 2FA verification, and logout.

## CSRF & Defense in Depth

- `PreventRequestForgery` runs on `web` and `stateful_api()` routes; SolidJS sends `X-XSRF-TOKEN` (or `X-CSRF-TOKEN` from `<meta name="csrf-token">`) on every mutating request.
- Protect sensitive admin actions (resetting another user's 2FA, rotating/removing signing keys, deleting extensions/users) with `RequirePassword`.
- Add strict response headers middleware (Phase 2): `Content-Security-Policy`, `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`.
- Log security-critical actions (`login`, `logout`, `2fa.enrolled`, `2fa.reset`, `user.*`, `key.*`, `release.*`, `mirror.*`) to `audit_events`.
