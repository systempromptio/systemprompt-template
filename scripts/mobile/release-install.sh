#!/usr/bin/env bash
# Install the release APK on a wiped emulator the way a person would: from the
# instance's download route, checksum verified, then launch it and sign in by
# pairing code, and assert the signed-in state from the device's own
# accessibility tree.
#   release-install.sh [APK]
# APK is the signed release build (default: what shared/build-android.sh
# release left under android/app/build/outputs/apk/release/). The device is
# the one adb sees (scripts/mobile/android-emulator.sh starts and wipes it); it
# must not have the app installed, and it must allow adb root (the emulator's
# system images do), because the instance's test certificate authority is put
# in the system trust store for this boot: the release build trusts nothing
# else and reaches no plain-HTTP origin.
# 1. Serves the APK from core's scripted instance (scripts/mobile/scripted-instance.sh)
#    with shared/phone-script.json, behind a TLS front (socat) on
#    MOBILE_RELEASE_TLS_PORT (8767) with a certificate for 10.0.2.2, 127.0.0.1
#    and localhost from a throwaway authority under target/.
# 2. Reads the discovery document and the release feed over TLS, downloads the
#    APK from the download route the document names, and fails unless its
#    SHA-256 and size match the feed and its app id is the app's.
# 3. Trusts the authority on the device, installs the downloaded APK, launches it.
# 4. Signs in through the screens by their accessible labels: the address
#    https://<device host>:<port>, then the pairing code MOBILE_RELEASE_PAIRING_CODE
#    (PAIR-PROOF, one of the script's), trusting the instance's key if asked.
# 5. Passes when the tree shows the "Signed in" step; the last tree and a
#    screenshot are kept under target/mobile-release-install/.
# MOBILE_RELEASE_DEVICE_HOST is the host the device reaches this machine at:
# 10.0.2.2 (an emulator here), or 127.0.0.1 over adb reverse (an emulator in a
# container, or a device on a cable). Works with macOS and Linux tools; needs
# adb, curl, openssl, socat, python3, and a running emulator.
set -euo pipefail
source "$(dirname "$0")/../../extensions/mobile/shared/env.sh"
repo="$(cd "$MOBILE_ROOT/../.." && pwd)"
apk="${1:-$MOBILE_ROOT/android/app/build/outputs/apk/release/app-release.apk}"
work="$repo/target/mobile-release-install"
port="$MOBILE_INSTANCE_PORT"
tls_port="${MOBILE_RELEASE_TLS_PORT:-8767}"
bind="${MOBILE_INSTANCE_BIND:-127.0.0.1}"
device_host="${MOBILE_RELEASE_DEVICE_HOST:-10.0.2.2}"
code="${MOBILE_RELEASE_PAIRING_CODE:-PAIR-PROOF}"
origin="https://$device_host:$tls_port"
local_origin="https://127.0.0.1:$tls_port"
adb="${ANDROID_HOME:+$ANDROID_HOME/platform-tools/}adb"
instance="$repo/scripts/mobile/scripted-instance.sh"

for tool in curl openssl socat python3; do
    command -v "$tool" > /dev/null || mobile_fail "$tool is needed and not installed"
done
command -v "$adb" > /dev/null || mobile_fail "adb is not installed (ANDROID_HOME/platform-tools)"
[ -f "$apk" ] || mobile_fail "no release APK at $apk (extensions/mobile/shared/build-android.sh release)"
[ "$("$adb" get-state 2> /dev/null)" = device ] || mobile_fail "no device attached (scripts/mobile/android-emulator.sh start)"
if "$adb" shell pm list packages "$MOBILE_APP_ID" | tr -d '\r' | grep -qx "package:$MOBILE_APP_ID"; then
    mobile_fail "$MOBILE_APP_ID is already on the device; start from a wiped emulator"
fi

rm -rf "$work"
mkdir -p "$work"

# The throwaway authority and the instance's certificate, both for this run only.
cat > "$work/ca.cnf" << 'EOF'
[req]
distinguished_name = dn
x509_extensions = ca
prompt = no
[dn]
CN = Release install test authority
[ca]
basicConstraints = critical, CA:TRUE
keyUsage = critical, keyCertSign, cRLSign
subjectKeyIdentifier = hash
EOF
cat > "$work/leaf.cnf" << 'EOF'
[req]
distinguished_name = dn
prompt = no
[dn]
CN = scripted instance
[leaf]
basicConstraints = critical, CA:FALSE
keyUsage = critical, digitalSignature, keyEncipherment
extendedKeyUsage = serverAuth
subjectAltName = IP:10.0.2.2, IP:127.0.0.1, DNS:localhost
EOF
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -config "$work/ca.cnf" \
    -keyout "$work/ca.key" -out "$work/ca.pem" > /dev/null 2>&1 || mobile_fail "openssl could not make the test authority"
