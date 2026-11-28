#!/usr/bin/env bash
# tour.sh: the screenshot tour on macOS (S2-C1; core testing/05-evidence.md section 2).
#
# Copies the app bundle packaging/harness/macos/bundle.sh produced into ~/Applications, starts the scripted
# instance (built from a core checkout at the rev extensions/harness/Cargo.toml pins; it lists a plugin that owns
# the governance hooks and answers with the verdicts of instance/verdicts.json), signs in with
# "harness login --stdin", seeds sessions with "harness run" (seeds.txt; a seed that reverts drives the run's
# control stream), then for each state in states.txt reachable by launch or deep link: brings the window to it,
# waits, captures the window with screencapture and checks the capture is not blank and matches the window's
# size. States that need the instance out of reach are captured last, after it is stopped; then the instance is
# restarted on the same port and key file serving a manifest whose signature fails, then one older than the
# manifest the data root applied, and once more accepting another personal access token, so the app refuses the
# stored credential and signs out. Every start of the instance signs with the keys in --out/.instance-keys, so a
# restart is the same instance to the app, enables the Drive extension, and seeds its Drive store with the
# documents in drive/. States no link reaches
# are written to the manual-walk list with the reason states.txt gives, never driven blind. The user's data root
# is moved aside for the tour and put back after.
#
# Writes into --out: <number>-<slug>-<theme>.png, tour.tsv (number|slug|theme|status|file|note, status one of
# captured, failed, blocked, manual) and manual-walk.txt. Exits 1 if any state that should be captured was not.
#
# Usage:
#   extensions/harness/tests/tour/tour.sh --out DIR [--core DIR] [--app PATH.app] [--dev-app PATH.app]
#       [--settle SECONDS] [--dry-run]
#
# --dev-app is a bundle of the Dev channel (bundle.sh --channel dev). Only that channel sends a prompt link, so the
# rows reached by "prompt" (states.txt) are captured with it, signed in to the same scripted instance, while the
# instance is online; without it they go to the manual-walk list.
#
# --dry-run installs, builds and launches nothing: it reads the lists, prints what each state would do, stands
# the fixture image in for every capture and runs the same checks on it.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../../.." && pwd)"
out=""
core=""
app=""
settle=4
sync_wait=60
dev_app=""
dry_run=0

usage() {
    sed -n '/^# Usage:/,/^# --dry-run/p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --out) [ "$#" -ge 2 ] || usage; out="$2"; shift 2 ;;
        --core) [ "$#" -ge 2 ] || usage; core="$2"; shift 2 ;;
        --app) [ "$#" -ge 2 ] || usage; app="$2"; shift 2 ;;
        --dev-app) [ "$#" -ge 2 ] || usage; dev_app="$2"; shift 2 ;;
        --settle) [ "$#" -ge 2 ] || usage; settle="$2"; shift 2 ;;
        --dry-run) dry_run=1; shift ;;
        -h | --help) usage ;;
        *) echo "tour.sh: unknown argument '$1'" >&2; usage ;;
    esac
done
[ -n "$out" ] || usage
mkdir -p "$out"
out="$(cd "$out" && pwd)"

governance_plugin="tour-governance"
pinned_rev="$(sed -nE 's/^systemprompt-harness = .*rev = "([0-9a-f]+)".*/\1/p' "$root/extensions/harness/Cargo.toml")"
results="$out/tour.tsv"
manual="$out/manual-walk.txt"
printf 'number|slug|theme|status|file|note\n' >"$results"
: >"$manual"
failures=0
sessions_file="$out/.sessions"
: >"$sessions_file"
backup=""
dev_backup=""

record() {
    printf '%s|%s|%s|%s|%s|%s\n' "$1" "$2" "$3" "$4" "$5" "$6" >>"$results"
    case "$4" in failed | blocked) failures=$((failures + 1)) ;; esac
    echo "  $1 $2 ($3): $4${6:+ - $6}"
}

