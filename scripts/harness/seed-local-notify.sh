#!/usr/bin/env bash
# shellcheck disable=SC2154,SC2034
# seed-local-notify.sh: the notifications part of seed-local.sh (sourced
# after seed-lib.sh). Nobody is told of their own notice, so a second account
# (harness-announcer, the admin role only while the seed runs) publishes three
# stream.published notices on the "instance-updates" stream for the admin.
# Titles are the idempotency key. The other kinds (document.shared,
# document.comment.mentioned, issue.reported, issue.status_changed) come from
# a person's acts, which core refuses to the bridge credential a script holds
# (agent_forbidden), so they are not seeded here.

feed_kinds() {
    api GET "/api/v1/notifications?limit=200"
    cp "$work/body" "$work/feed.json"
    jf "$work/feed.json" '" ".join(sorted({n["kind"] for n in doc["notifications"]}))'
}

# notice TITLE TEXT ATTENTION: a stream notice from the announcer, skipped
# when the admin's feed already holds the title.
notice() {
    if [ "$(jf "$work/feed.json" 'any(n["title"] == arg[0] for n in doc["notifications"])' "$1")" = "True" ]; then
        row found "notice $1"
        return
    fi
    token="$announcer_token"
    post_json /api/v1/notifications/streams/instance-updates/publish \
        "{\"title\": $(str "$1"), \"body\": $(str "$2"), \"subjects\": [], \"attention\": \"$3\"}"
    token="$admin_token"
    row seeded "notice $1"
}

seed_notifications() {
    admin_token="$token"
    announcer_up
    feed_kinds >/dev/null
    notice "Maintenance window on Saturday" "The instance restarts at 06:00 UTC." silent
    notice "New models available" "Haiku and Sonnet are on the gateway." human
    notice "Pilot feedback is open" "Tell us what is missing from the desktop app." human
    case " $(feed_kinds) " in
        *" stream.published "*) row found "the admin's feed holds the stream notices" ;;
        *) row skipped "no stream notice has reached the admin's feed yet (the outbox may be behind)" ;;
    esac
}
