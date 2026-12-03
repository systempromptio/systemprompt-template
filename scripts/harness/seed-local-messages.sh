#!/usr/bin/env bash
# shellcheck disable=SC2154,SC2034
# seed-local-messages.sh: the Messages part of seed-local.sh. Sourced, never
# run. Through /api/messaging only: one direct message between the admin and
# Ada with both sides posting, and one private group (launch-team) with Ada
# and Grace. An instance without the messaging member (any flavour but full)
# answers 404 on the list and the part is skipped. A second run finds the
# direct message by its two members and the group by its name.

# conv_id EXPR [ARG...]: the id of the first listed conversation EXPR holds
# for (c is the conversation), empty when none does.
conv_id() {
    local expr="$1"; shift
    json "next((c['id'] for c in doc['conversations'] if $expr), None)" "$@"
}

# say_as TOKEN CONVERSATION BODY: one message posted as that account.
say_as() {
    local mine="$token"
    token="$1"
    post_json "/api/messaging/conversations/$2/messages" "{\"body\":$(str "$3")}"
    token="$mine"
}

seed_messages() {
    local status ada grace ada_token dm group
    status="$(soft GET /api/messaging/conversations)"
    if [ "$status" != 200 ]; then
        row skipped "messages: GET /api/messaging/conversations answered $status ($(soft_note)); this flavour does not serve messaging"
        return 0
    fi
    ada="$(user_id_by_email ada@harness.invalid)"
    grace="$(user_id_by_email grace@harness.invalid)"
    if [ -z "$ada" ] || [ -z "$grace" ]; then
        row skipped "messages: the members part has not created Ada and Grace"
        return 0
    fi
    ada_token="$(mint_token "$ada")"

    api GET /api/messaging/conversations
    dm="$(conv_id "c['kind'] == 'dm' and arg[0] in __import__('json').dumps(c['members'])" "$ada")"
    if [ -n "$dm" ]; then
        row found "direct message with Ada Lovelace"
    else
        post_json /api/messaging/conversations "{\"kind\":\"dm\",\"with\":$(str "$ada")}"
        dm="$(json "doc['id']")"
        say_as "$token" "$dm" "Hi Ada, the handbook draft is in the Team space. Can you read the review section before Friday?"
        say_as "$ada_token" "$dm" "Reading it now. The release checklist link in section two is broken, I will fix it."
        say_as "$token" "$dm" "Thanks. Tell me when it is ready and I will share it with the pilot group."
        row seeded "direct message with Ada Lovelace (three messages, both sides)"
    fi

    api GET /api/messaging/conversations
    group="$(conv_id "c.get('name') == arg[0]" launch-team)"
    if [ -n "$group" ]; then
        row found "group launch-team"
    else
        post_json /api/messaging/conversations \
            "{\"kind\":\"channel\",\"name\":\"launch-team\",\"visibility\":\"private\",\"members\":[$(str "$ada"),$(str "$grace")]}"
        group="$(json "doc['id']")"
        say_as "$token" "$group" "Launch checklist is in Knowledge under Release checklist. Pilot feedback closes on Saturday."
        say_as "$ada_token" "$group" "Docs are done on my side. @harness-grace can you confirm the maintenance window?"
        row seeded "group launch-team (Ada, Grace; two messages)"
    fi
}
