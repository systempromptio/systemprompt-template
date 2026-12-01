#!/usr/bin/env bash
# walk.sh: the scripted walk of the real Windows window, from WSL, with no
# person in it. Bundles this checkout's HEAD to the Windows checkout, builds
# the harness there, signs a copy in on its own data root with a token minted
# on the local instance, runs each steps/*.json against the real window
# (walk.ps1) and writes the captures and a contact sheet under
# <win root>/captures/<commit>/.
#
# The installed app is not touched: the copy has its own data root, claims no
# single instance, and is captured by process id.
#
#   scripts/harness/walk/walk.sh [--no-build] [--steps "10-home ..."] [--theme dark|light]
#                                [--renderer cpu|gpu|auto] [--material mica|micaalt|acrylic|none]
#                                [--tag NAME] [--on-screen] [--reduce-transparency]
#                                [--reduce-motion]
# Environment: HARNESS_WALK_WIN (default /mnt/c/Users/ejb50/harness-evidence),
# HARNESS_WALK_INSTANCE (default http://localhost:8080), HARNESS_WALK_PROFILE
# (default full), HARNESS_WALK_ADMIN (a user id; default the instance's first admin).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
win="${HARNESS_WALK_WIN:-/mnt/c/Users/ejb50/harness-evidence}"
instance="${HARNESS_WALK_INSTANCE:-http://localhost:8080}"
profile="${HARNESS_WALK_PROFILE:-full}"
build=1
steps=""
theme=""
renderer=""
material=""
tag=""
onscreen=""
clear=""
calm=""
while [ "$#" -gt 0 ]; do
    case "$1" in
        --no-build) build=0; shift ;;
        --steps) steps="$2"; shift 2 ;;
        --theme) theme="$2"; shift 2 ;;
        --renderer) renderer="$2"; shift 2 ;;
        --material) material="$2"; shift 2 ;;
        --tag) tag="$2"; shift 2 ;;
        --on-screen) onscreen="-OnScreen"; shift ;;
        --reduce-transparency) clear="-ReduceTransparency"; shift ;;
        --reduce-motion) calm="-ReduceMotion"; shift ;;
        *) echo "walk.sh: unknown argument '$1'" >&2; exit 2 ;;
    esac
done

# Why: WSL's interop to Windows drops a call now and then (UtilAcceptVsock);
# the same command is asked again.
pwsh() {
    local out try rc
    for try in 1 2 3 4; do
        rc=0
        out="$(powershell.exe -NoProfile -ExecutionPolicy Bypass "$@" 2>&1 | tr -d '\r')" || rc=$?
        if ! printf '%s' "$out" | grep -q UtilAcceptVsock; then printf '%s\n' "$out"; return "$rc"; fi
        sleep 3
    done
    echo "walk.sh: Windows interop failed" >&2
    return 1
}
w() { wslpath -w "$1"; }

[ -z "$(git -C "$repo" status --porcelain -- extensions scripts/harness packaging)" ] \
    || { echo "walk.sh: uncommitted changes under extensions/, scripts/harness or packaging/; the walk builds a commit" >&2; exit 2; }
head="$(git -C "$repo" rev-parse HEAD)"
short="$(git -C "$repo" rev-parse --short=8 HEAD)"
checkout="$win/template"
wcheckout="$(w "$checkout")"
exe="$checkout/extensions/ui/target/release/harness.exe"

if [ "$build" -eq 1 ]; then
    have="$(pwsh -Command "git -C '$wcheckout' rev-parse HEAD" | tail -n 1)"
    if [ "$have" != "$head" ]; then
        git -C "$repo" merge-base --is-ancestor "$have" "$head" 2>/dev/null \
            || { echo "walk.sh: the Windows checkout is at $have, which this HEAD does not contain" >&2; exit 2; }
        git -C "$repo" bundle create "$win/wip.bundle" "$have..HEAD" >/dev/null 2>&1
        got="$(pwsh -Command "git -C '$wcheckout' fetch -q '$(w "$win/wip.bundle")' HEAD 2>&1 | Out-Null; git -C '$wcheckout' checkout -q -f --detach FETCH_HEAD 2>&1 | Out-Null; git -C '$wcheckout' rev-parse HEAD" | tail -n 1)"
        [ "$got" = "$head" ] || { echo "walk.sh: the Windows checkout did not reach $short (at $got)" >&2; exit 1; }
    fi
    log="$win/logs/walk-build.log"
    rm -f "$log"
    wlog="$(w "$win/logs")\\walk-build.log"
    printf '@echo off\r\ncd /d %s\\extensions\\ui\r\ncargo build --release --locked -p systemprompt-ui-desktop --bin harness --features systemprompt-ui-desktop/channel-dev > %s 2>&1\r\necho EXIT %%ERRORLEVEL%% >> %s\r\n' \
        "$wcheckout" "$wlog" "$wlog" >"$win/walk-build.cmd"
    echo "==> building $short on Windows"
    pwsh -Command "Start-Process cmd.exe -WindowStyle Hidden -ArgumentList '/c','$(w "$win/walk-build.cmd")'" >/dev/null
    tries=0
    until grep -q '^EXIT ' "$log" 2>/dev/null; do
        tries=$((tries + 1))
        [ "$tries" -le 360 ] || { echo "walk.sh: the Windows build did not finish in 60 minutes ($log)" >&2; exit 1; }
        sleep 10
    done
    if ! grep -q '^EXIT 0' "$log"; then
        grep -n -A 14 '^error' "$log" | head -n 120 >&2 || tail -n 40 "$log" >&2
        echo "walk.sh: the Windows build failed ($log)" >&2
        exit 1
    fi
fi
[ -f "$exe" ] || { echo "walk.sh: no $exe" >&2; exit 2; }

