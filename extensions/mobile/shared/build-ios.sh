#!/usr/bin/env bash
# Build the iOS app. macOS only: Xcode does not run anywhere else.
#   build-ios.sh [build|library|test|check]
# build (the default): the Rust library step (shared/env.sh,
#   mobile_rust_library_ios: the static libraries, the XCFramework and the
#   generated Swift), then `xcodebuild build` of the Mobile scheme for the
#   simulator, unsigned, linking the library into the app.
# library: the Rust library step alone.
# test: the Rust library step, core's scripted instance (re)started on the
#   loopback (scripts/mobile/scripted-instance.sh, named
#   http://127.0.0.1:$MOBILE_INSTANCE_PORT, which the simulator shares with
#   this Mac), then `xcodebuild test` of the unit tests (MobileTests) on
#   MOBILE_IOS_DESTINATION (an iPhone 17 Pro simulator by default), signed to
#   run locally, since the Keychain refuses an unsigned app. The tests read
#   the instance's address from MOBILE_INSTANCE.
# check: SwiftLint (--strict) and swift-format (lint --strict) over the
#   sources, every warning an error.
# Needs Xcode $MOBILE_XCODE_MIN or later and the iOS Rust targets
# (just mobile-rust-targets ios).
set -euo pipefail
source "$(dirname "$0")/env.sh"
mode="${1:-build}"
if [ "$(uname -s)" != Darwin ]; then
    echo "mobile: the iOS app builds only on macOS (this is $(uname -s)); the Mobile workflow's macOS job builds it" >&2
    exit 1
fi
cd "$MOBILE_ROOT/ios"
case "$mode" in
    build)
        mobile_rust_library_ios
        xcodebuild \
            -project Mobile.xcodeproj \
            -scheme Mobile \
            -configuration Debug \
            -sdk iphonesimulator \
            -destination "generic/platform=iOS Simulator" \
            -derivedDataPath build/DerivedData \
            -xcconfig "$MOBILE_IOS_XCCONFIG" \
            CODE_SIGNING_ALLOWED=NO \
            build
        echo "mobile: built $MOBILE_ROOT/ios/build/DerivedData/Build/Products/Debug-iphonesimulator/Mobile.app with $MOBILE_IOS_XCFRAMEWORK linked in"
        ;;
    library)
        mobile_rust_library_ios
        ;;
    test)
        mobile_rust_library_ios
        # Why: a pairing code redeems once, so each run starts a fresh instance.
        bash "$MOBILE_ROOT/../../scripts/mobile/scripted-instance.sh" stop
        MOBILE_INSTANCE_ORIGIN="http://127.0.0.1:$MOBILE_INSTANCE_PORT" \
            bash "$MOBILE_ROOT/../../scripts/mobile/scripted-instance.sh" start
        TEST_RUNNER_MOBILE_INSTANCE="http://127.0.0.1:$MOBILE_INSTANCE_PORT" xcodebuild \
            -project Mobile.xcodeproj \
            -scheme Mobile \
            -configuration Debug \
            -destination "${MOBILE_IOS_DESTINATION:-platform=iOS Simulator,name=iPhone 17 Pro}" \
            -derivedDataPath build/DerivedData \
            -xcconfig "$MOBILE_IOS_XCCONFIG" \
            -only-testing:MobileTests \
            CODE_SIGN_IDENTITY=- \
            test
        ;;
    check)
        swiftlint="build/tools/swiftlint"
        [ -x "$swiftlint" ] || swiftlint="$(command -v swiftlint || true)"
        [ -n "$swiftlint" ] || { echo "mobile: SwiftLint is not installed (just mobile-ios-tools)" >&2; exit 1; }
        "$swiftlint" lint --strict --config .swiftlint.yml
        xcrun swift-format lint --strict --recursive --configuration .swift-format App Design Features Tests UITests
        ;;
    *)
        echo "usage: build-ios.sh [build|library|test|check]" >&2
        exit 2
        ;;
esac
