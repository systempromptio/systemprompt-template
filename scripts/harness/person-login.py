#!/usr/bin/env python3
"""person-login.py: a person's web sign-in on a local instance, for the walk.

Only a person's browser session may review a proposed edit; every bearer
token (the walk's key, the desktop app's sign-in) is an agent to the
documents service. A person signs in to the web console with a passkey, so
this script is a software passkey: it links a new P-256 credential to the
user through a setup token the CLI issues (admin users webauthn
generate-setup-token), signs in with it, redeems the WebAuthn completion
for an authorization code and exchanges the code (with PKCE) for an access
token. The client is the staged flavour's person_ui client
(scripts/harness/e2e/run.sh declares it), so the token is the person's UI
session, sent as a bearer token. Prints the token. Standard library plus
cryptography.

    person-login.py --instance http://localhost:18080 --email admin@... --setup-token T
                    [--redirect-uri URI]
"""

import argparse
import base64
import hashlib
import json
import os
import secrets
import sys
import urllib.error
import urllib.parse
import urllib.request

from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec

OAUTH = "/api/v1/core/oauth"


def b64u(data):
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def unb64u(text):
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def cbor(value):
    def head(major, n):
        if n < 24:
            return bytes([major << 5 | n])
        for size, code in ((1, 24), (2, 25), (4, 26), (8, 27)):
            if n < 1 << (8 * size):
                return bytes([major << 5 | code]) + n.to_bytes(size, "big")
        raise ValueError(n)

    if isinstance(value, bool):
        return bytes([0xF5 if value else 0xF4])
    if isinstance(value, int):
        return head(0, value) if value >= 0 else head(1, -1 - value)
    if isinstance(value, bytes):
        return head(2, len(value)) + value
    if isinstance(value, str):
        raw = value.encode()
        return head(3, len(raw)) + raw
    if isinstance(value, dict):
        out = head(5, len(value))
        for key, item in value.items():
            out += cbor(key) + cbor(item)
        return out
    raise TypeError(type(value))


def call(base, method, route, body=None, headers=None, form=False):
    data = None
    sent = {"Accept": "application/json"}
    if body is not None:
        if form:
            data = urllib.parse.urlencode(body).encode()
            sent["Content-Type"] = "application/x-www-form-urlencoded"
        else:
            data = json.dumps(body).encode()
            sent["Content-Type"] = "application/json"
    sent.update(headers or {})
    request = urllib.request.Request(base + route, data=data, method=method, headers=sent)
    try:
        with urllib.request.urlopen(request) as answer:
            text = answer.read().decode()
            return answer.status, dict(answer.headers), (json.loads(text) if text else {})
    except urllib.error.HTTPError as error:
        sys.exit("%s %s answered %d: %s" % (method, route, error.code, error.read().decode()[:400]))


def client_data(kind, challenge, origin):
    return json.dumps(
        {"type": kind, "challenge": challenge, "origin": origin, "crossOrigin": False},
        separators=(",", ":"),
    ).encode()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--instance", required=True)
    parser.add_argument("--email", required=True)
    parser.add_argument("--setup-token", required=True)
    parser.add_argument("--client-id", default="harness-walk-person")
    parser.add_argument("--redirect-uri", default="http://127.0.0.1/harness-walk")
    args = parser.parse_args()
    base = args.instance.rstrip("/")

    key = ec.generate_private_key(ec.SECP256R1())
    numbers = key.public_key().public_numbers()
    cred_id = secrets.token_bytes(16)
    cose = cbor({1: 2, 3: -7, -1: 1, -2: numbers.x.to_bytes(32, "big"), -3: numbers.y.to_bytes(32, "big")})

    _, headers, start = call(base, "GET", OAUTH + "/webauthn/link/start?" + urllib.parse.urlencode({"token": args.setup_token}))
    challenge_id = {k.lower(): v for k, v in headers.items()}["x-challenge-id"]
    options = start.get("publicKey") or start.get("challenge", {}).get("publicKey") or start
    if "challenge" not in options:
        sys.exit("link/start returned no challenge: %s" % json.dumps(start)[:400])
    challenge = options["challenge"]
    # Why: the instance signs for its own relying party (its external host,
    # e.g. localhost) whatever address the rig reaches it on, so the passkey
    # and the client data name that host and the port the rig uses.
    parsed = urllib.parse.urlparse(base)
    rp_id = (options.get("rp") or {}).get("id") or parsed.hostname
    origin = "%s://%s%s" % (parsed.scheme, rp_id, ":%d" % parsed.port if parsed.port else "")
    rp_hash = hashlib.sha256(rp_id.encode()).digest()
    auth_data = rp_hash + bytes([0x45]) + (0).to_bytes(4, "big") + bytes(16) + len(cred_id).to_bytes(2, "big") + cred_id + cose
    attestation = cbor({"fmt": "none", "attStmt": {}, "authData": auth_data})
    created = client_data("webauthn.create", challenge, origin)
    credential = {
        "id": b64u(cred_id),
        "rawId": b64u(cred_id),
        "type": "public-key",
        "response": {"attestationObject": b64u(attestation), "clientDataJSON": b64u(created)},
        "extensions": {},
    }
    call(base, "POST", OAUTH + "/webauthn/link/finish", {"challenge_id": challenge_id, "token": args.setup_token, "credential": credential})

    _, _, start = call(base, "POST", OAUTH + "/webauthn/auth/start?" + urllib.parse.urlencode({"email": args.email}))
    challenge = start["publicKey"]["challenge"]
    asserted = client_data("webauthn.get", challenge, origin)
    auth_data = rp_hash + bytes([0x05]) + (1).to_bytes(4, "big")
    signature = key.sign(auth_data + hashlib.sha256(asserted).digest(), ec.ECDSA(hashes.SHA256()))
    credential = {
        "id": b64u(cred_id),
        "rawId": b64u(cred_id),
        "type": "public-key",
        "response": {
            "authenticatorData": b64u(auth_data),
            "clientDataJSON": b64u(asserted),
            "signature": b64u(signature),
        },
        "extensions": {},
    }
    _, _, finished = call(base, "POST", OAUTH + "/webauthn/auth/finish", {"challenge_id": start["challenge_id"], "credential": credential})

    verifier = b64u(secrets.token_bytes(32))
    code_challenge = b64u(hashlib.sha256(verifier.encode()).digest())
    redirect = args.redirect_uri
    query = {
        "user_id": finished["user_id"],
        "auth_token": finished["auth_token"],
        "response_type": "code",
        "client_id": args.client_id,
        "redirect_uri": redirect,
        "scope": "user",
        "state": b64u(secrets.token_bytes(8)),
        "code_challenge": code_challenge,
        "code_challenge_method": "S256",
    }
    _, _, completed = call(base, "GET", OAUTH + "/webauthn/complete?" + urllib.parse.urlencode(query))
    code = completed.get("authorization_code") or completed.get("code") or urllib.parse.parse_qs(urllib.parse.urlparse(completed.get("redirect_uri", completed.get("location", ""))).query).get("code", [""])[0]
    if not code:
        sys.exit("the WebAuthn completion named no code: %s" % json.dumps(completed)[:400])
    _, _, token = call(
        base,
        "POST",
        OAUTH + "/token",
        {"grant_type": "authorization_code", "code": code, "redirect_uri": redirect, "client_id": args.client_id, "code_verifier": verifier},
        form=True,
    )
    print(token["access_token"])


if __name__ == "__main__":
    main()
