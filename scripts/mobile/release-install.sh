#!/usr/bin/env bash
# Install the release APK on a wiped app state the way a person would: from
# the instance's download route, checksum verified, then launch it, sign in by
# pairing code through the phone shell's screens, and assert the signed-in
# shell from the device's own accessibility tree.
#   release-install.sh [APK]
# APK is the signed release build (default: what shared/build-android.sh
# release left under android/app/build/outputs/apk/release/). This script
# builds nothing. The device is the one adb sees (ANDROID_SERIAL picks one;
# the container emulator of scripts/mobile/android-emulator.sh is
# 127.0.0.1:5655). An app already installed under the app id is uninstalled
# first, which wipes its data and its Keystore keys without root.
# One step needs adb root: the release build trusts only the system's
# certificate authorities and reaches no plain-HTTP origin, so the run's
# throwaway authority is mounted into the system trust store for this boot.
# The emulator's google_apis images allow it; a device or image that refuses
# adb root fails there, naming it.
# 1. Serves the APK from core's scripted instance (scripts/mobile/scripted-instance.sh)
#    with shared/phone-script.json, behind a TLS front (socat) on
#    MOBILE_RELEASE_TLS_PORT (8767) with a certificate for 10.0.2.2, 127.0.0.1
#    and localhost from a throwaway authority under target/.
# 2. Reads the discovery document and the release feed over TLS, downloads the
#    APK from the download route the document names, and fails unless its
#    SHA-256 and size match the feed and its app id is the app's.
# 3. Trusts the authority on the device (root), installs the downloaded APK.
# 4. Drives the screens with the device tour's driver (tour/drive.py: system
#    animations off for the run, a settle after every action, nodes found by
#    the labels extensions/ui/crates/ui-phone draws): the address
#    https://<device host>:<port>, "Use a pairing code", the pairing code
#    MOBILE_RELEASE_PAIRING_CODE (PAIR-PROOF, one of the script's), "Sign in",
#    and "Trust" when the instance's key is offered.
# 5. Passes when the drawer control the shell's registry names
#    (ui-phone/src/destinations.tsv) is on the screen; the last tree and a
#    screenshot are kept under target/mobile-release-install/.
# MOBILE_RELEASE_DEVICE_HOST is the host the device reaches this machine at:
# 10.0.2.2 (an emulator here), or 127.0.0.1 over adb reverse (the container
# emulator, whose serial starts 127.0.0.1:, which is the default for it, or a
# device on a cable). Works with macOS and Linux tools; needs adb, curl,
# openssl, socat, python3, and a running device.
set -euo pipefail
source "$(dirname "$0")/../../extensions/mobile/shared/env.sh"
repo="$(cd "$MOBILE_ROOT/../.." && pwd)"
apk="${1:-$MOBILE_ROOT/android/app/build/outputs/apk/release/app-release.apk}"
work="$repo/target/mobile-release-install"
port="$MOBILE_INSTANCE_PORT"
tls_port="${MOBILE_RELEASE_TLS_PORT:-8767}"
bind="${MOBILE_INSTANCE_BIND:-127.0.0.1}"
case "${ANDROID_SERIAL:-}" in
    127.0.0.1:*) default_host=127.0.0.1 ;;
    *) default_host=10.0.2.2 ;;
esac
device_host="${MOBILE_RELEASE_DEVICE_HOST:-$default_host}"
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
[ "$("$adb" get-state 2> /dev/null)" = device ] || mobile_fail "no device attached (scripts/mobile/android-emulator.sh start; ANDROID_SERIAL with more than one)"
if "$adb" shell pm list packages "$MOBILE_APP_ID" | tr -d '\r' | grep -qx "package:$MOBILE_APP_ID"; then
    "$adb" uninstall "$MOBILE_APP_ID" > /dev/null || mobile_fail "adb could not uninstall the $MOBILE_APP_ID already on the device"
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
# Why: adb root restarts adbd, which drops a device attached by adb connect
# (the container emulator's 127.0.0.1: serial); it is attached again.
case "${ANDROID_SERIAL:-}" in
    127.0.0.1:*)
        for _ in $(seq 1 30); do
            "$adb" connect "$ANDROID_SERIAL" > /dev/null 2>&1 || true
            [ "$("$adb" get-state 2> /dev/null || true)" = device ] && break
            sleep 1
        done
        ;;
esac
"$adb" wait-for-device
[ "$("$adb" shell id -u | tr -d '\r')" = 0 ] || mobile_fail "adb root is refused on this device, and the release build trusts no authority but the system's; use an emulator system image that allows it"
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

python3 -I - "$repo/scripts/mobile/tour" "$adb" "$MOBILE_APP_ID" "$origin" "$code" "$work" << 'EOF' \
    || mobile_fail "the release APK did not sign in (last tree: $work/tree.xml)"
import os, sys
tour, adb, app_id, origin, code, work = sys.argv[1:7]
sys.path.insert(0, tour)
import drive, parity

findings = []
registry = parity.load_registry(parity.REPO, findings)
if findings or not registry:
    print("mobile: " + "; ".join(findings or ["no phone destination registry"]), file=sys.stderr)
    sys.exit(1)
shell = {"label": registry["drawer"]["label"], "match": "counted"}
device = drive.Device(adb, app_id)
status = 1
try:
    device.still()
    device.launch({})
    device.tap({"label": "Instance address"})
    device.act("input", "text", origin)
    device.tap({"label": "Continue"})
    device.wait({"label": "Use a pairing code"})
    device.tap({"label": "Use a pairing code"})
    device.tap({"label": "Pairing code"})
    device.act("input", "text", code)
    device.tap({"label": "Sign in", "last": True})
    try:
        device.wait({"label": "Trust"}, 20)
        device.tap({"label": "Trust"})
    except drive.Failed:
        pass
    device.wait(shell)
    status = 0
except drive.Failed as error:
    print("mobile: %s" % error, file=sys.stderr)
finally:
    with open(os.path.join(work, "tree.xml"), "w", encoding="utf-8") as handle:
        handle.write(device.window)
    device.unstill()
sys.exit(status)
EOF
"$adb" exec-out screencap -p > "$work/signed-in.png" || true
echo "mobile: the release APK from $origin$download_path installed, launched and signed in by pairing code (tree $work/tree.xml)"
