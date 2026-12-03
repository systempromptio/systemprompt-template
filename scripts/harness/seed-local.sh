#!/usr/bin/env bash
# seed-local.sh: fills a fresh LOCAL instance so the desktop app has something
# on every screen it draws: Brain, Notifications, Drive, Knowledge and the
# member list. Run it through "just harness-seed [INSTANCE] [PROFILE]".
#
#   scripts/harness/seed-local.sh [INSTANCE] [PROFILE]
#
# INSTANCE defaults to HARNESS_WALK_INSTANCE or http://localhost:8080 and must
# be localhost, 127.0.0.1 or ::1: anything else is refused (exit 2). PROFILE
# defaults to HARNESS_WALK_PROFILE or full and names the flavour build
# (target/flavour-PROFILE/debug/systemprompt) and its profile. HARNESS_WALK_ADMIN
# (a user id) picks the account the rows belong to, default the first admin.
# HARNESS_SEED_ONLY (planes, members, brain, notify, drive, knowledge, messages, space
# separated) seeds only those parts.
#
# Everything goes through the public HTTP APIs and the systemprompt CLI, never
# the database, and a second run seeds nothing it already finds (by a fact's
# subject and text, a title, a name or a slug). It does not replace
# seed-destinations.sh, the walk's own script.
#
#   planes     the brain and notifications declarations applied insert-only
#   members    two people and one anonymous account
#   brain      twelve org-scope facts over candidate, proposed, confirmed,
#              disputed and retired (stale and superseded: see seed-local-brain.sh)
#   notify     three stream notices for the admin
#   drive      two folders, five documents of mixed formats
#   knowledge  one space of four documents
#   messages   one direct message and one private group, both sides posting
#              (full flavour only; skipped where /api/messaging is absent)
#
# Not seeded: Scheduled tasks. The desktop reads them from the routines API at
# /api/dynwork/routines/v1 (changes feed; PUT routines/{id}, runs/{id}), which
# Governance serves; neither core nor this template mounts that route, and the
# local store the desktop keeps itself is not reachable from a script. See
# docs and the final line of the run.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
instance="${1:-${HARNESS_WALK_INSTANCE:-http://localhost:8080}}"
instance="${instance%/}"
profile="${2:-${HARNESS_WALK_PROFILE:-full}}"
only="${HARNESS_SEED_ONLY:-}"
wants() {
    [ -z "$only" ] && return 0
    case " $only " in *" $1 "*) return 0 ;; esac
    return 1
}

. "$here/seed-lib.sh"
. "$here/seed-local-brain.sh"
. "$here/seed-local-drive.sh"
. "$here/seed-local-notify.sh"
. "$here/seed-local-knowledge.sh"
. "$here/seed-local-messages.sh"

seed_init
echo "==> seeding $instance (profile $profile) as $admin"

# apply_plane PLANE: insert-only, so a declaration already applied (or edited
# in the console since) is left as it is.
apply_plane() {
    "$server" --json admin config planes apply --plane "$1" --mode insert-only \
        --reason "harness-seed: local fixtures" >"$work/plane.json" 2>&1 \
        || fail "applying the $1 plane failed: $(head -c 400 "$work/plane.json")"
    row seeded "plane $1 applied (insert-only)"
}
if wants planes; then
    apply_plane brain
    apply_plane notifications
fi

if wants members; then
    ensure_user harness-ada ada@harness.invalid "Ada Lovelace"
    ensure_user harness-grace grace@harness.invalid "Grace Hopper"
    ensure_user harness-guest guest@harness.invalid "Guest visitor" anonymous
fi

if wants brain; then seed_brain; fi
if wants drive; then seed_drive; fi
if wants knowledge; then seed_knowledge; fi
if wants notify; then seed_notifications; fi
if wants messages; then seed_messages; fi

row skipped "scheduled tasks: no route on this instance serves them (/api/dynwork/routines/v1 is Governance's); nothing seeded"
echo "==> $seeded seeded, $found found, $skipped skipped"
