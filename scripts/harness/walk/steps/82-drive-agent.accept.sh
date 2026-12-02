#!/usr/bin/env bash
# 82-drive-agent.accept.sh SHOT DOCUMENT: the person's side of a proposed
# edit, which the app hands to the browser. Started in the background by a
# segment's setup, it waits until the walk has captured SHOT (the proposal in
# the pane with "Review in the browser"), then accepts every open proposal on
# DOCUMENT through the instance's API as the walk's user in a browser
# session, as the person would on the document's page. DOCUMENT is an id, or
# name:TEXT for the first document whose name holds TEXT.
#
# Only a person's browser session may review a proposal; the walk's key and
# the app's sign-in are classed as agents and are refused. The session is
# the access_token cookie of the walk user's own web sign-in, given as
# HARNESS_WALK_PERSON_TOKEN; it is sent as that cookie with the site's
# Origin, as the browser sends it. Without it nothing is accepted and the
# segment's wait for the proposal to leave the pane fails, naming why here.
set -euo pipefail
shot="${1:?the capture to wait for}"
document="${2:?the document whose proposals to accept}"
instance="${HARNESS_WALK_INSTANCE:-http://localhost:8080}"
token="${HARNESS_WALK_PERSON_TOKEN:-}"
say() { printf '82-drive-agent.accept: %s\n' "$*"; }
[ -n "$token" ] || { say "no HARNESS_WALK_PERSON_TOKEN: no person session, so no proposal is accepted"; exit 1; }
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
api() {
    local method="$1" route="$2"
    curl -sS -o "$work/body" -w '%{http_code}' -X "$method" \
        -H "Cookie: access_token=$token" -H "Origin: $instance" -H 'Sec-Fetch-Site: same-origin' \
        -H 'Content-Type: application/json' "$instance$route" --data-binary @"$work/send"
}
printf '{}' >"$work/send"
for _ in $(seq 600); do [ -f "$shot" ] && break; sleep 1; done
[ -f "$shot" ] || { say "the walk never captured $shot"; exit 1; }
case "$document" in name:*)
    printf '' >"$work/send"
    query="$(python3 -I -c 'import sys, urllib.parse; print(urllib.parse.quote(sys.argv[1]))' "${document#name:}")"
    status="$(api GET "/api/v1/documents?scope=mine&query=$query")"
    [ "$status" = 200 ] || { say "listing documents answered $status"; exit 1; }
    document="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["documents"][0]["id"])' "$work/body")"
    printf '{}' >"$work/send"
    ;; esac
accepted=0
for _ in $(seq 60); do
    printf '' >"$work/send"
    status="$(api GET "/api/v1/documents/$document/proposals")"
    [ "$status" = 200 ] || { say "listing proposals answered $status"; exit 1; }
    open="$(python3 -I -c '
import json, sys
rows = json.load(open(sys.argv[1])).get("proposals", [])
print(" ".join(r["id"] for r in sorted(rows, key=lambda r: r["created_at"]) if r["status"] == "open"))' "$work/body")"
    if [ -n "$open" ]; then
        for proposal in $open; do
            printf '{}' >"$work/send"
            status="$(api POST "/api/v1/documents/$document/proposals/$proposal/accept")"
            [ "$status" = 200 ] || { say "accepting $proposal answered $status: $(head -c 300 "$work/body")"; exit 1; }
            say "accepted $proposal as the person"
            accepted=$((accepted + 1))
        done
        break
    fi
    sleep 1
done
[ "$accepted" -gt 0 ] || { say "no open proposal on $document"; exit 1; }
