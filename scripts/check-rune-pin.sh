#!/usr/bin/env bash
# Gate G10: the native UI workspace names exactly one Rune commit, and nothing
# else in the repository names Rune at all. Fails when:
#   1. extensions/ui/rune.lock-rev is not one 40-hex rev;
#   2. a Rune git line in an extensions/ui manifest names another rev, or none;
#   3. a Rune source in extensions/ui/Cargo.lock resolves to another rev;
#   4. a manifest or lockfile outside extensions/ui depends on Rune;
#   5. the [patch.crates-io] crate set in extensions/ui/Cargo.toml differs from
#      scripts/rune-upstream-patches.txt (Rune's own set at the pin, which
#      scripts/rune-bump.sh records, so this gate needs no network);
#   6. a [workspace.metadata.temporary-rune-patch] entry is past its expiry;
#   7. a crate in the [patch."https://github.com/anomalyco/rune"] table (a
#      temporary fork of Rune's pin) has no temporary-rune-patch entry naming
#      it at the rev it points to.
# Every check runs and every failure is reported.
#   scripts/check-rune-pin.sh              check the repository
#   scripts/check-rune-pin.sh --self-test  run the gate over fixture cases
# RUNE_PIN_ROOT overrides the tree checked; RUNE_PIN_TODAY (YYYY-MM-DD) the date.
set -euo pipefail
url="github.com/anomalyco/rune"
self="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"

check() {
    local root="$1" ui="$1/extensions/ui" fail=0 rev line f bad today
    today="${RUNE_PIN_TODAY:-$(date -u +%Y-%m-%d)}"
    err() { echo "check-rune-pin: $*" >&2; fail=1; }

    rev=""
    [ -f "$ui/rune.lock-rev" ] && rev="$(tr -d ' \r\n' < "$ui/rune.lock-rev")"
    case "$rev" in
        *[!0-9a-f]*|'') err "extensions/ui/rune.lock-rev must hold one 40-hex rev" ;;
        *) [ "${#rev}" -eq 40 ] || err "extensions/ui/rune.lock-rev must hold one 40-hex rev" ;;
    esac

    while IFS= read -r f; do
        while IFS= read -r line; do
            case "$line" in
                *"rev = \"$rev\""*) ;;
                *) err "${f#"$root"/}: Rune line not on rev $rev: $line" ;;
            esac
        done < <(grep -F "$url" "$f" | grep -v '^[[:space:]]*#' | grep -vxF "[patch.\"https://$url\"]" || true)
    done < <(find "$ui" -name target -prune -o -name Cargo.toml -type f -print)

    if [ -f "$ui/Cargo.lock" ]; then
        while IFS= read -r line; do
            case "$line" in
                *"?rev=$rev#$rev\"") ;;
                *) err "extensions/ui/Cargo.lock: Rune source not on rev $rev: $line" ;;
            esac
        done < <(grep -F "source = \"git+https://$url" "$ui/Cargo.lock" || true)
    else
        err "extensions/ui/Cargo.lock is missing"
    fi

    while IFS= read -r f; do
        bad="$(grep -nE -e "$url" -e '^[[:space:]]*rune(-[a-z]+)?[[:space:]]*=' -e '^name = "rune(-[a-z]+)?"$' "$f" | grep -v ':[[:space:]]*#' || true)"
        [ -z "$bad" ] || err "${f#"$root"/} names Rune outside extensions/ui: $(echo "$bad" | head -1)"
    done < <(find "$root" \( -name target -o -name .git -o -name node_modules -o -path "$ui" \) -prune \
        -o \( -name Cargo.toml -o -name Cargo.lock \) -type f -print)

    local want have
    want="$(grep -v '^#' "$root/scripts/rune-upstream-patches.txt" 2>/dev/null | sed '/^[[:space:]]*$/d' | sort || true)"
    have="$(awk '/^\[/{p = ($0 == "[patch.crates-io]"); next} p && /^[A-Za-z0-9_-]+[[:space:]]*=/ {sub(/[[:space:]]*=.*/, ""); print}' "$ui/Cargo.toml" 2>/dev/null | sort || true)"
    [ -n "$want" ] || err "scripts/rune-upstream-patches.txt is missing or empty"
    if [ "$want" != "$have" ]; then
        err "[patch.crates-io] in extensions/ui/Cargo.toml differs from scripts/rune-upstream-patches.txt:"
        diff <(echo "$want") <(echo "$have") | sed -n 's/^\([<>]\)/  \1/p' >&2 || true
    fi

    while IFS= read -r line; do
        case "$line" in
            [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9])
                [[ "$line" < "$today" ]] && err "temporary-rune-patch entry expired on $line (today $today)" ;;
            *) err "temporary-rune-patch entry with an unreadable expiry: '$line'" ;;
        esac
    done < <(awk '/^\[/{p = ($0 ~ /^\[+workspace\.metadata\.temporary-rune-patch/); next} p && /^expires[[:space:]]*=/ {gsub(/^expires[[:space:]]*=[[:space:]]*"|".*$/, ""); print}' "$ui/Cargo.toml" 2>/dev/null)

    local patched entries
    patched="$(awk -v h="[patch.\"https://$url\"]" '/^\[/{p = ($0 == h); next} p && /^[A-Za-z0-9_-]+[[:space:]]*=/ {n = $1; r = $0; sub(/.*rev = "/, "", r); sub(/".*/, "", r); print n " " r}' "$ui/Cargo.toml" 2>/dev/null | sort || true)"
    entries="$(awk '/^\[/{p = ($0 ~ /^\[+workspace\.metadata\.temporary-rune-patch/); next} p && /^crate[[:space:]]*=/ {c = $0; gsub(/^crate[[:space:]]*=[[:space:]]*"|".*$/, "", c)} p && /^rev[[:space:]]*=/ {r = $0; gsub(/^rev[[:space:]]*=[[:space:]]*"|".*$/, "", r); print c " " r}' "$ui/Cargo.toml" 2>/dev/null | sort || true)"
    while IFS= read -r line; do
        [ -z "$line" ] && continue
        grep -qxF "$line" <<<"$entries" || err "patched Rune crate without a temporary-rune-patch entry at its rev: $line"
    done <<<"$patched"

    [ "$fail" -eq 0 ] && echo "check-rune-pin: OK, extensions/ui on Rune $rev"
    return "$fail"
}