# check FILE EXPECTED_WIDTH EXPECTED_HEIGHT: prints nothing when the capture passes, else why not.
check() {
    local file="$1" want_w="$2" want_h="$3" w h size
    [ -s "$file" ] || { echo "no capture written"; return; }
    w="$(sips -g pixelWidth "$file" | awk '/pixelWidth/ {print $2}')"
    h="$(sips -g pixelHeight "$file" | awk '/pixelHeight/ {print $2}')"
    if [ "$w" != "$want_w" ] || [ "$h" != "$want_h" ]; then
        echo "capture is ${w}x${h}, the window ${want_w}x${want_h}"
        return
    fi
    size="$(wc -c <"$file" | tr -d ' ')"
    # Why: a PNG of one flat colour deflates to almost nothing; real window content does not.
    if [ "$size" -lt $((w * h / 400 + 200)) ]; then
        echo "capture looks blank ($size bytes for ${w}x${h})"
    fi
}

session_id() { sed -n "s/^$1|//p" "$sessions_file" | head -n 1; }

expand() {
    local target="$1" name id
    target="${target//\{project\}/$project}"
    target="${target//\{instance\}/$base_url}"
    while [[ "$target" =~ \{session:([a-z0-9-]+)\} ]]; do
        name="${BASH_REMATCH[1]}"
        id="$(session_id "$name")"
        target="${target//\{session:$name\}/$id}"
    done
    printf '%s' "$target"
}

# ---- the app -------------------------------------------------------------------------------------------------
pid=""

# use_app internal|dev: the channel the app functions below act on, with that channel's names from
# systemprompt-harness-brand (packaging/harness/macos/bundle.sh gives a bundle the same ones).
use_app() {
    case "$1" in
        dev) scheme="sp-harness-dev"; app_id="io.systemprompt.harness.dev"; display_name="systemprompt Harness Dev" ;;
        *) scheme="sp-harness"; app_id="io.systemprompt.harness"; display_name="systemprompt Harness" ;;
    esac
    data_root="$HOME/Library/Application Support/systemprompt/$display_name"
    installed="$HOME/Applications/$display_name.app"
    binary="$installed/Contents/MacOS/harness"
}
use_app internal

# install_bundle SOURCE.app: the bundle copied over the current channel's installed copy and registered.
install_bundle() {
    [ -d "$1" ] || { echo "tour.sh: no app bundle at $1 (run packaging/harness/macos/bundle.sh)" >&2; return 1; }
    mkdir -p "$HOME/Applications"
    rm -rf "$installed"
    ditto "$1" "$installed"
    /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$installed"
}

install_app() {
    [ -n "$app" ] || app="$root/dist/$display_name.app"
    install_bundle "$app" || return 1
    swiftc -O -o "$out/.window" "$here/window.swift" >/dev/null 2>&1 || echo "tour.sh: window.swift did not compile" >&2
}

set_theme() {
    mkdir -p "$data_root/state"
    printf '{"scheme":"%s"}\n' "$1" >"$data_root/state/ui-settings.json"
}

# launch [LINK...]: the app started, the links given as start-up arguments.
launch() {
    if [ "$#" -gt 0 ]; then open -n -a "$installed" --args "$@"; else open -n -a "$installed"; fi
    local tries=0
    pid=""
    while [ -z "$pid" ] && [ "$tries" -lt 30 ]; do
        sleep 1
        pid="$(pgrep -nf "$binary" || true)"
        tries=$((tries + 1))
    done
    [ -n "$pid" ] || return 1
    sleep "$settle"
}

quit_app() {
    osascript -e "tell application id \"$app_id\" to quit" >/dev/null 2>&1 || true
    local tries=0
    while pgrep -f "$binary" >/dev/null && [ "$tries" -lt 10 ]; do
        sleep 1
        tries=$((tries + 1))
    done
    pkill -f "$binary" 2>/dev/null || true
}

