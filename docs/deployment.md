# Self-Hosted Deployment

CartoRidge Mirror Manager is designed to run on a single small server or container with persistent disk storage for SQLite and Laravel Storage.

## Production Checklist

1. Set `APP_ENV=production` and `APP_DEBUG=false`.
2. Generate and back up a stable `APP_KEY`—rotating or losing it invalidates encrypted sessions, encrypted 2FA secrets, and server-managed Ed25519 private signing keys.
3. Set `APP_URL=https://mirror.example.com` and `SESSION_SECURE_COOKIE=true`.
4. Keep `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `SESSION_HTTP_ONLY=true`, and `SESSION_SAME_SITE=strict`.
5. Build frontend assets with `npm run build` and compile the Rust binary with `cargo build --release`.
6. Run `laravel migrate --force` before starting the server.
7. Bootstrap the first administrator account with `laravel admin:create` (there is no public signup route).
8. Terminate TLS at a reverse proxy (Caddy, Nginx, or Traefik) forwarding `Host`, `X-Forwarded-For`, and `X-Forwarded-Proto`.

## Reverse Proxy Example (Caddy)

```caddyfile
mirror.example.com {
    reverse_proxy 127.0.0.1:8000
}
```

## Reverse Proxy Example (Nginx)

```nginx
server {
    listen 443 ssl http2;
    server_name mirror.example.com;

    client_max_body_size 300M;

    location / {
        proxy_pass http://127.0.0.1:8000;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

Ensure large `.zip` extension uploads are permitted by your reverse proxy body-size limit (at least matching `MIRROR_MAX_ARCHIVE_BYTES` / per-mirror `max_archive_bytes`).

## systemd Service Example

```ini
[Unit]
Description=CartoRidge Mirror Manager
After=network.target

[Service]
Type=simple
User=cartoridge
WorkingDirectory=/opt/cartoridge-mirror-manager
EnvironmentFile=/opt/cartoridge-mirror-manager/.env
ExecStart=/opt/cartoridge-mirror-manager/target/release/cartoridge-mirror-manager serve --host 127.0.0.1 --port 8000
Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
```

## Backups

All persistent state lives inside `storage/app/`:

1. **SQLite database**: `storage/app/database.sqlite` (including `-wal` / `-shm` files if active). Use SQLite's online backup command for consistent snapshots:

   ```sh
   sqlite3 storage/app/database.sqlite ".backup /backups/mirror-$(date +%F).sqlite"
   ```

2. **Mirror storage disk**: `storage/app/mirror/` (configured via `MIRROR_STORAGE_ROOT`), containing `.zip` release archives and extracted cover/icon assets. Back up this directory alongside the database snapshot.

Keep your `APP_KEY` in a separate secure secret store—without it, restored 2FA secrets and server-managed Ed25519 private keys in SQLite cannot be decrypted.
