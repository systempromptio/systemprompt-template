#!/usr/bin/env bash
#
# seed-mock-data.sh - load (or remove) mock admin-console data in a local DB.
#
#   scripts/seed-mock-data.sh [--reset] [profile]
#
# Runs scripts/seed/mock-data.sql (or mock-data-reset.sql with --reset)
# against the database_url of .systemprompt/profiles/<profile>/secrets.json.
# The profile defaults to $PROFILE, then $FLAVOUR, then "full", the same
# default the justfile's db recipes use. The seed is idempotent and every row
# it writes carries the mock-seed- prefix, so the reset removes exactly those.
#
# Refuses a database host other than localhost/127.0.0.1/::1 unless
# SEED_MOCK_FORCE=1. Uses psql on the host when present, otherwise psql
# inside this clone's Postgres container (the project name "just db-up" uses).
set -euo pipefail

cd "$(dirname "$0")/.."
ROOT="$(pwd)"

MODE=seed
PROFILE_NAME="${PROFILE:-${FLAVOUR:-full}}"
for arg in "$@"; do
    case "$arg" in
        --reset) MODE=reset ;;
        -h|--help) sed -n '3,16p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        -*) echo "seed-mock-data: unknown option $arg" >&2; exit 2 ;;
        *) PROFILE_NAME="$arg" ;;
    esac
done

if [ "$MODE" = reset ]; then
    SQL_FILE="$ROOT/scripts/seed/mock-data-reset.sql"
else
    SQL_FILE="$ROOT/scripts/seed/mock-data.sql"
fi

SECRETS_FILE="$ROOT/.systemprompt/profiles/$PROFILE_NAME/secrets.json"
if [ ! -f "$SECRETS_FILE" ]; then
    echo "seed-mock-data: no profile secrets at $SECRETS_FILE" >&2
    echo "Run 'just setup-local' (or 'just db-up $PROFILE_NAME') first." >&2
    exit 1
fi
DB_URL="$(jq -r '.database_url // empty' "$SECRETS_FILE")"
if [ -z "$DB_URL" ]; then
    echo "seed-mock-data: $SECRETS_FILE carries no database_url" >&2
    exit 1
fi

# Why: a URL parser, not sed, so passwords with reserved characters and
# bracketed IPv6 hosts split correctly on both macOS and Linux.
read -r DB_HOST DB_USER DB_NAME <<EOF
$(python3 -c 'import sys, urllib.parse as up
u = up.urlsplit(sys.argv[1])
print(u.hostname or "", up.unquote(u.username or ""), u.path.lstrip("/") or "")' "$DB_URL")
EOF

case "$DB_HOST" in
    localhost|127.0.0.1|::1) ;;
    *)
        if [ "${SEED_MOCK_FORCE:-0}" != 1 ]; then
            echo "seed-mock-data: refusing database host '$DB_HOST' (not local)." >&2
            echo "Set SEED_MOCK_FORCE=1 to write mock rows there anyway." >&2
            exit 1
        fi
        ;;
esac

echo "seed-mock-data: $MODE on profile $PROFILE_NAME ($DB_HOST/$DB_NAME)"

if command -v psql >/dev/null 2>&1; then
    psql "$DB_URL" -X -q -t -A -f "$SQL_FILE"
    exit 0
fi

COMPOSE_FILE="$ROOT/.systemprompt/docker/$PROFILE_NAME.yaml"
if [ ! -f "$COMPOSE_FILE" ]; then
    echo "seed-mock-data: psql is not installed and $COMPOSE_FILE does not exist" >&2
    exit 1
fi
HASH=$(printf '%s' "$ROOT" | { sha256sum 2>/dev/null || shasum -a 256; } | cut -c1-8)
LEAF=$(basename "$ROOT" | tr '_' '-' | tr '[:upper:]' '[:lower:]' | sed 's/[^a-z0-9-]/-/g')
PROJECT="sp-$LEAF-$HASH-$PROFILE_NAME"

docker compose -p "$PROJECT" -f "$COMPOSE_FILE" exec -T postgres \
    psql -U "$DB_USER" -d "$DB_NAME" -X -q -t -A -f - < "$SQL_FILE"