# capture NUMBER SLUG THEME
# same_frame FILE: names an earlier capture of this run with identical pixels, which means the link or
# relaunch before it did not change the window.
same_frame() {
    local sum other
    sum="$(md5 -q "$1")"
    for other in "$out"/*.png; do
        [ "$other" = "$1" ] && continue
        if [ "$(md5 -q "$other")" = "$sum" ]; then
            printf 'same frame as %s: the window did not change' "$(basename "$other")"
            return
        fi
    done
}

capture() {
    local file="$out/$1-$2-$3.png" bounds wid w h scale problem
    if [ "$dry_run" -eq 1 ]; then
        cp "$here/fixture/screenshot.png" "$file"
        w="$(sips -g pixelWidth "$file" | awk '/pixelWidth/ {print $2}')"
        h="$(sips -g pixelHeight "$file" | awk '/pixelHeight/ {print $2}')"
        problem="$(check "$file" "$w" "$h")"
    else
        # Why: the window is never brought to the front; a key typed at the machine would reach the focused window
        # and could answer the permission or question dock a row is showing (Enter allows once).
        [ -x "$out/.window" ] || swiftc -O -o "$out/.window" "$here/window.swift" >/dev/null 2>&1 || true
        bounds="$("$out/.window" "$pid" 2>/dev/null)" || bounds=""
        if [ -z "$bounds" ]; then
            record "$1" "$2" "$3" failed "" "no window found (grant Screen Recording to the terminal)"
            return
        fi
        read -r wid _ _ w h <<<"$bounds"
        screencapture -x -o -l "$wid" "$file"
        scale="$(sips -g pixelWidth "$file" | awk -v w="$w" '/pixelWidth/ {printf "%d", $2 / w}')"
        [ "$scale" -ge 1 ] 2>/dev/null || scale=1
        problem="$(check "$file" $((w * scale)) $((h * scale)))"
        [ -n "$problem" ] || problem="$(same_frame "$file")"
    fi
    if [ -n "$problem" ]; then
        record "$1" "$2" "$3" failed "$(basename "$file")" "$problem"
    else
        record "$1" "$2" "$3" captured "$(basename "$file")" ""
    fi
}

# sync_failures: the lines of the app's log that report a failed sync; the governance rows wait for one more than
# were there before the app started, because the error shows only once the sync attempt gives up on the instance.
sync_failures() {
    cat "$data_root"/logs/*.log 2>/dev/null | grep -c 'sync failed' || true
}

# wait_sync_failure BEFORE: waits up to sync_wait seconds for the app to log a sync failure after BEFORE.
wait_sync_failure() {
    local tries=0
    while [ "$tries" -lt "$sync_wait" ]; do
        if [ "$(sync_failures)" -gt "$1" ]; then sleep 1; return 0; fi
        sleep 1
        tries=$((tries + 1))
    done
    return 1
}

# open_links TARGET: each link of an expanded target (states.txt), in order.
open_links() {
    local rest="$1" link
    while :; do
        link="${rest%% ;; *}"
        if [ "$dry_run" -eq 1 ]; then
            echo "    would open $scheme://$link"
        else
            open "$scheme://$link"
            sleep "$settle"
        fi
        if [ "$link" = "$rest" ]; then break; fi
        rest="${rest#* ;; }"
    done
}

# leaves_overlay TARGET: true when the target's last link opens a picker or a revert confirmation, which stays open.
leaves_overlay() {
    case "${1##* ;; }" in picker\?* | revert\?*) return 0 ;; *) return 1 ;; esac
}

# ---- the scripted instance and sign-in -------------------------------------------------------------------------
instance_pid=""
instance_bin=""
instance_port=0
base_url=""
pat=""
signed_in=0
blocked_reason=""
dev_signed_in=0
dev_blocked=""
signed_out_done=0
refused_pat="sp-live-tour-refused-credential"
documents=()
for document in "$here"/drive/*; do
    documents+=(--document "tour/$(basename "$document")=$document")
done
project="$out/.workspace"
keys_file="$out/.instance-keys"

cleanup() {
    [ "$dry_run" -eq 1 ] && return
    if [ -n "$dev_app" ]; then
        use_app dev
        quit_app
        if [ -n "$dev_backup" ] && [ -d "$dev_backup" ]; then
            rm -rf "$data_root"
            mv "$dev_backup" "$data_root"
        fi
    fi
    use_app internal
    quit_app
    if [ -n "$instance_pid" ]; then kill "$instance_pid" 2>/dev/null || true; fi
    if [ -n "$backup" ] && [ -d "$backup" ]; then
        rm -rf "$data_root"
        mv "$backup" "$data_root"
    fi
}
trap cleanup EXIT

# control_seed NAME PROMPT_NUMBER RUN_ARGUMENTS...: a run under --control, its control stream on a FIFO. Each
# permission request is approved once as it is asked; once every prompt has taken the session from busy to idle,
# the numbered prompt is reverted and the stream ended.
control_seed() {
    local revert="$2" log="$out/seed-$1.jsonl" fifo="$out/.control-$1"
    local prompts=0 turns=0 busy=0 sent=0 seen=0 waited=0 total line id argument run_pid
    shift 2
    if ! grep -a -q -- '--control' "$binary"; then
        echo "this harness binary has no run --control (core command module older than the control stream)" >"$log"
        return
    fi
    for argument in "$@"; do
        if [ "$argument" = --prompt ]; then prompts=$((prompts + 1)); fi
    done
    rm -f "$fifo"
    mkfifo "$fifo"
    "$binary" "$@" --control <"$fifo" >"$log" 2>&1 &
    run_pid=$!
    exec 4>"$fifo"
    # Why: a run that ended early leaves the FIFO without a reader; the write then fails instead of ending the tour.
    trap '' PIPE
    while kill -0 "$run_pid" 2>/dev/null && [ "$waited" -lt 150 ]; do
        total="$(wc -l <"$log" | tr -d ' ')"
        while [ "$seen" -lt "$total" ]; do
            seen=$((seen + 1))
            line="$(sed -n "${seen}p" "$log")"
            case "$line" in
                '{"type":"permission_asked"'*)
                    id="$(printf '%s' "$line" | sed -nE 's/^\{"type":"permission_asked","ask":\{"id":"([^"]+)".*/\1/p')"
                    printf '{"do":"reply","id":"%s","reply":{"type":"once"}}\n' "$id" >&4 2>/dev/null || true
                    ;;
                '{"type":"status"'*'"status":{"type":"busy"}'*) busy=1 ;;
                '{"type":"status"'*'"status":{"type":"idle"}'*)
                    if [ "$busy" -eq 1 ]; then turns=$((turns + 1)); fi
                    busy=0
                    ;;
            esac
        done
        if [ "$sent" -eq 0 ] && [ "$turns" -ge "$prompts" ]; then
            printf '{"do":"revert","prompt":%s}\n{"do":"end"}\n' "$revert" >&4 2>/dev/null || true
            sent=1
        fi
        sleep 1
        waited=$((waited + 1))
    done
    exec 4>&-
    trap - PIPE
    kill "$run_pid" 2>/dev/null || true
    wait "$run_pid" 2>/dev/null || true
    rm -f "$fifo"
}

