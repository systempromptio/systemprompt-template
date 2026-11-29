#!/usr/bin/env bash
# The screenshot tour of the Android app: every sign_in.* and shell.* state of
# extensions/mobile/shared/screens.yaml, in the light and the dark theme.
#   android-screenshots.sh OUT
# Each capture is OUT/<screen id>--<state>--<light|dark>.png, and
# OUT/manifest.json lists {screen, state, theme, file, commit}. A state the
# tour cannot put the app in is listed in the manifest's "unreached" with why.
# The installed debug build is driven with its debug-only launch arguments
# (app/src/debug: debug.instance, debug.pairing_code, debug.locked_instance,
# debug.app_version, debug.path), with taps on the test tags the screens
# publish as resource ids (read from a uiautomator dump), and with the
# platform: the night mode, the font scale (shell.home.large_text), the camera
# permission (the pairing scanner's rationale, refusal and preview), a display
# cutout overlay, the app's own pinned-key file under run-as (a changed key, an
# unreadable pin, an unwritable pin), a self-signed HTTPS origin (openssl
# s_server on MOBILE_SELF_SIGNED_PORT, a certificate refusal), and a restart of
# the scripted instance, which serves a new manifest key and the phone scripts
# under extensions/mobile/shared/scripts/ (empty-home.json; requires-runs.json
# with MOBILE_CHAT_APK, a chat-only debug build, for a build the instance
# refuses).
# The scripted instance (scripts/mobile/scripted-instance.sh, port
# MOBILE_INSTANCE_PORT) is started by this script, read over adb reverse at
# the device's loopback, and stopped afterwards. MOBILE_APP_ID_SUFFIX names a
# debug build installed under a suffixed id (-Pmobile.applicationIdSuffix).
# The pinned emulator image ships with drawing switched off
# (debug.hwui.drawing_enabled=0) and captures as an empty frame, so the
# property is set for the run; it, the night mode and the font scale are put
# back afterwards. A capture that is still blank fails the run.
# Needs a connected device or emulator, the debug APK (just mobile-android)
# and python3. Run by `just mobile-android-screenshots`.
set -euo pipefail
source "$(dirname "$0")/../../extensions/mobile/shared/env.sh"
[ -n "${ANDROID_HOME:-}" ] || mobile_fail "no Android SDK found: set ANDROID_HOME"
adb="$ANDROID_HOME/platform-tools/adb"
apk="$MOBILE_ROOT/android/app/build/outputs/apk/debug/app-debug.apk"
scripted_instance="$(dirname "$0")/scripted-instance.sh"
out="${1:-}"
[ -n "$out" ] && [ "$#" -eq 1 ] || { echo "usage: android-screenshots.sh OUT" >&2; exit 2; }
app_id="$MOBILE_APP_ID${MOBILE_APP_ID_SUFFIX:-}"
port="$MOBILE_INSTANCE_PORT"
origin="http://127.0.0.1:$port"
repo="$(cd "$MOBILE_ROOT/../.." && pwd)"
commit="$(git -C "$repo" rev-parse --short HEAD)"
[ "$("$adb" get-state 2> /dev/null || true)" = device ] \
    || mobile_fail "no device or emulator is connected, or more than one is (set ANDROID_SERIAL): just mobile-android-emulator starts one"
