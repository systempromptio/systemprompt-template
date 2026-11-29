#!/usr/bin/env bash
# Build the Android app.
#   build-android.sh [assemble|check|connected|library|aar]
# Every mode starts with the Rust library step (shared/env.sh): the binding
# crate (core/) compiled with cargo-ndk for each Android ABI, with the
# MOBILE_FEATURES slices (all by default), into the :bindings Gradle module,
# and the Kotlin that calls it generated into the same module. Both are build
# output under android/bindings/build/; the app does not compile without them.
# assemble (the default): then `gradlew assembleDebug`; prints the debug
#   APK's path and size. Unsigned beyond the debug key.
# check: rustfmt and clippy over the binding crate, then `gradlew check`:
#   Android lint, ktlint, detekt and the JVM unit tests. Every warning is an
#   error.
# connected: then `gradlew connectedDebugAndroidTest` on the connected device
#   or emulator (just mobile-android-emulator starts one), each test in a
#   process of its own. The tests read core's scripted instance on this
#   machine (scripts/mobile/scripted-instance.sh), which this mode restarts so
#   its one-use pairing codes are fresh, and an HTTPS origin with a
#   self-signed certificate (openssl s_server on MOBILE_SELF_SIGNED_PORT,
#   8766), which it starts and stops. Both listen on MOBILE_INSTANCE_BIND
#   (127.0.0.1 by default; 0.0.0.0 for an emulator outside this host's
#   loopback); the origins the tests read are http(s)://10.0.2.2, or the
#   device's loopback over adb reverse when MOBILE_INSTANCE_ORIGIN is
#   http://127.0.0.1:<port> (the scripted instance then names itself so). MOBILE_TEST_LOGS names a directory for
#   the tests' logcat.
# library: the Rust library step alone.
# aar: then `gradlew :bindings:assembleRelease`: the library and its Kotlin as
#   one AAR; prints its path and size.
# MOBILE_RUST_PROFILE=release builds the library with the release profile
# (small and slow to build); the default is the dev profile.
# Needs JDK $MOBILE_JDK, an Android SDK with the platform, build tools and NDK
# toolchain.env names (scripts/mobile/android-sdk.sh --ndk installs them), the
# Rust targets it names (scripts/mobile/rust-targets.sh android) and
# cargo-ndk $MOBILE_CARGO_NDK.
set -euo pipefail
source "$(dirname "$0")/env.sh"
mode="${1:-assemble}"
case "$mode" in
    assemble | check | connected | library | aar) ;;
    *)
        echo "usage: build-android.sh [assemble|check|connected|library|aar]" >&2
        exit 2
        ;;
esac
[ -n "${ANDROID_HOME:-}" ] || mobile_fail "no Android SDK found: set ANDROID_HOME"
mobile_no_stale_jni
if [ "$mode" = check ]; then mobile_rust_lint; fi
mobile_rust_library_android
mobile_gradle_resolve
cd "$MOBILE_ROOT/android"
case "$mode" in
    assemble)
        ./gradlew --console=plain assembleDebug
        apk="$MOBILE_ROOT/android/app/build/outputs/apk/debug/app-debug.apk"
        [ -f "$apk" ] || mobile_fail "the build left no APK at $apk"
        echo "mobile: $apk ($(wc -c < "$apk" | tr -d ' ') bytes)"
        ;;
    check)
        ./gradlew --console=plain check
        ;;
    aar)
        ./gradlew --console=plain :bindings:assembleRelease
        aar="$MOBILE_ROOT/android/bindings/build/outputs/aar/bindings-release.aar"
        [ -f "$aar" ] || mobile_fail "the build left no AAR at $aar"
        echo "mobile: $aar ($(wc -c < "$aar" | tr -d ' ') bytes, features $MOBILE_FEATURES)"
        ;;
    connected)
        adb="$ANDROID_HOME/platform-tools/adb"
        instance="$MOBILE_ROOT/../../scripts/mobile/scripted-instance.sh"
        tls_port="${MOBILE_SELF_SIGNED_PORT:-8766}"
        tls_dir="$MOBILE_ROOT/android/app/build/self-signed"
        command -v openssl > /dev/null || mobile_fail "openssl is needed for the self-signed origin"
        bash "$instance" stop > /dev/null
        bash "$instance" start
        mkdir -p "$tls_dir"
        openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=10.0.2.2" \
            -keyout "$tls_dir/key.pem" -out "$tls_dir/cert.pem" > /dev/null 2>&1 \
            || mobile_fail "openssl could not make a self-signed certificate"
        openssl s_server -accept "${MOBILE_INSTANCE_BIND:-127.0.0.1}:$tls_port" -cert "$tls_dir/cert.pem" -key "$tls_dir/key.pem" -www \
            > "$tls_dir/s_server.log" 2>&1 < /dev/null &
        tls_pid=$!
        trap 'kill "$tls_pid" 2> /dev/null || true; bash "$instance" stop > /dev/null' EXIT
        origin="${MOBILE_INSTANCE_ORIGIN:-http://10.0.2.2:$MOBILE_INSTANCE_PORT}"
        tls_host=10.0.2.2
        # Why: a device that cannot reach this host at 10.0.2.2 (a device on a
        # cable, or an emulator in a container with no route back) reads both
        # servers at its own loopback over adb reverse instead.
        case "$origin" in
            http://127.0.0.1:*)
                tls_host=127.0.0.1
                "$adb" reverse "tcp:$MOBILE_INSTANCE_PORT" "tcp:$MOBILE_INSTANCE_PORT" > /dev/null \
                    && "$adb" reverse "tcp:$tls_port" "tcp:$tls_port" > /dev/null \
                    || mobile_fail "adb could not forward ports $MOBILE_INSTANCE_PORT and $tls_port to the device"
                ;;
        esac
        "$adb" logcat -c || true
        status=0
        ./gradlew --console=plain connectedDebugAndroidTest \
            "-Pandroid.testInstrumentationRunnerArguments.instance=$origin" \
            "-Pandroid.testInstrumentationRunnerArguments.selfSignedInstance=https://$tls_host:$tls_port" \
            || status=$?
        if [ -n "${MOBILE_TEST_LOGS:-}" ]; then
            mkdir -p "$MOBILE_TEST_LOGS"
            "$adb" logcat -d -s MobileInstrumented:I TestRunner:I > "$MOBILE_TEST_LOGS/instrumented-logcat.txt" || true
            cp "$tls_dir/s_server.log" "$MOBILE_TEST_LOGS/self-signed-s_server.log" || true
            cp -R "$MOBILE_ROOT/android/app/build/outputs/androidTest-results" "$MOBILE_TEST_LOGS/" 2> /dev/null || true
        fi
        exit "$status"
        ;;
    library) ;;
esac