# run_seed NAME MODE PROMPTS: one line of seeds.txt.
run_seed() {
    local name="$1" mode="$2" rest="$3" prompt
    local -a arguments
    arguments=(run --workspace "$project" --timeout 120)
    while :; do
        prompt="${rest%% ;; *}"
        arguments+=(--prompt "$prompt")
        if [ "$prompt" = "$rest" ]; then break; fi
        rest="${rest#* ;; }"
    done
    case "$mode" in
        revert:*) control_seed "$name" "${mode#revert:}" "${arguments[@]}" ;;
        *) "$binary" "${arguments[@]}" --permission-mode "$mode" >"$out/seed-$name.jsonl" 2>&1 || true ;;
    esac
}

stop_instance() {
    if [ "$dry_run" -eq 1 ]; then
        echo "  would stop the scripted instance"
        return
    fi
    if [ -n "$instance_pid" ]; then
        kill "$instance_pid" 2>/dev/null || true
        wait "$instance_pid" 2>/dev/null || true
        instance_pid=""
    fi
}

# start_instance ARGUMENTS...: the scripted instance with its fixed fixtures, the Drive documents and the
# arguments given, on the port the first start took. Sets base_url and pat, or blocked_reason and returns 1.
start_instance() {
    local line
    rm -f "$out/.instance-out"
    mkfifo "$out/.instance-out"
    "$instance_bin" --port "$instance_port" --script "$here/instance/turns.json" \
        --verdicts "$here/instance/verdicts.json" --governance-plugin "$governance_plugin" \
        --messages-model tour-model --keys "$keys_file" --extension drive "${documents[@]}" "$@" >"$out/.instance-out" 2>>"$out/instance.log" &
    instance_pid=$!
    exec 3<"$out/.instance-out"
    line=""
    read -r line <&3 || true
    if [ -z "$line" ]; then
        blocked_reason="the scripted instance did not start (instance.log)"
        return 1
    fi
    base_url="$(printf '%s' "$line" | sed -nE 's/.*"base_url":"([^"]+)".*/\1/p')"
    pat="$(printf '%s' "$line" | sed -nE 's/.*"pat":"([^"]+)".*/\1/p')"
    instance_port="${base_url##*:}"
}

sign_in() {
    rm -rf "$project"
    cp -R "$here/workspace" "$project"
    if [ "$dry_run" -eq 1 ]; then
        echo "  would start the scripted instance from core at $pinned_rev and sign in with login --stdin"
        signed_in=1
        return
    fi
    # Why: a repository of its own, so the session's snapshots are of the workspace and not of whatever
    # repository the output folder sits in.
    git -C "$project" init --quiet
    if ! grep -a -q -- 'login --stdin' "$binary"; then
        blocked_reason="this harness binary does not dispatch login/run (core command module not at the pinned rev)"
        return
    fi
    if [ -z "$core" ] || [ "$(git -C "$core" rev-parse HEAD 2>/dev/null)" != "$pinned_rev" ]; then
        blocked_reason="no core checkout at $pinned_rev (--core) to build the scripted instance from"
        return
    fi
    local target="$out/.instance-target"
    cargo build --release --manifest-path "$core/crates/tests/Cargo.toml" -p systemprompt-scripted-instance \
        --target-dir "$target" >"$out/instance-build.log" 2>&1 || { blocked_reason="scripted instance did not build (instance-build.log)"; return; }
    instance_bin="$target/release/systemprompt-scripted-instance"
    : >"$out/instance.log"
    # Why: each tour is a new instance to the fresh data root; every restart after this keeps the keys.
    rm -f "$keys_file"
    start_instance || return
    signed_out_pass
    if ! printf '%s\n' "$pat" | "$binary" login --stdin --instance "$base_url" >"$out/login.jsonl" 2>&1; then
        blocked_reason="login --stdin failed (login.jsonl)"
        return
    fi
    signed_in=1
    local name mode prompts id
    while IFS='|' read -r name mode prompts; do
        case "$name" in '' | '#'*) continue ;; esac
        run_seed "$name" "$mode" "$prompts"
        id="$(sed -nE 's/^\{"type":"started","session_id":"([^"]+)".*/\1/p' "$out/seed-$name.jsonl" | head -n 1)"
        if [ -n "$id" ]; then printf '%s|%s\n' "$name" "$id" >>"$sessions_file"; fi
    done <"$here/seeds.txt"
}

# ---- the tour ------------------------------------------------------------------------------------------------
states() { grep -v -e '^#' -e '^$' "$here/states.txt"; }
on_theme() { [[ ",$1," == *",$2,"* ]]; }

mode_note=""
[ "$dry_run" -eq 1 ] && mode_note=", dry run"
echo "tour: $(states | wc -l | tr -d ' ') states, out $out$mode_note"
if [ "$dry_run" -eq 0 ]; then
    install_app
    quit_app
    if [ -d "$data_root" ]; then
        backup="$data_root.tour-backup-$(date +%Y%m%d%H%M%S)"
        mv "$data_root" "$backup"
    fi
fi

no_dev="no Dev-channel bundle given (--dev-app), and only that channel sends a prompt link"
while IFS='|' read -r number slug title themes reach _target _needs why; do
    if [ "$reach" = prompt ] && [ -z "$dev_app" ]; then
        printf '%s %s [%s]: %s\n' "$number" "$title" "$themes" "$no_dev" >>"$manual"
        record "$number" "$slug" "$themes" manual "" "$no_dev"
    elif [ "$reach" = manual ]; then
        printf '%s %s [%s]%s\n' "$number" "$title" "$themes" "${why:+: $why}" >>"$manual"
        record "$number" "$slug" "$themes" manual "" "${why:-no deep link or command reaches it}"
    fi
done < <(states)


# signed_out_pass: the launch rows with needs "-", on the fresh data root while the scripted instance runs and
# nothing has signed in; a row's link is given at launch, so a sign-in link names the scripted instance and the
# build's default instance is never contacted.
signed_out_pass() {
    local theme number slug _title themes reach target needs _why link
    signed_out_done=1
    for theme in light dark; do
        while IFS='|' read -r number slug _title themes reach target needs _why; do
            if [ "$reach" != launch ] || [ "$needs" != - ] || ! on_theme "$themes" "$theme"; then continue; fi
            link=""
            if [ "$target" != - ]; then
                if [[ "$target" == *"{instance}"* ]] && [ -z "$base_url" ] && [ "$dry_run" -eq 0 ]; then
                    record "$number" "$slug" "$theme" blocked "" "$blocked_reason"
                    continue
                fi
                link="$scheme://$(expand "$target")"
            fi
            if [ "$dry_run" -eq 1 ]; then
                echo "    would launch $display_name signed out ($theme)${link:+ with $link}"
            elif [ -n "$link" ]; then
                set_theme "$theme"
                launch "$link" || { record "$number" "$slug" "$theme" failed "" "the app did not start"; continue; }
            else
                set_theme "$theme"
                launch || { record "$number" "$slug" "$theme" failed "" "the app did not start"; continue; }
            fi
            capture "$number" "$slug" "$theme"
            [ "$dry_run" -eq 1 ] || quit_app
        done < <(states)
    done
}

# phase_of NEEDS: the instance phase a row is captured in.
phase_of() {
    case "$1" in offline | fault | stale | refused) printf '%s' "$1" ;; *) printf 'online' ;; esac
}

# link_pass WHICH: the states of one instance phase: online, offline, fault, stale or refused. A linked row opens its link
# in the running app; a launched row of a later phase starts the app, waits for it to act on the instance, and
# captures what it settled on.
link_pass() {
    local which="$1" theme launched number slug _title themes reach target needs _why seed row wait_sync=0 sync_mark=0
    case "$which" in offline | fault | stale) wait_sync=1 ;; esac
    for theme in light dark; do
        launched=0
        while IFS='|' read -r number slug _title themes reach target needs _why; do
            if ! on_theme "$themes" "$theme"; then continue; fi
            case "$reach" in link) ;; launch) [ "$needs" != - ] || continue ;; *) continue ;; esac
            row="$(phase_of "$needs")"
            if [ "$row" != "$which" ]; then continue; fi
            if [ "$needs" != - ] && [ "$signed_in" -eq 0 ]; then
                record "$number" "$slug" "$theme" blocked "" "$blocked_reason"
                continue
            fi
            seed="${needs#seed:}"
            if [[ "$needs" == seed:* ]]; then
                [ "$dry_run" -eq 1 ] && printf '%s|ses_dry_run_%s\n' "$seed" "$seed" >>"$sessions_file"
                if [ -z "$(session_id "$seed")" ]; then
                    record "$number" "$slug" "$theme" blocked "" "seed $seed made no session (seed-$seed.jsonl)"
                    continue
                fi
            fi
            if [ "$reach" = launch ]; then
                if [ "$dry_run" -eq 1 ]; then
                    echo "    would launch $display_name and wait for it to act on the instance ($theme)"
                else
                    if [ "$launched" -eq 1 ]; then quit_app; launched=0; fi
                    set_theme "$theme"
                    launch || { record "$number" "$slug" "$theme" failed "" "the app did not start"; continue; }
                    sleep "$settle"
                fi
                capture "$number" "$slug" "$theme"
                [ "$dry_run" -eq 1 ] || quit_app
                continue
            fi
            if [ "$launched" -eq 0 ] && [ "$dry_run" -eq 0 ]; then
                sync_mark="$(sync_failures)"
                set_theme "$theme"
                # Why: the app starts in the project it opens by default; a row captured after a restart shows the
                # tour workspace and its sessions only when the start names it.
                at_start=()
                [ -d "$project" ] && at_start=("$scheme://$(expand "open?dir={project}")")
                launch ${at_start[@]+"${at_start[@]}"} || { record "$number" "$slug" "$theme" failed "" "the app did not start"; continue; }
                launched=1
            fi
            open_links "$(expand "$target")"
            if [ "$wait_sync" -eq 1 ] && [ "$dry_run" -eq 0 ] && ! wait_sync_failure "$sync_mark"; then
                record "$number" "$slug" "$theme" failed "" "the app logged no sync result within $sync_wait seconds"
                continue
            fi
            capture "$number" "$slug" "$theme"
            if leaves_overlay "$target" && [ "$dry_run" -eq 0 ]; then
                quit_app
                launched=0
            fi
        done < <(states)
        if [ "$launched" -eq 1 ]; then quit_app; fi
    done
}