openssl req -new -newkey rsa:2048 -nodes -config "$work/leaf.cnf" \
    -keyout "$work/leaf.key" -out "$work/leaf.csr" > /dev/null 2>&1 || mobile_fail "openssl could not make the instance's key"
openssl x509 -req -days 2 -in "$work/leaf.csr" -CA "$work/ca.pem" -CAkey "$work/ca.key" -CAcreateserial \
    -extfile "$work/leaf.cnf" -extensions leaf -out "$work/leaf.pem" > /dev/null 2>&1 \
    || mobile_fail "openssl could not sign the instance's certificate"

# The phone script with the APK as the package the download route serves.
python3 -I - "$MOBILE_ROOT/shared/phone-script.json" "$work/phone-script.json" "$apk" "$MOBILE_APP_VERSION" << 'EOF'
import json, os, sys
source, target, apk, version = sys.argv[1:5]
with open(source, encoding="utf-8") as f:
    script = json.load(f)
script["android_package"] = {"version": version, "path": os.path.abspath(apk)}
with open(target, "w", encoding="utf-8") as f:
    json.dump(script, f, indent=2)
EOF

front_pid=""
cleanup() {
    if [ -n "$front_pid" ]; then kill "$front_pid" 2> /dev/null || true; fi
    bash "$instance" stop > /dev/null || true
}
trap cleanup EXIT
bash "$instance" stop > /dev/null
MOBILE_PHONE_SCRIPT="$work/phone-script.json" MOBILE_INSTANCE_ORIGIN="$origin" bash "$instance" start
socat "OPENSSL-LISTEN:$tls_port,bind=$bind,reuseaddr,fork,cert=$work/leaf.pem,key=$work/leaf.key,verify=0" \
    "TCP:127.0.0.1:$port" > "$work/tls-front.log" 2>&1 < /dev/null &
front_pid=$!
fetch() {
    curl --fail --silent --show-error --retry 10 --retry-connrefused --retry-delay 1 \
        --cacert "$work/ca.pem" "$@"
}
fetch -o "$work/discovery.json" "$local_origin/.well-known/systemprompt-bridge" \
    || mobile_fail "the instance's discovery document is not served over TLS at $local_origin"

# json FILE EXPRESSION: one value read from a JSON file, by a Python expression over "d".
json() {
    python3 -I -c 'import json, sys; d = json.load(open(sys.argv[1], encoding="utf-8")); print(eval(sys.argv[2]))' "$1" "$2"
}
app_id="$(json "$work/discovery.json" 'd["clients"]["android"]["app_id"]')"
download_path="$(json "$work/discovery.json" 'd["clients"]["android"]["download_path"]')"
[ "$app_id" = "$MOBILE_APP_ID" ] || mobile_fail "the instance offers $app_id, not $MOBILE_APP_ID"
fetch -o "$work/latest.json" "$local_origin/v1/bridge/latest?platform=android" || mobile_fail "the instance's release feed did not answer"
want_sha="$(json "$work/latest.json" 'd["sha256"]')"
want_size="$(json "$work/latest.json" 'd["size"]')"
fetch -o "$work/downloaded.apk" "$local_origin$download_path" || mobile_fail "the download route $download_path did not answer"
got_sha="$(mobile_sha256 "$work/downloaded.apk")"
got_size="$(wc -c < "$work/downloaded.apk" | tr -d ' ')"
[ "$got_sha" = "$want_sha" ] || mobile_fail "the downloaded APK's SHA-256 is $got_sha; the release feed names $want_sha"
[ "$got_size" = "$want_size" ] || mobile_fail "the downloaded APK is $got_size bytes; the release feed names $want_size"
echo "mobile: downloaded $download_path from the instance ($got_size bytes, sha256 $got_sha, version $(json "$work/latest.json" 'd["version"]'))"

