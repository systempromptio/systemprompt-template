#!/usr/bin/env bash
# Gate U11 (honest words): the strings of the native views, every .rs file
# under extensions/ui/crates/ui-views/src and extensions/ui/crates/ui-phone/src.
# Four rules, kept cheap and plain:
#   bare-error   a literal that is only "Error", "Failed", "An error occurred"
#                or "Something went wrong" (any case, a trailing . ! or :)
#                says nothing a person can act on (ui-views only: the phone
#                names a run's Failed state and an Error line of its log, and
#                keys its error state "error")
#   title        a title is a noun phrase: a `*TITLE*` const, a `title:`
#                field or a `.title(` call whose literal ends in . ! ? or :,
#                or holds a verb marker (is, are, was, were, has, have, can,
#                cannot, could, will, would, please, or a word ending n't),
#                is a sentence
#   raw-error    an error value interpolated as is ({e}, {err}, {error}, with
#                any format spec, or e, err, error, or .to_string() passed as
#                a format argument) shows the person a cause without the next
#                step; it must go through explain(cause, next_step), and a line
#                calling explain( passes
#   phone-literal  (ui-phone only) a literal that opens like a word a person
#                reads (a capital, then a lower-case letter) outside the
#                catalogues (a words/, faults/ or run_words/ directory): the
#                phone speaks four languages, so its words are catalogue keys.
#                A Debug name (debug_struct) and a key chord (Escape, Enter,
#                Mod+...) are not words on a screen and pass
# Comment lines are skipped.
#   scripts/check-ui-strings.sh              check the repository
#   scripts/check-ui-strings.sh --self-test  run the gate over fixtures
set -euo pipefail
LC_ALL=C
export LC_ALL

views="extensions/ui/crates/ui-views/src"
phone="extensions/ui/crates/ui-phone/src"

