#!/usr/bin/env python3
"""A stand-in harness release feed for the walk's update segment (94-update).

Serves GET /v1/harness/latest?platform=<slug>[&channel=<name>] with a release
manifest (version, sha256, size, notes) and GET /v1/harness/download/<slug>
with the artifact's bytes, so the window's check finds a newer release,
downloads it, verifies its size and SHA-256 and reaches Ready. The artifact is
a dummy file (the segment presses Later, never Restart). Standard library only.

    python3 scripts/harness/walk/fake-feed.py [--port 8899] [--version 99.0.0]
                                               [--artifact PATH] [--bind 0.0.0.0]

Point the window at it with SYSTEMPROMPT_HARNESS_UPDATE=1 and
SYSTEMPROMPT_HARNESS_UPDATE_FEED=http://<host>:<port> (see
scripts/harness/release/README.md). Any bearer is accepted.
"""

import argparse
import hashlib
import json
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlparse

LATEST = "/v1/harness/latest"
DOWNLOAD = "/v1/harness/download/"
NOTES = "## What's new\n\n- The title bar shows when an update is ready.\n- Settings has an Updates section.\n"
DUMMY_SIZE = 256 * 1024


def artifact_bytes(path):
    if path:
        with open(path, "rb") as handle:
            return handle.read()
    return os.urandom(DUMMY_SIZE)


def handler_for(version, body):
    manifest = json.dumps(
        {
            "version": version,
            "sha256": hashlib.sha256(body).hexdigest(),
            "size": len(body),
            "notes": NOTES,
        }
    ).encode()

    class Feed(BaseHTTPRequestHandler):
        def send(self, status, kind, payload):
            self.send_response(status)
            self.send_header("Content-Type", kind)
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def do_GET(self):
            path = urlparse(self.path).path
            if path == LATEST:
                self.send(200, "application/json", manifest)
            elif path.startswith(DOWNLOAD):
                self.send(200, "application/octet-stream", body)
            else:
                self.send(404, "text/plain", b"not a harness feed route")

    return Feed


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--port", type=int, default=8899)
    parser.add_argument("--bind", default="0.0.0.0")
    parser.add_argument("--version", default="99.0.0")
    parser.add_argument("--artifact", default=None)
    args = parser.parse_args()
    body = artifact_bytes(args.artifact)
    server = ThreadingHTTPServer((args.bind, args.port), handler_for(args.version, body))
    digest = hashlib.sha256(body).hexdigest()
    print(json.dumps({"base_url": f"http://{args.bind}:{args.port}", "version": args.version, "sha256": digest}), flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
