#!/usr/bin/env bash
# shellcheck disable=SC2154,SC2034
# seed-lib.sh: the helpers scripts/harness/seed-local.sh and its parts share.
# Sourced, never run. It holds the local-only guard, the account and session
# minting (a PAT issued through the CLI, exchanged at /v1/auth/bridge/pat for
# the session token the Drive, Brain and notification APIs take as a Bearer;
# the console JSON APIs refuse a PAT itself), the HTTP and JSON helpers, and
# the tally.
#
# Callers set: instance, profile, repo. After seed_init: server, work, admin,
# token (the Bearer every api/soft call sends; reassign it to act as another
# account).

fail() { echo "seed-local.sh: $*" >&2; exit 1; }

seeded=0
found=0
skipped=0
row() {
    case "$1" in
        seeded) seeded=$((seeded + 1)) ;;
        found) found=$((found + 1)) ;;
        skipped) skipped=$((skipped + 1)) ;;
    esac
    printf '%-8s %s\n' "$1" "$2"
}

# jf FILE EXPR [ARG...]: evaluates EXPR over the JSON in FILE as 'doc', the
# arguments as 'arg'; prints the value ("" for None).
jf() {
    python3 -I -c '
import json, sys
doc = json.load(open(sys.argv[1]))
value = eval(sys.argv[2], {"doc": doc, "arg": sys.argv[3:]})
print("" if value is None else value)' "$@"
}
# json EXPR [ARG...]: jf over the last api answer.
json() { local expr="$1"; shift; jf "$work/body" "$expr" "$@"; }
str() { python3 -I -c 'import json, sys; print(json.dumps(sys.argv[1]))' "$1"; }

# api METHOD ROUTE [curl args...]: the body lands in $work/body; a status
# outside 2xx ends the run naming the route and the status.
api() {
    local method="$1" route="$2" status
    shift 2
    status="$(curl -sS -o "$work/body" -w '%{http_code}' -X "$method" \
        -H "Authorization: Bearer $token" "$@" "$instance$route")" \
        || fail "$method $route did not answer"
    case "$status" in 2??) return 0 ;; esac
    fail "$method $route answered $status: $(head -c 300 "$work/body")"
}
post_json() { api POST "$1" -H 'Content-Type: application/json' --data-binary "$2"; }

# soft METHOD ROUTE [BODY]: a call whose refusal is reported, not fatal; the
# status is printed and the body kept in $work/soft.
soft() {
    local body="${3:-}"
    if [ -n "$body" ]; then
        curl -sS -o "$work/soft" -w '%{http_code}' -X "$1" -H "Authorization: Bearer $token" \
            -H 'Content-Type: application/json' --data-binary "$body" "$instance$2" || echo 000
    else
        curl -sS -o "$work/soft" -w '%{http_code}' -X "$1" -H "Authorization: Bearer $token" "$instance$2" || echo 000
    fi
}
soft_note() { head -c 160 "$work/soft" | tr '\r\n' '  '; }


# seed_init: the local-only guard, the server binary, the work directory and
# the admin account the walk signs in as.
seed_init() {
    command -v curl >/dev/null || fail "curl is not installed"
    command -v python3 >/dev/null || fail "python3 is not installed"
    local host
    host="$(python3 -I -c 'import sys, urllib.parse; print(urllib.parse.urlsplit(sys.argv[1]).hostname or "")' "$instance")"
    case "$host" in
        localhost | 127.0.0.1 | ::1) ;;
        *) echo "seed-local.sh: $instance is not a local instance; this seeds localhost, 127.0.0.1 or ::1 only" >&2; exit 2 ;;
    esac
    case "$profile" in *[!A-Za-z0-9_-]* | "") fail "profile '$profile' is not a profile name" ;; esac
    server="$repo/target/flavour-$profile/debug/systemprompt"
    [ -x "$server" ] || fail "no $server; build the $profile flavour first"
    export SYSTEMPROMPT_PROFILE="$repo/.systemprompt/profiles/$profile/profile.yaml"
    work="$(mktemp -d)"
    announcer=""
    trap 'cleanup' EXIT
    admin="${HARNESS_WALK_ADMIN:-}"
    if [ -z "$admin" ]; then
        admin="$(users_json | python3 -I -c '
