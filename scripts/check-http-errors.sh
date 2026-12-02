#!/usr/bin/env bash
# HTTP status mapping and error causes stay typed (core's check-http-errors.sh
# holds core's entry crates to the first rule; it scans only core's tree, and
# the last two rules are this repository's admin handlers):
#
#   1. No inline map_err(|e| ApiError::ctor(...)) at a call site: the status
#      comes from an entry-local error type's From impls and bare ?.
#   2. No map_err closure stringifying its error binding into format!(): add a
#      typed variant carrying the source (#[from]/#[source]) instead.
#   3. An admin handler returns AdminResult<Response> / AdminHtmlResult<Response>,
#      never a bare Response or impl IntoResponse with no error channel.
#   4. No StatusCode::INTERNAL_SERVER_ERROR or FORBIDDEN literal in a handler:
#      the AdminError variant picks the status.
#
# A deliberate exception carries '// lint-ok: http-error' (rules 1, 3, 4) or
# '// lint-ok: error-adapt' (rule 2) on the line, within the three lines above
# it, or on the line below (rustfmt moves long trailing comments).
#
#   scripts/check-http-errors.sh [--self-test]
set -uo pipefail
. "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"
HANDLERS=extensions/web/admin/src/handlers

if [ "${1:-}" = --self-test ]; then
    gate_tmp
    t="$GATE_TMP/tree"
    gate_plant "$t" extensions/web/admin/Cargo.toml '[package]'
    gate_plant "$t" extensions/web/admin/src/handlers/ok.rs 'pub async fn h() -> AdminResult<Response> {' '    Ok(x.map_err(|e| Error::Db {' '        source: e,' '        context: format!("ctx"),' '    })?)' '}'
    gate_expect pass "a typed handler keeping its cause" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/web/admin/src/handlers/bad.rs 'pub async fn h() -> Response {' '}'
    gate_expect fail "a handler with no error channel" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/web/admin/src/handlers/bad.rs '// lint-ok: http-error' 'pub async fn h() -> Response {' '}'
    gate_expect pass "an annotated exception" env GATE_ROOT="$t" bash "$0"
    gate_plant "$t" extensions/web/admin/src/flat.rs 'fn f() {' '    x.map_err(|e| Error::Db(format!("db: {}", e)))' '}'
    gate_expect fail "a cause flattened into format!" env GATE_ROOT="$t" bash "$0"
    rm "$t/extensions/web/admin/src/flat.rs"
    gate_plant "$t" extensions/web/admin/src/inline.rs 'fn f() { x.map_err(|e| ApiError::not_found(e))?; }'
    gate_expect fail "an inline ApiError mapping" env GATE_ROOT="$t" bash "$0"
    gate_self_test_done check-http-errors
fi

cd "$GATE_ROOT" || exit 2
gate_tmp
command -v rg > /dev/null || { echo "check-http-errors: ripgrep (rg) is required" >&2; exit 2; }
gate_files_under extensions src | grep -E '\.rs$' | grep -Ev '(^|/)(tests|target)/' > "$GATE_TMP/files"
grep -E "^$HANDLERS/" "$GATE_TMP/files" > "$GATE_TMP/handlers"
status=0

# report TITLE FIX FILE: prints FILE's hits under TITLE and FIX, and fails.
report() {
    [ -s "$3" ] || return 0
    printf 'check-http-errors: %s\n%s\n' "$1" "$2"
    cat "$3"
    status=1
}

: > "$GATE_TMP/inline"
[ -s "$GATE_TMP/files" ] && xargs rg -Un --multiline-dotall --no-heading --color=never --with-filename \
    'map_err\(\s*\|[^|]*\|\s*ApiError::' < "$GATE_TMP/files" | grep -v 'lint-ok: http-error' | grep -v '^[[:space:]]*$' > "$GATE_TMP/inline"
report "inline map_err into ApiError at a call site." \
    "Map domain -> HTTP via an entry-local error type's From impls and propagate with bare ?:" "$GATE_TMP/inline"

: > "$GATE_TMP/flattened"
[ -s "$GATE_TMP/files" ] && xargs awk '
    function judge(   i, j, hi, bind, bre, stripped, hit, kept, ok) {
        for (i = 1; i <= n; i++) {
            if (!match(line[i], /map_err\(\|[a-z_][a-z0-9_]*[:|]/)) continue
            bind = substr(line[i], RSTART + 9, RLENGTH - 10)
            hi = i + 3; if (hi > n) hi = n
            hit = 0; kept = 0; ok = 0
            bre = "[^A-Za-z0-9_]" bind "[^A-Za-z0-9_]"
            for (j = i; j <= hi; j++) {
                stripped = line[j]
                if (j == i) sub(/.*map_err\(\|[a-z_][a-z0-9_]*[:|]*/, "", stripped)
                if (line[j] ~ /lint-ok: error-adapt/) ok = 1
                if (stripped ~ ("format!\\(.*\\)[[:space:]]*,[[:space:]]*&?" bind "[^A-Za-z0-9_]")) kept = 1
                else if (stripped ~ /format!/ && (" " stripped " ") ~ bre) hit = 1
                else if ((" " stripped " ") ~ bre) kept = 1
            }
            if (i > 1 && line[i-1] ~ /lint-ok: error-adapt/) ok = 1
            if (hit && !kept && !ok) printf "%s:%d:%s\n", fname, i, line[i]
        }
        delete line
    }
    FNR == 1 { if (NR > 1) judge(); n = 0; fname = FILENAME }
    { line[++n] = $0 }
    END { if (NR > 0) judge() }' < "$GATE_TMP/files" > "$GATE_TMP/flattened"
report "map_err flattening a typed cause into format!()." \
    "Add a typed error variant carrying the source (#[from]/#[source]) and propagate with bare ?:" "$GATE_TMP/flattened"

# scan PATTERN: handler lines matching PATTERN with no http-error exemption near them.
scan() {
    [ -s "$GATE_TMP/handlers" ] || return 0
    xargs awk -v pat="$1" '
        function judge(   i, j, lo, ok) {
            for (i = 1; i <= n; i++) {
                if (line[i] !~ pat) continue
                lo = i - 3; if (lo < 1) lo = 1
                ok = 0
                for (j = lo; j <= i + 1; j++) if (line[j] ~ /lint-ok: http-error/) ok = 1
                if (!ok) printf "%s:%d:%s\n", fname, i, line[i]
            }
            delete line
        }
        FNR == 1 { if (NR > 1) judge(); n = 0; fname = FILENAME }
        { line[++n] = $0 }
        END { if (NR > 0) judge() }' < "$GATE_TMP/handlers"
}

scan '->[[:space:]]*(impl IntoResponse|Response)[[:space:]]*[{]' > "$GATE_TMP/untyped"
report "handler returns an untyped response." \
    "Return AdminResult<Response>, or AdminHtmlResult<Response> for a page, so the error variant picks the status:" "$GATE_TMP/untyped"

scan 'StatusCode::(INTERNAL_SERVER_ERROR|FORBIDDEN)' > "$GATE_TMP/literals"
report "raw status literal in a handler." \
    "Use AdminError::Forbidden / AdminError::internal so classification and logging happen in one place:" "$GATE_TMP/literals"

[ "$status" -eq 0 ] && echo "check-http-errors: OK"
exit "$status"
