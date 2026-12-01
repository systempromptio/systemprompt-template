#!/usr/bin/env bash
# The screenshot tour of the Android app: every state of
# extensions/mobile/shared/screens.yaml the tour parts under tour/*.json can
# reach, in the light and the dark theme, captured from the installed app and
# checked on the device's accessibility tree.
#   android-screenshots.sh OUT
# Each capture is OUT/<screen id>--<state>--<light|dark>.png, and
# OUT/manifest.json lists the captures, the states no part can reach (with
# why) and any failed expectation (its window dump is kept beside it).
# The app is Rune drawn in a thin Kotlin host, so the tour knows no toolkit:
# it starts the installed app by its package name (the launcher activity the
# package manager resolves), finds every control and fact by its accessible
# label in a uiautomator dump, and navigates through the destinations of the
# phone shell's registry (extensions/ui/crates/ui-phone/src/destinations.tsv).
# The driver switches the system animations off for the run and waits 6 s
# after every action: the emulator draws a frame in 1.5 to 3 s.
# tour/drive.py is the driver; its header gives the part format. Signing in uses the debug build's launch arguments (debug.instance,
# debug.pairing_code, debug.trust_first_key).
# The scripted instance (scripts/mobile/scripted-instance.sh, port
# MOBILE_INSTANCE_PORT) serves each part's phone script, read over adb reverse
# at the device's loopback, and is stopped afterwards. MOBILE_APP_ID_SUFFIX
# names a debug build installed under a suffixed id; MOBILE_APK another APK;
# MOBILE_TOURS the parts to run (space separated, all by default).
# The pinned emulator image ships with drawing switched off
# (debug.hwui.drawing_enabled=0) and captures as an empty frame, so the
# property is set for the run; it, the night mode and the font scale are put
# back afterwards. A blank capture fails its state.
# Needs a connected device or emulator, the debug APK and python3; runs from
# macOS and Linux shells. Run by `just mobile-android-screenshots`.
set -euo pipefail
source "$(dirname "$0")/../../extensions/mobile/shared/env.sh"
[ -n "${ANDROID_HOME:-}" ] || mobile_fail "no Android SDK found: set ANDROID_HOME"
adb="$ANDROID_HOME/platform-tools/adb"
apk="${MOBILE_APK:-$MOBILE_ROOT/android/app/build/outputs/apk/debug/app-debug.apk}"
scripted_instance="$(dirname "$0")/scripted-instance.sh"
driver="$(dirname "$0")/tour/drive.py"
out="${1:-}"
[ -n "$out" ] && [ "$#" -eq 1 ] || { echo "usage: android-screenshots.sh OUT" >&2; exit 2; }
app_id="$MOBILE_APP_ID${MOBILE_APP_ID_SUFFIX:-}"
origin="http://127.0.0.1:$MOBILE_INSTANCE_PORT"
repo="$(cd "$MOBILE_ROOT/../.." && pwd)"
commit="$(git -C "$repo" rev-parse --short HEAD)"
[ "$("$adb" get-state 2> /dev/null || true)" = device ] \
    || mobile_fail "no device or emulator is connected, or more than one is (set ANDROID_SERIAL): just mobile-android-emulator starts one"
[ -f "$apk" ] || mobile_fail "no debug APK at $apk: just mobile-android builds it"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
drawing="$("$adb" shell getprop debug.hwui.drawing_enabled | tr -d '\r')"
# "Night mode: no", "yes" or "auto"; put back as it was.
night="$("$adb" shell cmd uimode night | tr -d '\r' | sed -n 's/^Night mode: //p')"
font_scale="$("$adb" shell settings get system font_scale | tr -d '\r')"
cleanup() {
    bash "$scripted_instance" stop > /dev/null 2>&1 || true
    "$adb" shell settings put system font_scale "${font_scale:-1.0}" > /dev/null 2>&1 || true
    "$adb" shell cmd uimode night "${night:-no}" > /dev/null 2>&1 || true
    "$adb" shell setprop debug.hwui.drawing_enabled "${drawing:-\"\"}" 2> /dev/null || true
}
trap cleanup EXIT

"$adb" install -r "$apk" > /dev/null
"$adb" shell setprop debug.hwui.drawing_enabled 1
parts="$(printf '%s' "${MOBILE_TOURS:-signin shell approvals chat runs schedules inbox documents preferences}" | tr ' ' ',')"
python3 "$driver" --adb "$adb" --app-id "$app_id" --origin "$origin" --out "$out" \
    --commit "$commit" --parts "$parts"
