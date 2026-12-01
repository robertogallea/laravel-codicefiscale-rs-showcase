#!/usr/bin/env bash
# Re-downloads the vendored front-end libraries into public/js at the pinned
# versions. The files are committed, so this is only needed to bump a version;
# tests and CI never run it.
set -euo pipefail

HTMX_VERSION="2.0.8"
ALPINE_VERSION="3.15.2"

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
mkdir -p "$root/public/js"

curl -fsSL "https://cdn.jsdelivr.net/npm/htmx.org@${HTMX_VERSION}/dist/htmx.min.js" -o "$root/public/js/htmx.min.js"
curl -fsSL "https://cdn.jsdelivr.net/npm/alpinejs@${ALPINE_VERSION}/dist/cdn.min.js" -o "$root/public/js/alpine.min.js"