[ -f "$apk" ] || mobile_fail "no debug APK at $apk: just mobile-android builds it"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
work="$(mktemp -d)"
drawing="$("$adb" shell getprop debug.hwui.drawing_enabled | tr -d '\r')"
# "Night mode: no", "yes" or "auto"; put back as it was.
night="$("$adb" shell cmd uimode night | tr -d '\r' | sed -n 's/^Night mode: //p')"
font_scale="$("$adb" shell settings get system font_scale | tr -d '\r')"
tls_pid=""
cleanup() {
    [ -z "$tls_pid" ] || kill "$tls_pid" 2> /dev/null || true
    "$adb" shell cmd overlay disable com.android.internal.display.cutout.emulation.tall > /dev/null 2>&1 || true
    bash "$scripted_instance" stop > /dev/null 2>&1 || true
    "$adb" shell settings put system font_scale "${font_scale:-1.0}" > /dev/null 2>&1 || true
    "$adb" shell cmd uimode night "${night:-no}" > /dev/null 2>&1 || true
    "$adb" shell setprop debug.hwui.drawing_enabled "${drawing:-\"\"}" 2> /dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT

wait_seconds=60
# node FIELD TAG: the centre ("x y") or the text of the node whose resource id
# is TAG in the current window; exit 1 when the window has no such node.
node() {
    "$adb" exec-out uiautomator dump /dev/tty > "$work/window.xml" 2> /dev/null || true
    python3 - "$work/window.xml" "$1" "$2" << 'PY'
import re
import sys
import xml.etree.ElementTree as ET

path, field, tag = sys.argv[1:]
raw = open(path, encoding="utf-8", errors="replace").read()
start, end = raw.find("<hierarchy"), raw.rfind("</hierarchy>")
if start < 0 or end < 0:
    sys.exit(1)
root = ET.fromstring(raw[start:end + len("</hierarchy>")])
for found in root.iter("node"):
    if found.get("resource-id") == tag:
        if field == "text":
            print(found.get("text", ""))
        else:
            left, top, right, bottom = map(int, re.findall(r"-?\d+", found.get("bounds", "")))
            print((left + right) // 2, (top + bottom) // 2)
        sys.exit(0)
sys.exit(1)
PY
}

# wait_for TAG...: until one of the tags is on the screen; prints the one found.
wait_for() {
    local waited=0 tag
    while [ "$waited" -lt "$wait_seconds" ]; do
        for tag in "$@"; do
            if node text "$tag" > /dev/null; then
                echo "$tag"
                return 0
            fi
        done
        sleep 1
        waited=$((waited + 1))
    done
    mobile_fail "none of these appeared on the screen in $wait_seconds seconds: $*"
}

tap() {
    local centre
    centre="$(node centre "$1")" || mobile_fail "the screen has no $1 to tap"
    # shellcheck disable=SC2086
    "$adb" shell input tap $centre
}

hide_keyboard() {
    if "$adb" shell dumpsys input_method | grep -q 'mInputShown=true'; then
        "$adb" shell input keyevent KEYCODE_BACK
        sleep 1
    fi
}

# capture SCREEN STATE THEME: the screen as it is now, and its manifest entry.
capture() {
    local name="$1--$2--$3.png"
    local file="$out/$name"
    hide_keyboard
    "$adb" exec-out screencap -p > "$file"
    python3 - "$file" << 'PY' || mobile_fail "the capture $1 is blank: the device drew nothing"
import struct
import sys
import zlib

data = open(sys.argv[1], "rb").read()
if data[:8] != b"\x89PNG\r\n\x1a\n":
    sys.exit(1)
position, width, height, packed = 8, 0, 0, b""
while position < len(data):
    length, kind = struct.unpack(">I4s", data[position:position + 8])
    body = data[position + 8:position + 8 + length]
    if kind == b"IHDR":
        width, height = struct.unpack(">II", body[:8])
    elif kind == b"IDAT":
        packed += body
    position += 12 + length
pixels = zlib.decompress(packed)
stride = len(pixels) // height if height else 0
rows = {pixels[row * stride:(row + 1) * stride] for row in range(height)}
# Why: an empty frame still has one odd row (the status bar line), so a drawn
# screen is one with many distinct rows, not merely more than one.
sys.exit(0 if width and len(rows) > 8 else 1)
PY
    printf '{"screen": "%s", "state": "%s", "theme": "%s", "file": "%s", "commit": "%s"}\n' \
        "$1" "$2" "$3" "$name" "$commit" >> "$work/captured.jsonl"
    echo "mobile: $file"
}


# launch [EXTRA VALUE]...: a cold start of the app with these debug launch arguments.
launch() {
    local -a extras=()
    while [ "$#" -ge 2 ]; do
        extras+=(--es "$1" "$2")
        shift 2
    done
    "$adb" shell am force-stop "$app_id"
    "$adb" shell am start -W -n "$app_id/io.systemprompt.mobile.MainActivity" ${extras[@]+"${extras[@]}"} > /dev/null
}

# fresh: the app as installed, nothing signed in and no key pinned.
fresh() {
    "$adb" shell am force-stop "$app_id"
    "$adb" shell pm clear "$app_id" > /dev/null
}

codes=0
# next_code: sets CODE to a pairing code the running script has not redeemed
# yet (not in a subshell, so the count is kept).
next_code() {
    codes=$((codes + 1))
    CODE="$(printf '%s-%02d' "$code_prefix" "$codes")"
}

# instance SCRIPT PREFIX: (re)start the scripted instance with a phone script
# whose pairing codes start with PREFIX. A restart also changes its manifest key.
instance() {
    bash "$scripted_instance" stop > /dev/null 2>&1 || true
    MOBILE_PHONE_SCRIPT="$1" MOBILE_INSTANCE_ORIGIN="$origin" bash "$scripted_instance" start > /dev/null
    code_prefix="$2"
    codes=0
    "$adb" reverse "tcp:$port" "tcp:$port" > /dev/null || mobile_fail "adb could not forward port $port to the device"
}

# pin TEXT: replace the app's pinned key for the instance with TEXT.
pin() {
    local file
    file="$("$adb" shell run-as "$app_id" find files/key-pins -name '*.pin' | head -1 | tr -d '\r')"
    [ -n "$file" ] || mobile_fail "the app has pinned no key"
    "$adb" shell am force-stop "$app_id"
    "$adb" shell "run-as $app_id sh -c 'printf %s $1 > $file'"
}

# signed_in: a fresh sign-in by pairing code, the key trusted, home on screen.
signed_in() {
    fresh
    next_code
    launch debug.instance "$origin" debug.pairing_code "$CODE"
    wait_for sign_in.key_trust.prompt > /dev/null
    tap sign_in.key_trust.trust
    wait_for shell.home > /dev/null
}

# signed_in_raw: a fresh sign-in by pairing code with the key trusted, home or not.
signed_in_raw() {
    fresh
    next_code
    launch debug.instance "$origin" debug.pairing_code "$CODE"
    wait_for sign_in.key_trust.prompt > /dev/null
    tap sign_in.key_trust.trust
}

theme() {
    case "$1" in
        light) "$adb" shell cmd uimode night no > /dev/null ;;
        dark) "$adb" shell cmd uimode night yes > /dev/null ;;
    esac
    sleep 1
}

