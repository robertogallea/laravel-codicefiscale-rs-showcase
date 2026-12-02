#!/usr/bin/env bash
# Tests scripts/check-crates-io.sh against fixture lockfiles.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
failures=0

reg='registry+https://github.com/rust-lang/crates.io-index'
git='git+https://github.com/robertogallea/laravel-codicefiscale-rs?branch=main#501690cf000b4305e320ffd775095cf2b89121ca'

# pkg NAME SOURCE: one [[package]] entry; an empty SOURCE writes none.
pkg() {
  printf '[[package]]\nname = "%s"\nversion = "0.1.0"\n' "$1"
  [[ -n "$2" ]] && printf 'source = "%s"\n' "$2"
  printf '\n'
}

# expect NAME WANT_EXIT: the lock on stdin is checked and must exit WANT_EXIT.
expect() {
  cat >"$tmp/Cargo.lock"
  "$root/scripts/check-crates-io.sh" "$tmp/Cargo.lock" >/dev/null 2>&1
  got=$?
  if [[ "$got" -ne "$2" ]]; then
    echo "FAIL: $1 (exit $got, wanted $2)"
    failures=$((failures + 1))
  else
    echo "ok: $1"
  fi
}

{ pkg codicefiscale "$reg"; pkg laravel-codicefiscale "$reg"; } | expect "both from crates.io" 0
{ pkg codicefiscale "$git"; pkg laravel-codicefiscale "$reg"; } | expect "core from git" 1
{ pkg codicefiscale "$reg"; pkg laravel-codicefiscale "$git"; } | expect "adapter from git" 1
{ pkg codicefiscale ""; pkg laravel-codicefiscale "$reg"; } | expect "core from a path" 1
{ pkg codicefiscale "$reg"; pkg codicefiscale "$git"; pkg laravel-codicefiscale "$reg"; } | expect "a second, git copy of the core" 1
{ pkg codicefiscale "$reg"; } | expect "adapter missing" 1
{ pkg codicefiscale "$reg"; pkg codicefiscale-extra "$git"; pkg laravel-codicefiscale "$reg"; } | expect "unrelated crate with a similar name" 0

exit $((failures > 0))