# dev_sign_in: the Dev bundle installed, its own data root moved aside, and signed in to the running scripted
# instance with the token the internal build signed in with.
dev_sign_in() {
    dev_signed_in=0
    if [ "$dry_run" -eq 1 ]; then
        echo "  would install the Dev bundle $dev_app and sign it in with login --stdin"
        dev_signed_in=1
        return
    fi
    [ "$signed_in" -eq 1 ] || { dev_blocked="$blocked_reason"; return; }
    use_app dev
    if ! install_bundle "$dev_app"; then
        dev_blocked="no Dev bundle at $dev_app"
        use_app internal
        return
    fi
    quit_app
    if [ -d "$data_root" ]; then
        dev_backup="$data_root.tour-backup-$(date +%Y%m%d%H%M%S)"
        mv "$data_root" "$dev_backup"
    fi
    if printf '%s\n' "$pat" | "$binary" login --stdin --instance "$base_url" >"$out/login-dev.jsonl" 2>&1; then
        dev_signed_in=1
    else
        dev_blocked="login --stdin of the Dev bundle failed (login-dev.jsonl)"
    fi
    use_app internal
}

# prompt_pass: the rows reached by a prompt link, in the Dev bundle. Each starts the app, opens a new session in the
# tour workspace, sends the row's prompt link, waits for the scripted reply to raise what the row shows, captures
# it and quits, so the pending ask or question ends with the process. Every row takes the next turns of
# instance/turns.json, in the order this pass visits them.
prompt_pass() {
    local theme number slug _title themes reach target _needs _why
    for theme in light dark; do
        while IFS='|' read -r number slug _title themes reach target _needs _why; do
            if [ "$reach" != prompt ] || ! on_theme "$themes" "$theme"; then continue; fi
            if [ "$dev_signed_in" -eq 0 ]; then
                record "$number" "$slug" "$theme" blocked "" "$dev_blocked"
                continue
            fi
            use_app dev
            if [ "$dry_run" -eq 0 ]; then
                set_theme "$theme"
                if ! launch; then
                    record "$number" "$slug" "$theme" failed "" "the Dev app did not start"
                    use_app internal
                    continue
                fi
            fi
            open_links "$(expand "new?dir={project}")"
            open_links "$(expand "$target")"
            [ "$dry_run" -eq 1 ] || sleep "$settle"
            capture "$number" "$slug" "$theme"
            [ "$dry_run" -eq 1 ] || quit_app
            use_app internal
        done < <(states)
    done
}

# restart_instance ARGUMENTS...: the scripted instance stopped and started again on the same port and key file.
restart_instance() {
    stop_instance
    if [ "$dry_run" -eq 1 ]; then
        echo "  would restart the scripted instance on the same port with: $*"
        return
    fi
    [ "$signed_in" -eq 1 ] || return 0
    start_instance "$@" || signed_in=0
}


sign_in
[ "$signed_out_done" -eq 1 ] || signed_out_pass
link_pass online
if [ -n "$dev_app" ]; then
    dev_sign_in
    prompt_pass
fi
stop_instance
link_pass offline
restart_instance --manifest-fault bad-signature
link_pass fault
# Why: the data root keeps the healthy manifest the online phase applied (a refused signature applies nothing), so
# an older version is refused against it.
restart_instance --manifest-fault stale-version
link_pass stale
restart_instance --pat "$refused_pat"
link_pass refused

captured="$(grep -c '|captured|' "$results" || true)"
echo "tour: $captured captured, $failures failed or blocked, $(wc -l <"$manual" | tr -d ' ') on the manual walk"
[ "$failures" -eq 0 ]
