#!/usr/bin/env bash
# Make a throwaway release keystore for local and dry-run release builds.
#   release-keystore.sh [--force]
# Writes extensions/mobile/android/.signing/throwaway-release.jks (PKCS12, one
# RSA 3072 key, alias "throwaway", random password) and
# extensions/mobile/android/keystore.properties naming it, which the release
# build reads (shared/build-android.sh release). Both are ignored by git and
# never leave this machine; the key proves the signing path, it is not the
# publisher's identity, and an APK signed with it cannot update one signed
# with the real key. Refuses to replace a keystore.properties it did not
# write, and keeps an existing throwaway unless --force is given.
# Needs keytool (the JDK).
set -euo pipefail
source "$(dirname "$0")/../../extensions/mobile/shared/env.sh"
android="$MOBILE_ROOT/android"
dir="$android/.signing"
store="$dir/throwaway-release.jks"
properties="$android/keystore.properties"
alias=throwaway
marker="# written by scripts/mobile/release-keystore.sh"
force=0
case "${1:-}" in
    "") ;;
    --force) force=1 ;;
    *)
        echo "usage: release-keystore.sh [--force]" >&2
        exit 2
        ;;
esac
command -v keytool > /dev/null || mobile_fail "keytool is not on PATH (it ships with JDK $MOBILE_JDK)"
if [ -f "$properties" ] && ! grep -qxF "$marker" "$properties"; then
    mobile_fail "$properties exists and names another keystore; move it aside to make a throwaway one"
fi
if [ -f "$store" ] && [ -f "$properties" ] && [ "$force" -eq 0 ]; then
    echo "mobile: the throwaway keystore is already at $store (--force replaces it)"
    exit 0
fi
password="$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')"
[ "${#password}" -eq 48 ] || mobile_fail "could not read random bytes for the password"
rm -f "$store"
mkdir -p "$dir"
chmod 700 "$dir"
keytool -genkeypair -noprompt -keystore "$store" -storetype PKCS12 \
    -storepass "$password" -keypass "$password" -alias "$alias" \
    -keyalg RSA -keysize 3072 -validity 30 \
    -dname "CN=Throwaway release key, O=Not for distribution" > /dev/null
chmod 600 "$store"
umask 077
cat > "$properties" << EOF
$marker
storeFile=.signing/throwaway-release.jks
storePassword=$password
keyAlias=$alias
keyPassword=$password
EOF
echo "mobile: throwaway keystore at $store, named by $properties (both untracked)"