# The authority in the system trust store for this boot (Android 14 and later
# read it from the Conscrypt module, which each app's mount namespace sees
# through zygote's).
"$adb" root > /dev/null 2>&1 || true
"$adb" wait-for-device
[ "$("$adb" shell id -u | tr -d '\r')" = 0 ] || mobile_fail "adb root is refused on this device; use an emulator system image that allows it"
hash="$(openssl x509 -in "$work/ca.pem" -noout -subject_hash_old)"
"$adb" push "$work/ca.pem" "/data/local/tmp/$hash.0" > /dev/null
"$adb" shell "set -e
copy=/data/local/tmp/release-install-cacerts
rm -rf \$copy && mkdir -p -m 700 \$copy
cp /apex/com.android.conscrypt/cacerts/* \$copy/
mount -t tmpfs tmpfs /system/etc/security/cacerts
cp \$copy/* /system/etc/security/cacerts/
cp /data/local/tmp/$hash.0 /system/etc/security/cacerts/
chown root:root /system/etc/security/cacerts/*
chmod 644 /system/etc/security/cacerts/*
chcon u:object_r:system_file:s0 /system/etc/security/cacerts/*
for pid in \$(pidof zygote zygote64); do
    nsenter --mount=/proc/\$pid/ns/mnt -- mount --bind /system/etc/security/cacerts /apex/com.android.conscrypt/cacerts
done" || mobile_fail "the test authority could not be put in the device's trust store"
if [ "$device_host" = 127.0.0.1 ]; then
    "$adb" reverse "tcp:$tls_port" "tcp:$tls_port" > /dev/null || mobile_fail "adb could not forward port $tls_port to the device"
fi

"$adb" install "$work/downloaded.apk" > /dev/null || mobile_fail "adb could not install the downloaded APK"
activity="$("$adb" shell cmd package resolve-activity --brief -c android.intent.category.LAUNCHER "$MOBILE_APP_ID" | tr -d '\r' | tail -n 1)"
case "$activity" in
    "$MOBILE_APP_ID"/*) ;;
    *) mobile_fail "the installed app has no launcher activity ($activity)" ;;
esac
"$adb" shell am start -W -n "$activity" > /dev/null

# node LABEL: the centre ("x y") of the node whose text, content description or
# hint is LABEL in a fresh dump of the device's accessibility tree; fails when
# there is none. The dump is kept as tree.xml.
node() {
    "$adb" exec-out uiautomator dump /dev/tty > "$work/dump.txt" 2> /dev/null || true
    python3 -I - "$work/dump.txt" "$work/tree.xml" "$1" << 'EOF'
import re, sys
import xml.etree.ElementTree as ET
raw = open(sys.argv[1], encoding="utf-8", errors="replace").read()
end = raw.rfind("</hierarchy>")
if end < 0:
    sys.exit(1)
tree = raw[raw.find("<?xml"):end + len("</hierarchy>")]
open(sys.argv[2], "w", encoding="utf-8").write(tree)
for n in ET.fromstring(tree).iter("node"):
    if sys.argv[3] in (n.get("text"), n.get("content-desc"), n.get("hint")):
        x1, y1, x2, y2 = map(int, re.findall(r"-?\d+", n.get("bounds", "")))
        print((x1 + x2) // 2, (y1 + y2) // 2)
        sys.exit(0)
sys.exit(1)
EOF
}
# appears LABEL SECONDS: node LABEL, retried once a second until it shows;
# status 1 when it has not shown within SECONDS.
appears() {
    local deadline=$((SECONDS + $2)) at
    while :; do
        if at="$(node "$1")"; then
            printf '%s\n' "$at"
            return 0
        fi
        [ "$SECONDS" -lt "$deadline" ] || return 1
        sleep 1
    done
}
# wait_for LABEL [SECONDS]: appears, or the run fails naming the label.
wait_for() {
    appears "$1" "${2:-30}" || mobile_fail "no \"$1\" on screen within ${2:-30} s (last tree: $work/tree.xml)"
}
tap() {
    local at
    at="$(wait_for "$1" "${2:-30}")"
    # shellcheck disable=SC2086
    "$adb" shell input tap $at
}
type_into() {
    tap "$1"
    "$adb" shell input text "$2"
}

if node "Get started" > /dev/null; then tap "Get started"; fi
type_into "Instance address" "$origin"
tap "Continue"
tap "Use a pairing code" 60
type_into "Pairing code" "$code"
tap "Sign in"
if appears "Trust this instance" 15 > /dev/null; then tap "Trust this instance"; fi
wait_for "Signed in" 60 > /dev/null
"$adb" exec-out screencap -p > "$work/signed-in.png" || true
echo "mobile: the release APK from $origin$download_path installed, launched and signed in by pairing code (tree $work/tree.xml)"
