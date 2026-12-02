#!/usr/bin/env bash
# Tests docker/entrypoint.sh with a fake binary on PATH (no network, no
# docker). The fake records each call, answers `list` with the command
# listing the test gives it and records its environment on `serve`. Usage: scripts/test-entrypoint.sh
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cat >"$work/codice-fiscale-studio" <<'FAKE'
#!/bin/sh
echo "$*" >>"$CALLS"
case "$1" in
  list) cat "$LISTING" ;;
  serve) echo "APP_KEY=${APP_KEY-<unset>} SERVER_PORT=$SERVER_PORT SERVER_HOST=$SERVER_HOST" >"$SERVE_ENV" ;;
  "${FAIL_ON:-none}") exit 1 ;;
esac
FAKE
chmod +x "$work/codice-fiscale-studio"

failures=0
# Runs the entrypoint against a listing; prints the calls it made, joined by `;`.
calls_for() {
  local listing="$1"; shift
  : >"$work/calls"
  printf '%s' "$listing" >"$work/listing"
  env -i PATH="$work:/usr/bin:/bin" CALLS="$work/calls" LISTING="$work/listing" SERVE_ENV="$work/serve_env" "$@" \
    sh "$root/docker/entrypoint.sh" >/dev/null 2>&1 || printf 'exit-status-nonzero;' >>"$work/calls"
  paste -sd';' "$work/calls"
}
# The environment `serve` saw, for a binary with no optional commands.
env_for() { calls_for "" "$@" >/dev/null; cat "$work/serve_env"; }
expect() {
  local name="$1" want="$2" got="$3"
  if [ "$got" = "$want" ]; then echo "ok   $name"; else
    echo "FAIL $name"; echo "  want: $want"; echo "  got:  $got"; failures=$((failures + 1))
  fi
}

# The framework's `list` pads each command name to a fixed width.
both=$'Commands:\n\n  migrate              Run the database migrations\n  migrate:fresh        Drop all tables and migrate\n\n db\n  db:seed              Seed the database\n'
migrate_only=$'Commands:\n\n  migrate              Run the database migrations\n'
bare=$'Commands:\n\n  serve                Serve the application\n  list                 List commands\n'
fresh_only=$'Commands:\n\n  migrate:fresh        Drop all tables and migrate\n  db:seedling          Not the seeder\n'

expect "a binary with the People directory migrates, seeds, then serves" \
  "list;migrate --force;db:seed people --force;serve" "$(calls_for "$both")"
expect "a binary with migrate but no db:seed migrates and serves" \
  "list;migrate --force;serve" "$(calls_for "$migrate_only")"
expect "a binary with neither (the infra stack alone) only serves" \
  "list;serve" "$(calls_for "$bare")"
expect "migrate:fresh and a longer db:seed name do not count as the commands" \
  "list;serve" "$(calls_for "$fresh_only")"
expect "a failing seeder stops the container before it serves" \
  "list;migrate --force;db:seed people --force;exit-status-nonzero;" \
  "$(calls_for "$both" FAIL_ON=db:seed)"
expect "a failing migrate does not seed or serve" \
  "list;migrate --force;exit-status-nonzero;" "$(calls_for "$both" FAIL_ON=migrate)"

# Render's generated APP_KEY is bare base64; the framework needs `base64:`.
expect "a bare APP_KEY gets the base64: prefix" \
  "APP_KEY=base64:abc= SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(env_for APP_KEY=abc=)"
expect "a prefixed APP_KEY is left alone" \
  "APP_KEY=base64:abc= SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(env_for APP_KEY=base64:abc=)"
expect "an unset APP_KEY stays unset" \
  "APP_KEY=<unset> SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(env_for)"
expect "an empty APP_KEY stays empty" \
  "APP_KEY= SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(env_for APP_KEY=)"
expect "PORT becomes SERVER_PORT" \
  "APP_KEY=<unset> SERVER_PORT=8123 SERVER_HOST=0.0.0.0" \
  "$(env_for PORT=8123)"

# TrustHosts needs APP_URL in production: the entrypoint warns on stderr, and still serves.
warning_for() {
  : >"$work/calls"; printf '' >"$work/listing"
  env -i PATH="$work:/usr/bin:/bin" CALLS="$work/calls" LISTING="$work/listing" SERVE_ENV="$work/serve_env" "$@" \
    sh "$root/docker/entrypoint.sh" 2>&1 >/dev/null | paste -sd';'
}
expect "production without APP_URL warns" \
  "warning: APP_URL is not set; the app will answer 400 to any Host but localhost" \
  "$(warning_for APP_ENV=production)"
expect "production with an empty APP_URL warns" \
  "warning: APP_URL is not set; the app will answer 400 to any Host but localhost" \
  "$(warning_for APP_ENV=production APP_URL=)"
expect "production with APP_URL does not warn" "" \
  "$(warning_for APP_ENV=production APP_URL=https://example.test)"
expect "outside production a missing APP_URL does not warn" "" "$(warning_for APP_ENV=local)"
expect "production without APP_URL still serves" "list;serve" "$(calls_for "$bare" APP_ENV=production)"

exit "$failures"
