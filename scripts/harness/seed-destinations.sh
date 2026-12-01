#!/usr/bin/env bash
# seed-destinations.sh: seeds the rows the harness's destination pages draw
# (Drive, Brain, Inbox) on the LOCAL instance, as the user the walk signs in
# as, so a walk captures full pages rather than empty states.
#
#   scripts/harness/seed-destinations.sh
#
# Drive: a folder "Harness walk" and three Markdown documents in it, the first
# carrying a comment and a reply. Brain: four facts of the first fact kind
# declared under services/brain/kinds/ whose fields are all text. Inbox: three
# notices on the "instance-updates" stream, one about a session.
#
# Every row is looked up by its title or name first, so a second run seeds
# nothing it already finds. Brain facts and notices are written through an
# outbox, so a run straight after another may not see the first run's rows yet.
#
# Environment: HARNESS_WALK_INSTANCE (default http://localhost:8080; it must be
# localhost or 127.0.0.1), HARNESS_WALK_PROFILE (default full),
# HARNESS_WALK_ADMIN (a user id; default the instance's first admin), and
# HARNESS_SEED_SESSION (a harness session id, ses_..., for the notice about a
# session; without it that notice is published with no subject).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
instance="${HARNESS_WALK_INSTANCE:-http://localhost:8080}"
instance="${instance%/}"
profile="${HARNESS_WALK_PROFILE:-full}"
session="${HARNESS_SEED_SESSION:-}"

fail() { echo "seed-destinations.sh: $*" >&2; exit 1; }

host="$(python3 -I -c 'import sys, urllib.parse; print(urllib.parse.urlsplit(sys.argv[1]).hostname or "")' "$instance")"
case "$host" in
    localhost|127.0.0.1) ;;
    *) echo "seed-destinations.sh: $instance is not a local instance; this script seeds localhost or 127.0.0.1 only" >&2; exit 2 ;;
esac
command -v curl >/dev/null || fail "curl is not installed"

server="$repo/target/flavour-$profile/debug/systemprompt"
[ -x "$server" ] || fail "no $server; build the $profile flavour first"
export SYSTEMPROMPT_PROFILE="$repo/.systemprompt/profiles/$profile/profile.yaml"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Why: the same user the walk signs in as, picked the way walk.sh picks it.
user="${HARNESS_WALK_ADMIN:-}"
if [ -z "$user" ]; then
    user="$("$server" --json admin users list 2>/dev/null | python3 -I -c '
import json, sys
text = sys.stdin.read()
rows = json.loads(text[text.index("{"):])["items"]
admins = [r for r in rows if "admin" in r.get("roles", "")]
print((admins or rows)[0]["id"])')" || fail "listing the instance's users failed"
fi
"$server" --json admin users api-key issue --user "$user" --name "harness-seed-$(date +%s)" \
    --secret-file "$work/pat.txt" >"$work/pat.json" 2>&1 \
    || fail "PAT issue failed: $(cat "$work/pat.json")"
pat="$(tr -d '\r\n' <"$work/pat.txt")"
# Why: the API takes a session token, not the key itself; the key is
# exchanged for one the way a signed-in device does it.
status="$(curl -sS -o "$work/session.json" -w '%{http_code}' -X POST \
    -H "Authorization: Bearer $pat" -H 'Content-Type: application/json' --data-binary '{}' \
    "$instance/v1/auth/bridge/pat")" || fail "POST /v1/auth/bridge/pat did not answer"
[ "$status" = 200 ] || fail "POST /v1/auth/bridge/pat answered $status: $(head -c 300 "$work/session.json")"
token="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["token"])' "$work/session.json")"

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

