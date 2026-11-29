# The runs feature's part of the screenshot tour (../android-screenshots.sh
# sources this): every runs.* state of shared/screens.yaml in theme $1, and
# the machine states beside them (empty, stale, error, the stream's phases,
# a start's outcomes, each schedule outcome), against the phone scripts
# shared/scripts/runs-*.json. Uses the tour script's helpers; manifest_runs
# writes what it could not reach to $work/manifest.d/runs.json.
# shellcheck shell=bash
# shellcheck disable=SC2154 # Why: adb, app_id, out, work and the rest are the sourcing script's.

runs_tour_script="$MOBILE_ROOT/shared/scripts/runs-tour.json"
runs_empty_script="$MOBILE_ROOT/shared/scripts/runs-empty.json"
runs_locked_script="$MOBILE_ROOT/shared/scripts/runs-remote-disabled.json"
runs_live="4a1d0c2e-6b7f-4c8d-9e0a-1b2c3d4e5f60"
runs_awaiting="5b2e1d3f-7c8a-4d9e-8f1b-2c3d4e5f6a71"
runs_done="6c3f2e4a-8d9b-4eaf-9a2c-3d4e5f6a7b82"
runs_failed="7d4a3f5b-9eac-4fb0-8b3d-4e5f6a7b8c93"
runs_nightly="0b6c8a52-3f0e-4c1d-9e2a-7b5d4c3a2f10"
runs_reconnecting="9f6c5b7d-b0ce-4bd2-8d5f-6a7b8c9daeb5"

# runs_tap TAG: taps TAG, scrolling the screen up (then down) until it is on it;
# a filter chip's line is scrolled sideways instead.
runs_tap() {
    local swipes=0 row y
    while ! node centre "$1" > /dev/null; do
        [ "$swipes" -lt 6 ] || mobile_fail "the screen has no $1 to tap, even scrolled"
        row=""
        case "$1" in
            runs.list.filter.state.*) row=runs.list.filters.state ;;
            runs.list.filter.mode.*) row=runs.list.filters.mode ;;
        esac
        if [ -n "$row" ] && y="$(node centre "$row" | cut -d' ' -f2)" && [ -n "$y" ]; then
            if [ "$swipes" -lt 3 ]; then
                "$adb" shell input swipe 900 "$y" 300 "$y" 300
            else
                "$adb" shell input swipe 300 "$y" 900 "$y" 300
            fi
        elif [ "$swipes" -lt 3 ]; then
            "$adb" shell input swipe 540 1500 540 800 300
        else
            "$adb" shell input swipe 540 800 540 1500 300
        fi
        swipes=$((swipes + 1))
        sleep 1
    done
    tap "$1"
}

# runs_type TAG TEXT: types TEXT into the field tagged TAG.
runs_type() {
    runs_tap "$1"
    sleep 1
    "$adb" shell input text "$(printf '%s' "$2" | sed 's/ /%s/g')"
    hide_keyboard
    # Why: the layout settles after the keyboard goes; the next tap must find the field where it now is.
    sleep 2
}

# runs_open: signed in (by the current instance script) with the run list on screen.
runs_open() {
    signed_in
    tap shell.tab.runs
    wait_for runs.list > /dev/null
}

runs_back() {
    "$adb" shell input keyevent KEYCODE_BACK
    sleep 1
}

