#!/usr/bin/env bash
# seed-destinations.sh: seeds the rows the harness's destination pages draw
# (Drive, Brain, Inbox) on the LOCAL instance, as the user the walk signs in
# as, so a walk captures full pages rather than empty states.
#
#   scripts/harness/seed-destinations.sh
#
# Drive: a folder "Harness walk" and three Markdown documents in it, the first
# carrying a comment and a reply, and a tree under it (Plans/Roadmap.md,
# Plans/Archive/Retrospective.md). Brain: four facts of the first fact kind
# declared under services/brain/kinds/ whose fields are all text, and an open
# proposal (the brain_analysis job runs when none is open). Governance: an
# allowed and a denied tool call through the govern hook. Inbox: three notices
# on the "instance-updates" stream, one about a session.
#
# Every row is looked up by its title or name first, so a second run seeds
# nothing it already finds. Brain facts and notices are written through an
# outbox, so a run straight after another may not see the first run's rows yet.
#
# Environment: HARNESS_WALK_INSTANCE (default http://localhost:8080; it must be
# localhost or 127.0.0.1), HARNESS_WALK_PROFILE (default full),
# HARNESS_WALK_ADMIN (a user id; default the instance's first admin), and
# HARNESS_SEED_SESSION (a harness session id, ses_..., for the notice about a
# session; without it that notice is published with no subject),
# HARNESS_SEED_PLUGIN (the govern hook's plugin_id, default enterprise-demo) and
# HARNESS_SEED_REQUIRE_DENY (1: the denied call must answer deny, not warn).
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

# Drive, the folder tree: "Plans" under the walk's folder and "Archive" under
# "Plans", each with a document, so the Drive draws nested folders.
# ensure_folder NAME PARENT LABEL: sets $got to the folder's id, seeding it when absent.
ensure_folder() {
    local name="$1" parent="$2" label="$3" body
    # Why: a listing holds one level, the folders under ?folder=.
    api GET "/api/v1/document-folders?folder=$parent"
    got="$(json 'next((f["id"] for f in doc["folders"] if f["name"] == arg[0] and (f.get("parent_id") or "") == arg[1]), None)' "$name" "$parent")"
    if [ -n "$got" ]; then
        row found "folder $label"
        return
    fi
    body="{\"name\": $(str "$name"), \"parent_id\": $(str "$parent")}"
    post_json /api/v1/document-folders "$body"
    got="$(json 'doc["id"]')"
    row seeded "folder $label"
}
# ensure_document NAME FOLDER LABEL: seeds a Markdown document in FOLDER when absent.
ensure_document() {
    local name="$1" in="$2" label="$3" have
    api GET "/api/v1/documents?folder=$in&limit=200"
    have="$(json 'next((d["id"] for d in doc["documents"] if d["name"] == arg[0]), None)' "$name")"
    if [ -n "$have" ]; then
        row found "document $label"
        return
    fi
    printf '# %s\n\nSeeded for the harness walk, inside a nested folder.\n' "${name%.md}" >"$work/doc.md"
    api POST /api/v1/documents \
        -F "file=@$work/doc.md;type=text/markdown" \
        --form-string "name=$name" \
        --form-string "folder_id=$in"
    row seeded "document $label"
}
got=""
ensure_folder "Plans" "$folder" "$folder_name/Plans"
plans="$got"
ensure_document "Roadmap.md" "$plans" "$folder_name/Plans/Roadmap.md"
ensure_folder "Archive" "$plans" "$folder_name/Plans/Archive"
archive="$got"
ensure_document "Retrospective.md" "$archive" "$folder_name/Plans/Archive/Retrospective.md"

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
# Brain proposals: only the brain's analyses create one, so the analysis job
# runs once when none is open, and the queue is read again.
# Why: the read runs in this shell, not in a substitution, so a refused read
# ends the run instead of reading as an empty queue.
open_proposals() {
    api GET "/api/v1/brain/proposals?limit=100"
    open_count="$(json 'sum(1 for p in (doc if isinstance(doc, list) else doc.get("proposals", [])) if p.get("status") == "open")')"
}
open_proposals
if [ "${open_count:-0}" -gt 0 ]; then
    row found "brain proposal ($open_count open)"
