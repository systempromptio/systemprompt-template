#!/usr/bin/env bash
# Pins systemprompt-core by git rev. bridge/CORE_REF holds the one rev; every
# core crate the root and tests/ manifests name (each is a separate
# workspace) is a git dependency on that rev, so core's own
# inter-crate dependencies resolve inside the same git source and each
# lockfile carries exactly one copy of every systemprompt-* crate.
#
# The native UI workspace (extensions/ui, with its theme crate and themegen;
# its desktop host is the `harness` app) is pinned the same way, and its rev
# is the one its own manifests name. The phone apps' binding workspace
# (extensions/mobile/core) belongs to that group: ui-phone links it by path,
# so the two must name one rev or two copies of systemprompt-mobile link. While that rev equals bridge/CORE_REF the
# UI workspace FOLLOWS: moving the pin moves it with the root. While it
# differs (the desktop app needs core's device crates before the root adopts
# them) it is APART: it is checked against its own rev, a root move leaves it
# where it is, and every run says so. It follows again from the moment the
# two revs are equal. The brand workspace (extensions/harness) names no core
# crate and is not pinned.
#   scripts/core-pin.sh <rev>          write CORE_REF and every root entry, re-resolve every root lock;
#                                      the UI workspace too, when it follows
#   scripts/core-pin.sh --ui <rev>     move the UI workspace only (CORE_REF untouched)
#   scripts/core-pin.sh --check        fail on another rev, a registry or duplicate core crate, or an
#                                      override; a UI workspace that is apart is reported, not failed
#   scripts/core-pin.sh --check-one    --check, and fail while the UI workspace is apart
set -euo pipefail
cd "$(dirname "$0")/.."
url=https://github.com/systempromptio/systemprompt-core
ref_file=bridge/CORE_REF
manifests=(Cargo.toml tests/Cargo.toml)
locks=(Cargo.lock tests/Cargo.lock)
ui_manifests=(extensions/ui/Cargo.toml extensions/ui/crates/ui-theme/Cargo.toml extensions/ui/crates/ui-phone/Cargo.toml extensions/ui/tools/themegen/Cargo.toml extensions/mobile/core/Cargo.toml)
ui_locks=(extensions/ui/Cargo.lock extensions/mobile/core/Cargo.lock)

core_entries() {
    grep -E '^systemprompt[a-z-]* = \{' "$1" | grep -vE 'path = |workspace = true' || true
}

lock_sources() {
    awk '/^\[\[package\]\]/ { name = ""; next }
         /^name = "/ { name = $3; gsub(/"/, "", name); next }
         /^source = "/ && name ~ /^systemprompt/ { print name, $3 }' "$1"
}

# group_revs <manifest>... : every distinct rev the manifests name, one per line.
group_revs() {
    local m
    for m in "$@"; do core_entries "$m"; done \
        | sed -n 's/.*rev = "\([0-9a-f]\{40\}\)".*/\1/p' | sort -u
}

read_ref() {
    local ref
    ref="$(tr -d '[:space:]' < "$ref_file")"
    [[ "$ref" =~ ^[0-9a-f]{40}$ ]] || { echo "core-pin: $ref_file must hold one 40-char core SHA, got '$ref'" >&2; exit 1; }
    printf '%s\n' "$ref"
}

# core_patches <manifest> : true when a [patch] table in it names a core crate. The UI workspace
# carries a [patch.crates-io] of Rune's vendored crates, which is not a core override.
core_patches() {
    awk '/^\[/ { inpatch = ($0 ~ /^\[patch[.]/) } inpatch && /^systemprompt[a-z-]* = / { found = 1 } END { exit !found }' "$1"
}

# check_group <rev> <what the rev is> <manifest count> <manifest>... <lock>...
check_group() {
    local ref="$1" what="$2" count="$3" fail=0 m l bad
    shift 3
    for m in "${@:1:$count}"; do
        if core_patches "$m"; then
            echo "core-pin: $m carries a [patch] table (a local core override); run scripts/core-patch.sh off" >&2
            fail=1
        fi
        [ -n "$(core_entries "$m")" ] || { echo "core-pin: $m names no core crate" >&2; fail=1; continue; }
        if core_entries "$m" | grep -vF "git = \"$url\", rev = \"$ref\""; then
            echo "core-pin: the entries above in $m are not git dependencies on $url at $what ($ref)" >&2
            fail=1
        fi
    done
    for l in "${@:$((count + 1))}"; do
        bad="$(lock_sources "$l" | grep -vF "\"git+$url?rev=$ref#$ref\"" || true)"
        [ -z "$bad" ] || { printf '%s\n' "$bad" >&2; echo "core-pin: $l resolves the core crates above from another source than $what ($ref)" >&2; fail=1; }
        bad="$(lock_sources "$l" | awk '{ print $1 }' | sort | uniq -d)"
        [ -z "$bad" ] || { printf '%s\n' "$bad" >&2; echo "core-pin: $l holds more than one copy of the core crates above" >&2; fail=1; }
        [ -n "$(lock_sources "$l")" ] || { echo "core-pin: $l resolves no core crate from $ref" >&2; fail=1; }
    done
    return "$fail"
}

