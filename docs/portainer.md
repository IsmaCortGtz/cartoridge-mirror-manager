# Portainer Deployment

This guide covers deploying RN-Extended Mirror Manager through **Portainer → Stacks → Add stack → Web editor**, including split ports (private VPN admin console + public mirror-only listener), custom TLS certificates, and Let's Encrypt (Certbot) mounts.

For standard CLI `docker run` / `docker compose` workflows, image architecture tags, upgrades, and backups, see [Docker & Compose](./docker.md).

## Stack Environment Variables

In Portainer's **Web editor**, you cannot run shell `export` commands or reference relative `./nginx/...` paths directly. Instead, generate a stable `APP_KEY` in any terminal:

```sh
echo "base64:$(openssl rand -base64 32)"
```

Then add these variables in Portainer's **Environment variables** section for the stack:

| Variable | Example Value | Description |
| --- | --- | --- |
| `APP_NAME` | `RN-Extended Mirror Manager` | Optional override: baked into the image `ENV` by default, so only add it to the stack `environment:` / **Environment variables** if you want a custom browser tab title |
| `APP_KEY` | `base64:REPLACE_WITH_GENERATED_KEY` | Required encryption key for sessions, 2FA secrets, and Ed25519 keys |
| `ADMIN_BIND_IP` | `100.64.0.10` | Private VPN/LAN interface IP (for example WireGuard or Tailscale) |
| `ADMIN_PORT` | `8080` | Host port for the admin console, API, and docs |
| `MIRROR_BIND_IP` | `0.0.0.0` | Public interface IP for `/mirror/*` |
| `MIRROR_PORT` | `8081` | Public HTTP port (used by HTTP stacks only) |
| `MIRROR_HTTPS_PORT` | `443` | Public HTTPS port (used by TLS stacks only) |
| `APP_URL` | `http://100.64.0.10:8080` | Exact origin of the admin console including scheme and port |
| `APP_HOST_HEADER` | `100.64.0.10:8080` | Exact `host:port` from `APP_URL` forwarded by the public mirror block |

### Why Both `APP_URL` and `APP_HOST_HEADER`?

They serve two different containers in a split-port setup:

- **`APP_URL` (used by `app`)**: The full origin of the admin console **including the scheme** (`http://` or `https://`), host/IP, and port if non-standard (for example `http://100.64.0.10:8080`). In production, Laravel for Rust enforces strict `Host` validation against `APP_URL`, manages cookies/CSRF using that origin, and uses it as the fallback base URL when a mirror has no `public_url` set.
- **`APP_HOST_HEADER` (used by `nginx`)**: **Only** the `host:port` part of `APP_URL`, **without** `http://` or `https://` (for example `100.64.0.10:8080`). Public mirror clients arrive with a different `Host` header (such as `mirror.example.com` or `vps.example.com:8443`), which `app` would reject with `400 Bad Request`. Nginx uses `proxy_set_header Host ${APP_HOST_HEADER};` on the public `/mirror/` block so `app` accepts those requests.

To prevent `repository.json` from pointing public download links at your private VPN `APP_URL`, set each mirror's **Public URL override** (for example `https://mirror.example.com`) inside **Mirrors & Keys**.

> [!IMPORTANT]
> Never lose or rotate `APP_KEY` without a migration plan. It encrypts active sessions, TOTP 2FA secrets, and server-managed Ed25519 private signing keys stored in SQLite.

## HTTP Deployments (No TLS)

Use these options when running behind an existing TLS-terminating proxy or inside a trusted VPN/LAN.

### Option A — Single-YAML Stack with Inline `configs:` (Compose v2.23+)

Paste everything into Portainer's **Web editor** without creating any files on the host. Inside `content: |`, escape every `$` as `$$` so Docker Compose does not interpolate Nginx variables:

