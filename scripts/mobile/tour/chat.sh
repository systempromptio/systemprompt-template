# shellcheck shell=bash
# The chat part of the screenshot tour (chat.agents, chat.conversation and
# chat.composer), sourced by ../android-screenshots.sh, whose helpers it calls.
# The scripted instance serves shared/scripts/chat-flow.json: two agents, a
# running session whose stream stays open mid reply with one tool done and
# one running, a finished one whose first connection drops mid reply, one
# holding a call for approval, one whose stream cannot be resumed, and 26
# past sessions for a second page of history.
# A conversation is opened the way a notification opens it: a cold start with
# the route extra. The composer is captured with the keyboard open, at the
# default and the largest text size. The states the instance or the tour
# cannot reach (attachments, which need the platform's pickers; dictation,
# which needs a recogniser and a microphone; a send the instance refused,
# since it accepts every send of a conversation it admits; a paused stream; a
# reply held in reconnecting or stopping, a refused stop, an upload part-way; a
# failed or slow open; the agents and the history loading, failed, empty or
# stale) are drawn
# by the instrumented ChatGalleryTest from the snapshot the library reports,
# captured on the device and pulled here; it needs the test APK
# (assembleDebugAndroidTest).
# shellcheck disable=SC2154 # Why: adb, app_id, out, work and the rest are the sourcing script's.
chat_script="$MOBILE_ROOT/shared/scripts/chat-flow.json"
chat_test_apk="$MOBILE_ROOT/android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk"
chat_route_extra="io.systemprompt.mobile.extra.ROUTE"
chat_live="3b0c7d1e-2f4a-4c5b-8d6e-7f8091a2b3c4"
chat_done="9e8d7c6b-5a49-4b3c-8d2e-1f0a9b8c7d6e"
chat_held="4c1d2e3f-5a6b-4c7d-8e9f-0a1b2c3d4e5f"
chat_failing="5d2e3f4a-6b7c-4d8e-9f0a-1b2c3d4e5f60"

chat_unreached_file="$work/chat-unreached.jsonl"
: > "$chat_unreached_file"
chat_unreached() {
    printf '{"screen": "%s", "state": "%s", "why": "%s"}\n' "$1" "$2" "$3" >> "$chat_unreached_file"
}

# chat_route ROUTE TAG: a cold start that opens ROUTE, then waits for TAG.
chat_route() {
    launch "$chat_route_extra" "$1"
    wait_for "$2" > /dev/null
    sleep 2
}

# chat_type TEXT: focus the composer and type TEXT (one word per call keeps
# adb's input text away from spaces); the keyboard stays open.
chat_type() {
    local word first=1
    tap chat.composer.input
    sleep 1
    for word in $1; do
        if [ "$first" = 0 ]; then "$adb" shell input keyevent KEYCODE_SPACE; fi
        "$adb" shell input text "$word"
        first=0
    done
    sleep 1
}

# chat_capture_keyboard SCREEN STATE THEME: a capture that keeps the keyboard
# open (capture closes it first).
chat_capture_keyboard() {
    local saved
    saved="$(declare -f hide_keyboard)"
    hide_keyboard() { :; }
    capture "$@"
    eval "$saved"
}

tour_chat() {
    local t="$1" ime
    # Why: the pinned emulator has a hardware keyboard, so the on-screen one
    # stays hidden; the composer is captured with it shown, and the setting is
    # put back.
    ime="$("$adb" shell settings get secure show_ime_with_hard_keyboard | tr -d '\r')"
    "$adb" shell settings put secure show_ime_with_hard_keyboard 1
    theme "$t"
    instance "$chat_script" CHAT
    signed_in

    tap shell.tab.chat
    wait_for chat.agents.list > /dev/null
    sleep 1
    capture chat.agents list "$t"

    chat_route "chat/conversation/$chat_live" chat.conversation.stream.live
    capture chat.conversation streaming "$t"

    chat_route "chat/conversation/$chat_done" chat.conversation.stream.finished
    capture chat.conversation finished "$t"

    chat_route "chat/conversation/$chat_held" chat.conversation.held.chat-held-edit
    capture chat.conversation held_scripted "$t"
    tap chat.conversation.held.chat-held-edit.open
    wait_for approvals.request.pending > /dev/null
    sleep 1
    capture chat.conversation held_opened "$t"

    chat_route "chat/conversation/$chat_live" chat.conversation.stop
    tap chat.conversation.stop
    wait_for chat.conversation.stopped > /dev/null
    sleep 1
    capture chat.conversation stopped_scripted "$t"

    # Its stream closes with nothing new each time; after the library's eight
    # tries (about 32 s) it ends failed, and Try again follows it again.
    chat_route "chat/conversation/$chat_failing" chat.conversation.stream.reconnecting
    capture chat.conversation reconnecting_scripted "$t"
    wait_seconds=60 wait_for chat.conversation.stream.failed > /dev/null
    sleep 1
    capture chat.conversation stream_failed_scripted "$t"
    tap chat.conversation.retry
    wait_for chat.conversation.stream.connecting chat.conversation.stream.reconnecting > /dev/null
    capture chat.conversation retried "$t"

    tap shell.tab.chat
    tap chat.agents.history
    wait_for chat.history.list > /dev/null
    sleep 1
    capture chat.history list_scripted "$t"
    tap chat.history.more
    sleep 3
    capture chat.history last_page "$t"

    chat_route chat/agent/scripted-agent chat.conversation.empty
    capture chat.conversation empty "$t"
    chat_type "Tidy the docs"
    chat_capture_keyboard chat.composer keyboard "$t"
    hide_keyboard
    tap chat.composer.send
    wait_for chat.conversation.sent.0 > /dev/null
    sleep 1
    capture chat.conversation sent "$t"

    "$adb" shell settings put system font_scale 2.0
    chat_route "chat/conversation/$chat_live" chat.conversation.stream.live
    capture chat.conversation large_text "$t"
    chat_type "Check the links"
    chat_capture_keyboard chat.composer keyboard_large_text "$t"
    hide_keyboard
    "$adb" shell settings put system font_scale "${font_scale:-1.0}"
    if [ "$ime" = null ]; then
        "$adb" shell settings delete secure show_ime_with_hard_keyboard > /dev/null
    else
        "$adb" shell settings put secure show_ime_with_hard_keyboard "$ime"
    fi

    if [ "$t" = dark ]; then chat_gallery; fi
}

