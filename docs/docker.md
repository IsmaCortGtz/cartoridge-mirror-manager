# Docker & Compose

RN-Extended Mirror Manager publishes a minimal, multi-architecture container image to GitHub Container Registry (GHCR). The application image runs a single non-root Rust binary without Node.js, Cargo, or Nginx baked in.

```text
ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest
```

> [!TIP]
> Deploying via **Portainer Stacks** (including inline `configs:` and Let's Encrypt mounts)? See the dedicated [Portainer Deployment](./portainer.md) guide.

## Available Architectures & Tags

| Architecture | Native CI Runner | Tag Pattern |
| --- | --- | --- |
| `linux/amd64` | `ubuntu-latest` | `amd64-latest`, `amd64-<version>`, `amd64-sha-<short>` |
| `linux/arm64` | `ubuntu-24.04-arm` | `arm64-latest`, `arm64-<version>`, `arm64-sha-<short>` |
| Multi-arch manifest | Combined via `imagetools` | `latest`, `<version>` |

Images are built **natively** on each target architecture without QEMU emulation.

## Quick Start (`docker run`)

Generate a stable `APP_KEY` first and save it in a secret manager or `.env` file:

```sh
echo "base64:$(openssl rand -base64 32)"
```

Run the container on a custom host port (`8080` -> container `8000`) with a persistent volume:

```sh
docker run -d \
  --name rn-extended-mirror \
  --restart unless-stopped \
  -p 8080:8000 \
  -e APP_KEY="base64:REPLACE_WITH_GENERATED_KEY" \
  -e APP_URL="http://localhost:8080" \
  -e SESSION_SECURE_COOKIE="false" \
  -v rn_extended_mirror_data:/app/storage/app \
  ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest
```

Bootstrap the first administrator account (there is no public signup route):

```sh
docker exec -it rn-extended-mirror /app/rn-extended-mirror-manager admin:create
```

Verify the server is live:

```sh
curl -fsS http://localhost:8080/mirror/repository.json
curl -fsS -H "Accept: text/markdown" http://localhost:8080/docs | head -n 5
```

> [!IMPORTANT]
> Never lose or rotate `APP_KEY` without a migration plan. It encrypts active sessions, TOTP 2FA secrets, and server-managed Ed25519 private signing keys stored in SQLite.

> [!NOTE]
> In production mode, `APP_URL` must match the incoming `Host` header (including non-standard ports); mismatched hosts return `400 Bad Request`. A brand-new database returns `404 Not Found` on `/mirror/repository.json` until you create and set a default mirror in the admin console.

## Persistent Volumes

Everything stateful lives inside `/app/storage/app`:

| Container Path | Contents |
| --- | --- |
| `/app/storage/app/database.sqlite` | SQLite database (WAL mode: also `-wal` and `-shm` files) |
| `/app/storage/app/mirror/` | Uploaded `.zip` extension archives and extracted cover/icon assets |

You can mount either a named Docker volume (`mirror_data:/app/storage/app`) or a bind mount (`./data:/app/storage/app`). If using a bind mount on Linux, ensure UID/GID `10001:10001` can write to the host directory:

```sh
mkdir -p ./data/mirror
sudo chown -R 10001:10001 ./data
```

## Environment Variables

| Variable | Default | Description |
| --- | --- | --- |
| `APP_NAME` | `RN-Extended Mirror Manager` | Built into the image `ENV` by default; pass `-e APP_NAME="..."` (`docker run`) or add it under `environment:` in `compose.yml` only if you want to customize it |
| `APP_KEY` | *(required)* | Encryption key (`base64:...`) for sessions, 2FA secrets, and Ed25519 keys |
| `APP_URL` | `http://localhost:8000` | Public base URL including scheme and non-standard port (for example `https://mirror.example.com:8443`) |
| `APP_ENV` | `production` | Runtime environment |
| `APP_DEBUG` | `false` | Keep `false` in production |
| `APP_HOST` | `0.0.0.0` | Listen address inside the container |
| `APP_PORT` | `8000` | Listen port inside the container |
| `AUTO_MIGRATE` | `true` | Runs `migrate --force` automatically on container start when `true` |
| `SESSION_SECURE_COOKIE` | *(auto from `APP_URL`)* | Set `true` for HTTPS deployments; set `false` only for plain HTTP local/LAN tests |
| `DATABASE_URL` | `sqlite:///app/storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000` | SQLite DSN |
| `MIRROR_STORAGE_ROOT` | `/app/storage/app/mirror` | Directory for `.zip` archives and assets |

## HTTP Deployments (No TLS)

Use these templates for local testing, trusted LANs/VPNs, or behind an existing TLS-terminating reverse proxy (Caddy, Traefik, Cloudflare Tunnel, or host Nginx).

### Scenario 1 — Minimal HTTP on a Custom Port

Save as `compose.yml` (or use `docker/compose.minimal.yml` from the repository):

```yaml
services:
  app:
    image: ghcr.io/ismacortgtz/rn-extended-mirror-manager:latest
    restart: unless-stopped
    ports:
      - "${PORT:-8080}:8000"
    environment:
      APP_ENV: production
      APP_DEBUG: "false"
      APP_KEY: "${APP_KEY:?Set APP_KEY}"
      APP_URL: "${APP_URL:-http://localhost:8080}"
      AUTO_MIGRATE: "true"
      SESSION_DRIVER: database
      SESSION_ENCRYPT: "true"
      SESSION_HTTP_ONLY: "true"
      SESSION_SAME_SITE: strict
      SESSION_SECURE_COOKIE: "${SESSION_SECURE_COOKIE:-false}"
    volumes:
      - mirror_data:/app/storage/app

volumes:
  mirror_data:
```

Start and create your admin user:

```sh
export APP_KEY="base64:$(openssl rand -base64 32)"
export PORT=9090
export APP_URL="http://localhost:9090"

docker compose up -d
docker compose exec app /app/rn-extended-mirror-manager admin:create
```

### Scenario 2 — Nginx Mirror Cache (HTTP)

Adds a lightweight `nginx:1.27-alpine` sidecar in front of the app to cache public `/mirror/*` responses while keeping `/api/*`, admin pages, and `Authorization`-bearing requests completely uncached.

Using the repository's `docker/compose.nginx.yml`:

```sh
cd docker
export APP_KEY="base64:$(openssl rand -base64 32)"
export PORT=8080
export APP_URL="http://localhost:8080"

docker compose -f compose.nginx.yml up -d
docker compose -f compose.nginx.yml exec app /app/rn-extended-mirror-manager admin:create
```

#### Verifying Nginx Cache Behavior

```sh
# 1st request: populated into Nginx cache
curl -sI http://localhost:8080/mirror/repository.json | grep -i x-cache-status
# X-Cache-Status: MISS

# 2nd request: served directly from Nginx cache
curl -sI http://localhost:8080/mirror/repository.json | grep -i x-cache-status
# X-Cache-Status: HIT

# Authenticated request: never cached
curl -sI -H "Authorization: Bearer example-token" http://localhost:8080/mirror/repository.json | grep -i x-cache-status
# X-Cache-Status: BYPASS
```

Because the app emits `Cache-Control: public, max-age=60` on public mirrors and `Cache-Control: private, no-store` on token-protected mirrors, Nginx automatically refuses to cache private mirror catalogs or archives.

### Scenario 3 — Split Ports: Private Admin (VPN) + Public Mirror-Only (HTTP)

Restricts the admin console, API, and docs to a private interface (WireGuard, Tailscale, or `127.0.0.1`) while serving `/mirror/*` publicly on a second HTTP port.

Files in `docker/`:

```text
docker/
├── compose.split-ports.yml
└── nginx/
    └── split-ports.conf.template
```

Nginx's official Alpine image substitutes `${APP_HOST_HEADER}` from the container environment when mounting a `.template` file into `/etc/nginx/templates/`. Setting `NGINX_ENVSUBST_FILTER: APP_HOST_HEADER` keeps Nginx variables like `$http_host` untouched.

Start the stack (replace `100.64.0.10` with your VPN interface IP). `APP_URL` is used by `app` (full origin **with** scheme, e.g. `http://100.64.0.10:8080`) for strict `Host` validation and session cookies, while `APP_HOST_HEADER` is used by `nginx` (only `host:port`, **without** scheme, e.g. `100.64.0.10:8080`) to rewrite the upstream `Host` header on public `/mirror/` requests so `app` does not reject them with `400 Bad Request`:

```sh
cd docker
export APP_KEY="base64:$(openssl rand -base64 32)"
export ADMIN_BIND_IP=100.64.0.10
export ADMIN_PORT=8080
export MIRROR_BIND_IP=0.0.0.0
export MIRROR_PORT=8081
export APP_URL="http://100.64.0.10:8080"
export APP_HOST_HEADER="100.64.0.10:8080"

docker compose -f compose.split-ports.yml up -d
docker compose -f compose.split-ports.yml exec app /app/rn-extended-mirror-manager admin:create
```

> [!IMPORTANT]
> Because the public listener rewrites `Host` to `${APP_HOST_HEADER}`, set each mirror's **Public URL override** in **Mirrors & Keys** (for example `http://mirror.example.com:8081`) so `repository.json` generates public download links instead of the private VPN `APP_URL`.

Verify both ports:

```sh
# Public port: mirror endpoints are served
curl -i http://localhost:8081/mirror/repository.json

# Public port: admin UI, docs, and API return 404
curl -s -o /dev/null -w "%{http_code}\n" http://localhost:8081/
curl -s -o /dev/null -w "%{http_code}\n" http://localhost:8081/docs
curl -s -o /dev/null -w "%{http_code}\n" http://localhost:8081/api/

# Admin / VPN port: full access
curl -fsS -H "Accept: text/markdown" http://100.64.0.10:8080/docs | head -n 5
```

## HTTPS / TLS Deployments

Use these templates when terminating TLS directly in the Nginx sidecar container.

### Scenario 4 — Nginx Mirror Cache + TLS (Port 443 or Custom 8443)

Place your TLS certificate and private key in `./certs/`:

```text
certs/
├── fullchain.pem
└── privkey.pem
```

Start `docker/compose.nginx-tls.yml` on port `8443` (or set `HTTPS_PORT=443` for standard HTTPS):

```sh
cd docker
export APP_KEY="base64:$(openssl rand -base64 32)"
export HTTPS_PORT=8443
export APP_URL="https://mirror.example.com:8443"
export CERTS_DIR=./certs

docker compose -f compose.nginx-tls.yml up -d
docker compose -f compose.nginx-tls.yml exec app /app/rn-extended-mirror-manager admin:create
```

> [!TIP]
> In `docker/nginx/mirror-cache-tls.conf`, Nginx forwards `Host $http_host` (which includes `:8443` when using a custom port) and `X-Forwarded-Proto https` so generated download URLs in `repository.json` preserve the exact scheme and port.

### Scenario 5 — Split Ports: Private Admin (VPN) + Public Mirror-Only (HTTPS)

Exposes `/mirror/*` over HTTPS (`443 ssl`, `http2 on`) using `docker/nginx/split-ports-tls.conf.template`, while keeping the admin console, API, and docs bound to your private VPN port (`8080`).

- **With existing certificate files**: mount `/path/to/certs:/etc/nginx/certs:ro` (`fullchain.pem` and `privkey.pem`).
- **With Let's Encrypt (Certbot)**: do **not** symlink files out of `/etc/letsencrypt/live/`—mount `/etc/letsencrypt:/etc/letsencrypt:ro` directly and point `ssl_certificate` / `ssl_certificate_key` at `/etc/letsencrypt/live/<domain>/`.

See [Portainer Deployment — HTTPS / TLS Deployments](./portainer.md#https--tls-deployments) for the full Compose YAML, Let's Encrypt symlink explanation, and certificate reload command.

## Upgrades

Pull the latest image and recreate the container (migrations run automatically when `AUTO_MIGRATE=true`):

```sh
docker compose pull
docker compose up -d
```

Always take a backup of `storage/app/database.sqlite` before upgrading major releases.

## Backups & Restores

Copy the SQLite database safely while the container is running (or briefly stop `app`):

```sh
# Copy full persistent state directory to a timestamped archive
docker run --rm \
  -v docker_mirror_data:/data:ro \
  -v "$(pwd)/backups:/backup" \
  debian:bookworm-slim \
  tar -czf "/backup/mirror-data-$(date +%F).tar.gz" -C /data .
```

To restore into a fresh volume:

```sh
docker run --rm \
  -v docker_mirror_data:/data \
  -v "$(pwd)/backups:/backup:ro" \
  debian:bookworm-slim \
  tar -xzf /backup/mirror-data-2026-12-28.tar.gz -C /data
```

## Building Locally (`x86_64` or `arm64`)

```sh
docker build -t rn-extended-mirror-manager:local .
```

## Publishing the GHCR Package as Public (Maintainers)

GitHub Container Registry creates newly pushed packages as **private** by default. After the first workflow run pushes `ghcr.io/ismacortgtz/rn-extended-mirror-manager`:

1. Open your GitHub repository -> **Packages** -> `rn-extended-mirror-manager`.
2. Open **Package settings** (right sidebar).
3. Under **Danger Zone**, click **Change visibility** -> select **Public** and confirm.
4. Verify the repository is linked under **Manage Actions access** so `docker-amd64.yml`, `docker-arm64.yml`, and `docker-manifest.yml` can push updates with `GITHUB_TOKEN`.
