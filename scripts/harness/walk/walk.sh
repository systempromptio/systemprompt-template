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
#                                [--reduce-motion] [--display left]
# Environment: HARNESS_WALK_WIN (default /mnt/c/Users/ejb50/harness-evidence),
# HARNESS_WALK_INSTANCE (default http://localhost:8080), HARNESS_WALK_PROFILE
# (default full), HARNESS_WALK_ADMIN (a user id; default the instance's first admin),
# HARNESS_WALK_UPSTREAM (the upstream-target.json of a server whose model is
# the scripted instance, as e2e/run.sh --hold prints it) and
# HARNESS_WALK_SCRIPTED_INSTANCE (that instance's binary; default
# target-core/debug/systemprompt-scripted-instance).
#
# A segment sets up what it needs itself, before its window starts:
#   steps/<segment>.turns.json  the model turns it sends, served by a scripted
#       instance started for that segment alone (HARNESS_WALK_UPSTREAM is
#       repointed at it and back); @RUN@ becomes this run's tag, so tool call
#       ids are new each run. Without HARNESS_WALK_UPSTREAM the segment is
#       refused: its sends need a scripted model, not a real one.
#   steps/<segment>.setup.sh    run with the instance, server, user, data root
#       and captures in the environment; a non-zero exit fails the segment.
#       WALK_RUN (and HARNESS_SEED_RUN) is the run's tag; NAME=VALUE lines the
#       setup writes to WALK_VARS become @NAME@ in the segment's steps and
#       turns, as @RUN@ and @INSTANCE@ do in every segment.
#   steps/<segment>.check.sh    run after the segment's window (and its .after
#       window) with the same environment plus WALK_SINCE (UTC, when the
#       segment's setup began) and WALK_LOG_MARKS (the size of each of the
#       app's logs then, "size<TAB>path" lines); a non-zero exit fails the
#       segment, its reason the last line of events.txt.
# Segments run in file order; *.fresh, *.own and *.handoff are explained
# where the data root is picked below.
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
display=""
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
        --display) display="$2"; shift 2 ;;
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

[ "$build" -eq 0 ] || [ -z "$(git -C "$repo" status --porcelain -- extensions scripts/harness packaging)" ] \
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

# Why: one tag names this run's tool calls, documents and notices, so a
# rerun meets fresh rows instead of the ones an earlier run left read,
# replied to or accepted.
run_tag="$(date +%s)-$$"
echo "==> run $run_tag; signing the copy in at $instance"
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
"$server" --json admin bridge enable-harness --user-id "$user" --host harness >"$root/enable-harness.json" 2>&1 \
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