# chat_gallery: ChatGalleryTest's captures (both themes), pulled into OUT.
chat_gallery() {
    local name screen state theme
    [ -f "$chat_test_apk" ] || mobile_fail "no test APK at $chat_test_apk: gradlew assembleDebugAndroidTest builds it"
    "$adb" install -r -t "$chat_test_apk" > /dev/null
    "$adb" shell am instrument -w -e class io.systemprompt.mobile.ChatGalleryTest -e chatGallery chat-gallery \
        "$app_id.test/androidx.test.runner.AndroidJUnitRunner" > "$work/chat-gallery.txt"
    grep -q '^OK ' "$work/chat-gallery.txt" || { cat "$work/chat-gallery.txt" >&2; mobile_fail "the chat gallery failed"; }
    rm -rf "$work/chat-gallery"
    "$adb" pull "/sdcard/Android/data/$app_id/files/chat-gallery" "$work/" > /dev/null
    for name in "$work"/chat-gallery/*.png; do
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

manifest_chat() {
    python3 - "$chat_unreached_file" "$work/manifest.d/chat.json" << 'PY'
import json
import sys

unreached = [json.loads(line) for line in open(sys.argv[1], encoding="utf-8") if line.strip()]
notes = [
    {"screen": "chat.composer", "state": "attachments",
     "note": "drawn from a snapshot (drawn_from: snapshot): the platform's camera, photo and file pickers cannot be "
             "driven by the tour. The flow test opens an attachment upload on the scripted instance through the "
             "library instead"},
    {"screen": "chat.composer", "state": "dictating",
     "note": "drawn from a snapshot: the pinned emulator has no speech recogniser and no microphone input"},
    {"screen": "chat.composer", "state": "attachment_refused",
     "note": "drawn from a snapshot, for the same reason as attachments"},
    {"screen": "chat.composer", "state": "send_refused",
     "note": "drawn from a snapshot: chat is admitted only with Remote sessions, and the scripted instance then "
             "starts and steers a session on every request, so it cannot refuse a send"},
    {"screen": "chat.conversation", "state": "paused",
     "note": "drawn from a snapshot: a stream pauses only while the app is in the background, when nothing is drawn"},
    {"screen": "chat.conversation", "state": "stream_failed",
     "note": "drawn from a snapshot in both themes; stream_failed_scripted is the same state reached against the "
             "scripted instance (a running session whose stream closes with nothing new until the library's "
             "reconnect budget is spent), and retried the state after Try again"},
    {"screen": "chat.conversation", "state": "held",
     "note": "drawn from a snapshot in both themes; held_scripted is the same state against the scripted "
             "instance, a call held for approval drawn at the tool call it holds, and held_opened the approval "
             "request its link opens through Routes.approval"},
    {"screen": "chat.conversation", "state": "stopped",
     "note": "drawn from a snapshot in both themes; stopped_scripted is the same state after the tour stops a live "
             "reply on the scripted instance"},
    {"screen": "chat.history", "state": "list",
     "note": "drawn from a snapshot in both themes; list_scripted is the same state against the scripted instance's "
             "30 sessions, 25 to a page, and last_page the second page loaded"},
    {"screen": "chat.conversation", "state": "stopping",
     "note": "drawn from a snapshot: the scripted instance accepts a stop before the window can be read"},
    {"screen": "chat.composer", "state": "uploading",
     "note": "drawn from a snapshot: the platform's pickers cannot be driven by the tour; ChatFlowTest uploads "
             "through the library to Uploaded and has a type outside the limits Refused"},
    {"screen": "chat.conversation", "state": "open_failed",
     "note": "drawn from a snapshot: the instance answered every open the tour made"},
    {"screen": "chat.conversation", "state": "loading",
     "note": "drawn from a snapshot: the scripted instance answers before the window can be read"},
    {"screen": "chat.agents", "state": "loading",
     "note": "drawn from a snapshot: the scripted instance answers before the window can be read"},
    {"screen": "chat.agents", "state": "error",
     "note": "drawn from a snapshot: a first load that failed, so nothing is known"},
    {"screen": "chat.agents", "state": "empty",
     "note": "drawn from a snapshot: the chat flow script lists two agents"},
    {"screen": "chat.agents", "state": "stale",
     "note": "drawn from a snapshot: the scripted instance cannot fail a refresh on cue"},
]
json.dump({"unreached": unreached, "notes": notes}, open(sys.argv[2], "w", encoding="utf-8"), indent=2)
PY
}
