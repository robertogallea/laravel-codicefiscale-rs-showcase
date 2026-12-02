#!/bin/sh
# Container entrypoint: migrate, seed, serve. Every step is idempotent, so a
# restarted container (its SQLite database is ephemeral) starts cleanly.
set -eu

app=codice-fiscale-studio

# Render sets PORT (10000); the framework reads SERVER_PORT.
export SERVER_PORT="${PORT:-10000}"
export SERVER_HOST="${SERVER_HOST:-0.0.0.0}"

# Migrations and the production seeder arrive with the People directory.
# Until the binary has them, the steps are skipped rather than failing.
commands="$($app list 2>/dev/null || true)"
if printf '%s\n' "$commands" | grep -q '^ *migrate  '; then
  $app migrate --force
fi
# The production seeder is run here once it exists (a registered seeder
# command, run after migrate).

exec $app serve
