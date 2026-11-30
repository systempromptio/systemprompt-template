# shellcheck shell=bash
# The inbox part of the screenshot tour (inbox.feed and inbox.notification),
# sourced by ../android-screenshots.sh, whose helpers it calls. The scripted
# instance serves shared/scripts/inbox-flow.json (an approval waiting, a
# finished run folded from three events, a mention on a document of a feature
# the instance disabled, a weekly summary held for quiet hours, an escalated run
# already read) and inbox-empty.json (nothing in the feed). The permission to
# post notifications is driven on the device (revoked, the system prompt
# refused, then granted); this build has no push provider, so with the
# permission granted the feed says so. A notification is opened the way a push
# opens it: a cold start with the route of its id, which the library resolves.
# No real push is delivered. The states the instance cannot put the app in (a
# read in flight, a failed or stale read, older pages, a refused mark as read,
# every state of a registered token, a notification being resolved or whose
# read failed) are drawn by the instrumented InboxGalleryTest from the snapshot
# the library reports, captured on the device and pulled here; it needs the test
# APK (assembleDebugAndroidTest).
# shellcheck disable=SC2154 # Why: adb, app_id, out, work and the rest are the sourcing script's.
inbox_script="$MOBILE_ROOT/shared/scripts/inbox-flow.json"
inbox_empty_script="$MOBILE_ROOT/shared/scripts/inbox-empty.json"
inbox_test_apk="$MOBILE_ROOT/android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk"
inbox_route_extra="io.systemprompt.mobile.extra.ROUTE"
inbox_approval="1e0c7a52-0001-4a00-8000-000000000001"
inbox_run="1e0c7a52-0001-4a00-8000-000000000002"
inbox_document="1e0c7a52-0001-4a00-8000-000000000003"
inbox_missing="1e0c7a52-0001-4a00-8000-0000000000ff"
inbox_offline_reached=""

# inbox_permission granted|revoked: the app's permission to post notifications
# (revoking it stops the app; the next launch restores the session).
inbox_permission() {
    case "$1" in
        granted) "$adb" shell pm grant "$app_id" android.permission.POST_NOTIFICATIONS ;;
        revoked)
            "$adb" shell pm revoke "$app_id" android.permission.POST_NOTIFICATIONS 2> /dev/null || true
            "$adb" shell pm clear-permission-flags "$app_id" android.permission.POST_NOTIFICATIONS user-set user-fixed 2> /dev/null || true
            ;;
    esac
}

# inbox_feed: a cold start that restores the session, then the inbox tab.
inbox_feed() {
    launch
    wait_for shell.home > /dev/null
    tap shell.tab.inbox
    wait_for inbox.feed.content > /dev/null
    sleep 1
}

# inbox_route ROUTE TAG: a cold start that opens ROUTE (as a push would), then waits for TAG.
inbox_route() {
    launch "$inbox_route_extra" "$1"
    wait_for "$2" > /dev/null
    sleep 1
}

# inbox_open ID TAG: from the feed, open the notification ID's row and wait for TAG.
inbox_open() {
    inbox_feed
    tap "inbox.feed.row.$1"
    wait_for "$2" > /dev/null
    sleep 1
}

tour_inbox() {
    local t="$1" deny
    theme "$t"
    instance "$inbox_script" INBX
    signed_in

    inbox_permission revoked
    inbox_feed
    wait_for inbox.push.ask > /dev/null
    capture inbox.feed list "$t"
    tap inbox.push.allow
    sleep 2
    capture inbox.feed push_prompt "$t"
    deny="$(node centre com.android.permissioncontroller:id/permission_deny_button || node centre com.android.permissioncontroller:id/permission_deny_and_dont_ask_again_button || true)"
    [ -n "$deny" ] || mobile_fail "the notification permission dialog did not appear"
    # shellcheck disable=SC2086
    "$adb" shell input tap $deny
    wait_for inbox.push.denied > /dev/null
    capture inbox.feed push_denied "$t"

    inbox_permission granted
    inbox_feed
    wait_for inbox.push.unavailable > /dev/null
    capture inbox.feed push_unavailable "$t"

    "$adb" shell settings put system font_scale 2.0
    inbox_feed
    capture inbox.feed large_text "$t"
    "$adb" shell settings put system font_scale "${font_scale:-1.0}"

    # Each row opens the screen the library says it leads to, through the routes.
    inbox_open "$inbox_approval" approvals.request.pending
    inbox_open "$inbox_run" runs.events
    inbox_open "$inbox_document" inbox.notification.unavailable
    capture inbox.notification unavailable "$t"

    # A push carries only the notification's id: a cold start with its route.
    inbox_route "inbox/notification/$inbox_missing" inbox.notification.unknown
    capture inbox.notification unknown "$t"
    inbox_route "inbox/notification/$inbox_approval" approvals.request.pending

    inbox_feed
    tap inbox.feed.mark_all_read
    wait_for inbox.feed.all_read > /dev/null
    capture inbox.feed all_read "$t"

    # The instance goes away under a refresh: the feed stays, stale, with when and why.
    bash "$scripted_instance" stop > /dev/null 2>&1 || true
    tap inbox.refresh
    if (wait_seconds=90 wait_for inbox.feed.stale) > /dev/null 2>&1; then
        sleep 1
        capture inbox.feed offline "$t"
        inbox_offline_reached="${inbox_offline_reached}$t "
    fi

    instance "$inbox_empty_script" INBX-EMPTY
    signed_in
    tap shell.tab.inbox
    wait_for inbox.feed.empty > /dev/null
    sleep 1
    capture inbox.feed empty "$t"

    if [ "$t" = dark ]; then inbox_gallery; fi
}