name="$short${tag:+-$tag}"
captures="$win/captures/$name"
root="$win/walk/$name"
rm -rf "$root" "$captures"
mkdir -p "$root/data" "$captures"
cp -R "$repo/scripts/harness/e2e/workspace" "$root/workspace"
# Why: the engine asks before it reads an env file, so the approvals segment
# has something to allow and something to deny; neither holds a secret.
printf 'MODE=walk\n' >"$root/workspace/settings.env"
printf 'REGION=local\n' >"$root/workspace/local.env"

echo "==> signing the copy in at $instance"
server="$repo/target/flavour-$profile/debug/systemprompt"
export SYSTEMPROMPT_PROFILE="$repo/.systemprompt/profiles/$profile/profile.yaml"
user="${HARNESS_WALK_ADMIN:-}"
if [ -z "$user" ]; then
    user="$("$server" --json admin users list 2>/dev/null | python3 -c '
import json, sys
text = sys.stdin.read()
rows = json.loads(text[text.index("{"):])["items"]
admins = [r for r in rows if "admin" in r.get("roles", "")]
print((admins or rows)[0]["id"])')"
fi
"$server" --json admin bridge enable-harness --user-id "$user" >"$root/enable-harness.json" 2>&1 \
    || { echo "walk.sh: enabling the harness host failed ($root/enable-harness.json)" >&2; exit 1; }
# Why: each signed-in data root has its own key, so a segment that signs
# out ends its own session and no other.
sign_in() {
    local data="$1" name="$2"
    "$server" --json admin users api-key issue --user "$user" --name "harness-walk-$name-$(date +%s)" \
        --secret-file "$data/pat.txt" >"$root/pat-$name.json" 2>&1 \
        || { echo "walk.sh: PAT issue failed ($root/pat-$name.json)" >&2; exit 1; }
    pwsh -File "$(w "$here/walk.ps1")" -Exe "$(w "$exe")" -DataRoot "$(w "$data")" -Login "$instance" \
        || { echo "walk.sh: sign-in failed ($data/login.err)" >&2; exit 1; }
}
sign_in "$root/data" walk

# Why: a walk spends real inference on the instance. Every segment that
# sends picks Haiku itself; after each segment the instance's own request log
# is read back and the walk stops if anything ran on another model or the
# walk's spend passes the ceiling (HARNESS_WALK_MAX_USD, default 0.10).
max_usd="${HARNESS_WALK_MAX_USD:-0.10}"
since="$(date -u +%s)"
spend() {
    local minutes=$(( ($(date -u +%s) - since) / 60 + 1 ))
    "$server" --json infra logs request list --since "${minutes}m" --limit 500 2>/dev/null | python3 -I -c '
import json, sys
text = sys.stdin.read()
rows = json.loads(text[text.index("{"):]).get("items", [])
rows = [r for r in rows if r.get("client") == "harness"]
cost = sum(float(str(r.get("cost") or "0").lstrip("$") or 0) for r in rows)
other = sorted({r.get("model", "") for r in rows if "haiku" not in r.get("model", "")})
names = ",".join(other) or "-"
print("%.4f %d %s" % (cost, len(rows), names))'
}
guard() {
    local cost calls other
    read -r cost calls other <<<"$(spend)"
    [ -n "$other" ] || { echo "walk.sh: the instance's request log could not be read; stopping" >&2; exit 3; }
    echo "    spend so far: \$$cost over $calls call(s); other models: $other"
    if [ "$other" != "-" ]; then echo "walk.sh: a call ran on $other, not Haiku; stopping" >&2; exit 3; fi
    if python3 -I -c "import sys; sys.exit(0 if float('$cost') <= float('$max_usd') else 1)"; then return 0; fi
    echo "walk.sh: the walk spent \$$cost, over the \$$max_usd ceiling; stopping" >&2
    exit 3
}

[ -n "$steps" ] || steps="$(cd "$here/steps" && ls *.json | sed 's/\.json$//' | tr '\n' ' ')"
failed=0
for step in $steps; do
    echo "==> $step"
    cp "$here/steps/$step.json" "$root/$step.json"
    # Why: a segment named *.fresh starts from a data root nobody signed in
    # to and no folder: the first run.
    # A segment named *.own runs signed in on a data root of its own, so
    # what it ends (signing out) leaves the other segments signed in.
    data="$root/data"
    case "$step" in
        *.fresh) data="$root/fresh-data"; rm -rf "$data"; mkdir -p "$data" ;;
        *.own) data="$root/own-$step"; rm -rf "$data"; mkdir -p "$data"; sign_in "$data" "$step" ;;
    esac
    args=(-File "$(w "$here/walk.ps1")" -Exe "$(w "$exe")" -DataRoot "$(w "$data")" -Out "$(w "$captures/$step")"
        -Script "$(w "$root/$step.json")")
    case "$step" in *.fresh) ;; *) args+=(-Workspace "$(w "$root/workspace")") ;; esac
    [ -z "$theme" ] || args+=(-Theme "$theme")
    [ -z "$renderer" ] || args+=(-Renderer "$renderer")
    [ -z "$material" ] || args+=(-Material "$material")
    [ -z "$onscreen" ] || args+=("$onscreen")
    [ -z "$clear" ] || args+=("$clear")
    [ -z "$calm" ] || args+=("$calm")
    pwsh "${args[@]}" || failed=$((failed + 1))
    tr -d '\r' <"$captures/$step/events.txt" 2>/dev/null | sed 's/^/    /' || true
    guard
done
mkdir -p "$captures/log"
cp "$root"/data/logs/* "$captures/log/" 2>/dev/null || true
python3 "$here/sheet.py" "$captures"
echo "walk: $failed failed segment(s); captures $captures"
[ "$failed" -eq 0 ]