import json, sys
rows = json.load(sys.stdin)["items"]
admins = [r for r in rows if "admin" in r.get("roles", "")]
print((admins or rows)[0]["id"])')" || fail "listing the instance's users failed"
    fi
    token="$(mint_token "$admin")"
}

# cleanup: the announcer holds the admin role only while the seed runs.
cleanup() {
    if [ -n "$announcer" ]; then
        "$server" --json admin users role demote "$announcer" -y >/dev/null 2>&1 || true
    fi
    rm -rf "$work"
}

# users_json: every account, anonymous ones included, as the CLI's JSON.
users_json() {
    "$server" --json admin users list --limit 500 --include-anonymous 2>/dev/null | python3 -I -c '
import sys
text = sys.stdin.read()
sys.stdout.write(text[text.index("{"):])'
}
# user_id_by_email EMAIL: the account's id, empty when there is none.
user_id_by_email() {
    users_json | python3 -I -c '
import json, sys
rows = json.load(sys.stdin)["items"]
print(next((r["id"] for r in rows if r.get("email") == sys.argv[1]), ""))' "$1"
}

# mint_token USER_ID: a session token for the account (a fresh key each run).
mint_token() {
    local pat status
    "$server" --json admin users api-key issue --user "$1" --name "harness-seed-$(date +%s)" \
        --secret-file "$work/pat.txt" >"$work/pat.json" 2>&1 \
        || fail "PAT issue failed: $(head -c 300 "$work/pat.json")"
    pat="$(tr -d '\r\n' <"$work/pat.txt")"
    status="$(curl -sS -o "$work/session.json" -w '%{http_code}' -X POST \
        -H "Authorization: Bearer $pat" -H 'Content-Type: application/json' --data-binary '{}' \
        "$instance/v1/auth/bridge/pat")" || fail "POST /v1/auth/bridge/pat did not answer"
    [ "$status" = 200 ] || fail "POST /v1/auth/bridge/pat answered $status: $(head -c 300 "$work/session.json")"
    python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["token"])' "$work/session.json"
}

# ensure_user NAME EMAIL DISPLAY [ROLES]: creates the account when absent
# (by name), sets ROLES when given, and leaves its id in $made_user.
ensure_user() {
    local name="$1" email="$2" display="$3" roles="${4:-}" had
    had="$(user_id_by_email "$email")"
    "$server" --json admin users create --name "$name" --email "$email" \
        --display-name "$display" --if-not-exists >"$work/user.json" 2>&1 \
        || fail "creating $name failed: $(head -c 300 "$work/user.json")"
    made_user="$(user_id_by_email "$email")"
    [ -n "$made_user" ] || fail "the account $email is not listed after creating it"
    if [ -n "$roles" ]; then
        "$server" --json admin users role assign "$made_user" --roles "$roles" -y >"$work/user.json" 2>&1 \
            || fail "assigning $roles to $name failed: $(head -c 300 "$work/user.json")"
    fi
    if [ -n "$had" ]; then row found "member $display"; else row seeded "member $display"; fi
}

# announcer_up: the second account that publishes what the admin is to
# receive (nobody is told of their own notice); it holds the admin role only
# until cleanup. Leaves $announcer, $announcer_token.
announcer_up() {
    ensure_user harness-announcer announcer@harness.invalid "Instance operator"
    announcer="$made_user"
    "$server" --json admin users role promote "$announcer" -y >"$work/promote.json" 2>&1 \
        || fail "promoting the announcer failed: $(head -c 300 "$work/promote.json")"
    announcer_token="$(mint_token "$announcer")"
}