upstream="${HARNESS_WALK_UPSTREAM:-}"
scripted="${HARNESS_WALK_SCRIPTED_INSTANCE:-$repo/target-core/debug/systemprompt-scripted-instance}"
model_pid=""
held=""
# subst FROM TO [VARS]: FROM with @RUN@ made this run's tag, @INSTANCE@ the
# instance's address, and each @NAME@
# made the value a segment's setup wrote as NAME=VALUE into VARS.
subst() {
    python3 -I - "$1" "$2" "$run_tag" "${3:-}" "$instance" <<'PY'
import os, sys
source, out, tag, varfile, instance = sys.argv[1:6]
text = open(source, encoding="utf-8").read().replace("@RUN@", tag).replace("@INSTANCE@", instance)
if varfile and os.path.exists(varfile):
    for line in open(varfile, encoding="utf-8"):
        name, sep, value = line.rstrip("\n").partition("=")
        if sep and name:
            text = text.replace("@%s@" % name, value)
open(out, "w", encoding="utf-8").write(text)
PY
}
fifo=""
# Why: the proxy rereads its target on every request, so a segment's own
# scripted model is put in front for that segment and the previous target
# is put back after it.
model_start() {
    local step="$1" turns="$here/steps/$1.turns.json" line url key
    [ -f "$turns" ] || return 0
    if [ -z "$upstream" ]; then
        echo "walk.sh: $step sends to the model and needs a scripted one (HARNESS_WALK_UPSTREAM); refused" >&2
        return 1
    fi
    [ -x "$scripted" ] || { echo "walk.sh: no scripted instance at $scripted" >&2; return 1; }
    subst "$turns" "$root/$step.turns.json" "$root/$step.vars"
    # Why: the captures root is on a Windows drive, where a fifo cannot be made.
    fifo="$(mktemp -u "${TMPDIR:-/tmp}/walk-model.XXXXXX")"
    mkfifo "$fifo"
    "$scripted" --port 0 --script "$root/$step.turns.json" --messages-model claude-e2e-scripted \
        --title-reply "harness walk" >"$fifo" 2>"$root/$step.model.log" &
    model_pid=$!
    exec 5<"$fifo"
    read -r line <&5 || { echo "walk.sh: the scripted instance for $step printed nothing ($root/$step.model.log)" >&2; return 1; }
    url="$(printf '%s' "$line" | sed -nE 's/.*"base_url":"([^"]+)".*/\1/p')"
    key="$(printf '%s' "$line" | sed -nE 's/.*"pat":"([^"]+)".*/\1/p')"
    [ -n "$url" ] && [ -n "$key" ] || { echo "walk.sh: the scripted instance for $step named no origin" >&2; return 1; }
    held="$root/$step.upstream-was.json"
    cp "$upstream" "$held" 2>/dev/null || : >"$held"
    printf '{"url": "%s", "key": "%s"}\n' "$url" "$key" >"$upstream.new"
    mv "$upstream.new" "$upstream"
    echo "    scripted model for $step at $url ($(grep -c '"respond"' "$root/$step.turns.json") turns)"
}
model_stop() {
    if [ -n "$model_pid" ]; then kill "$model_pid" 2>/dev/null || true; wait "$model_pid" 2>/dev/null || true; fi
    # Why: an exec with a redirection keeps it for the whole shell; braced,
    # only the close is silenced, so later errors still reach the log.
    { exec 5<&-; } 2>/dev/null || true
    [ -z "$fifo" ] || rm -f "$fifo"
    model_pid=""
    if [ -n "$held" ]; then
        if [ -s "$held" ]; then mv "$held" "$upstream"; else rm -f "$held"; fi
        held=""
    fi
}
feed_pid=""
feed_url=""
# Why: a segment that presses update-check needs a newer release to find; a
# stand-in feed (fake-feed.py) serves one, so the walk never reaches the
# real release channel.
feed_start() {
    grep -q '"update-check"' "$here/steps/$1.json" || return 0
    [ -z "$feed_pid" ] || return 0
    local port=8899
    python3 -I "$here/fake-feed.py" --port "$port" --bind 127.0.0.1 >"$root/feed.log" 2>&1 &
    feed_pid=$!
    sleep 1
    kill -0 "$feed_pid" 2>/dev/null || { echo "walk.sh: the stand-in feed did not start ($root/feed.log)" >&2; return 1; }
    feed_url="http://127.0.0.1:$port"
}
stop_all() {
    model_stop
    if [ -n "$feed_pid" ]; then kill "$feed_pid" 2>/dev/null || true; fi
}
trap stop_all EXIT
# marks DATA OUT: the size of each of the app's logs under DATA now, so a
# check reads only what the segment wrote.
marks() {
    local log
    : >"$2"
    for log in "$1"/logs/*; do
        [ -f "$log" ] || continue
        printf '%s\t%s\n' "$(wc -c <"$log" | tr -d ' ')" "$log" >>"$2"
    done
}
check() {
    local step="$1" data="$2" since="$3" script="$here/steps/$1.check.sh" why
    [ -f "$script" ] || return 0
    if HARNESS_WALK_INSTANCE="$instance" HARNESS_WALK_PROFILE="$profile" HARNESS_WALK_ADMIN="$user" \
        WALK_DATA="$data" WALK_CAPTURES="$captures" WALK_SERVER="$server" WALK_RUN="$run_tag" \
        WALK_SINCE="$since" WALK_LOG_MARKS="$root/$step.logmarks" \
        bash "$script" >"$root/$step.check.log" 2>&1; then
        sed 's/^/    check: /' "$root/$step.check.log"
        return 0
    fi
    why="$(tail -n 1 "$root/$step.check.log")"
    echo "walk.sh: the check of $step failed: $why ($root/$step.check.log)" >&2
    printf '0.000 FAIL check: %s\n' "${why:-the check failed}" >>"$captures/$step/events.txt"
    return 1
}
setup() {
    local step="$1" data="$2" script="$here/steps/$1.setup.sh"
    rm -f "$root/$step.vars"
    [ -f "$script" ] || return 0
    HARNESS_WALK_INSTANCE="$instance" HARNESS_WALK_PROFILE="$profile" HARNESS_WALK_ADMIN="$user" \
        WALK_DATA="$data" WALK_CAPTURES="$captures" WALK_SERVER="$server" \
        WALK_RUN="$run_tag" HARNESS_SEED_RUN="$run_tag" WALK_VARS="$root/$step.vars" \
        bash "$script" >"$root/$step.setup.log" 2>&1 \
        || { echo "walk.sh: the setup of $step failed ($root/$step.setup.log)" >&2; tail -n 5 "$root/$step.setup.log" >&2; return 1; }
    sed 's/^/    setup: /' "$root/$step.setup.log"
}

[ -n "$steps" ] || steps="$(cd "$here/steps" && ls *.json | grep -v -e '\.turns\.json$' -e '\.after\.json$' | sed 's/\.json$//' | tr '\n' ' ')"
failed=0
# window STEP DATA OUT: one window over STEP's steps (already in $root), its
# captures into OUT.
window() {
    local step="$1" data="$2" out="$3"
    local args=(-File "$(w "$here/walk.ps1")" -Exe "$(w "$exe")" -DataRoot "$(w "$data")" -Out "$(w "$out")"
        -Script "$(w "$root/$step.json")")
    case "$step" in *.fresh | *.handoff) ;; *) args+=(-Workspace "$(w "$root/workspace")") ;; esac
    [ -z "$theme" ] || args+=(-Theme "$theme")
    [ -z "$renderer" ] || args+=(-Renderer "$renderer")
    [ -z "$material" ] || args+=(-Material "$material")
    [ -z "$onscreen" ] || args+=("$onscreen")
    [ -z "$clear" ] || args+=("$clear")
    [ -z "$calm" ] || args+=("$calm")
    [ -z "$display" ] || args+=(-Display "$display")
    if grep -q '"update-check"' "$root/$step.json"; then args+=(-UpdateFeed "$feed_url"); fi
    mkdir -p "$out"
    local rc=0
    pwsh "${args[@]}" || rc=$?
    tr -d '\r' <"$out/events.txt" 2>/dev/null | sed 's/^/    /' || true
    if grep -q ' refused ' "$out/events.txt" 2>/dev/null; then
        echo "    $step: a capture was refused (window not in front); its PNGs are not evidence"
    fi
    return "$rc"
}
for step in $steps; do
    echo "==> $step"
    # Why: a segment named *.fresh starts from a data root nobody signed in
    # to and no folder: the first run.
    # A segment named *.own runs signed in on a data root of its own, so
    # what it ends (signing out) leaves the other segments signed in.
    # A segment named *.handoff starts like *.fresh, is then signed in on
    # that same data root, and runs <segment>.after.json in a second window
    # (captures <segment>.after/): the gate to the app on one profile.
    data="$root/data"
    case "$step" in
        *.fresh | *.handoff) data="$root/fresh-$step"; rm -rf "$data"; mkdir -p "$data" ;;
        *.own) data="$root/own-$step"; rm -rf "$data"; mkdir -p "$data"; sign_in "$data" "$step" ;;
    esac
    mkdir -p "$captures/$step"
    if ! feed_start "$step"; then
        printf '0.000 FAIL setup: the stand-in release feed did not start\n' >"$captures/$step/events.txt"
        failed=$((failed + 1))
        continue
    fi
    began="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    marks "$data" "$root/$step.logmarks"
    if ! setup "$step" "$data" || ! model_start "$step"; then
        model_stop
        printf '0.000 FAIL setup: the segment could not set up what it needs (see the walk log)\n' >"$captures/$step/events.txt"
        failed=$((failed + 1))
        continue
    fi
    subst "$here/steps/$step.json" "$root/$step.json" "$root/$step.vars"
    window "$step" "$data" "$captures/$step" || failed=$((failed + 1))
    case "$step" in
        *.handoff)
            after="$step.after"
            mkdir -p "$captures/$after"
            if [ ! -f "$here/steps/$after.json" ]; then
                printf '0.000 FAIL setup: no steps/%s.json\n' "$after" >"$captures/$after/events.txt"
                failed=$((failed + 1))
            else
                sign_in "$data" "$step"
                subst "$here/steps/$after.json" "$root/$after.json" "$root/$step.vars"
                window "$after" "$data" "$captures/$after" || failed=$((failed + 1))
            fi
            ;;
    esac
    model_stop
    check "$step" "$data" "$began" || failed=$((failed + 1))
    guard
done
mkdir -p "$captures/log"
cp "$root"/data/logs/* "$captures/log/" 2>/dev/null || true
python3 "$here/sheet.py" "$captures"
echo "walk: $failed failed segment(s); captures $captures"
[ "$failed" -eq 0 ]