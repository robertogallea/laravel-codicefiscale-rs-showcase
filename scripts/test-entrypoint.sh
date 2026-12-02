#!/usr/bin/env bash
# Tests docker/entrypoint.sh with a fake binary on PATH (no network, no
# docker). Usage: scripts/test-entrypoint.sh
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# The fake binary answers `list` with nothing and prints its environment on `serve`.
cat >"$work/codice-fiscale-studio" <<'FAKE'
#!/bin/sh
case "$1" in
  list) exit 0 ;;
  serve) echo "APP_KEY=${APP_KEY-<unset>} SERVER_PORT=$SERVER_PORT SERVER_HOST=$SERVER_HOST" ;;
esac
FAKE
chmod +x "$work/codice-fiscale-studio"

failures=0
run_entrypoint() { env -i PATH="$work:/usr/bin:/bin" "$@" sh "$root/docker/entrypoint.sh"; }
expect() {
  local name="$1" want="$2" got="$3"
  if [ "$got" = "$want" ]; then echo "ok   $name"; else
    echo "FAIL $name"; echo "  want: $want"; echo "  got:  $got"; failures=$((failures + 1))
  fi
}

# Render's generated APP_KEY is bare base64; the framework needs `base64:`.
expect "a bare APP_KEY gets the base64: prefix" \
  "APP_KEY=base64:abc= SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(run_entrypoint APP_KEY=abc=)"
expect "a prefixed APP_KEY is left alone" \
  "APP_KEY=base64:abc= SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(run_entrypoint APP_KEY=base64:abc=)"
expect "an unset APP_KEY stays unset" \
  "APP_KEY=<unset> SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(run_entrypoint)"
expect "an empty APP_KEY stays empty" \
  "APP_KEY= SERVER_PORT=10000 SERVER_HOST=0.0.0.0" \
  "$(run_entrypoint APP_KEY=)"
expect "PORT becomes SERVER_PORT" \
  "APP_KEY=<unset> SERVER_PORT=8123 SERVER_HOST=0.0.0.0" \
  "$(run_entrypoint PORT=8123)"

exit "$failures"