# side_rev <name> <verb> <manifest>... : the one rev a group's manifests name; exits when they name
# none or several.
side_rev() {
    local name="$1" verb="$2" revs
    shift 2
    revs="$(group_revs "$@")"
    if [ "$(printf '%s\n' "$revs" | grep -c .)" -ne 1 ]; then
        echo "core-pin: the $name manifests ($*) must name exactly one core rev between them, found:" >&2
        printf '%s\n' "${revs:-none}" | sed 's/^/  /' >&2
        echo "core-pin: fix with scripts/core-pin.sh $verb <rev>" >&2
        exit 1
    fi
    printf '%s\n' "$revs"
}

# report_apart <name> <verb> <ref> <rev> <manifest>... : says a group is apart from CORE_REF.
report_apart() {
    local name="$1" verb="$2" ref="$3" rev="$4"
    shift 4
    {
        echo "core-pin: the $name is APART from $ref_file:"
        echo "  $ref  $ref_file"
        echo "  $rev  $*"
        echo "  Each side resolves one copy of each core crate from its own rev. The $name follows the root"
        echo "  again once the two are equal: 'scripts/core-pin.sh $rev' moves the root onto the"
        echo "  $name's rev, 'scripts/core-pin.sh $verb $ref' moves the $name onto the root's."
    } >&2
}

check() {
    local one="$1" ref ui fail=0
    ref="$(read_ref)"
    check_group "$ref" "$ref_file" "${#manifests[@]}" "${manifests[@]}" "${locks[@]}" \
        || { echo "core-pin: fix with scripts/core-pin.sh $ref" >&2; fail=1; }
    ui="$(side_rev "UI workspace" --ui "${ui_manifests[@]}")"
    check_group "$ui" "the UI workspace's rev" "${#ui_manifests[@]}" "${ui_manifests[@]}" "${ui_locks[@]}" \
        || { echo "core-pin: fix with scripts/core-pin.sh --ui $ui" >&2; fail=1; }
    [ "$fail" -eq 0 ] || exit 1
    if [ "$ui" = "$ref" ]; then
        echo "core-pin: every workspace (${manifests[*]} ${ui_manifests[*]}) resolves one copy of each core crate from $url at $ref"
        return 0
    fi
    echo "core-pin: the root workspaces (${manifests[*]}) resolve one copy of each core crate from $url at $ref"
    report_apart "UI workspace" --ui "$ref" "$ui" "${ui_manifests[@]}"
    [ "$one" -eq 0 ] || { echo "core-pin: --check-one requires one rev for every workspace" >&2; exit 1; }
}

resolve_rev() {
    local ref="$1"
    if ! [[ "$ref" =~ ^[0-9a-f]{40}$ ]]; then
        ref="$(git ls-remote "$url" | awk -v r="$ref" '$1 ~ "^"r || $2 == "refs/heads/"r || $2 == "refs/tags/"r { print $1; exit }')"
        [ -n "$ref" ] || { echo "core-pin: $1 names no commit, branch or tag of $url; pass the full SHA" >&2; exit 1; }
    fi
    printf '%s\n' "$ref"
}

# rewrite <rev> <manifest>...
rewrite() {
    local ref="$1" m
    shift
    for m in "$@"; do
        # Why: the address is delimited with "#" because the URL holds
        # slashes, and the edit goes through a copy because `sed -i` takes
        # different arguments on macOS and Linux.
        sed -E "\\#^systemprompt[a-z-]* = \{.*git = \"$(printf '%s' "$url" | sed 's|[.]|[.]|g')\"# s|rev = \"[0-9a-f]{40}\"|rev = \"$ref\"|" "$m" > "$m.pin"
        mv "$m.pin" "$m"
    done
}

# Why: rustup resolves the toolchain from the working directory, not from
# --manifest-path, and the UI workspace pins its own
# (extensions/ui/rust-toolchain.toml), so its lock is re-resolved from inside it.
move_ui() {
    rewrite "$1" "${ui_manifests[@]}"
    (cd extensions/ui && cargo metadata --format-version 1 >/dev/null)
    cargo metadata --manifest-path extensions/mobile/core/Cargo.toml --format-version 1 >/dev/null
}

require_pin() {
    [ "$(bash scripts/core-patch.sh status)" = pin ] || { echo "core-pin: a local core override is on; run scripts/core-patch.sh off first" >&2; exit 1; }
}

case "${1:?usage: scripts/core-pin.sh <rev> | --ui <rev> | --check | --check-one}" in
    --check) check 0 ;;
    --check-one) check 1 ;;
    --ui)
        require_pin
        ref="$(resolve_rev "${2:?usage: scripts/core-pin.sh --ui <rev>}")"
        move_ui "$ref"
        check 0
        ;;
    *)
        require_pin
        ref="$(resolve_rev "$1")"
        was="$(tr -d '[:space:]' < "$ref_file")"
        ui_was="$(group_revs "${ui_manifests[@]}")"
        printf '%s\n' "$ref" > "$ref_file"
        rewrite "$ref" "${manifests[@]}"
        for m in "${manifests[@]}"; do
            cargo metadata --manifest-path "$m" --format-version 1 >/dev/null
        done
        if [ "$ui_was" = "$was" ]; then
            move_ui "$ref"
        fi
        check 0
        ;;
esac
