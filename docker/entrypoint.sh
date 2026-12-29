#!/bin/sh
set -eu

STORAGE_ROOT="${MIRROR_STORAGE_ROOT:-storage/app/mirror}"
mkdir -p storage/app "$STORAGE_ROOT"

if [ "${AUTO_MIGRATE:-true}" = "true" ] && [ "$#" -eq 0 ]; then
    /app/rn-extended-mirror-manager migrate --force
fi

if [ "$#" -gt 0 ]; then
    exec /app/rn-extended-mirror-manager "$@"
fi

exec /app/rn-extended-mirror-manager serve --host "${APP_HOST:-0.0.0.0}" --port "${APP_PORT:-8000}"
