#!/usr/bin/env bash
# Asserts the two codice fiscale crates resolve from crates.io (ADR-0004): in
# Cargo.lock each must carry the crates.io registry source, never a git one.
# Usage: scripts/check-crates-io.sh [Cargo.lock]
set -euo pipefail

lock="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/Cargo.lock}"
registry='registry+https://github.com/rust-lang/crates.io-index'
status=0

for crate in codicefiscale laravel-codicefiscale; do
  src="$(awk -v n="$crate" '
    $0 == "name = \"" n "\"" { found = 1; next }
    found && /^source = / { gsub(/^source = "|"$/, ""); print; exit }
    found && /^$/ { exit }
  ' "$lock")"
  if [[ "$src" != "$registry" ]]; then
    echo "FAIL: $crate resolves from '${src:-<no source>}', not crates.io" >&2
    status=1
  fi
done

[[ $status -eq 0 ]] && echo "ok: codicefiscale and laravel-codicefiscale resolve from crates.io"
exit $status
