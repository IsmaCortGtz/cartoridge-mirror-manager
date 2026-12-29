# syntax=docker/dockerfile:1.7

FROM node:24-slim AS frontend-builder
WORKDIR /build

COPY package.json package-lock.json .npmrc ./
RUN npm ci

COPY tsconfig.json vite.config.ts ./
COPY resources ./resources
COPY public ./public
RUN npm run build

FROM rust:1-slim-bookworm AS rust-builder
WORKDIR /build

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY resources ./resources

RUN cargo build --release --locked \
    && strip target/release/rn-extended-mirror-manager

FROM debian:bookworm-slim AS runtime

LABEL org.opencontainers.image.title="RN-Extended Mirror Manager" \
      org.opencontainers.image.description="Self-hosted extension mirror and admin console for react-native-extended" \
      org.opencontainers.image.source="https://github.com/IsmaCortGtz/rn-extended-mirror-manager" \
      org.opencontainers.image.licenses="GPL-3.0-only"

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tini \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system --gid 10001 app \
    && useradd --system --uid 10001 --gid app --home-dir /app --shell /usr/sbin/nologin app

WORKDIR /app

COPY --from=rust-builder /build/target/release/rn-extended-mirror-manager /app/rn-extended-mirror-manager
COPY --from=frontend-builder /build/public /app/public
COPY resources/views /app/resources/views
COPY docs /app/docs
COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh

RUN chmod +x /usr/local/bin/entrypoint.sh \
    && mkdir -p /app/storage/app/mirror \
    && chown -R app:app /app

USER app

ENV APP_NAME="RN-Extended Mirror Manager" \
    APP_ENV=production \
    APP_DEBUG=false \
    APP_HOST=0.0.0.0 \
    APP_PORT=8000 \
    AUTO_MIGRATE=true \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite:///app/storage/app/database.sqlite?mode=rwc&journal_mode=wal&synchronous=normal&busy_timeout=5000" \
    MIRROR_STORAGE_ROOT=/app/storage/app/mirror

EXPOSE 8000
VOLUME ["/app/storage/app"]

ENTRYPOINT ["/usr/bin/tini", "--", "/usr/local/bin/entrypoint.sh"]