# inbox_gallery: InboxGalleryTest's captures (both themes), pulled into OUT.
inbox_gallery() {
    local name screen state theme
    [ -f "$inbox_test_apk" ] || mobile_fail "no test APK at $inbox_test_apk: gradlew assembleDebugAndroidTest builds it"
    "$adb" install -r -t "$inbox_test_apk" > /dev/null
    "$adb" shell am instrument -w -e class io.systemprompt.mobile.InboxGalleryTest -e inboxGallery inbox-gallery \
        "$app_id.test/androidx.test.runner.AndroidJUnitRunner" > "$work/inbox-gallery.txt"
    grep -q '^OK ' "$work/inbox-gallery.txt" || { cat "$work/inbox-gallery.txt" >&2; mobile_fail "the inbox gallery failed"; }
    rm -rf "$work/inbox-gallery"
    "$adb" pull "/sdcard/Android/data/$app_id/files/inbox-gallery" "$work/" > /dev/null
    for name in "$work"/inbox-gallery/*.png; do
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

manifest_inbox() {
python3 - "$work/manifest.d/inbox.json" "$inbox_offline_reached" << 'PY'
import json
import sys

target, offline = sys.argv[1], sys.argv[2].split()
snapshot = "drawn from a snapshot (InboxGalleryTest): "
notes = [
    {"screen": "inbox.feed", "state": "loading", "note": snapshot + "the scripted instance answers before the window can be read"},
    {"screen": "inbox.feed", "state": "error", "note": snapshot + "a first load that failed (status 502) with nothing known"},
    {"screen": "inbox.feed", "state": "stale", "note": snapshot + "a refresh the instance answered with 502; offline is the "
                                                       "same phase reached by stopping the instance under a refresh"},
    {"screen": "inbox.feed", "state": "next_page", "note": snapshot + "the scripted instance serves the whole feed as one page"},
    {"screen": "inbox.feed", "state": "action_failed", "note": snapshot + "the scripted instance cannot refuse a mark as read"},
    {"screen": "inbox.feed", "state": "push_registering", "note": snapshot + "the instance answers a registration at once"},
    {"screen": "inbox.feed", "state": "push_registered",
     "note": snapshot + "this build has no push provider to obtain a token from; InboxFlowTest registers a scripted "
                        "token through the library against the scripted instance and asserts this state, then revokes it"},
    {"screen": "inbox.feed", "state": "push_revoked", "note": snapshot + "reached for real by InboxFlowTest after a revoke"},
    {"screen": "inbox.feed", "state": "push_failed", "note": snapshot + "the scripted instance cannot refuse a registration"},
    {"screen": "inbox.feed", "state": "push_refused", "note": snapshot + "reached for real by InboxFlowTest with a blank token, "
                                                              "which the library refuses as InvalidPushToken"},
    {"screen": "inbox.notification", "state": "resolving", "note": snapshot + "a held notification resolves before the window can be read"},
    {"screen": "inbox.notification", "state": "failed", "note": snapshot + "a notification whose feed read failed"},
    {"screen": "inbox.feed", "state": "push_prompt", "note": "the system dialog over the feed, after Allow notifications"},
]
unreached = [
    {"screen": "inbox.feed", "state": "offline", "theme": theme,
     "why": "the stopped instance did not turn the feed stale within 90 seconds"}
    for theme in ("light", "dark") if theme not in offline
]
json.dump({"unreached": unreached, "notes": notes}, open(target, "w", encoding="utf-8"), indent=2)
PY
}
