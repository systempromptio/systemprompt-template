#!/usr/bin/env bash
# Prints the maintenance database URL the DB-backed test tiers create their
# throwaway databases on: SYSTEMPROMPT_TEST_DATABASE_URL when set, otherwise
# the FLAVOUR profile's database_url (default full) with the database swapped
# to postgres. With neither it says how to get one and exits 1: a DB tier with
# no database must fail, not skip.
set -euo pipefail
cd "$(dirname "$0")/.."
flavour="${FLAVOUR:-full}"
secrets=".systemprompt/profiles/$flavour/secrets.json"
if [ -n "${SYSTEMPROMPT_TEST_DATABASE_URL:-}" ]; then
    printf '%s\n' "$SYSTEMPROMPT_TEST_DATABASE_URL"
elif [ -f "$secrets" ] && url="$(jq -er '.database_url' "$secrets")"; then
    printf '%s\n' "$url" | sed -E 's#^([a-z]+://[^/]+)/.*$#\1/postgres#'
else
    echo "No test database. Set SYSTEMPROMPT_TEST_DATABASE_URL, or run \`just setup $flavour\`" >&2
    echo "so $secrets carries a database_url." >&2
    exit 1
fi
