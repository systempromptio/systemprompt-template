#!/usr/bin/env bash
# shellcheck disable=SC2154,SC2034
# seed-local-knowledge.sh: the Knowledge part of seed-local.sh (sourced
# after seed-lib.sh). One space, "Harness handbook", with four documents (one
# nested), read by every member (role user, read), through /api/v1/knowledge.
# A 404 from the tree means the profile has Knowledge off; it is noted, not
# fatal. Scheduled tasks are not seeded: see the end of seed-local.sh.

# know_body SPACE SLUG TITLE PARENT TEXT: the body of a document create.
know_body() {
    python3 -I -c '
import json, sys
space, slug, title, parent, text = sys.argv[1:6]
document = {"space": space, "slug": slug}
if parent:
    document["parent"] = parent
print(json.dumps({
    "document": document,
    "lang": "en",
    "variant": {"title": title, "description": text.split(".")[0], "body": "# " + title + "\n\n" + text + "\n"},
}))' "$1" "$2" "$3" "$4" "$5"
}

# ensure_know_doc SPACE SLUG TITLE PARENT TEXT: sets $know_doc to the id.
ensure_know_doc() {
    know_doc="$(jf "$work/tree.json" 'next((e["document"]["id"] for s in doc["spaces"] if s["space"]["id"] == arg[0] for e in s["documents"] if e["document"]["slug"] == arg[1]), None)' "$1" "$2")"
    if [ -n "$know_doc" ]; then
        row found "knowledge document $3"
        return
    fi
    post_json /api/v1/knowledge/documents "$(know_body "$1" "$2" "$3" "$4" "$5")"
    know_doc="$(json 'doc["document"]["id"]')"
    row seeded "knowledge document $3"
}

seed_knowledge() {
    local status space slug_name="harness-handbook" parent
    status="$(curl -sS -o "$work/tree.json" -w '%{http_code}' -H "Authorization: Bearer $token" \
        "$instance/api/v1/knowledge/tree")" || status=000
    case "$status" in
        2??) ;;
        404) row skipped "knowledge: /api/v1/knowledge answered 404 (Knowledge is off in profile $profile)"; return ;;
        *) row skipped "knowledge: GET /api/v1/knowledge/tree answered $status: $(head -c 160 "$work/tree.json")"; return ;;
    esac
    space="$(jf "$work/tree.json" 'next((s["space"]["id"] for s in doc["spaces"] if s["space"]["slug"] == arg[0]), None)' "$slug_name")"
    if [ -n "$space" ]; then
        row found "knowledge space Harness handbook"
    else
        post_json /api/v1/knowledge/spaces \
            "{\"slug\": \"$slug_name\", \"name\": \"Harness handbook\", \"default_lang\": \"en\", \"langs\": [\"en\"]}"
        space="$(json 'doc["id"]')"
        row seeded "knowledge space Harness handbook"
    fi
    api GET "/api/v1/knowledge/spaces/$space/access"
    if [ -n "$(json 'next((g["level"] for g in doc["own"] if g["subject"]["kind"] == "role" and g["subject"]["id"] == "user"), None)')" ]; then
        row found "knowledge space readable by every member"
    else
        # Why: the grant route replaces the space's own grants, so the existing ones go back with the new one.
        python3 -I -c '
import json, sys
panel = json.load(open(sys.argv[1]))
grants = [{"subject": g["subject"], "level": g["level"]} for g in panel["own"]]
grants.append({"subject": {"kind": "role", "id": "user"}, "level": "read"})
print(json.dumps(grants))' "$work/body" >"$work/grants.json"
        api PUT "/api/v1/knowledge/spaces/$space/access" -H 'Content-Type: application/json' \
            --data-binary "@$work/grants.json"
        row seeded "knowledge space readable by every member"
    fi
    ensure_know_doc "$space" getting-started "Getting started" "" \
        "Sign in, open the Brain and Drive from the sidebar, and start a session. Everything you save here is searchable by your agents."
    ensure_know_doc "$space" how-we-review "How we review" "" \
        "Every change needs one review and a green build before it merges. Reviewers answer within one working day."
    parent="$know_doc"
    ensure_know_doc "$space" release-checklist "Release checklist" "$parent" \
        "Run the migration dry run, post in the release channel, deploy the canary first, then the rest."
    ensure_know_doc "$space" glossary "Glossary" "" \
        "Brain: the facts the organisation keeps. Drive: shared documents. Routine: a task that runs on a schedule."
}
