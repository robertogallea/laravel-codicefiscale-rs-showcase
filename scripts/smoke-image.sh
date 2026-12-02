#!/usr/bin/env bash
# Smoke check of the built image, with no network: the committed fixture
# dataset stands in for the real one. Usage: scripts/smoke-image.sh <image>
#
# Starts the container, asserts /up and / respond, restarts it and asserts they
# respond again (migrate and seed must be idempotent). When the image has the
# People directory (its binary lists `db:seed`), /people must list the three
# seeded profiles, exactly three, before and after the restart. An image
# without it (the infra stack alone) is checked on / and /up only.
#
# The container runs as it does on Render: APP_ENV=production, with the
# APP_URL that render.yaml declares, and every request carries that site's Host
# header the way a proxy sends it. The framework's TrustHosts middleware trusts
# only the APP_URL host and answers any other Host with 400, so a Blueprint
# without APP_URL fails here (the live site once answered 400 everywhere but
# /up), and a request for a foreign Host must be rejected (the check is live).
set -euo pipefail

image="${1:?usage: scripts/smoke-image.sh <image>}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
port="${SMOKE_PORT:-10000}"

# APP_URL as the Blueprint sets it, and its host (what the proxy sends as Host).
app_url="$(sed -n 's/^ *value: *\(https\{0,1\}:\/\/[^ ]*\) *$/\1/p' <(grep -A1 -- '- key: APP_URL' "$root/render.yaml") | head -n1)"
[ -n "$app_url" ] || { echo "render.yaml sets no APP_URL: TrustHosts would answer 400 on Render" >&2; exit 1; }
host="${app_url#*://}"
host="${host%%/*}"

# The same probe the entrypoint uses: the directory arrives with `db:seed`.
# Captured first: `grep -q` closing the pipe early would fail docker under pipefail.
commands="$(docker run --rm --entrypoint codice-fiscale-studio "$image" list)"
if grep -q '^ *db:seed  ' <<<"$commands"; then
  people=yes
else
  people=no
fi

container="$(docker run -d --rm \
  -p "$port:$port" -e "PORT=$port" -e "APP_URL=$app_url" \
  -e APP_KEY=base64:Yxel+g8BIV5fFM2qEGwc0xVyFvM6HUvDochVV4eYzVM= \
  -e CODICEFISCALE_DATASET_PATH=/fixtures/places.json \
  -v "$root/tests/fixtures:/fixtures:ro" \
  "$image")"
trap 'docker logs "$container" 2>&1 | tail -30 || true; docker rm -f "$container" >/dev/null 2>&1 || true' EXIT

wait_for_up() {
  for _ in $(seq 1 30); do
    if curl -fsS -H "Host: $host" "http://localhost:$port/up" >/dev/null 2>&1; then return 0; fi
    sleep 1
  done
  echo "/up did not answer within 30s" >&2
  return 1
}

check() {
  wait_for_up
  # Into a variable: `grep -q` closing the pipe early would fail curl under pipefail.
  body="$(curl -fsS -H "Host: $host" "http://localhost:$port/")"
  grep -q "Codice Fiscale Studio" <<<"$body"
  echo "$1: /up and / respond"
  check_hosts "$1"
  if [ "$people" = yes ]; then check_people "$1"; fi
}

# TrustHosts is configured and live: the site's own Host passes, a foreign one gets 400.
check_hosts() {
  own="$(curl -sS -o /dev/null -w '%{http_code}' -H "Host: $host" "http://localhost:$port/")"
  other="$(curl -sS -o /dev/null -w '%{http_code}' -H "Host: other.example.test" "http://localhost:$port/")"
  [ "$own" = 200 ] || { echo "Host $host: / answers $own, want 200" >&2; return 1; }
  [ "$other" = 400 ] || { echo "Host other.example.test: / answers $other, want 400" >&2; return 1; }
  echo "$1: Host $host is trusted, a foreign Host is rejected"
}

# The three profiles of the production seeder, each listed once, three rows in all.
check_people() {
  body="$(curl -fsS -H "Host: $host" "http://localhost:$port/people")"
  for code in RSSMRA85D12F205O BNCGLI90P63F839R VRDLCU78T01L219R; do
    [ "$(grep -o "$code" <<<"$body" | wc -l)" -eq 1 ] || { echo "/people does not list $code exactly once" >&2; return 1; }
  done
  rows="$(grep -o 'href="/people/[0-9][0-9]*"' <<<"$body" | wc -l || true)"
  [ "$rows" -eq 3 ] || { echo "/people lists $rows people, want 3" >&2; return 1; }
  echo "$1: /people lists the three seeded profiles"
}

check "first start"
docker restart "$container" >/dev/null
check "after restart"

# The image's own dataset is the one it loads when no path is overridden: the
# footer shows the source date only when a dataset is loaded.
docker rm -f "$container" >/dev/null
container="$(docker run -d --rm -p "$port:$port" -e "PORT=$port" \
  -e "APP_URL=$app_url" -e APP_KEY=base64:Yxel+g8BIV5fFM2qEGwc0xVyFvM6HUvDochVV4eYzVM= "$image")"
wait_for_up
body="$(curl -fsS -H "Host: $host" "http://localhost:$port/")"
grep -q "Birthplace data as of" <<<"$body"
echo "baked dataset: loaded"
