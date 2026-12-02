#!/usr/bin/env python3
"""A loopback recording proxy between the server's gateway and the scripted upstream.

The scripted instance keeps its request record in memory, so this proxy is the
record the end-to-end run reads: one JSON line per request (method, path, the
model named in the body, whether an x-api-key header was sent, the response
status and the peer address), with every byte relayed unchanged, streamed
responses included. It listens on 127.0.0.1 only and forwards only to the
loopback origin it is given.

    upstream-proxy.py --target http://127.0.0.1:PORT --log FILE
    upstream-proxy.py --target-file FILE --log FILE
With --target-file the origin is read from FILE ({"url": ..., "key": ...}) on
every request, and the key replaces the x-api-key the server sent: run.sh
starts the scripted instance after the server, once the document its script
names exists. Until FILE exists every request is answered 503.
Prints {"port": N} on its first line once it listens.
"""
import argparse
import http.client
import http.server
import json
import socketserver
import sys
import threading
import urllib.parse

HOP = {"connection", "keep-alive", "transfer-encoding", "te", "trailer", "upgrade",
       "proxy-authorization", "proxy-authenticate", "host", "content-length"}


def loopback(url):
    return urllib.parse.urlsplit(url).hostname in ("127.0.0.1", "localhost", "::1")


def main():
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--target")
    group.add_argument("--target-file")
    parser.add_argument("--log", required=True)
    args = parser.parse_args()
    if args.target and not loopback(args.target):
        sys.exit("upstream-proxy: the target must be a loopback origin")
    lock = threading.Lock()

    def resolve():
        if args.target:
            return urllib.parse.urlsplit(args.target), None
        try:
            with open(args.target_file) as handle:
                named = json.load(handle)
        except (OSError, ValueError):
            return None, None
        if not loopback(named.get("url", "")):
            return None, None
        return urllib.parse.urlsplit(named["url"]), named.get("key")

    class Handler(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def log_message(self, *_):
            pass

        def relay(self):
            length = int(self.headers.get("Content-Length") or 0)
            body = self.rfile.read(length) if length else b""
            model = None
            try:
                model = json.loads(body).get("model") if body else None
            except (ValueError, AttributeError):
                model = None
            headers = {k: v for k, v in self.headers.items() if k.lower() not in HOP}
            target, key = resolve()
            if target is None:
                self.send_response(503)
                self.send_header("Content-Length", "0")
                self.send_header("Connection", "close")
                self.end_headers()
                self.close_connection = True
                return
            if key is not None:
                headers = {k: v for k, v in headers.items() if k.lower() != "x-api-key"}
                headers["x-api-key"] = key
            conn = http.client.HTTPConnection(target.hostname, target.port, timeout=120)
            conn.request(self.command, self.path, body=body, headers=headers)
            upstream = conn.getresponse()
            with lock, open(args.log, "a") as log:
                log.write(json.dumps({
                    "method": self.command,
                    "path": self.path,
                    "model": model,
                    "x_api_key": "x-api-key" in {k.lower() for k in self.headers.keys()},
                    "status": upstream.status,
                    "peer": self.client_address[0],
                }) + "\n")
            self.send_response(upstream.status)
            for key, value in upstream.getheaders():
                if key.lower() not in HOP:
                    self.send_header(key, value)
            self.send_header("Transfer-Encoding", "chunked")
            self.send_header("Connection", "close")
            self.end_headers()
            while True:
                chunk = upstream.read1(65536) if hasattr(upstream, "read1") else upstream.read(65536)
                if not chunk:
                    break
                self.wfile.write(b"%x\r\n%s\r\n" % (len(chunk), chunk))
                self.wfile.flush()
            self.wfile.write(b"0\r\n\r\n")
            self.wfile.flush()
            conn.close()
            self.close_connection = True

        do_GET = relay
        do_POST = relay

    class Server(socketserver.ThreadingMixIn, http.server.HTTPServer):
        daemon_threads = True

    server = Server(("127.0.0.1", 0), Handler)
    print(json.dumps({"port": server.server_address[1]}), flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
