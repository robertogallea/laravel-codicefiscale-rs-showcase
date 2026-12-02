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

# Migrations and the production seeder arrive with the People directory.
# Until the binary has them, the steps are skipped rather than failing.
commands="$($app list 2>/dev/null || true)"
if printf '%s\n' "$commands" | grep -q '^ *migrate  '; then
  $app migrate --force
fi
# The production seeder is run here once it exists (a registered seeder
# command, run after migrate).

exec $app serve
