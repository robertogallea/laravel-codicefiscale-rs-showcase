"""Serves the mirrored ISTAT suppressed-comuni report in the paged shape the adapter expects.

The adapter downloads an ISTAT report with `POST <url>?PageNum=N&PageSize=M`
and reads `{"totalRows": .., "body": [..]}` pages. The PHP showcase's mirror
holds the report as one static `{"resultset": [..]}` file on a GitHub release,
which answers a POST with 422. This shim, run only inside the image build,
fetches the release asset named in the request path and pages it.

    python3 istat-mirror-shim.py <port> <release-assets-base-url>
"""

import json
import sys
import urllib.parse
import urllib.request
from http.server import BaseHTTPRequestHandler, HTTPServer

PORT = int(sys.argv[1])
BASE = sys.argv[2].rstrip("/")
cache = {}


def rows(asset):
    if asset not in cache:
        with urllib.request.urlopen(f"{BASE}/{asset}", timeout=60) as response:
            cache[asset] = json.load(response)["resultset"]
    return cache[asset]


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        self.rfile.read(int(self.headers.get("Content-Length", 0)))
        url = urllib.parse.urlparse(self.path)
        query = urllib.parse.parse_qs(url.query)
        number = int(query["PageNum"][0])
        size = int(query["PageSize"][0])
        try:
            all_rows = rows(url.path.lstrip("/"))
        except Exception as error:
            self.send_error(502, str(error))
            return
        body = json.dumps(
            {"totalRows": len(all_rows), "body": all_rows[(number - 1) * size : number * size]}
        ).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


HTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