# runs_paused THEME: runs.events--paused. The stream pauses only while the
# shared library is in the background (App.background()), which adb cannot
# ask for with the run on screen. RunsFlowTest's paused test draws it and saves
# the window under the app's external files; it is run here, in this theme,
# against a fresh instance serving the default phone script (its pairing code
# PAIR-RUNS-05) and the app cleared first, then pulled with its manifest entry.
# It needs the test APK (assembleDebugAndroidTest); without it, or when the
# test fails, the state is listed as unreached.
runs_test_apk="$MOBILE_ROOT/android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk"
runs_paused() {
    local t="$1" name saved
    name="runs.events--paused--$t.png"
    saved="/sdcard/Android/data/$app_id/files/$name"
    if [ ! -f "$runs_test_apk" ]; then
        runs_unreached runs.events paused "no test APK at $runs_test_apk: gradlew assembleDebugAndroidTest builds it"
        return
    fi
    instance "$default_script" PAIR-RUNS
    fresh
    "$adb" install -r -t "$runs_test_apk" > /dev/null
    "$adb" shell am instrument -w \
        -e class io.systemprompt.mobile.RunsFlowTest#aStreamClosedInTheBackgroundIsDrawnPausedAndResumes \
        -e instance "$origin" "$app_id.test/androidx.test.runner.AndroidJUnitRunner" > "$work/runs-paused-$t.txt"
    if grep -q '^OK ' "$work/runs-paused-$t.txt" && "$adb" pull "$saved" "$out/$name" > /dev/null 2>&1; then
        printf '{"screen": "runs.events", "state": "paused", "theme": "%s", "file": "%s", "commit": "%s", "by": "RunsFlowTest"}\n' \
            "$t" "$name" "$commit" >> "$work/captured.jsonl"
        echo "mobile: $out/$name (from RunsFlowTest)"
    else
        runs_unreached runs.events paused "RunsFlowTest's paused test did not save the window in $t: $(tail -n 3 "$work/runs-paused-$t.txt" | tr -d '"\r' | tr '\n' ' ')"
    fi
}

runs_unreached_file="$work/runs-unreached.jsonl"
: > "$runs_unreached_file"
runs_unreached() {
    printf '{"screen": "%s", "state": "%s", "why": "%s"}\n' "$1" "$2" "$3" >> "$runs_unreached_file"
}

manifest_runs() {
    python3 - "$runs_unreached_file" "$work/manifest.d/runs.json" << 'PY'
import json
import sys

unreached = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
json.dump({"unreached": unreached, "notes": []}, open(sys.argv[2], "w", encoding="utf-8"), indent=2)
PY
}

