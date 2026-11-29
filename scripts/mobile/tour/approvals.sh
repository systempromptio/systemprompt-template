# shellcheck shell=bash
# The approvals part of the screenshot tour (approvals.request and
# approvals.recent), sourced by ../android-screenshots.sh, whose helpers it
# calls. The scripted instance serves shared/scripts/approvals-flow.json (a
# plain pending call, one widening a path, one opening a network
# destination, one decided on another client, one past its expiry) and
# approvals-empty.json (nothing waiting). Each request is opened the way a
# notification opens it: a cold start with the route extra. The states the
# instance cannot script (a decision in flight, an allow refused by policy, a
# decision that could not be sent, a failed, loading or stale read) are drawn by the instrumented
# ApprovalsGalleryTest from the snapshot the library reports, captured on the
# device and pulled here; it needs the test APK (assembleDebugAndroidTest).
# shellcheck disable=SC2154 # Why: adb, app_id, out, work and the rest are the sourcing script's.
approvals_script="$MOBILE_ROOT/shared/scripts/approvals-flow.json"
approvals_empty_script="$MOBILE_ROOT/shared/scripts/approvals-empty.json"
approvals_test_apk="$MOBILE_ROOT/android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk"
approvals_route_extra="io.systemprompt.mobile.extra.ROUTE"

# approval_route ROUTE TAG: a cold start that opens ROUTE, then waits for TAG.
approval_route() {
    launch "$approvals_route_extra" "$1"
    wait_for "$2" > /dev/null
    sleep 1
}

tour_approvals() {
    local t="$1"
    theme "$t"
    instance "$approvals_script" APPR
    signed_in

    approval_route approvals/request/call-approve-1 approvals.request.pending
    capture approvals.request pending "$t"

    approval_route approvals/request/call-approve-path approvals.request.widening
    capture approvals.request pending_widening "$t"
    tap approvals.request.allow_once
    wait_for approvals.request.confirm > /dev/null
    capture approvals.request confirm_allow "$t"
    tap approvals.request.confirm
    wait_for approvals.request.decided > /dev/null
    capture approvals.request decided "$t"

    approval_route approvals/request/call-elsewhere approvals.request.pending
    tap approvals.request.deny
    wait_for approvals.request.decided_elsewhere > /dev/null
    capture approvals.request decided_elsewhere "$t"

    approval_route approvals/request/call-expired approvals.request.timed_out
    capture approvals.request timed_out "$t"

    approval_route approvals/request/call-missing approvals.request.not_found
    capture approvals.request not_found "$t"

    "$adb" shell settings put system font_scale 2.0
    approval_route approvals/request/call-approve-net approvals.request.widening
    capture approvals.request large_text "$t"
    "$adb" shell settings put system font_scale "${font_scale:-1.0}"

    approval_route approvals approvals.recent.waiting
    capture approvals.recent list "$t"

    # approvals.recent.stale is drawn by ApprovalsGalleryTest: with the
    # instance stopped under a refresh the banner did not appear within 180
    # seconds on the pinned emulator.

    instance "$approvals_empty_script" APPR-EMPTY
    signed_in
    tap shell.tab.approvals
    wait_for approvals.recent.empty > /dev/null
    capture approvals.recent empty "$t"

    if [ "$t" = dark ]; then approvals_gallery; fi
}

# approvals_gallery: ApprovalsGalleryTest's captures (both themes), pulled into OUT.
approvals_gallery() {
    local name screen state theme
    [ -f "$approvals_test_apk" ] || mobile_fail "no test APK at $approvals_test_apk: gradlew assembleDebugAndroidTest builds it"
    "$adb" install -r -t "$approvals_test_apk" > /dev/null
    "$adb" shell am instrument -w -e class io.systemprompt.mobile.ApprovalsGalleryTest -e approvalsGallery approvals-gallery \
        "$app_id.test/androidx.test.runner.AndroidJUnitRunner" > "$work/approvals-gallery.txt"
    grep -q '^OK ' "$work/approvals-gallery.txt" || { cat "$work/approvals-gallery.txt" >&2; mobile_fail "the approvals gallery failed"; }
    rm -rf "$work/approvals-gallery"
    "$adb" pull "/sdcard/Android/data/$app_id/files/approvals-gallery" "$work/" > /dev/null
    for name in "$work"/approvals-gallery/*.png; do
        cp "$name" "$out/"
        name="$(basename "$name")"
        screen="${name%%--*}"
        state="${name#*--}"
        state="${state%%--*}"
        theme="${name##*--}"
        theme="${theme%.png}"
        printf '{"screen": "%s", "state": "%s", "theme": "%s", "file": "%s", "commit": "%s", "drawn_from": "snapshot"}\n' \
            "$screen" "$state" "$theme" "$name" "$commit" >> "$work/captured.jsonl"
        echo "mobile: $out/$name"
    done
}

manifest_approvals() {
python3 - "$work/manifest.d/approvals.json" << 'PY'
import json
import sys

notes = [
    {"screen": "approvals.request", "state": "refused_by_policy",
     "note": "drawn from a snapshot (drawn_from: snapshot): the scripted instance at the pinned core cannot refuse a "
             "decision. The instance re-checks policy at decision time from core 4bca69dbc8 and answers 403 with the "
             "generic forbidden error_key, which the screen reads as refused by policy"},
    {"screen": "approvals.request", "state": "deciding",
     "note": "drawn from a snapshot: the scripted instance answers a decision before the window can be read"},
    {"screen": "approvals.request", "state": "decision_offline",
     "note": "drawn from a snapshot: a decision whose request could not reach the instance"},
    {"screen": "approvals.request", "state": "error",
     "note": "drawn from a snapshot: a call whose read failed with nothing known about it"},
    {"screen": "approvals.request", "state": "loading",
     "note": "drawn from a snapshot: the scripted instance answers before the window can be read"},
    {"screen": "approvals.request", "state": "stale",
     "note": "drawn from a snapshot: the scripted instance cannot fail a read on cue"},
    {"screen": "approvals.recent", "state": "loading",
     "note": "drawn from a snapshot: the scripted instance answers before the window can be read"},
    {"screen": "approvals.recent", "state": "error",
     "note": "drawn from a snapshot: a first load that failed, so nothing is known"},
    {"screen": "approvals.recent", "state": "stale",
     "note": "drawn from a snapshot: with the instance stopped under a refresh the banner did not appear within "
             "180 seconds on the pinned emulator. The phase carries only the time of the last good refresh, not why "
             "the next failed, so an offline device and a failing instance read the same"},
]
json.dump({"unreached": [], "notes": notes}, open(sys.argv[1], "w", encoding="utf-8"), indent=2)
PY
}