check() {
    local root="$1" dir="$1/$views" out
    if [ ! -d "$dir" ]; then echo "check-ui-strings: no $views" >&2; return 1; fi
    local roots=("$views")
    [ -d "$root/$phone" ] && roots+=("$phone")
    out="$(cd "$root" && find "${roots[@]}" -name '*.rs' -type f | sort | xargs awk -v phone="$phone/" '
        function low(s) { return tolower(s) }
        FNR == 1 { n = 0; inphone = (index(FILENAME, phone) == 1); worded = (inphone && FILENAME !~ /\/(words|faults|run_words)\//) }
        /^[[:space:]]*\/\// { next }
        {
            line = $0
            rest = line
            while (match(rest, /"([^"\\]|\\.)*"/)) {
                lit = substr(rest, RSTART + 1, RLENGTH - 2)
                if (!inphone && low(lit) ~ /^(error|failed|an error occurred|something went wrong)[.!:]?$/)
                    print FILENAME ":" FNR ": bare-error: \"" lit "\" names no cause and no next step"
                if (worded && lit ~ /^[A-Z][a-z]/ && lit !~ /^(Escape|Enter|Mod\+.*)$/ && line !~ /debug_struct\(/)
                    print FILENAME ":" FNR ": phone-literal: \"" lit "\" is a word on a screen; make it a catalogue key"
                rest = substr(rest, RSTART + RLENGTH)
            }
            if (line ~ /[A-Z_]*TITLE[A-Z_]*:[[:space:]]*&(.static )?str[[:space:]]*=[[:space:]]*"/ || line ~ /(^|[^A-Za-z_])title:[[:space:]]*"/ || line ~ /\.title\([[:space:]]*"/) {
                t = line
                sub(/^[^"]*"/, "", t)
                sub(/".*$/, "", t)
                lt = " " low(t) " "
                if (t ~ /[.!?:]$/)
                    print FILENAME ":" FNR ": title: \"" t "\" ends like a sentence; a title is a noun phrase"
                else if (lt ~ /[^a-z](is|are|was|were|has|have|can|cannot|could|will|would|please)[^a-z]/ || lt ~ /n.t[^a-z]/)
                    print FILENAME ":" FNR ": title: \"" t "\" holds a verb; a title is a noun phrase"
            }
            if (line !~ /explain\(/ && (line ~ /\{(e|err|error)(:[^}]*)?\}/ || (line ~ /(format|write|writeln|print|println|eprintln)!\(/ && line ~ /,[[:space:]]*(e|err|error|[A-Za-z_.]*\.to_string\(\))[[:space:]]*[,)]/)))
                print FILENAME ":" FNR ": raw-error: an error is shown as is; wrap it in explain(cause, next_step)"
        }')"
    if [ -n "$out" ]; then
        printf '%s\n' "$out" | sed 's/^/check-ui-strings: /' >&2
        echo "check-ui-strings: FAILED, $(printf '%s\n' "$out" | wc -l | tr -d ' ') finding(s)" >&2
        return 1
    fi
    echo "check-ui-strings: OK, $(cd "$root" && find "${roots[@]}" -name '*.rs' -type f | wc -l | tr -d ' ') view sources read"
}

st_pass=0
st_wrong=0
case_() {
    local name="$1" expect="$2" dir="$tmp/$1" got
    mkdir -p "$dir/$views"
    printf '%s\n' "$3" > "$dir/$views/strings.rs"
    if check "$dir" > "$dir.log" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$expect" ]; then st_pass=$((st_pass + 1)); echo "  ok    $name ($got)"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$dir.log"; fi
}

# phone_case_ NAME EXPECT FILE SNIPPET: SNIPPET as ui-phone's FILE.
phone_case_() {
    local name="$1" expect="$2" dir="$tmp/$1" got
    mkdir -p "$dir/$views" "$(dirname "$dir/$phone/$3")"
    printf '%s\n' "$4" > "$dir/$phone/$3"
    if check "$dir" > "$dir.log" 2>&1; then got=pass; else got=fail; fi
    if [ "$got" = "$expect" ]; then st_pass=$((st_pass + 1)); echo "  ok    $name ($got)"
    else st_wrong=$((st_wrong + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$dir.log"; fi
}

self_test() {
    case_ clean pass 'pub const TITLE: &str = "Sessions";
pub const EMPTY: &str = "No sessions yet. Start one with New session.";'
    case_ bare-error fail 'pub const FAILED: &str = "Error";'
    case_ bare-error-punctuated fail 'pub const FAILED: &str = "Something went wrong.";'
    case_ error-with-cause pass 'pub const OFFLINE: &str = "Could not reach the server. Check your connection and try again.";'
    case_ sentence-title fail 'pub const SETTINGS_TITLE: &str = "Your settings.";'
    case_ verb-title fail 'pub const TITLE: &str = "Session is loading";'
    case_ contraction-title fail '    title: "Nothing here wasn'"'"'t saved",'
    case_ title-call fail '    .title("Are you sure?")'
    case_ noun-title pass '    title: "Pending approvals",'
    case_ raw-error-named fail '    format!("Sign-in failed: {err}")'
    case_ raw-error-positional fail '    format!("Sign-in failed: {}", e)'
    case_ raw-error-to-string fail '    format!("{}", error.to_string())'
    case_ wrapped-error pass '    explain(format!("{err}"), "Sign in again.")'
    case_ comment-skipped pass '// "Error" was the old text'
    case_ views-may-hold-words pass '    .label("Show runs")'
    phone_case_ phone-literal fail view/runs.rs '    .label("Show runs")'
    phone_case_ phone-catalogue pass view/words/en.rs '        ShellWords::Runs => "Runs",'
    phone_case_ phone-key pass view/runs.rs '    .key("run-filter")'
    phone_case_ phone-debug-name pass state/poll.rs '        f.debug_struct("PhoneState")'
    phone_case_ phone-chord pass view/remote/bindings.rs '        chord(RemoteKeyIntent::Send, "Mod+Enter"),'
}

case "${1:-}" in
    --self-test)
        tmp="$(mktemp -d)"
        # Why: expand now; tmp is gone from scope by the time the EXIT trap runs.
        trap "rm -rf '$tmp'" EXIT
        echo "check-ui-strings: self-test"
        self_test
        echo "check-ui-strings: self-test $st_pass passed, $st_wrong wrong"
        [ "$st_wrong" -eq 0 ]
        ;;
    '') check "$(cd "$(dirname "$0")/.." && pwd)" ;;
    *) echo "usage: scripts/check-ui-strings.sh [--self-test]" >&2; exit 2 ;;
esac