# api METHOD ROUTE [curl args...]: the answer's body lands in $work/body; a
# status outside 2xx ends the run naming the route and the status.
api() {
    local method="$1" route="$2" status
    shift 2
    status="$(curl -sS -o "$work/body" -w '%{http_code}' -X "$method" \
        -H "Authorization: Bearer $token" "$@" "$instance$route")" \
        || fail "$method $route did not answer"
    case "$status" in
        2??) return 0 ;;
    esac
    case "$status:$route" in
        404:/api/v1/brain/*) fail "$method $route answered 404: the brain is off in profile $profile (brain.enabled)" ;;
    esac
    fail "$method $route answered $status: $(head -c 300 "$work/body")"
}

# json EXPR [ARG...]: evaluates EXPR over $work/body as 'doc', with the
# arguments as 'arg', and prints the value.
json() {
    python3 -I -c '
import json, sys
doc = json.load(open(sys.argv[1]))
value = eval(sys.argv[2], {"doc": doc, "arg": sys.argv[3:]})
print("" if value is None else value)' "$work/body" "$@"
}

post_json() {
    api POST "$1" -H 'Content-Type: application/json' --data-binary "$2"
}

str() { python3 -I -c 'import json, sys; print(json.dumps(sys.argv[1]))' "$1"; }

echo "==> seeding $instance as $user"

# Drive
folder_name="Harness walk"
api GET /api/v1/documents
folder="$(json 'next((f["id"] for f in doc["folders"] if f["name"] == arg[0]), None)' "$folder_name")"
if [ -n "$folder" ]; then
    row found "folder $folder_name"
else
    post_json /api/v1/document-folders "{\"name\": $(str "$folder_name")}"
    folder="$(json 'doc["id"]')"
    row seeded "folder $folder_name"
fi

api GET "/api/v1/documents?folder=$folder&limit=200"
cp "$work/body" "$work/listing.json"
first=""
# Why: the name's extension picks the format, and only a Markdown document
# has the lines a comment anchors to.
for name in "Launch plan.md" "Weekly notes.md" "Onboarding checklist.md"; do
    cp "$work/listing.json" "$work/body"
    doc="$(json 'next((d["id"] for d in doc["documents"] if d["name"] == arg[0]), None)' "$name")"
    if [ -n "$doc" ]; then
        row found "document $name"
    else
        printf '# %s\n\nSeeded for the harness walk.\n' "${name%.md}" >"$work/doc.md"
        api POST /api/v1/documents \
            -F "file=@$work/doc.md;type=text/markdown" \
            --form-string "name=$name" \
            --form-string "folder_id=$folder"
        doc="$(json 'doc["document"]["id"]')"
        row seeded "document $name"
    fi
    [ -n "$first" ] || first="$doc"
done

comment_body="Can we move the launch to Thursday?"
reply_body="Thursday works for the team."
api GET "/api/v1/documents/$first/comments"
cp "$work/body" "$work/comments.json"
comment="$(json 'next((c["id"] for c in doc["comments"] if c["body"] == arg[0] and not c.get("parent_id")), None)' "$comment_body")"
if [ -n "$comment" ]; then
    row found "comment on Launch plan"
else
    api GET "/api/v1/documents/$first/read"
    node="$(json 'doc["lines"][-1].split(":")[0]')"
    post_json "/api/v1/documents/$first/comments" \
        "{\"body\": $(str "$comment_body"), \"anchor\": {\"node\": $(str "$node")}}"
    comment="$(json 'doc["id"]')"
    row seeded "comment on Launch plan"
fi
cp "$work/comments.json" "$work/body"
reply="$(json 'next((c["id"] for c in doc["comments"] if c["body"] == arg[0] and c.get("parent_id") == arg[1]), None)' "$reply_body" "$comment")"
if [ -n "$reply" ]; then
    row found "reply on Launch plan"
else
    post_json "/api/v1/documents/$first/comments" \
        "{\"body\": $(str "$reply_body"), \"parent_id\": $(str "$comment")}"
    row seeded "reply on Launch plan"
fi

# Brain
api GET "/api/v1/brain/facts?limit=1"
kinds_dir="$repo/services/brain/kinds"
decl=""
if [ -d "$kinds_dir" ]; then
    decl="$(python3 -I -c '
import glob, json, sys
try:
    import yaml
except ImportError:
    sys.exit(0)
for path in sorted(glob.glob(sys.argv[1] + "/*.yaml")):
    with open(path) as f:
        kind = yaml.safe_load(f) or {}
    fields = kind.get("fields") or {}
    texts = [n for n, d in fields.items() if (d or {}).get("type") == "text"]
    if texts and len(texts) == len(fields):
        print(json.dumps({"kind": kind["kind"], "subject": kind["subject"], "fields": texts}))
        break' "$kinds_dir")"
fi
if [ -z "$decl" ]; then
    row skipped "brain facts: no kind under services/brain/kinds/ has only text fields (or python3 has no yaml)"
else
    kind="$(python3 -I -c 'import json, sys; print(json.loads(sys.argv[1])["kind"])' "$decl")"
    subject_kind="$(python3 -I -c 'import json, sys; print(json.loads(sys.argv[1])["subject"])' "$decl")"
    api GET "/api/v1/brain/facts?kind=$kind&subject=$subject_kind:harness-walk&limit=100"
    cp "$work/body" "$work/facts.json"
    for text in "The launch moved to Thursday" "Weekly notes go out on Fridays" \
                "New starters pair for their first week" "The design review is fortnightly"; do
        cp "$work/facts.json" "$work/body"
        have="$(json 'any(arg[0] in [str(v) for v in f["fields"].values()] for f in doc["facts"])' "$text")"
        if [ "$have" = "True" ]; then
            row found "fact $text"
            continue
        fi
        body="$(python3 -I -c '
import json, sys
decl, user, text = json.loads(sys.argv[1]), sys.argv[2], sys.argv[3]
print(json.dumps({
    "kind": decl["kind"],
    "subject": {"kind": decl["subject"], "id": "harness-walk"},
    "fields": {name: text for name in decl["fields"]},
    "scope": {"level": "user", "key": user},
}))' "$decl" "$user" "$text")"
        post_json /api/v1/brain/facts "$body"
        row seeded "fact $text"
    done
fi
# Why: proposals come only from the brain's analyses; no route creates one.
row skipped "brain proposals: only the brain's analyses create them, and no route does"

# Inbox
api GET "/api/v1/notifications?limit=200"
cp "$work/body" "$work/feed.json"

# Why: nobody is told of their own notice, so the walk's user cannot publish
# the notices they are to receive. A second account publishes them: it holds
# the admin role (the stream's publishers) only while this script runs.
announcer_email="announcer@harness.invalid"
"$server" --json admin users create --name harness-announcer --email "$announcer_email" \
    --display-name "Instance operator" --if-not-exists >"$work/announcer.json" 2>&1 \
    || fail "creating the announcer account failed: $(tail -c 300 "$work/announcer.json")"
announcer="$("$server" --json admin users list 2>/dev/null | python3 -I -c '
import json, sys
text = sys.stdin.read()
rows = json.loads(text[text.index("{"):])["items"]
print(next(r["id"] for r in rows if r["email"] == sys.argv[1]))' "$announcer_email")" \
    || fail "the announcer account is not listed"
demote() { "$server" --json admin users role demote "$announcer" -y >/dev/null 2>&1 || true; }
trap 'demote; rm -rf "$work"' EXIT
"$server" --json admin users role promote "$announcer" -y >"$work/promote.json" 2>&1 \
    || fail "promoting the announcer failed: $(tail -c 300 "$work/promote.json")"
"$server" --json admin users api-key issue --user "$announcer" --name "harness-seed-$(date +%s)" \
    --secret-file "$work/announcer-pat.txt" >"$work/pat.json" 2>&1 \
    || fail "PAT issue failed: $(cat "$work/pat.json")"
status="$(curl -sS -o "$work/session.json" -w '%{http_code}' -X POST \
    -H "Authorization: Bearer $(tr -d '\r\n' <"$work/announcer-pat.txt")" \
    -H 'Content-Type: application/json' --data-binary '{}' \
    "$instance/v1/auth/bridge/pat")" || fail "POST /v1/auth/bridge/pat did not answer"
[ "$status" = 200 ] || fail "POST /v1/auth/bridge/pat answered $status: $(head -c 300 "$work/session.json")"
token="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["token"])' "$work/session.json")"

notice() {
    local title="$1" text="$2" subjects="$3" attention="$4"
    cp "$work/feed.json" "$work/body"
    if [ "$(json 'any(n["title"] == arg[0] for n in doc["notifications"])' "$title")" = "True" ]; then
        row found "notice $title"
        return
    fi
    post_json /api/v1/notifications/streams/instance-updates/publish \
        "{\"title\": $(str "$title"), \"body\": $(str "$text"), \"subjects\": $subjects, \"attention\": \"$attention\"}"
    row seeded "notice $title"
}
notice "Maintenance window on Saturday" "The instance restarts at 06:00 UTC." "[]" "silent"
notice "New models available" "Haiku and Sonnet are on the gateway." "[]" "human"
case "$session" in
    ses_*)
        notice "A session needs your review" "The walk's session finished a run." \
            "[{\"kind\": \"session\", \"id\": $(str "$session")}]" "human"
        ;;
    *)
        echo "no HARNESS_SEED_SESSION (ses_...) set; the session notice is published with no subject"
        notice "A session needs your review" "The walk's session finished a run." "[]" "human"
        ;;
esac

echo "==> $seeded seeded, $found found, $skipped skipped"
