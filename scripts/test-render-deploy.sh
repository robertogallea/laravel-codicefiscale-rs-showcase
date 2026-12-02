#!/usr/bin/env bash
# Tests scripts/render-deploy.sh against a local stand-in for Render's deploy
# hook. Usage: scripts/test-render-deploy.sh
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
script="$root/scripts/render-deploy.sh"
work="$(mktemp -d)"
port="${HOOK_PORT:-18099}"
server_pid=""
trap '[ -z "$server_pid" ] || kill "$server_pid" 2>/dev/null || true; rm -rf "$work"' EXIT

# Records "<METHOD> <path>" of each request; answers 200, or 500 on /fail.
cat >"$work/hook.py" <<'PY'
import sys
from http.server import BaseHTTPRequestHandler, HTTPServer

log = sys.argv[2]

class Hook(BaseHTTPRequestHandler):
    def do_POST(self):
        with open(log, "a") as f:
            f.write(f"POST {self.path}\n")
        self.send_response(500 if self.path.startswith("/fail") else 200)
        self.end_headers()
        self.wfile.write(b"{}")
    def log_message(self, *args):
        pass

HTTPServer(("127.0.0.1", int(sys.argv[1])), Hook).serve_forever()
PY
python3 "$work/hook.py" "$port" "$work/requests.log" &
server_pid=$!
for _ in $(seq 1 30); do
  (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null && break
  sleep 0.2
done

digest="sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
image="ghcr.io/robertogallea/laravel-codicefiscale-rs-showcase@$digest"
encoded="ghcr.io%2Frobertogallea%2Flaravel-codicefiscale-rs-showcase%40sha256%3A0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

failures=0
ok() { echo "ok   $1"; }
fail() { echo "FAIL $1"; shift; for l in "$@"; do echo "  $l"; done; failures=$((failures + 1)); }
last_request() { tail -n 1 "$work/requests.log" 2>/dev/null || true; }

# 1. POSTs the hook with imgURL set to the URL-encoded digest reference.
: >"$work/requests.log"
if RENDER_DEPLOY_HOOK_URL="http://127.0.0.1:$port/deploy/srv-1?key=k" "$script" "$image" >/dev/null 2>&1 \
   && [ "$(last_request)" = "POST /deploy/srv-1?key=k&imgURL=$encoded" ]; then
  ok "calls the hook with the encoded digest after the existing query"
else
  fail "calls the hook with the encoded digest after the existing query" "got: $(last_request)"
fi

# 2. A hook URL without a query gets imgURL as its first parameter.
: >"$work/requests.log"
if RENDER_DEPLOY_HOOK_URL="http://127.0.0.1:$port/deploy/srv-1" "$script" "$image" >/dev/null 2>&1 \
   && [ "$(last_request)" = "POST /deploy/srv-1?imgURL=$encoded" ]; then
  ok "starts the query when the hook has none"
else
  fail "starts the query when the hook has none" "got: $(last_request)"
fi

# 3. A refused deploy fails the script.
if RENDER_DEPLOY_HOOK_URL="http://127.0.0.1:$port/fail" "$script" "$image" >/dev/null 2>&1; then
  fail "fails when Render rejects the hook"
else
  ok "fails when Render rejects the hook"
fi

# 4. A missing or empty secret fails with a clear message and no request.
for value in unset empty; do
  : >"$work/requests.log"
  if [ "$value" = unset ]; then
    out="$(env -u RENDER_DEPLOY_HOOK_URL "$script" "$image" 2>&1)" && status=0 || status=$?
  else
    out="$(RENDER_DEPLOY_HOOK_URL="" "$script" "$image" 2>&1)" && status=0 || status=$?
  fi
  if [ "$status" -ne 0 ] && grep -q "RENDER_DEPLOY_HOOK_URL" <<<"$out" && [ ! -s "$work/requests.log" ]; then
    ok "a $value secret fails clearly"
  else
    fail "a $value secret fails clearly" "status=$status out=$out"
  fi
done

# 5. --check validates the secret without deploying.
if env -u RENDER_DEPLOY_HOOK_URL "$script" --check >/dev/null 2>&1; then
  fail "--check fails without the secret"
else
  ok "--check fails without the secret"
fi
if RENDER_DEPLOY_HOOK_URL="http://127.0.0.1:$port/x" "$script" --check >/dev/null 2>&1 && [ ! -s "$work/requests.log" ]; then
  ok "--check passes with the secret and sends nothing"
else
  fail "--check passes with the secret and sends nothing"
fi

# 6. An argument that is not a digest reference is refused (a moving tag would not redeploy).
if RENDER_DEPLOY_HOOK_URL="http://127.0.0.1:$port/x" "$script" "ghcr.io/o/r:latest" >/dev/null 2>&1; then
  fail "refuses an image reference without a digest"
else
  ok "refuses an image reference without a digest"
fi

exit "$failures"
