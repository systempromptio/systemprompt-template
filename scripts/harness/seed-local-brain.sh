#!/usr/bin/env bash
# shellcheck disable=SC2154,SC2034
# seed-local-brain.sh: the Brain part of seed-local.sh (sourced after
# seed-lib.sh). Twelve facts of four kinds in the ORG scope, which every
# signed-in member reads (a user-scope fact is the author's alone), spread
# over the statuses the Brain screen filters by. What the HTTP routes can
# reach: entering gives candidate or proposed, confirm gives confirmed,
# dispute gives disputed, retract gives retired. Stale is set only when a
# document revision lands under a fact extracted from that document, and
# superseded only by the store's own revision folding; no route sets either,
# so the seed names them as skipped rather than faking a row.

all_statuses="candidate,proposed,confirmed,disputed,stale,superseded,retired"

# fact_rows: KIND|SUBJECT|STATUS|TEXT[|SEVERITY]. A subject is unique per
# fact, so the store never folds one into another as a revision.
fact_rows() {
    cat <<'FACTS'
note|mobile-app|confirmed|Mobile releases go to the beta group two days before the store.
note|data-platform|confirmed|Data tables keep thirteen months of history before rows move to cold storage.
note|billing|candidate|Billing exports run at 02:00 UTC and finance reads them at 08:00.
note|legacy-portal|retired|The legacy portal is read-only from the first of the month.
preference|globex|confirmed|Globex wants incident updates in a shared channel, not by email.
preference|initech|proposed|Initech prefers a fortnightly demo over a weekly status note.
policy|support|confirmed|Support replies to a priority-one ticket within thirty minutes.
policy|security|proposed|Production access is requested per task and expires after eight hours.
policy|finance|disputed|Purchases under 500 pounds need no second approval.
policy|travel|confirmed|Flights over four hours may be booked in premium economy.
risk|search-rewrite|candidate|The search rewrite depends on one engineer who leaves in March.|high
risk|vendor-sso|retired|The SSO vendor contract ends in June.|medium
FACTS
}

# subject_kind_of KIND: the subject kind each declaration under
# services/brain/kinds/ names (note, policy and risk: project; preference: customer).
subject_kind_of() { case "$1" in preference) echo customer ;; *) echo project ;; esac; }

# fact_lookup KIND SUBJECT TEXT: $fact_id and $fact_status of the fact whose
# text field is TEXT, empty when the Brain holds none.
fact_lookup() {
    api GET "/api/v1/brain/facts?kind=$1&subject=$(subject_kind_of "$1"):$2&status=$all_statuses&limit=200"
    fact_id="$(json 'next((f["id"] for f in doc["facts"] if arg[0] in [str(v) for v in f["fields"].values()]), None)' "$3")"
    fact_status="$(json 'next((f.get("status") for f in doc["facts"] if arg[0] in [str(v) for v in f["fields"].values()]), None)' "$3")"
}

fact_body() {
    python3 -I -c '
import json, sys
kind, subject_kind, subject, text, status, severity = sys.argv[1:7]
fields = {"text": text}
if severity:
    fields["severity"] = severity
body = {
    "kind": kind,
    "subject": {"kind": subject_kind, "id": subject},
    "fields": fields,
    "scope": {"level": "org"},
}
if status == "proposed":
    body["status"] = "proposed"
print(json.dumps(body))' "$1" "$(subject_kind_of "$1")" "$2" "$3" "$4" "$5"
}

# transition ACTION LABEL ROUTE [BODY]: one lifecycle call, its refusal noted.
transition() {
    local status
    status="$(soft POST "$3" "${4:-}")"
    case "$status" in
        2??) row seeded "fact $2 -> $1" ;;
        *) row skipped "fact $2 -> $1 refused with $status: $(soft_note)" ;;
    esac
}

# settle ID CURRENT TARGET LABEL: moves a fact toward its target status.
settle() {
    local id="$1" current="$2" target="$3" label="$4"
    case "$target:$current" in
        confirmed:candidate | confirmed:proposed)
            transition confirmed "$label" "/api/v1/brain/facts/$id/confirm"
            ;;
        disputed:candidate | disputed:proposed)
            transition confirmed "$label" "/api/v1/brain/facts/$id/confirm"
            transition disputed "$label" "/api/v1/brain/facts/$id/dispute" \
                '{"reason": "A second team reads the policy differently."}'
            ;;
        disputed:confirmed)
            transition disputed "$label" "/api/v1/brain/facts/$id/dispute" \
                '{"reason": "A second team reads the policy differently."}'
            ;;
        retired:retired) ;;
        retired:*)
            transition retired "$label" "/api/v1/brain/facts/$id/retract" \
                '{"reason": "Overtaken by events; kept so the Brain shows a retired fact."}'
            ;;
    esac
}

seed_brain() {
    api GET "/api/v1/brain/facts?limit=1"
    local kind subject target text severity entered=0 waited label
    while IFS='|' read -r kind subject target text severity; do
        fact_lookup "$kind" "$subject" "$text"
        [ -z "$fact_id" ] || continue
        # Why: the status a fact is entered with is candidate or proposed; the rest are reached by lifecycle calls.
        post_json /api/v1/brain/facts "$(fact_body "$kind" "$subject" "$text" "$target" "$severity")"
        entered=$((entered + 1))
    done < <(fact_rows)
    [ "$entered" -eq 0 ] || row seeded "$entered brain fact(s) entered at org scope"
    while IFS='|' read -r kind subject target text severity; do
        label="$kind/$subject"
        waited=0
        fact_lookup "$kind" "$subject" "$text"
        # Why: facts are written through an outbox, so a fact entered a moment ago is not listed yet.
        while [ -z "$fact_id" ] && [ "$waited" -lt 30 ]; do
            sleep 1
            waited=$((waited + 1))
            fact_lookup "$kind" "$subject" "$text"
        done
        if [ -z "$fact_id" ]; then
            row skipped "fact $label: not listed after 30s (the outbox is behind)"
            continue
        fi
        if [ "$fact_status" = "$target" ]; then
            row found "fact $label ($target)"
        else
            settle "$fact_id" "$fact_status" "$target" "$label"
        fi
    done < <(fact_rows)
    row skipped "brain status stale: only a landed document revision under a document-sourced fact sets it; no route or CLI command does"
    row skipped "brain status superseded: only the store's own revision folding sets it; no route or CLI command does"
}
