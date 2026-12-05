#!/usr/bin/env bash
# Build, test, run or lint the iOS app (extensions/mobile/ios): a UIKit shell
# around the Rune phone, drawn by the Rust host extensions/ui/hosts/ios.
# macOS only: Xcode does not run anywhere else.
#   build-ios.sh [build|library|test|run|check] [xcodebuild args...]
# build (the default): the Rust library step (shared/env.sh,
#   mobile_rust_library_ios: the host's static library and the Swift bindings
#   generated from it), then `xcodebuild build` of the Mobile scheme for the
#   simulator (IOS_SIM_ID, else MOBILE_IOS_DESTINATION, else an iPhone 17 Pro),
#   unsigned, for the architectures the Rust step built.
# library: the Rust library step alone.
# test: the Rust library step, core's scripted instance (re)started on the
#   loopback (scripts/mobile/scripted-instance.sh, named
#   http://127.0.0.1:$MOBILE_INSTANCE_PORT, which the simulator shares with
#   this Mac), then `xcodebuild test` of the unit tests (MobileTests: the
#   bindings against that instance, the launch-screen colours, marked text
#   through the real text responder in the spike view) and the UI tests
#   (MobileUITests: the phone's sign-in at launch, the spike's field and
#   button through the accessibility elements, and one test per drawer
#   destination signed in to the scripted instance), signed to run locally,
#   since the Keychain refuses an unsigned app. The UI tests launch the app
#   with -reset-state, so a session the simulator kept is forgotten first.
#   The tests read the instance's address from MOBILE_INSTANCE; the
#   phone-against-an-instance UI test runs when SP_INSTANCE is set
#   (SP_PAIRING carries it through a pairing code, SP_CHAT on to a chat).
#   Every TEST_RUNNER_* variable set by the caller reaches the tests too.
#   The result bundle and its screenshots land in ios/build/.
# run [launch args]: build, install and launch on the simulator, print the
#   app's log (first-frame time) and save a screenshot to ios/build/run.png
#   (`run -spike` mounts the gate spike's view).
# check: SwiftLint (--strict) and swift-format (lint --strict) over the
#   sources, every warning an error.
# CONFIG=Release builds the Release configuration with the Rust release
# profile. Needs Xcode $MOBILE_XCODE_MIN or later and the iOS Rust targets for
# the UI workspace's toolchain.
set -euo pipefail
source "$(dirname "$0")/env.sh"
mode="${1:-build}"
[ "$#" -gt 0 ] && shift
if [ "$(uname -s)" != Darwin ]; then
    echo "mobile: the iOS app builds only on macOS (this is $(uname -s)); the Mobile workflow's macOS job builds it" >&2
    exit 1
fi
cd "$MOBILE_ROOT/ios"
config="${CONFIG:-Debug}"
[ "$config" = Release ] && export MOBILE_RUST_PROFILE="${MOBILE_RUST_PROFILE:-release}"
derived=build/DerivedData
app="$derived/Build/Products/$config-iphonesimulator/Mobile.app"
bundle_id="$MOBILE_APP_ID"
if [ -n "${IOS_SIM_ID:-}" ]; then
    destination="id=$IOS_SIM_ID"
else
    destination="${MOBILE_IOS_DESTINATION:-platform=iOS Simulator,name=iPhone 17 Pro,OS=26.3}"
fi

xcode() {
    local archs
    archs="$(mobile_ios_archs iphonesimulator)"
    [ -n "$archs" ] || mobile_fail "IOS_SIM_TARGETS names no simulator target"
    # Why: Xcode does not track the Rust static library as an input, so a
    # rebuilt library alone would not relink the app; dropping the linked
    # executable forces the link step.
    rm -f "$app/Mobile"
    xcodebuild \
        -project Mobile.xcodeproj \
        -scheme Mobile \
        -configuration "$config" \
        -destination "$destination" \
        -derivedDataPath "$derived" \
        ARCHS="$archs" ONLY_ACTIVE_ARCH=NO \
        "$@"
}

