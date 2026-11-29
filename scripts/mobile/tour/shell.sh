# shellcheck shell=bash
# The sign_in.* and shell.* part of the screenshot tour, sourced by
# ../android-screenshots.sh, whose helpers (launch, fresh, capture, wait_for,
# tap, instance, signed_in, ...) it calls. tour_shell THEME captures every
# state it can reach in one theme; manifest_shell writes what it could not
# reach, and its notes, to $work/manifest.d/shell.json.
# shellcheck disable=SC2154 # Why: adb, app_id, origin, work and the rest are the sourcing script's.
requires_runs_script="$MOBILE_ROOT/shared/scripts/requires-runs.json"
delayed_script="$MOBILE_ROOT/shared/scripts/delayed-sync.json"
refused_script="$MOBILE_ROOT/shared/scripts/refused-credential.json"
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

tour_shell() {
    local t="$1"
    theme "$t"
    instance "$default_script" PAIR-TOUR

    fresh
    launch
    wait_for sign_in.instance > /dev/null
    capture sign_in.instance empty "$t"

    fresh
    launch debug.locked_instance "$origin"
    wait_for sign_in.instance.locked > /dev/null
    capture sign_in.instance managed_lock "$t"

    fresh
    launch debug.instance demo.systemprompt.io
    wait_for sign_in.instance.error > /dev/null
    capture sign_in.instance invalid_address "$t"

    fresh
    launch debug.instance http://127.0.0.1:9
    wait_for sign_in.instance.error > /dev/null
    capture sign_in.instance unreachable "$t"

    fresh
    launch debug.instance "$foreign_http"
    wait_for sign_in.instance.error > /dev/null
    capture sign_in.instance cleartext_refused "$t"

    fresh
    launch debug.instance "https://127.0.0.1:$tls_port"
    wait_for sign_in.instance.error > /dev/null
    sleep 3
    capture sign_in.instance certificate_refused "$t"

    fresh
    launch debug.instance "$origin" debug.app_version 0.0.1
    wait_for sign_in.instance.below_minimum_version > /dev/null
    capture sign_in.instance below_minimum_version "$t"

    fresh
    launch debug.instance "$origin"
    wait_for sign_in.options > /dev/null
    capture sign_in.options options "$t"

    fresh
    camera revoked
    launch debug.instance "$origin" debug.path pairing
    wait_for sign_in.pairing.camera_rationale > /dev/null
    capture sign_in.pairing camera_rationale "$t"
    tap sign_in.pairing.allow_camera
    sleep 2
    deny="$(node centre com.android.permissioncontroller:id/permission_deny_button || node centre com.android.permissioncontroller:id/permission_deny_and_dont_ask_again_button || true)"
    [ -n "$deny" ] || mobile_fail "the camera permission dialog did not appear"
    # shellcheck disable=SC2086
    "$adb" shell input tap $deny
    wait_for sign_in.pairing.camera_denied > /dev/null
    capture sign_in.pairing camera_denied "$t"
    tap sign_in.pairing.type_instead
    wait_for sign_in.pairing.code > /dev/null
    capture sign_in.pairing typing "$t"

    fresh
    camera granted
    launch debug.instance "$origin" debug.path pairing
    wait_for sign_in.pairing.scanner > /dev/null
    # Why: the camera takes a few seconds to deliver its first frame.
    sleep 8
    capture sign_in.pairing scanning "$t"

    fresh
    launch debug.instance "$origin" debug.pairing_code PAIR-WRONG
    wait_for sign_in.pairing.error > /dev/null
    capture sign_in.pairing wrong_code "$t"

    fresh
    launch debug.instance "$origin" debug.pairing_code PAIR-EXPIRED
    wait_for sign_in.pairing.error > /dev/null
    capture sign_in.pairing expired "$t"

    fresh
    launch debug.instance "$origin" debug.pairing_code PAIR-LIMITED
    wait_for sign_in.pairing.error > /dev/null
    capture sign_in.pairing rate_limited "$t"

    fresh
    next_code
    launch debug.instance "$origin" debug.pairing_code "$CODE"
    wait_for sign_in.key_trust.prompt > /dev/null
    capture sign_in.key_trust prompt "$t"

    tap sign_in.key_trust.trust
    wait_for shell.home.approvals > /dev/null
    capture shell.home populated "$t"

    tap shell.home.row.disabled.documents
    wait_for shell.feature_disabled > /dev/null
    capture shell.feature_disabled disabled "$t"

    "$adb" shell settings put system font_scale 2.0
    launch
    wait_for shell.home > /dev/null
    sleep 2
    capture shell.home large_text "$t"
    "$adb" shell settings put system font_scale "${font_scale:-1.0}"

    # The restore between launch and home: captured when the window is read
    # while it is up; the instrumented restore test asserts no sign-in screen
    # is drawn during it.
    "$adb" shell am force-stop "$app_id"
    "$adb" shell am start -n "$app_id/io.systemprompt.mobile.MainActivity" > /dev/null
    if (wait_seconds=3 wait_for sign_in.restoring) > /dev/null 2>&1; then
        capture sign_in.restore restoring "$t"
        restoring_seen=1
    fi
    wait_for shell.home > /dev/null

    tap shell.home.sign_out
    wait_for sign_in.options.signed_out > /dev/null
    capture sign_in.options signed_out "$t"

    signed_in
    pin AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=
    launch
    wait_for sign_in.key_trust.changed_key > /dev/null
    capture sign_in.key_trust changed_key "$t"

    pin not-a-key
    launch
    wait_for sign_in.sync.error > /dev/null
    capture sign_in.sync error "$t"

    # The pinned-key directory replaced by a file: the trusted key cannot be written.
    fresh
    next_code
    launch debug.instance "$origin" debug.pairing_code "$CODE"
    wait_for sign_in.key_trust.prompt > /dev/null
    "$adb" shell "run-as $app_id sh -c 'rm -rf files/key-pins; echo > files/key-pins'"
    tap sign_in.key_trust.trust
    wait_for sign_in.sync.error > /dev/null
    capture sign_in.sync pin_unwritable "$t"

    if [ -n "${MOBILE_CHAT_APK:-}" ]; then
        instance "$requires_runs_script" REFUSE-TOUR
        "$adb" install -r "$MOBILE_CHAT_APK" > /dev/null
        signed_in_raw
        wait_for sign_in.sync.build_refused > /dev/null
        capture sign_in.sync build_refused "$t"
        "$adb" install -r "$apk" > /dev/null
    fi

    # The instance holds its manifest back (delayed-sync.json): the sync is seen.
    instance "$delayed_script" SLOW-TOUR
    signed_in_raw
    wait_for sign_in.sync.syncing > /dev/null
    capture sign_in.sync syncing "$t"
    syncing_seen=1
    wait_for shell.home > /dev/null

    # The instance refuses every session mint after the sign-in's own
    # (refused-credential.json): the restore at the next launch is refused.
    instance "$refused_script" REFUSED-TOUR
    signed_in
    launch
    wait_for sign_in.options.refused_credential > /dev/null
    capture sign_in.options refused_credential "$t"

    instance "$empty_script" EMPTY-TOUR
    signed_in
    wait_for shell.home.empty > /dev/null
    capture shell.home empty "$t"

    if [ "$t" = light ]; then
        # A tall display cutout (an overlay of the platform): the content stays below it.
        "$adb" shell cmd overlay enable com.android.internal.display.cutout.emulation.tall
        sleep 3
        launch
        wait_for shell.home > /dev/null
        capture shell.home cutout "$t"
        fresh
        launch
        wait_for sign_in.instance > /dev/null
        capture sign_in.instance cutout "$t"
        "$adb" shell cmd overlay disable com.android.internal.display.cutout.emulation.tall
        sleep 3
    fi
}

manifest_shell() {
python3 - "$work/manifest.d/shell.json" "${syncing_seen:-}" "${restoring_seen:-}" "${MOBILE_CHAT_APK:-}" << 'PY'
import json
import sys

target, syncing, restoring, chat_apk = sys.argv[1:]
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
if not restoring:
    unreached.append({"screen": "sign_in.restore", "state": "restoring",
                      "why": "the restore finished before the window could be read; the instrumented restore test "
                             "asserts no sign-in screen is drawn between launch and home"})
if not chat_apk:
    unreached.append({"screen": "sign_in.sync", "state": "build_refused",
                      "why": "no chat-only build was given (MOBILE_CHAT_APK)"})
if not syncing:
    unreached.append({"screen": "sign_in.sync", "state": "syncing",
                      "why": "the scripted instance syncs before the window can be read"})
json.dump({"unreached": unreached, "notes": notes}, open(target, "w", encoding="utf-8"), indent=2)
PY

}
