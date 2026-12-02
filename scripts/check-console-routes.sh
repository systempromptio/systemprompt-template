#!/usr/bin/env bash
# Gate: every admin console template is in the route manifest the browser walk
# reads (playwright/tests/support/console-routes.json).
#
# A template under storage/files/admin/templates is a page, so it needs a GET
# route, a page kind and, when its route carries an id, the list page and link
# that lead to one. A template no route reaches is listed under "unrouted" with
# a date and a reason. Every .hbs under storage/files/admin/partials is
# declared as a layout or a partial. An entry naming a file that no longer
# exists fails the gate, so the lists only shrink. Waivers name a page and a
# check, with a date and a reason; the walk itself fails a waiver whose check
# passes.
#   scripts/check-console-routes.sh              check the repository
#   scripts/check-console-routes.sh --self-test  run the gate over fixture cases
# Needs jq. Read-only, no server.
set -euo pipefail
LC_ALL=C
export LC_ALL

kinds='^(list|detail|form|dashboard)$'
shapes='^(list|detail|stackedList|form|waterfall|dashboard)$'
principals='^(admin|user|anon)$'
checks='^(open|shell|tokens|focus|axe-light|axe-dark|density-(1440|1024|768|390))$'
dated='^[0-9]{4}-[0-9]{2}-[0-9]{2}$'

# comm_report WHAT PROBLEM : one problem per line of `comm -3` output, whose
# tab-led lines are manifest entries with no file.
comm_report() {
    awk -F'\t' -v what="$1" -v problem="$2" '
        $1 == "" { print "stale manifest entry: " what " " $2 " has no file"; next }
        { print what " " $1 " " problem }'
}