simulator() {
    local id
    id="$(xcrun simctl list devices available -j | python3 -c '
import json, re, sys
want = sys.argv[1]
fields = dict(f.split("=", 1) for f in want.split(",") if "=" in f)
for runtime, devices in json.load(sys.stdin)["devices"].items():
    version = re.sub(r"^.*iOS-", "", runtime).replace("-", ".")
    for d in devices:
        if "id" in fields and d["udid"] == fields["id"]:
            print(d["udid"]); sys.exit()
        if d["name"] == fields.get("name") and fields.get("OS", version) == version:
            print(d["udid"]); sys.exit()
' "$destination")"
    [ -n "$id" ] || mobile_fail "no available simulator matches $destination"
    xcrun simctl bootstatus "$id" -b > /dev/null
    echo "$id"
}

case "$mode" in
    build)
        mobile_rust_library_ios
        [ -n "${IOS_SIM_ID:-}${MOBILE_IOS_DESTINATION:-}" ] || destination="generic/platform=iOS Simulator"
        xcode CODE_SIGNING_ALLOWED=NO build "$@"
        echo "mobile: built $MOBILE_ROOT/ios/$app"
        ;;
    library)
        mobile_rust_library_ios
        ;;
    test)
        mobile_rust_library_ios
        sim="$(simulator)"
        destination="id=$sim"
        # Why: on an Apple-silicon Mac one simulator matches both arm64 and
        # x86_64, and xcodebuild takes arm64; the UI test runner then runs as
        # arm64 and cannot load a test bundle built only for the simulator
        # architecture the Rust library was built for, so a single built
        # architecture is named in the destination.
        test_archs="$(mobile_ios_archs iphonesimulator)"
        case "$test_archs" in
            *" "*) ;;
            ?*) destination="$destination,arch=$test_archs" ;;
        esac
        # Why: a pairing code redeems once, so each run starts a fresh instance.
        bash "$MOBILE_ROOT/../../scripts/mobile/scripted-instance.sh" stop
        MOBILE_INSTANCE_ORIGIN="http://127.0.0.1:$MOBILE_INSTANCE_PORT" \
            bash "$MOBILE_ROOT/../../scripts/mobile/scripted-instance.sh" start
        rm -rf build/Mobile.xcresult build/attachments
        # Why: xcodebuild hands TEST_RUNNER_* to the test runner without the
        # prefix; an empty value would still name an instance, so only a set
        # one is passed.
        export TEST_RUNNER_MOBILE_INSTANCE="http://127.0.0.1:$MOBILE_INSTANCE_PORT"
        for name in SP_INSTANCE SP_PAIRING SP_CHAT; do
            if [ -n "${!name:-}" ]; then export "TEST_RUNNER_$name=${!name}"; fi
        done
        env | grep -o '^TEST_RUNNER_[A-Z_]*' | sort | sed 's/^/mobile: the tests read /' || true
        status=0
        xcode CODE_SIGN_IDENTITY=- -resultBundlePath build/Mobile.xcresult test "$@" || status=$?
        mkdir -p build/attachments
        xcrun xcresulttool export attachments --path build/Mobile.xcresult \
            --output-path build/attachments > /dev/null 2>&1 || true
        echo "mobile: result bundle $MOBILE_ROOT/ios/build/Mobile.xcresult, attachments $MOBILE_ROOT/ios/build/attachments"
        exit "$status"
        ;;
    run)
        mobile_rust_library_ios
        sim="$(simulator)"
        destination="id=$sim"
        xcode CODE_SIGN_IDENTITY=- build
        xcrun simctl install "$sim" "$app"
        log=build/run.log
        xcrun simctl launch --terminate-running-process --stdout="$log" --stderr="$log" "$sim" "$bundle_id" "$@"
        sleep "${RUN_SECONDS:-8}"
        xcrun simctl io "$sim" screenshot build/run.png > /dev/null
        cat "$log"
        echo "mobile: log $MOBILE_ROOT/ios/$log, screenshot $MOBILE_ROOT/ios/build/run.png"
        ;;
    check)
        swiftlint="build/tools/swiftlint"
        [ -x "$swiftlint" ] || swiftlint="$(command -v swiftlint || true)"
        [ -n "$swiftlint" ] || { echo "mobile: SwiftLint is not installed (just mobile-ios-tools)" >&2; exit 1; }
        "$swiftlint" lint --strict --config .swiftlint.yml
        xcrun swift-format lint --strict --recursive --configuration .swift-format App Rune Tests UITests
        ;;
    *)
        echo "usage: build-ios.sh [build|library|test|run|check] [args...]" >&2
        exit 2
        ;;
esac
