# Self-Hosted Deployment

CartoRidge Mirror Manager is designed to run on a single small server or container with persistent disk storage for SQLite and Laravel Storage.

## Production Checklist

1. Set `APP_ENV=production` and `APP_DEBUG=false`.
2. Generate and back up a stable `APP_KEY`—rotating or losing it invalidates encrypted sessions and encrypted 2FA secrets.
3. Set `APP_URL=https://mirror.example.com` and `SESSION_SECURE_COOKIE=true`.
4. Keep `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `SESSION_HTTP_ONLY=true`, and `SESSION_SAME_SITE=strict`.
5. Build frontend assets with `npm run build` and compile the Rust binary with `cargo build --release`.
6. Run `laravel migrate --force` before starting the server.
7. Terminate TLS at a reverse proxy (Caddy, Nginx, or Traefik) forwarding `Host`, `X-Forwarded-For`, and `X-Forwarded-Proto`.

## Reverse Proxy Example (Caddy)

```caddyfile
mirror.example.com {
    reverse_proxy 127.0.0.1:8000
}
```

Ensure large `.zip` extension uploads are permitted by your reverse proxy body-size limit (e.g., `client_max_body_size` in Nginx).

## Backups

All persistent state lives in two places inside `storage/app/`:

1. **SQLite database**: `storage/app/database.sqlite` (including `-wal` / `-shm` files if active). Use SQLite's online backup command for consistent snapshots:

   ```sh
   sqlite3 storage/app/database.sqlite ".backup /backups/mirror-$(date +%F).sqlite"
   ```

2. **Laravel Storage files**: `storage/app/private/` (and the dedicated `mirror` disk once configured in Phase 1). Back up this directory alongside the database snapshot.

Keep your `APP_KEY` in a separate secure secret store—without it, restored 2FA secrets in SQLite cannot be decrypted.
