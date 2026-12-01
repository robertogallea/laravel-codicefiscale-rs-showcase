#!/usr/bin/env bash
# Builds public/css/app.css with the Tailwind standalone CLI (no Node).
#
# The CLI is pinned to an exact version, downloaded once into bin/ (ignored by
# git) and checked against the checksum its release publishes. Usage:
#
#   scripts/build-css.sh          # one minified build
#   scripts/build-css.sh --watch  # rebuild on change, for development
set -euo pipefail

TAILWIND_VERSION="4.1.18"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) asset="tailwindcss-linux-x64" ;;
  Linux-aarch64 | Linux-arm64) asset="tailwindcss-linux-arm64" ;;
  Darwin-arm64) asset="tailwindcss-macos-arm64" ;;
  Darwin-x86_64) asset="tailwindcss-macos-x64" ;;
  *) echo "No Tailwind standalone CLI for $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

cli="bin/tailwindcss-${TAILWIND_VERSION}-${asset#tailwindcss-}"
if [ ! -x "$cli" ]; then
  base="https://github.com/tailwindlabs/tailwindcss/releases/download/v${TAILWIND_VERSION}"
  mkdir -p bin
  curl -fsSL "$base/$asset" -o "$cli.part"
  expected="$(curl -fsSL "$base/sha256sums.txt" | awk -v a="./$asset" '$2 == a { print $1 }')"
  actual="$( (sha256sum "$cli.part" 2>/dev/null || shasum -a 256 "$cli.part") | awk '{ print $1 }')"
  if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
    rm -f "$cli.part"
    echo "Checksum mismatch for $asset (expected '$expected', got '$actual')" >&2
    exit 1
  fi
  chmod +x "$cli.part"
  mv "$cli.part" "$cli"
fi

if [ "${1:-}" = "--watch" ]; then
  exec "$cli" -i resources/css/app.css -o public/css/app.css --watch
fi
exec "$cli" -i resources/css/app.css -o public/css/app.css --minify