"$adb" install -r "$apk" > /dev/null
"$adb" shell setprop debug.hwui.drawing_enabled 1
default_script="$MOBILE_ROOT/shared/phone-script.json"
requires_runs_script="$MOBILE_ROOT/shared/scripts/requires-runs.json"
delayed_script="$MOBILE_ROOT/shared/scripts/delayed-sync.json"
refused_script="$MOBILE_ROOT/shared/scripts/refused-credential.json"
# The self-signed HTTPS origin a certificate refusal is shown against.
tls_port="${MOBILE_SELF_SIGNED_PORT:-8766}"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=127.0.0.1" \
    -keyout "$work/key.pem" -out "$work/cert.pem" > /dev/null 2>&1 || mobile_fail "openssl could not make a certificate"
openssl s_server -accept "127.0.0.1:$tls_port" -cert "$work/cert.pem" -key "$work/key.pem" -www \
    > "$work/s_server.log" 2>&1 < /dev/null &
tls_pid=$!
"$adb" reverse "tcp:$tls_port" "tcp:$tls_port" > /dev/null || mobile_fail "adb could not forward port $tls_port"
restoring_seen=""
empty_script="$MOBILE_ROOT/shared/scripts/empty-home.json"
syncing_seen=""

# camera granted|revoked: the app's camera permission for the pairing scanner.
camera() {
    case "$1" in
        granted) "$adb" shell pm grant "$app_id" android.permission.CAMERA ;;
        revoked)
            "$adb" shell pm revoke "$app_id" android.permission.CAMERA 2> /dev/null || true
            "$adb" shell pm clear-permission-flags "$app_id" android.permission.CAMERA user-set user-fixed 2> /dev/null || true
            ;;
    esac
}

