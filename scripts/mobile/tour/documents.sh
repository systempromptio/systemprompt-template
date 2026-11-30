# shellcheck shell=bash
# The documents part of the screenshot tour (documents.list and
# documents.document), sourced by ../android-screenshots.sh, whose helpers it
# calls. The scripted instance serves shared/scripts/documents-flow.json (two
# documents with their comments, one thread with a reply) and lists the Drive
# seeded from documents-flow.documents/; documents-empty.json holds nothing.
# The listing and the read are two stores in the scripted instance: a listed
# document's id is not one the read holds, so each document is opened the way
# a notification opens it, a cold start with the route extra. The states the
# instance cannot hold still (a load or a read in flight, a failed or stale
# one, folders and more than one page, a comment in flight or refused) are
# drawn by the instrumented DocumentsGalleryTest from the snapshot the library
# reports, captured on the device and pulled here; it needs the test APK
# (assembleDebugAndroidTest).
# shellcheck disable=SC2154 # Why: adb, app_id, out, work and the rest are the sourcing script's.
documents_script="$MOBILE_ROOT/shared/scripts/documents-flow.json"
documents_empty_script="$MOBILE_ROOT/shared/scripts/documents-empty.json"
documents_test_apk="$MOBILE_ROOT/android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk"
documents_route_extra="io.systemprompt.mobile.extra.ROUTE"
documents_plan="3c4d5e6f-7a8b-4c9d-8e0f-1a2b3c4d5e6f"
documents_notes="5a6b7c8d-9e0f-4a1b-8c2d-3e4f5a6b7c8d"
documents_missing="00000000-0000-4000-8000-000000000000"
documents_question="6e5d4c3b-2a19-4f8e-9d7c-6b5a4f3e2d1c"

# documents_route ROUTE TAG: a cold start that opens ROUTE, then waits for TAG.
documents_route() {
    launch "$documents_route_extra" "$1"
    wait_for "$2" > /dev/null
    sleep 1
}

# documents_search TEXT: a cold start of the list, TEXT typed into the search and sent.
documents_search() {
    documents_route documents documents.list.content
    tap documents.list.search
    "$adb" shell input text "$1"
    hide_keyboard
    tap documents.list.search_submit
}

tour_documents() {
    local t="$1"
    theme "$t"
    instance "$documents_script" DOCS
    signed_in

    documents_route documents documents.list.content
    capture documents.list list "$t"

    documents_search plan
    wait_for documents.list.matching > /dev/null
    sleep 1
    capture documents.list search "$t"

    documents_search nothing-is-called-this
    wait_for documents.list.search_empty > /dev/null
    capture documents.list search_empty "$t"

    documents_route "documents/document/$documents_plan" "documents.document.comment.$documents_question"
    capture documents.document with_comments "$t"
    tap "documents.document.reply.$documents_question"
    # Why: the composer is the last item of the lazy thread, so its reply line is
    # composed only once scrolled to; reveal swipes until it is on the screen.
    reveal documents.document.replying
    capture documents.document replying "$t"

    documents_route "documents/document/$documents_notes" documents.document.no_comments
    capture documents.document no_comments "$t"

    documents_route "documents/document/$documents_missing" documents.document.not_found
    capture documents.document not_found "$t"

    "$adb" shell settings put system font_scale 2.0
    documents_route documents documents.list.content
    capture documents.list large_text "$t"
    documents_route "documents/document/$documents_plan" documents.document.facts
    capture documents.document large_text "$t"
    "$adb" shell settings put system font_scale "${font_scale:-1.0}"

    instance "$documents_empty_script" DOCE
    signed_in
    documents_route documents documents.list.empty
    capture documents.list empty "$t"

    if [ "$t" = dark ]; then documents_gallery; fi
}

# documents_gallery: DocumentsGalleryTest's captures (both themes), pulled into OUT.
documents_gallery() {
    local name screen state theme
    [ -f "$documents_test_apk" ] || mobile_fail "no test APK at $documents_test_apk: gradlew assembleDebugAndroidTest builds it"
    "$adb" install -r -t "$documents_test_apk" > /dev/null
    "$adb" shell am instrument -w -e class io.systemprompt.mobile.DocumentsGalleryTest -e documentsGallery documents-gallery \
        "$app_id.test/androidx.test.runner.AndroidJUnitRunner" > "$work/documents-gallery.txt"
    grep -q '^OK ' "$work/documents-gallery.txt" || { cat "$work/documents-gallery.txt" >&2; mobile_fail "the documents gallery failed"; }
    rm -rf "$work/documents-gallery"
    "$adb" pull "/sdcard/Android/data/$app_id/files/documents-gallery" "$work/" > /dev/null
    for name in "$work"/documents-gallery/*.png; do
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

manifest_documents() {
python3 - "$work/manifest.d/documents.json" << 'PY'
import json
import sys

snapshot = "drawn from a snapshot in both themes: "
notes = [
    {"screen": "documents.list", "state": "loading", "note": snapshot + "the scripted instance answers before the window can be read"},
    {"screen": "documents.list", "state": "error", "note": snapshot + "a first load that failed, so nothing is known"},
    {"screen": "documents.list", "state": "stale", "note": snapshot + "the scripted instance cannot fail a refresh on cue"},
    {"screen": "documents.list", "state": "more", "note": snapshot + "the scripted instance lists no folders and never a next page"},
    {"screen": "documents.document", "state": "loading", "note": snapshot + "the scripted instance answers before the window can be read"},
    {"screen": "documents.document", "state": "error", "note": snapshot + "a read that failed with nothing known about the document"},
    {"screen": "documents.document", "state": "stale", "note": snapshot + "the scripted instance cannot fail a refresh on cue"},
    {"screen": "documents.document", "state": "commenting", "note": snapshot + "the scripted instance adds a comment before the window can be read"},
    {"screen": "documents.document", "state": "comment_refused", "note": snapshot + "the scripted instance refuses no comment the composer can send"},
    {"screen": "documents.list", "state": "list", "note": "the Drive listing of the scripted instance (documents-flow.documents/); its ids are not the read's, so documents are opened by route"},
]
json.dump({"unreached": [], "notes": notes}, open(sys.argv[1], "w", encoding="utf-8"), indent=2)
PY
}
