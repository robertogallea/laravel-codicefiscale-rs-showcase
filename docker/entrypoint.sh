#!/bin/sh
# Container entrypoint: migrate, seed, serve. Every step is idempotent, so a
# restarted container (its SQLite database is ephemeral) starts cleanly.
set -eu

app=codice-fiscale-studio

# Render sets PORT (10000); the framework reads SERVER_PORT.
export SERVER_PORT="${PORT:-10000}"
export SERVER_HOST="${SERVER_HOST:-0.0.0.0}"

# Render's generated APP_KEY is bare base64 (256 bits); the framework wants
# the `base64:` form and answers every page but /up with a 500 otherwise.
case "${APP_KEY:-}" in
  "" | base64:*) ;;
  *) export APP_KEY="base64:$APP_KEY" ;;
esac

# TrustHosts answers 400 to every Host but APP_URL's outside local/testing;
# unset, only localhost is trusted and the public site fails on every page
# but /up. Warn, do not stop: a container behind no proxy may be fine.
if [ "${APP_ENV:-}" = production ] && [ -z "${APP_URL:-}" ]; then
  echo "warning: APP_URL is not set; the app will answer 400 to any Host but localhost" >&2
fi

# Migrations and the production seeder arrive with the People directory (its
# SQLite file is created on first use, DB_CONNECTION and DATABASE_URL are set
# in the image). The binary lists its commands; a step it does not have is
# skipped rather than failing, so the image also runs without the directory.
# Each step is idempotent: the seeder (`people`) keys its rows on the code.
commands="$($app list 2>/dev/null || true)"
if printf '%s\n' "$commands" | grep -q '^ *migrate  '; then
  $app migrate --force
fi
if printf '%s\n' "$commands" | grep -q '^ *db:seed  '; then
  $app db:seed people --force
fi

exec $app serve
