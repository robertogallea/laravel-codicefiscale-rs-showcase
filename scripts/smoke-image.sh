#!/usr/bin/env bash
# Smoke check of the built image, with no network: the committed fixture
# dataset stands in for the real one. Usage: scripts/smoke-image.sh <image>
#
# Starts the container, asserts /up and / respond, restarts it and asserts they
# respond again (migrate and seed must be idempotent).
set -euo pipefail

image="${1:?usage: scripts/smoke-image.sh <image>}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
port="${SMOKE_PORT:-10000}"

container="$(docker run -d --rm \
  -p "$port:$port" -e "PORT=$port" \
  -e APP_KEY=base64:Yxel+g8BIV5fFM2qEGwc0xVyFvM6HUvDochVV4eYzVM= \
  -e CODICEFISCALE_DATASET_PATH=/fixtures/places.json \
  -v "$root/tests/fixtures:/fixtures:ro" \
  "$image")"
trap 'docker logs "$container" 2>&1 | tail -30 || true; docker rm -f "$container" >/dev/null 2>&1 || true' EXIT

wait_for_up() {
  for _ in $(seq 1 30); do
    if curl -fsS "http://localhost:$port/up" >/dev/null 2>&1; then return 0; fi
    sleep 1
  done
  echo "/up did not answer within 30s" >&2
  return 1
}

check() {
  wait_for_up
  # Into a variable: `grep -q` closing the pipe early would fail curl under pipefail.
  body="$(curl -fsS "http://localhost:$port/")"
  grep -q "Codice Fiscale Studio" <<<"$body"
  echo "$1: /up and / respond"
}

check "first start"
docker restart "$container" >/dev/null
check "after restart"

# The image's own dataset is the one it loads when no path is overridden: the
# footer shows the source date only when a dataset is loaded.
docker rm -f "$container" >/dev/null
container="$(docker run -d --rm -p "$port:$port" -e "PORT=$port" \
  -e APP_KEY=base64:Yxel+g8BIV5fFM2qEGwc0xVyFvM6HUvDochVV4eYzVM= "$image")"
wait_for_up
body="$(curl -fsS "http://localhost:$port/")"
grep -q "Birthplace data as of" <<<"$body"
echo "baked dataset: loaded"