self_test() {
    local tmp base rev other pass=0 failn=0
    tmp="$(mktemp -d)"
    # Why: expand now; `tmp` is local and gone when the EXIT trap runs.
    trap "rm -rf '$tmp'" EXIT
    rev="7b4354bbbab514357c23e9eee29f9aa67cadac09"
    other="0000000000000000000000000000000000000000"
    base="$tmp/base"
    mkdir -p "$base/extensions/ui/hosts/desktop" "$base/scripts/ui"
    printf '%s\n' "$rev" > "$base/extensions/ui/rune.lock-rev"
    printf '# list\nnaga\nwinit\n' > "$base/scripts/rune-upstream-patches.txt"
    cat > "$base/extensions/ui/Cargo.toml" <<EOF
[workspace.dependencies]
rune = { git = "https://$url", rev = "$rev" }

[patch.crates-io]
winit = { git = "https://$url", rev = "$rev" }
naga = { git = "https://$url", rev = "$rev" }

[workspace.metadata.temporary-rune-patch]
entries = []
EOF
    printf '[package]\nname = "host"\n' > "$base/extensions/ui/hosts/desktop/Cargo.toml"
    cat > "$base/extensions/ui/Cargo.lock" <<EOF
[[package]]
name = "rune"
source = "git+https://$url?rev=$rev#$rev"
EOF
    printf '[workspace]\nexclude = ["extensions/ui"]\n' > "$base/Cargo.toml"

    # case NAME EXPECT(pass|fail) SHELL-SNIPPET (run inside the case's copy)
    case_() {
        local name="$1" expect="$2" dir="$tmp/$1" got
        cp -R "$base" "$dir"
        (cd "$dir" && eval "$3")
        if RUNE_PIN_TODAY=2026-06-01 check "$dir" > "$dir.log" 2>&1; then got=pass; else got=fail; fi
        if [ "$got" = "$expect" ]; then pass=$((pass + 1)); echo "  ok    $name ($got)"
        else failn=$((failn + 1)); echo "  WRONG $name: expected $expect, got $got"; sed 's/^/        /' "$dir.log"; fi
    }
    echo "check-rune-pin: self-test"
    case_ clean pass ':'
    case_ lock-rev-differs fail "printf '%s\n' $other > extensions/ui/rune.lock-rev"
    case_ lock-rev-malformed fail "printf 'abc\n' > extensions/ui/rune.lock-rev"
    case_ manifest-rev-differs fail "printf 'x = { git = \"https://$url\", rev = \"$other\" }\n' >> extensions/ui/hosts/desktop/Cargo.toml"
    case_ manifest-branch-not-rev fail "printf 'x = { git = \"https://$url\", branch = \"main\" }\n' >> extensions/ui/hosts/desktop/Cargo.toml"
    case_ lockfile-rev-differs fail "printf 'source = \"git+https://$url?rev=$other#$other\"\n' >> extensions/ui/Cargo.lock"
    case_ rune-outside-manifest fail "printf '[dependencies]\nrune = \"0.1\"\n' > Cargo.toml"
    case_ rune-outside-lockfile fail "printf '[[package]]\nname = \"rune-kit\"\n' > Cargo.lock"
    case_ rune-in-comment-outside pass "printf '# rune = \"0.1\" is not a dependency\n' >> Cargo.toml"
    case_ patch-missing fail "grep -v '^naga' extensions/ui/Cargo.toml > c && mv c extensions/ui/Cargo.toml"
    case_ patch-extra fail "printf 'wgpu = { path = \"x\" }\n' > p && sed '/^\[patch.crates-io\]/r p' extensions/ui/Cargo.toml > c && mv c extensions/ui/Cargo.toml"
    case_ temp-patch-current pass "printf '[[workspace.metadata.temporary-rune-patch.entries]]\ncrate = \"winit\"\nrev = \"$other\"\nreason = \"r\"\nexpires = \"2026-06-01\"\n' >> extensions/ui/Cargo.toml"
    case_ temp-patch-expired fail "printf '[[workspace.metadata.temporary-rune-patch.entries]]\ncrate = \"winit\"\nrev = \"$other\"\nreason = \"r\"\nexpires = \"2026-05-31\"\n' >> extensions/ui/Cargo.toml"
    case_ fork-patch-with-entry pass "printf '[[workspace.metadata.temporary-rune-patch.entries]]\ncrate = \"rune\"\nrev = \"$other\"\nreason = \"r\"\nexpires = \"2026-06-01\"\n\n[patch.\"https://$url\"]\nrune = { git = \"https://github.com/fork/rune\", rev = \"$other\" }\n' >> extensions/ui/Cargo.toml"
    case_ fork-patch-without-entry fail "printf '[patch.\"https://$url\"]\nrune = { git = \"https://github.com/fork/rune\", rev = \"$other\" }\n' >> extensions/ui/Cargo.toml"
    case_ temp-patch-bad-date fail "printf '[[workspace.metadata.temporary-rune-patch.entries]]\nexpires = \"soon\"\n' >> extensions/ui/Cargo.toml"
    echo "check-rune-pin: self-test $pass passed, $failn wrong"
    [ "$failn" -eq 0 ]
}

case "${1:-}" in
    --self-test) self_test ;;
    '') check "${RUNE_PIN_ROOT:-$(cd "$(dirname "$self")/.." && pwd)}" ;;
    *) echo "usage: scripts/check-rune-pin.sh [--self-test]" >&2; exit 2 ;;
esac