else
    "$server" --json infra jobs run brain_analysis >"$work/analysis.json" 2>&1 \
        || fail "running brain_analysis failed: $(tail -c 300 "$work/analysis.json")"
    open_proposals
    if [ "${open_count:-0}" -gt 0 ]; then
        row seeded "brain proposal ($open_count open, from brain_analysis)"
    else
        row skipped "brain proposal: brain_analysis drafted none from this instance's history"
    fi
fi

# Governance: one allowed call and one carrying an AWS key signature, sent to
# the govern hook the harness itself calls, under one session id so a second
# run finds them. The second is a deny when secret_scan enforces and a warn in
# the shipped warn mode; HARNESS_SEED_REQUIRE_DENY=1 makes a warn a failure.
gov_session="harness-walk-governance"
plugin="${HARNESS_SEED_PLUGIN:-enterprise-demo}"
decisions() {
    "$server" --json infra db query \
        "SELECT decision FROM governance_decisions WHERE session_id = '$gov_session' AND tool_name = '$1'" \
        2>/dev/null | python3 -I -c '
import json, sys
text = sys.stdin.read()
rows = json.loads(text[text.index("{"):]).get("items", []) if "{" in text else []
print(",".join(sorted({str(r.get("decision", "")) for r in rows})))'
}
# Why: the govern hook takes a hook token (audience hook), never a session
# token; it is minted as the harness mints it: a hook client provisioned
# with the session token, then a client-credentials grant for the plugin.
api POST /v1/auth/bridge/oauth-client -H 'Content-Type: application/json' --data-binary '{}'
hook_client="$(json 'doc["client_id"]')"
hook_secret="$(json 'doc["client_secret"]')"
hook_path="$(json '__import__("urllib.parse").parse.urlsplit(doc.get("token_endpoint") or "/oauth/token").path')"
status="$(curl -sS -o "$work/hook.json" -w '%{http_code}' -X POST \
    --data-urlencode grant_type=client_credentials --data-urlencode "client_id=$hook_client" \
    --data-urlencode "client_secret=$hook_secret" --data-urlencode "scope=hook:govern hook:track" \
    --data-urlencode audience=hook --data-urlencode "plugin_id=$plugin" \
    "$instance$hook_path")" || fail "POST $hook_path did not answer"
[ "$status" = 200 ] || fail "POST $hook_path answered $status: $(head -c 300 "$work/hook.json")"
hook_token="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["access_token"])' "$work/hook.json")"
govern() {
    local tool="$1" input="$2" label="$3" want="$4" have answer status
    have="$(decisions "$tool")" || fail "reading governance_decisions failed"
    case ",$have," in
        *",$want,"* | *",warn,"*)
            row found "governance decision $label ($have)"
            return
            ;;
    esac
    status="$(curl -sS -o "$work/body" -w '%{http_code}' -X POST \
        -H "Authorization: Bearer $hook_token" -H 'Content-Type: application/json' \
        --data-binary "{\"hook_event_name\": \"PreToolUse\", \"tool_name\": $(str "$tool"), \"tool_use_id\": \"toolu_seed_$tool\", \"agent_id\": \"harness\", \"session_id\": \"$gov_session\", \"cwd\": $(str "$repo"), \"tool_input\": $input}" \
        "$instance/api/public/hooks/govern?plugin_id=$plugin")" || fail "the govern hook did not answer"
    case "$status" in 2??) ;; *) fail "the govern hook answered $status: $(head -c 300 "$work/body")" ;; esac
    answer="$(json '(doc.get("hookSpecificOutput") or {}).get("permissionDecision") or ""')"
    case "$want:$answer" in
        allow:allow | deny:deny) row seeded "governance decision $label ($answer)" ;;
        deny:*)
            [ "${HARNESS_SEED_REQUIRE_DENY:-0}" != 1 ] \
                || fail "the govern hook answered '$answer' for $label, not deny (set secret_scan to mode: enforce)"
            row seeded "governance decision $label ($answer: governance runs in warn mode)"
            ;;
        *) fail "the govern hook answered '$answer' for $label, not $want: $(head -c 400 "$work/body")" ;;
    esac
}
govern Read '{"file_path": "README.md"}' "allowed Read" allow
govern Bash '{"command": "echo AKIAIOSFODNN7EXAMPLE"}' "denied Bash with an AWS key" deny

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
