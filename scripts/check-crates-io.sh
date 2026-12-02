#!/usr/bin/env bash
# Asserts the two codice fiscale crates resolve from crates.io (ADR-0004): in
# Cargo.lock every entry of each must carry the crates.io registry source,
# never a git or path one, and each must be present.
# Usage: scripts/check-crates-io.sh [Cargo.lock]
set -euo pipefail

lock="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/Cargo.lock}"
registry='registry+https://github.com/rust-lang/crates.io-index'
status=0

for crate in codicefiscale laravel-codicefiscale; do
  # One line per lock entry of the crate: its source, or "none".
  sources="$(awk -v n="$crate" '
    /^\[\[package\]\]/ { if (hit) print (src == "" ? "none" : src); hit = 0; src = "" }
    $0 == "name = \"" n "\"" { hit = 1 }
    /^source = / { s = $0; gsub(/^source = "|"$/, "", s); src = s }
    END { if (hit) print (src == "" ? "none" : src) }
  ' "$lock")"
  if [[ -z "$sources" ]]; then
    echo "FAIL: $crate is not in $lock" >&2
    status=1
    continue
  fi
  while IFS= read -r src; do
    if [[ "$src" != "$registry" ]]; then
      echo "FAIL: $crate resolves from '$src', not crates.io" >&2
      status=1
    fi
  done <<<"$sources"
done

[[ $status -eq 0 ]] && echo "ok: codicefiscale and laravel-codicefiscale resolve from crates.io"
exit $status
