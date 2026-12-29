# Self-Hosted Deployment

RN-Extended Mirror Manager runs on a single small VPS, homelab server, or container with persistent disk storage for SQLite and Laravel Storage. For container-based deployments, see [Docker & Compose](./docker.md).

## Production Checklist

1. Set `APP_ENV=production` and `APP_DEBUG=false`.
2. Generate and back up a stable `APP_KEY`—rotating or losing it invalidates encrypted sessions, encrypted 2FA secrets, and server-managed Ed25519 private signing keys.
3. Set `APP_URL` to your exact public origin including any non-standard port (for example `https://mirror.example.com` or `https://mirror.example.com:8443`).
4. Set `SESSION_SECURE_COOKIE=true` when serving over HTTPS.
5. Keep `SESSION_DRIVER=database`, `SESSION_ENCRYPT=true`, `SESSION_HTTP_ONLY=true`, and `SESSION_SAME_SITE=strict`.
6. Build frontend assets with `npm run build` and compile the Rust binary with `cargo build --release`.
7. Run `laravel migrate --force` before starting the server.
8. Bootstrap the first administrator account with `laravel admin:create` (there is no public signup route).
9. Terminate TLS at a reverse proxy forwarding `Host` (including port), `X-Forwarded-For`, and `X-Forwarded-Proto`.

## Reverse Proxy Examples

### Nginx (with Mirror Caching & Custom Port Support)

Nginx can safely cache public `/mirror/*` responses while honoring the app's `Cache-Control: private, no-store` header on token-protected mirrors and bypassing cache whenever an `Authorization` header is present:

```nginx
proxy_cache_path /var/cache/nginx/mirror levels=1:2 keys_zone=mirror_cache:10m max_size=2g inactive=24h use_temp_path=off;

server {
    listen 443 ssl;
    http2 on;
    server_name mirror.example.com;

    ssl_certificate /etc/letsencrypt/live/mirror.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/mirror.example.com/privkey.pem;

    # Match or exceed per-mirror max_archive_bytes for .zip uploads
    client_max_body_size 300M;

    location /mirror/ {
        proxy_pass http://127.0.0.1:8000;
        proxy_http_version 1.1;
        proxy_set_header Connection "";
        # Use $http_host (not $host) so non-standard ports like :8443 are preserved
        proxy_set_header Host $http_host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;

        proxy_cache mirror_cache;
        proxy_cache_key "$scheme$http_host$request_uri";
        proxy_cache_use_stale error timeout updating http_500 http_502 http_503 http_504;
        proxy_cache_lock on;
        proxy_cache_bypass $http_authorization;
        proxy_no_cache $http_authorization;

        add_header X-Cache-Status $upstream_cache_status always;
    }

    location / {
        proxy_pass http://127.0.0.1:8000;
        proxy_http_version 1.1;
        proxy_set_header Connection "";
        proxy_set_header Host $http_host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;

        proxy_cache off;
    }
}
```

Test and verify cache behavior:

```sh
sudo nginx -t && sudo systemctl reload nginx

# First call -> MISS, second call -> HIT
curl -sI https://mirror.example.com/mirror/repository.json | grep -i x-cache-status
curl -sI https://mirror.example.com/mirror/repository.json | grep -i x-cache-status

# Authenticated request -> BYPASS
curl -sI -H "Authorization: Bearer test" https://mirror.example.com/mirror/repository.json | grep -i x-cache-status
```

### Caddy (Automatic HTTPS)

Standard port `443`:

```caddyfile
mirror.example.com {
    reverse_proxy 127.0.0.1:8000
}
```

Custom HTTPS port (`8443`):

```caddyfile
mirror.example.com:8443 {
    reverse_proxy 127.0.0.1:8000
}
```

### Traefik (Docker Labels)

```yaml
services:
  app:
    image: ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest
    labels:
      - "traefik.enable=true"
      - "traefik.http.routers.rn-extended.rule=Host(`mirror.example.com`)"
      - "traefik.http.routers.rn-extended.entrypoints=websecure"
      - "traefik.http.routers.rn-extended.tls.certresolver=letsencrypt"
      - "traefik.http.services.rn-extended.loadbalancer.server.port=8000"
```

## Deploying Without TLS (Trusted LAN / Tailscale)

When running on plain HTTP inside a private network (for example port `8080`):

- Set `APP_URL=http://192.168.1.50:8080`
- Set `SESSION_SECURE_COOKIE=false`
- Ensure your reverse proxy (if used) sends `X-Forwarded-Proto http` and `Host $http_host`.

Never expose an unencrypted admin console directly to the public internet.

## systemd Service Example

```ini
[Unit]
Description=RN-Extended Mirror Manager
After=network.target

[Service]
Type=simple
User=rn-extended
WorkingDirectory=/opt/rn-extended-mirror-manager
EnvironmentFile=/opt/rn-extended-mirror-manager/.env
ExecStart=/opt/rn-extended-mirror-manager/target/release/rn-extended-mirror-manager serve --host 127.0.0.1 --port 8000
Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
```

Enable and start:

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now rn-extended-mirror-manager
sudo journalctl -u rn-extended-mirror-manager -f
```

## Backups & Restore

All persistent state lives inside `storage/app/`:

1. **SQLite database** (`storage/app/database.sqlite`): use SQLite's online backup command for consistent WAL snapshots:

   ```sh
   sqlite3 storage/app/database.sqlite ".backup /backups/mirror-$(date +%F).sqlite"
   ```

2. **Mirror storage disk** (`storage/app/mirror/`, configured via `MIRROR_STORAGE_ROOT`):

   ```sh
   tar -czf "/backups/mirror-files-$(date +%F).tar.gz" -C storage/app mirror
   ```

3. **Restore**: stop the service, replace `storage/app/database.sqlite` (removing stale `-wal`/`-shm` files), extract `mirror/` back into `storage/app/`, ensure file ownership matches the service user, and start the service again.

Keep `APP_KEY` in a separate secure secret store—without it, restored 2FA secrets and server-managed Ed25519 private keys cannot be decrypted.