# an address the device refuses before connecting (outside the debug build's allow list)
foreign_http="http://demo.systemprompt.io"

# Each feature's part of the tour is a file of its own under tour/ (shell.sh,
# runs.sh, ...) defining tour_<name> THEME; MOBILE_TOUR names the parts to run
# (space-separated, default every file). A part that cannot reach a state
# appends {"screen", "state", "why"} lines to $work/unreached.jsonl, and notes
# to $work/notes.jsonl; both are merged into the manifest.
tour_dir="$(dirname "$0")/tour"
for part in "$tour_dir"/*.sh; do
    # shellcheck source=/dev/null
    source "$part"
done
parts="${MOBILE_TOUR:-$(cd "$tour_dir" && ls -- *.sh | sed 's/\.sh$//' | tr '\n' ' ')}"
tour() {
    local t="$1" part
    for part in $parts; do
        theme "$t"
        "tour_$part" "$t"
    done
}
: > "$work/unreached.jsonl"
: > "$work/notes.jsonl"

tour light
tour dark

python3 - "$work/captured.jsonl" "$out/manifest.json" "$commit" "${syncing_seen:-}" "${restoring_seen:-}" "${MOBILE_CHAT_APK:-}" "$work/unreached.jsonl" "$work/notes.jsonl" "$parts" << 'PY'
import json
import sys

source, target, commit, syncing, restoring, chat_apk, more_unreached, more_notes, parts = sys.argv[1:]
shell = "shell" in parts.split()
captures = [json.loads(line) for line in open(source, encoding="utf-8")]
unreached = [
    {"screen": "shell.home", "state": "second_brand",
     "why": "the scripted instance can serve an appearance now, but the app does not apply an instance's "
            "brand yet: the design module has one token set"},
]
notes = [
    {"screen": "sign_in.instance", "state": "certificate_refused",
     "note": "the self-signed origin's certificate is refused (the TLS server logs 'unknown ca'), but the sign-in "
             "reports SignInFault.Unreachable rather than CertificateRefused, so the screen shows the unreachable "
             "message: a core defect, reported"},
    {"screen": "sign_in.instance", "state": "found",
     "note": "the library goes from discovery straight to the options step, so the instance card is drawn "
             "by sign_in.options.options"},
    {"screen": "sign_in.pairing", "state": "scanning",
     "note": "the camera preview reading the code; camera_rationale, camera_denied and typing are the "
             "scanner's other states, which screens.yaml does not list"},
    {"screen": "sign_in.sync", "state": "awaiting_key_trust",
     "note": "not distinct: SyncStop.AwaitingKeyTrust comes with KeyTrust.Prompt, drawn as sign_in.key_trust.prompt"},
    {"screen": "sign_in.instance", "state": "keyboard_open",
     "note": "the test image draws no keyboard; InsetsTest gives the window an IME inset and asserts the "
             "address field and its button stay above it"},
]
if not shell:
    unreached, notes = [], []
unreached += [json.loads(line) for line in open(more_unreached, encoding="utf-8") if line.strip()]
notes += [json.loads(line) for line in open(more_notes, encoding="utf-8") if line.strip()]
if shell and not restoring:
    unreached.append({"screen": "sign_in.restore", "state": "restoring",
                      "why": "the restore finished before the window could be read; the instrumented restore test "
                             "asserts no sign-in screen is drawn between launch and home"})
if shell and not chat_apk:
    unreached.append({"screen": "sign_in.sync", "state": "build_refused",
                      "why": "no chat-only build was given (MOBILE_CHAT_APK)"})
if shell and not syncing:
    unreached.append({"screen": "sign_in.sync", "state": "syncing",
                      "why": "the scripted instance syncs before the window can be read"})
json.dump({"commit": commit, "captures": captures, "unreached": unreached, "notes": notes}, open(target, "w", encoding="utf-8"), indent=2)
PY
echo "mobile: $(wc -l < "$work/captured.jsonl" | tr -d ' ') captures into $out (manifest.json)"