```yaml
services:
    app:
        image: ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest
        restart: unless-stopped
        expose:
            - '8000'
        environment:
            APP_ENV: production
            APP_DEBUG: 'false'
            APP_KEY: ${APP_KEY}
            APP_URL: ${APP_URL}
            AUTO_MIGRATE: 'true'
            SESSION_DRIVER: database
            SESSION_ENCRYPT: 'true'
            SESSION_HTTP_ONLY: 'true'
            SESSION_SAME_SITE: strict
            SESSION_SECURE_COOKIE: 'false'
        volumes:
            - mirror_data:/app/storage/app

    nginx:
        image: nginx:1.27-alpine
        restart: unless-stopped
        depends_on:
            - app
        ports:
            - '${ADMIN_BIND_IP}:${ADMIN_PORT:-8080}:8080'
            - '${MIRROR_BIND_IP:-0.0.0.0}:${MIRROR_PORT:-8081}:8081'
        environment:
            APP_HOST_HEADER: ${APP_HOST_HEADER}
            NGINX_ENVSUBST_FILTER: APP_HOST_HEADER
        configs:
            - source: nginx_split_ports
              target: /etc/nginx/templates/default.conf.template
        volumes:
            - nginx_cache:/var/cache/nginx/mirror

configs:
    nginx_split_ports:
        content: |
            proxy_cache_path /var/cache/nginx/mirror levels=1:2 keys_zone=mirror_cache:10m max_size=2g inactive=24h use_temp_path=off;
            upstream rn_extended_app {
                server app:8000;
                keepalive 16;
            }
            server {
                listen 8080;
                listen [::]:8080;
                server_name _;
                client_max_body_size 300M;
                location / {
                    proxy_pass http://rn_extended_app;
                    proxy_http_version 1.1;
                    proxy_set_header Connection "";
                    proxy_set_header Host $$http_host;
                    proxy_set_header X-Real-IP $$remote_addr;
                    proxy_set_header X-Forwarded-For $$proxy_add_x_forwarded_for;
                    proxy_set_header X-Forwarded-Proto $$scheme;
                    proxy_cache off;
                }
            }
            server {
                listen 8081;
                listen [::]:8081;
                server_name _;
                location /mirror/ {
                    proxy_pass http://rn_extended_app;
                    proxy_http_version 1.1;
                    proxy_set_header Connection "";
                    proxy_set_header Host $${APP_HOST_HEADER};
                    proxy_set_header X-Real-IP $$remote_addr;
                    proxy_set_header X-Forwarded-For $$proxy_add_x_forwarded_for;
                    proxy_set_header X-Forwarded-Proto $$scheme;
                    proxy_cache mirror_cache;
                    proxy_cache_key "$$scheme$$http_host$$request_uri";
                    proxy_cache_use_stale error timeout updating http_500 http_502 http_503 http_504;
                    proxy_cache_lock on;
                    proxy_cache_bypass $$http_authorization;
                    proxy_no_cache $$http_authorization;
                    add_header X-Cache-Status $$upstream_cache_status always;
                }
                location / {
                    return 404;
                }
            }

volumes:
    mirror_data:
    nginx_cache:
```

### Option B — Absolute Host Path Bind Mount

For older Docker/Portainer versions without inline `configs:`, save `docker/nginx/split-ports.conf.template` on the host (for example `/opt/rn-extended-mirror/nginx/split-ports.conf.template`) and mount it using an absolute path in the `nginx` service:

```yaml
volumes:
    - /opt/rn-extended-mirror/nginx/split-ports.conf.template:/etc/nginx/templates/default.conf.template:ro
    - nginx_cache:/var/cache/nginx/mirror
```

## HTTPS / TLS Deployments

Use these options when exposing `/mirror/*` publicly over HTTPS while keeping the admin console restricted to your VPN interface.

### Option A — Existing Certificate Files on Host

Place your TLS certificate and Nginx template (from `docker/nginx/split-ports-tls.conf.template`) on the host:

```text
/opt/rn-extended-mirror/
├── certs/
│   ├── fullchain.pem
│   └── privkey.pem
└── nginx/
    └── split-ports-tls.conf.template
```

