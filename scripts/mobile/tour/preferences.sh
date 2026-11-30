# shellcheck shell=bash
# The preferences part of the screenshot tour (preferences.settings), sourced
# by ../android-screenshots.sh, whose helpers it calls. The scripted instance
# serves shared/scripts/preferences-flow.json (an instance that names its
# documentation and a contact and suggests the dark theme). The settings open
# the way a notification opens a screen, a cold start with the route extra.
# The states the instance cannot hold still (a setting this device could not
# keep, a sign-out in flight) are drawn by the instrumented
# PreferencesGalleryTest from the snapshot the library reports, captured on
# the device and pulled here; it needs the test APK (assembleDebugAndroidTest).
# shellcheck disable=SC2154 # Why: adb, app_id, out, work and the rest are the sourcing script's.
preferences_script="$MOBILE_ROOT/shared/scripts/preferences-flow.json"
preferences_test_apk="$MOBILE_ROOT/android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk"
preferences_route_extra="io.systemprompt.mobile.extra.ROUTE"

# preferences_open: a cold start that opens the settings and waits for them.
preferences_open() {
    launch "$preferences_route_extra" preferences
    wait_for preferences.settings.content > /dev/null
    sleep 1
}

tour_preferences() {
    local t="$1"
    theme "$t"
    instance "$preferences_script" PREF
    signed_in

    preferences_open
    capture preferences.settings overview "$t"

    tap preferences.settings.sign_out
    wait_for preferences.settings.confirm_sign_out > /dev/null
    reveal preferences.settings.sign_out.cancel
    capture preferences.settings confirm_sign_out "$t"
    tap preferences.settings.sign_out.cancel

    "$adb" shell settings put system font_scale 2.0
    preferences_open
    capture preferences.settings large_text "$t"
    "$adb" shell settings put system font_scale "${font_scale:-1.0}"

    if [ "$t" = dark ]; then preferences_gallery; fi
}

# preferences_gallery: PreferencesGalleryTest's captures (both themes), pulled into OUT.
preferences_gallery() {
    local name screen state theme
    [ -f "$preferences_test_apk" ] || mobile_fail "no test APK at $preferences_test_apk: gradlew assembleDebugAndroidTest builds it"
    "$adb" install -r -t "$preferences_test_apk" > /dev/null
    "$adb" shell am instrument -w -e class io.systemprompt.mobile.PreferencesGalleryTest -e preferencesGallery preferences-gallery \
        "$app_id.test/androidx.test.runner.AndroidJUnitRunner" > "$work/preferences-gallery.txt"
    grep -q '^OK ' "$work/preferences-gallery.txt" || { cat "$work/preferences-gallery.txt" >&2; mobile_fail "the preferences gallery failed"; }
    rm -rf "$work/preferences-gallery"
    "$adb" pull "/sdcard/Android/data/$app_id/files/preferences-gallery" "$work/" > /dev/null
    for name in "$work"/preferences-gallery/*.png; do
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

manifest_preferences() {
python3 - "$work/manifest.d/preferences.json" << 'PY'
import json
import sys

notes = [
    {"screen": "preferences.settings", "state": "save_failed",
     "note": "drawn from a snapshot in both themes: the device's settings store does not fail on cue"},
    {"screen": "preferences.settings", "state": "signing_out",
     "note": "drawn from a snapshot in both themes: the scripted instance signs out before the window can be read"},
]
json.dump({"unreached": [], "notes": notes}, open(sys.argv[1], "w", encoding="utf-8"), indent=2)
PY
}
