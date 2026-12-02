#!/usr/bin/env bash
# person-token.sh SERVER USER INSTANCE: prints a UI session token for USER
# signed in as a person: the CLI (SERVER, with SYSTEMPROMPT_PROFILE set)
# issues a WebAuthn setup token for the user's email, and person-login.py
# links a software passkey with it and signs in. Only a person may review a
# proposed edit or tidy what a person owns; the walk's key and the app's
# sign-in are classed as agents.
set -euo pipefail
server="${1:?the systemprompt CLI}"
user="${2:?the user id}"
instance="${3:?the instance URL}"
here="$(cd "$(dirname "$0")" && pwd)"
first() {
    python3 -I -c '
import json, sys
text = sys.stdin.read()
doc, _ = json.JSONDecoder().raw_decode(text[text.index("{"):])
'"$1"
}
email="$("$server" --json admin users show "$user" 2>/dev/null \
    | first 'print(doc.get("email") or doc.get("user", {}).get("email", ""))')"
[ -n "$email" ] || { echo "person-token: no email for user $user" >&2; exit 1; }
setup="$("$server" --json admin users webauthn generate-setup-token --email "$email" 2>/dev/null \
    | first 'print(doc["content"].split("token=")[1])')"
python3 -I "$here/../person-login.py" --instance "$instance" --email "$email" --setup-token "$setup"
