# Sourced by the template's own gate scripts: the repository root, a scratch
# directory removed on exit, tracked-file listing, per-package allowlists and
# the self-test assertions.
#
#   . "$(dirname "${BASH_SOURCE[0]}")/lib/gate.sh"
#
# GATE_ROOT may be set by the caller (a self-test points it at a scratch tree);
# otherwise it is this repository. A scratch tree that is not a git work tree
# is listed with find.

GATE_ROOT="${GATE_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"

gate_tmp() {
    GATE_TMP="$(mktemp -d)"
    trap 'rm -rf "$GATE_TMP"' EXIT
}

# Tracked and untracked-not-ignored files under the given root-relative paths,
# root-relative, sorted; only files that exist.
gate_files_under() {
    local p
    if git -C "$GATE_ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
        git -C "$GATE_ROOT" ls-files -co --exclude-standard -- "$@"
    else
        (cd "$GATE_ROOT" && find . -type f -not -path '*/target/*' -not -path './.git/*') | sed 's#^\./##' \
            | while IFS= read -r f; do
                for p in "$@"; do
                    # shellcheck disable=SC2254
                    case "$f" in $p | $p/*) printf '%s\n' "$f"; break ;; esac
                done
            done
    fi | sort -u | while IFS= read -r p; do [ -f "$GATE_ROOT/$p" ] && printf '%s\n' "$p"; done
}

gate_files() {
    gate_files_under "$@"
}

# Every per-package allowlist of GATE (<package>/gates/GATE.allow, and
# gates/GATE.allow for the root package), each entry's leading path rebased
# onto the repository root, comments and blank lines dropped. An allowlist
# that sits beside no Cargo.toml exits 2.
gate_allow() {
    local gate="$1" f pkg prefix line
    while IFS= read -r f; do
        pkg="$(dirname "$(dirname "$f")")"
        if [ ! -f "$GATE_ROOT/$pkg/Cargo.toml" ]; then
            echo "gate: $f sits beside no Cargo.toml" >&2
            exit 2
        fi
        prefix=""
        [ "$pkg" = "." ] || prefix="$pkg/"
        while IFS= read -r line; do
            line="${line#"${line%%[![:space:]]*}"}"
            case "$line" in ''|'#'*) continue ;; esac
            printf '%s%s\n' "$prefix" "$line"
        done < "$GATE_ROOT/$f"
    done < <(gate_files_under "gates/$gate.allow" "*/gates/$gate.allow")
}

# The leading path of an allowlist entry (up to whitespace, ':' or '|').
gate_allow_path() {
    local e="$1"
    e="${e%%[[:space:]:|#]*}"
    printf '%s\n' "$e"
}

# gate_expect pass|fail LABEL CMD...: runs CMD and fails the self-test when its
# outcome is not the expected one.
gate_expect() {
    local want="$1" label="$2" out status=0
    shift 2
    out="$("$@" 2>&1)" || status=$?
    if { [ "$want" = pass ] && [ "$status" -ne 0 ]; } || { [ "$want" = fail ] && [ "$status" -eq 0 ]; }; then
        echo "self-test: $label: expected $want, got exit $status" >&2
        printf '%s\n' "$out" | sed 's/^/    /' >&2
        GATE_SELF_TEST_FAILED=1
    fi
}

# Writes FILE (relative to DIR) with the remaining arguments as its lines.
gate_plant() {
    local dir="$1" rel="$2"
    shift 2
    mkdir -p "$(dirname "$dir/$rel")"
    printf '%s\n' "$@" > "$dir/$rel"
}

gate_self_test_done() {
    if [ "${GATE_SELF_TEST_FAILED:-0}" -ne 0 ]; then
        echo "$1 self-test: FAILED" >&2
        exit 1
    fi
    echo "$1 self-test: OK"
    exit 0
}

# Applies GATE's per-package allowlist to HITS (one `path[:line]: message`
# per line): a hit in a listed file, or under a listed `dir/`, is dropped;
# an entry no hit uses is stale. Prints what is left and fails when anything
# is, or prints NAME: OK.
gate_finish() {
    local gate="$1" hits="$2" allow
    allow="$(mktemp)"
    gate_allow "$gate" > "$allow" || { rm -f "$allow"; exit 2; }
    if gate_filter_hits "$hits" "$allow" > "$allow.kept"; then
        rm -f "$allow" "$allow.kept"
        echo "$gate: OK"
        return 0
    fi
    cat "$allow.kept"
    rm -f "$allow" "$allow.kept"
    echo "$gate: FAILED (fix the hits above; a deliberate exception goes in <package>/gates/$gate.allow)"
    return 1
}

# gate_filter_hits OUT ALLOW: OUT's lines minus those whose path ALLOW lists,
# plus a line per stale entry; fails when either is left.
gate_filter_hits() {
    python3 -B - "$1" "$2" <<'PY'
import re, sys
out_path, allow_path = sys.argv[1], sys.argv[2]
entries = [line.split()[0] for line in open(allow_path) if line.strip()]
used = set()
path_re = re.compile(r"(?:^|[\s(\[])((?:\./)?[A-Za-z0-9_.@-]+(?:/[A-Za-z0-9_.@-]+)+\.(?:rs|toml|sql))\b")
kept, hits = [], 0
for line in open(out_path, errors="replace"):
    m = path_re.search(line)
    if not m:
        kept.append(line)
        continue
    path = m.group(1).removeprefix("./")
    hit = next((e for e in entries if path == e or (e.endswith("/") and path.startswith(e))), None)
    if hit is None:
        hits += 1
        kept.append(line)
    else:
        used.add(hit)
stale = [e for e in entries if e not in used]
sys.stdout.write("".join(kept) if hits else "")
for e in stale:
    print(f"stale allowlist entry (no hit left; remove it): {e}")
sys.exit(1 if hits or stale else 0)
PY
}