Deploy this stack in Portainer's **Web editor**:

```yaml
services:
    app:
        image: ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest
        restart: unless-stopped
        expose:
            - '8000'
        environment:
            APP_ENV: production
            APP_DEBUG: 'false'
            APP_KEY: ${APP_KEY}
            APP_URL: ${APP_URL}
            AUTO_MIGRATE: 'true'
            SESSION_DRIVER: database
            SESSION_ENCRYPT: 'true'
            SESSION_HTTP_ONLY: 'true'
            SESSION_SAME_SITE: strict
            SESSION_SECURE_COOKIE: ${SESSION_SECURE_COOKIE:-false}
        volumes:
            - mirror_data:/app/storage/app

    nginx:
        image: nginx:1.27-alpine
        restart: unless-stopped
        depends_on:
            - app
        ports:
            - '${ADMIN_BIND_IP}:${ADMIN_PORT:-8080}:8080'
            - '${MIRROR_BIND_IP:-0.0.0.0}:${MIRROR_HTTPS_PORT:-443}:443'
        environment:
            APP_HOST_HEADER: ${APP_HOST_HEADER}
            NGINX_ENVSUBST_FILTER: APP_HOST_HEADER
        volumes:
            - /opt/rn-extended-mirror/nginx/split-ports-tls.conf.template:/etc/nginx/templates/default.conf.template:ro
            - /opt/rn-extended-mirror/certs:/etc/nginx/certs:ro
            - nginx_cache:/var/cache/nginx/mirror

volumes:
    mirror_data:
    nginx_cache:
```

> [!NOTE]
> Keep `SESSION_SECURE_COOKIE: 'false'` only while the private VPN admin listener (`8080`) runs over plain HTTP. If you also enable TLS on the admin listener, set `SESSION_SECURE_COOKIE: 'true'`.

### Option B — Let's Encrypt (Certbot) Certificates

> [!WARNING]
> **Do not create symlinks inside your Portainer directory pointing to `/etc/letsencrypt/live/...`.**
> Docker cannot follow symlinks that escape the mounted directory, and Certbot's files in `/etc/letsencrypt/live/<domain>/` are themselves relative symlinks to `../../archive/<domain>/`. Mounting only `live/<domain>/` or symlinking them elsewhere leaves broken links inside the container.

Instead, mount the entire `/etc/letsencrypt` directory **read-only** into the `nginx` container:

```yaml
volumes:
    - /opt/rn-extended-mirror/nginx/split-ports-tls.conf.template:/etc/nginx/templates/default.conf.template:ro
    - /etc/letsencrypt:/etc/letsencrypt:ro
    - nginx_cache:/var/cache/nginx/mirror
```

Then update the certificate paths in `/opt/rn-extended-mirror/nginx/split-ports-tls.conf.template` to point directly at `live/`:

```nginx
ssl_certificate /etc/letsencrypt/live/mirror.example.com/fullchain.pem;
ssl_certificate_key /etc/letsencrypt/live/mirror.example.com/privkey.pem;
```

**Why this works cleanly:**

- Both `live/` and `archive/` are visible inside the container, so Certbot's relative symlinks resolve properly.
- Nginx's master process reads certificates as `root` before dropping privileges, so you do not need to relax permissions on `/etc/letsencrypt`.
- After automatic Certbot renewals, reload Nginx without recreating the stack or copying files:

```sh
docker exec <nginx-container-name> nginx -s reload
```

## Bootstrapping the Admin User & Public URL

After deploying the stack, open the `app` container in Portainer → **Console** (`sh` → **Connect**) and run:

```sh
/app/rn-extended-mirror-manager admin:create
```

Once signed into the admin console:

1. Open **Mirrors & Keys**.
2. Set each mirror's **Public URL override** to your public mirror origin (for example `https://mirror.example.com`, or `https://mirror.example.com:8443` when using a non-standard port).
3. Save the setting so `repository.json` emits public download links instead of the private VPN `APP_URL`.