tour_runs() {
    local t="$1"
    theme "$t"
    runs_paused "$t"
    instance "$runs_tour_script" RUNS-TOUR
    runs_open
    wait_for runs.list.content > /dev/null
    capture runs.list content "$t"
    runs_tap runs.list.filter.state.running
    wait_for runs.list.content > /dev/null
    runs_tap runs.list.filter.state.awaiting_approval
    sleep 2
    wait_for runs.list.content > /dev/null
    capture runs.list filtered "$t"
    runs_tap runs.list.filter.state.running
    runs_tap runs.list.filter.state.awaiting_approval
    runs_tap runs.list.filter.state.idle
    wait_for runs.list.empty > /dev/null
    capture runs.list empty_filtered "$t"
    runs_tap runs.list.filter.state.idle
    wait_for runs.list.content > /dev/null

    runs_tap "runs.list.row.$runs_live"
    wait_for runs.events.stream.live > /dev/null
    sleep 2
    capture runs.events live "$t"
    runs_tap runs.outputs.tab
    sleep 1
    capture runs.outputs outputs "$t"
    runs_back

    runs_tap "runs.list.row.$runs_awaiting"
    wait_for runs.events.awaiting_approval > /dev/null
    sleep 1
    capture runs.events awaiting_approval "$t"
    runs_back

    runs_tap "runs.list.row.$runs_done"
    wait_for runs.events.stream.finished > /dev/null
    sleep 1
    capture runs.events finished "$t"
    runs_tap runs.outputs.tab
    wait_for runs.outputs.empty > /dev/null
    capture runs.outputs empty "$t"
    runs_back

    # Its first connection drops after two events and every later one is held
    # back (reconnect_delay_ms), so the stream stays Reconnecting.
    runs_tap "runs.list.row.$runs_reconnecting"
    wait_for runs.events.stream.reconnecting > /dev/null
    sleep 1
    capture runs.events reconnecting "$t"
    runs_back

    runs_tap "runs.list.row.$runs_failed"
    wait_for runs.events.stream.finished runs.events.stream.failed > /dev/null
    sleep 1
    capture runs.events run_failed "$t"
    runs_back

    runs_tap runs.list.start
    wait_for runs.start.agent > /dev/null
    runs_type runs.start.agent scripted-agent
    runs_type runs.start.prompt "Tidy the changelog"
    capture runs.start start "$t"
    runs_tap runs.start.workspace.repository
    wait_for runs.start.workspace.address > /dev/null
    runs_type runs.start.workspace.address "https://me:secret@example.com/repo.git"
    runs_tap runs.start.send
    wait_for runs.start.workspace.address_error > /dev/null
    capture runs.start address_fault "$t"
    runs_tap runs.start.workspace.none
    runs_tap runs.start.send
    wait_for runs.start.started > /dev/null
    capture runs.start started "$t"
    runs_tap runs.start.open_started
    wait_for runs.start.cancel > /dev/null
    sleep 1
    capture runs.events new_run "$t"
    runs_tap runs.start.cancel
    wait_for runs.start.cancelled > /dev/null
    capture runs.start cancel "$t"
    runs_back
    runs_back

    runs_tap runs.list.schedules
    wait_for "runs.schedules.schedule.$runs_nightly" > /dev/null
    capture runs.schedules list "$t"
    runs_tap "runs.schedules.run_now.$runs_nightly"
    wait_for runs.schedules.fired > /dev/null
    capture runs.schedules fired "$t"
    runs_tap runs.schedules.new
    sleep 1
    runs_type runs.schedules.name "Morning summary"
    runs_type runs.schedules.agent scripted-agent
    runs_type runs.schedules.prompt "Summarise yesterday"
    runs_type runs.schedules.cron "0 7 * * *"
    capture runs.schedules create "$t"
    runs_tap runs.schedules.create
    wait_for runs.schedules.saved > /dev/null
    capture runs.schedules saved "$t"

    # The instance goes away: a change is refused, a refresh leaves the last list stale.
    bash "$scripted_instance" stop > /dev/null 2>&1 || true
    runs_tap "runs.schedules.pause.$runs_nightly"
    if (wait_seconds=20 wait_for "runs.schedules.refused.$runs_nightly") > /dev/null 2>&1; then
        capture runs.schedules refused "$t"
    else
        runs_unreached runs.schedules refused "a change to a schedule while the instance is away did not report Refused within 20 s"
    fi
    runs_tap runs.schedules.refresh
    for _ in 1 2 3 4; do "$adb" shell input swipe 540 800 540 1600 200; done
    wait_for runs.schedules.stale > /dev/null
    capture runs.schedules stale "$t"
    runs_back
    runs_tap runs.list.refresh
    wait_for runs.list.stale > /dev/null
    capture runs.list stale "$t"

    # A run list opened while the instance is away: nothing to show.
    instance "$runs_tour_script" RUNS-TOUR
    signed_in
    bash "$scripted_instance" stop > /dev/null 2>&1 || true
    tap shell.tab.runs
    wait_for runs.list.error > /dev/null
    capture runs.list error "$t"

    instance "$runs_empty_script" RUNS-EMPTY
    runs_open
    wait_for runs.list.empty > /dev/null
    capture runs.list empty "$t"
    runs_tap runs.list.schedules
    wait_for runs.schedules.empty > /dev/null
    capture runs.schedules empty "$t"

    instance "$runs_locked_script" RUNS-LOCKED
    runs_open
    runs_tap runs.list.start
    wait_for runs.start.unavailable > /dev/null
    capture runs.start unavailable "$t"

    if [ "$t" = light ]; then
        instance "$runs_tour_script" RUNS-TOUR
        "$adb" shell settings put system font_scale 2.0
        runs_open
        wait_for runs.list.content > /dev/null
        capture runs.list large_text "$t"
        runs_tap "runs.list.row.$runs_live"
        wait_for runs.events.stream.live > /dev/null
        sleep 2
        capture runs.events large_text "$t"
        "$adb" shell settings put system font_scale "${font_scale:-1.0}"
    fi
}