# check ROOT : prints every problem, returns 1 when there is one.
check() {
    local root="$1" m="$1/playwright/tests/support/console-routes.json" tdir="$1/storage/files/admin/templates"
    local pdir="$1/storage/files/admin/partials" probs
    [ -f "$m" ] || { echo "check-console-routes: $m is missing"; return 1; }
    jq -e . "$m" > /dev/null 2>&1 || { echo "check-console-routes: $m is not valid JSON"; return 1; }
    probs="$(
        {
            # Templates on disk against pages and unrouted, both directions.
            comm -3 \
                <(find "$tdir" -maxdepth 1 -name '*.hbs' -exec basename {} .hbs \; | sort) \
                <(jq -r '(.pages // [])[].template, (.unrouted // [])[].template' "$m" | sort -u) \
                | comm_report template 'has no manifest entry'
            jq -r '(.pages // [])[].template, (.unrouted // [])[].template' "$m" | sort | uniq -d \
                | sed 's/^/template listed more than once: /'
            # Partials on disk against layouts and partials.
            comm -3 \
                <(cd "$pdir" && find . -name '*.hbs' | sed 's#^\./##' | sort) \
                <(jq -r '(.layouts // [])[], (.partials // [])[]' "$m" | sort -u) \
                | comm_report partial 'is declared neither a layout nor a partial'
            jq -r '(.layouts // [])[], (.partials // [])[]' "$m" | sort | uniq -d \
                | sed 's/^/partial declared more than once: /'
            # Each page entry is complete.
            jq -r --arg k "$kinds" --arg s "$shapes" --arg p "$principals" '
                (.pages // []) as $pages | ($pages | map(.template)) as $names
                | $pages[] | . as $e
                | (if (.route // "" | test("^/(admin|bridge-auth)(/|$)")) then empty else "page \(.template): route must start with /admin or /bridge-auth" end),
                  (if (.kind // "" | test($k)) then empty else "page \(.template): kind must be list, detail, form or dashboard" end),
                  (if has("density") and (.density | test($s) | not) then "page \(.template): unknown density shape \(.density)" else empty end),
                  (if has("as") and (.as | test($p) | not) then "page \(.template): as must be admin, user or anon" else empty end),
                  (if (.route | test("[{]")) then
                      (if (.seed.from // "") == "" or (.seed.link // "") == "" then "page \(.template): an id route needs seed.from and seed.link"
                       elif ($names | index($e.seed.from)) == null then "page \(.template): seed.from \($e.seed.from) is not a page"
                       else empty end)
                   else empty end)' "$m"
            # Dated entries carry a date and a reason.
            jq -r --arg d "$dated" '
                (.unrouted // [])[] | select((.since // "" | test($d) | not) or ((.reason // "") == ""))
                | "unrouted \(.template): needs since (YYYY-MM-DD) and reason"' "$m"
            jq -r --arg d "$dated" --arg c "$checks" '
                (.pages // [] | map(.template)) as $names
                | (.waivers // [])[] | . as $w
                | (if (.since // "" | test($d) | not) or ((.reason // "") == "") then "waiver \(.template)/\(.check): needs since (YYYY-MM-DD) and reason" else empty end),
                  (if (.check // "" | test($c) | not) then "waiver \(.template): unknown check \(.check)" else empty end),
                  (if ($names | index($w.template)) == null then "waiver \(.template): not a page in the manifest" else empty end)' "$m"
        } 2>&1
    )"
    if [ -n "$probs" ]; then
        echo "check-console-routes: $(printf '%s\n' "$probs" | wc -l | tr -d ' ') problem(s) in playwright/tests/support/console-routes.json:"
        printf '%s\n' "$probs" | sed 's/^/  /'
        return 1
    fi
    echo "check-console-routes: OK ($(jq '.pages | length' "$m") pages, $(jq '.unrouted | length' "$m") unrouted, $(jq '(.layouts | length) + (.partials | length)' "$m") layouts and partials)"
}

st_pass=0
st_wrong=0
case_() {
    local name="$1" expect="$2" dir="$tmp/$1" got
    cp -R "$base" "$dir"
    (cd "$dir" && eval "$3")
    if check "$dir" > "$dir.log" 2>&1; then got=pass; else got=fail; fi
    # Why: a jq failure also fails the gate, which would let a broken filter
    # pass every fail case for the wrong reason.
    if grep -q 'jq: error' "$dir.log"; then got=jq-error; fi
    if [ "$got" = "$expect" ]; then st_pass=$((st_pass + 1)); echo "  ok    $name ($got)"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$dir.log"; fi
}

# mf JQ-FILTER : rewrites the fixture manifest through a jq filter.
mf() {
    local f=playwright/tests/support/console-routes.json
    jq "$1" "$f" > "$f.new" && mv "$f.new" "$f"
}

self_test() {
    mkdir -p "$base/storage/files/admin/templates" "$base/storage/files/admin/partials/components" "$base/playwright/tests/support"
    : > "$base/storage/files/admin/templates/users.hbs"
    : > "$base/storage/files/admin/templates/user-detail.hbs"
    : > "$base/storage/files/admin/templates/orphan.hbs"
    : > "$base/storage/files/admin/partials/layout.hbs"
    : > "$base/storage/files/admin/partials/components/table.hbs"
    cat > "$base/playwright/tests/support/console-routes.json" <<'JSON'
{
  "pages": [
    { "template": "users", "route": "/admin/users", "kind": "list" },
    { "template": "user-detail", "route": "/admin/users/{id}", "kind": "detail",
      "seed": { "from": "users", "link": "a[href^='/admin/users/']" } }
  ],
  "layouts": ["layout.hbs"],
  "partials": ["components/table.hbs"],
  "unrouted": [{ "template": "orphan", "since": "2026-11-29", "reason": "no handler" }],
  "waivers": []
}
JSON
    export -f mf
    case_ clean pass ':'
    case_ template-without-entry fail ": > storage/files/admin/templates/new-page.hbs"
    case_ partial-undeclared fail ": > storage/files/admin/partials/components/kpi.hbs"
    case_ stale-page fail "rm storage/files/admin/templates/users.hbs; mf '.pages[1].seed.from = \"user-detail\"'"
    case_ stale-partial fail "rm storage/files/admin/partials/components/table.hbs"
    case_ duplicate fail "mf '.unrouted += [{template: \"users\", since: \"2026-11-29\", reason: \"x\"}]'"
    case_ bad-kind fail "mf '.pages[0].kind = \"page\"'"
    case_ bad-route fail "mf '.pages[0].route = \"/users\"'"
    case_ id-route-without-seed fail "mf 'del(.pages[1].seed)'"
    case_ seed-not-a-page fail "mf '.pages[1].seed.from = \"nowhere\"'"
    case_ unrouted-undated fail "mf 'del(.unrouted[0].since)'"
    case_ unrouted-unreasoned fail "mf '.unrouted[0].reason = \"\"'"
    case_ waiver-dated pass "mf '.waivers = [{template: \"users\", check: \"density-390\", since: \"2026-11-29\", reason: \"wide table\", owner: \"W4\"}]'"
    case_ waiver-undated fail "mf '.waivers = [{template: \"users\", check: \"density-390\", reason: \"wide table\"}]'"
    case_ waiver-unknown-check fail "mf '.waivers = [{template: \"users\", check: \"vibes\", since: \"2026-11-29\", reason: \"x\"}]'"
    case_ waiver-not-a-page fail "mf '.waivers = [{template: \"orphan\", check: \"shell\", since: \"2026-11-29\", reason: \"x\"}]'"
    case_ invalid-json fail "printf '{' > playwright/tests/support/console-routes.json"
    case_ missing-manifest fail "rm playwright/tests/support/console-routes.json"
}

self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        base="$tmp/base"
        mkdir -p "$base"
        echo "check-console-routes: self-test"
        self_test
        echo "check-console-routes: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '')
        check "$(cd "$(dirname "$self")/.." && pwd)"
        ;;
    *) echo "usage: scripts/check-console-routes.sh [--self-test]" >&2; exit 2 ;;
esac
