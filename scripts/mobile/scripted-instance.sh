#!/usr/bin/env bash
# The scripted instance the phone tour reads: core's
# systemprompt-scripted-instance binary, serving every phone route from
# extensions/mobile/shared/phone-script.json, or the phone script
# MOBILE_PHONE_SCRIPT names (each tour part names its own).
#   scripted-instance.sh start    build it if needed, start it in the background, wait until it serves
#   scripted-instance.sh stop     stop the one this script started
#   scripted-instance.sh status   exit 0 and print its origin when one this script started is serving
# It listens on MOBILE_INSTANCE_BIND (127.0.0.1, the host's loopback, which is
# what a normal emulator reads as 10.0.2.2; 0.0.0.0 when the emulator runs
# elsewhere, such as in a container whose loopback forwards to this host),
# port MOBILE_INSTANCE_PORT (8765), and
# names itself http://10.0.2.2:<port>, which is the host's loopback as an
# Android emulator sees it, so every URL it hands out reaches the emulator.
# MOBILE_INSTANCE_ORIGIN names another origin (a device on adb reverse reads
# http://127.0.0.1:<port>).
# The binary is built from the core checkout: MOBILE_CORE_CHECKOUT, or
# ../systemprompt-core beside this repository, where CI places it. Its build
# output goes under this repository's target/, never into the core checkout.
# The script file and the log live under target/mobile-scripted-instance/.
# A directory beside the phone script named after it (documents-flow.json's
# documents-flow.documents/) seeds the Drive listing: each file in it is a
# document of that name (the binary's --document NAME=FILE). The seeds are
# JSON, so the repository's prose gate does not read them as documentation.
# Run by `just mobile-scripted-instance`.
set -euo pipefail
source "$(dirname "$0")/../../extensions/mobile/shared/env.sh"
repo="$(cd "$MOBILE_ROOT/../.." && pwd)"
action="${1:-start}"
state="$repo/target/mobile-scripted-instance"
pid_file="$state/pid"
log="$state/instance.log"
script="${MOBILE_PHONE_SCRIPT:-$MOBILE_ROOT/shared/phone-script.json}"
port="$MOBILE_INSTANCE_PORT"
bind="${MOBILE_INSTANCE_BIND:-127.0.0.1}"
origin="${MOBILE_INSTANCE_ORIGIN:-http://10.0.2.2:$port}"
core="${MOBILE_CORE_CHECKOUT:-$repo/../systemprompt-core}"
binary="$state/target/debug/systemprompt-scripted-instance"

running_pid() {
    local pid
    [ -f "$pid_file" ] || return 1
    pid="$(cat "$pid_file")"
    kill -0 "$pid" 2> /dev/null || return 1
    printf '%s\n' "$pid"
}

build() {
    # Why: the scripted instance is a member of core's test workspace
    # (crates/tests), not of its root workspace.
    [ -f "$core/crates/tests/Cargo.toml" ] || mobile_fail "no core checkout at $core: set MOBILE_CORE_CHECKOUT, or just core-checkout"
    mkdir -p "$state"
    (
        cd "$core/crates/tests"
        CARGO_TARGET_DIR="$state/target" cargo build --locked --quiet \
            -p systemprompt-scripted-instance --bin systemprompt-scripted-instance
    ) || mobile_fail "the scripted instance did not build from $core"
}

case "$action" in
    start)
        if pid="$(running_pid)"; then
            echo "mobile: the scripted instance is already running (pid $pid, $origin)"
            exit 0
        fi
        build
        : > "$log"
        seeded=()
        drive="${script%.json}.documents"
        if [ -d "$drive" ]; then
            for document in "$drive"/*; do
                if [ -f "$document" ]; then seeded+=(--document "$(basename "$document")=$document"); fi
            done
        fi
        "$binary" --bind "$bind" --port "$port" --public-origin "$origin" \
            --phone-script "$script" ${seeded[@]+"${seeded[@]}"} >> "$log" 2>&1 &
        echo "$!" > "$pid_file"
        for _ in $(seq 1 60); do
            if grep -q '"base_url"' "$log" 2> /dev/null; then
                echo "mobile: the scripted instance serves $origin (listening on $bind:$port, pid $(cat "$pid_file"), log $log)"
                exit 0
            fi
            running_pid > /dev/null || { cat "$log" >&2; mobile_fail "the scripted instance exited"; }
            sleep 1
        done
        mobile_fail "the scripted instance did not report ready within 60 s (log $log)"
        ;;
    stop)
        if pid="$(running_pid)"; then
            kill "$pid"
            for _ in $(seq 1 20); do
                kill -0 "$pid" 2> /dev/null || break
                sleep 0.5
            done
            echo "mobile: stopped the scripted instance (pid $pid)"
        else
            echo "mobile: no scripted instance started by this script is running"
        fi
        rm -f "$pid_file"
        ;;
    status)
        pid="$(running_pid)" || { echo "mobile: no scripted instance is running"; exit 1; }
        echo "mobile: the scripted instance serves $origin (pid $pid)"
        ;;
    *)
        echo "usage: scripted-instance.sh [start|stop|status]" >&2
        exit 2
        ;;
esac
