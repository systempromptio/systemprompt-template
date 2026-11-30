#!/usr/bin/env bash
# Build, test or run the iOS gate spike (extensions/ui/spikes/ios): the Rust
# host (extensions/ui/hosts/ios, crate systemprompt-ui-ios) as a static
# library for the simulator slice(s), then the Xcode app around it.
#
#   scripts/ui/ios-spike.sh rust              the static library only
#   scripts/ui/ios-spike.sh build             library + app (Debug)
#   scripts/ui/ios-spike.sh test              library + app + XCTest and XCUITest on the simulator;
#                                             the result bundle and its screenshots land in spikes/ios/build/
#   scripts/ui/ios-spike.sh run [args...]     build, install and launch on the simulator, print the
#                                             app's log (first-frame time) and save a screenshot
#
# Environment:
#   IOS_SIM_ID        simulator to use (default: the iPhone 17 Pro, iOS 26.3, of the spike's runs)
#   IOS_SIM_TARGETS   Rust targets lipo'd into the simulator library (default x86_64-apple-ios, an
#                     Intel Mac's simulator; add aarch64-apple-ios-sim on Apple silicon)
#   IOS_SIM_ARCHS     Xcode ARCHS for the simulator build (default x86_64)
#   CONFIG            Debug (default) or Release; Release builds the Rust library with --release
#   CARGO_TARGET_DIR  as for scripts/ui/cargo.sh (default extensions/ui/target)
#
# cargo runs from inside extensions/ui so rustup picks that workspace's
# toolchain (rust-toolchain.toml), as scripts/ui/cargo.sh does.
set -euo pipefail
usage="usage: scripts/ui/ios-spike.sh rust|build|test|run [args]"
root="$(cd "$(dirname "$0")/../.." && pwd)"
ui="$root/extensions/ui"
spike="$ui/spikes/ios"
sim="${IOS_SIM_ID:-E0EDA364-76F6-49FC-8CB3-8D94E807DA69}"
targets="${IOS_SIM_TARGETS:-x86_64-apple-ios}"
archs="${IOS_SIM_ARCHS:-x86_64}"
config="${CONFIG:-Debug}"
bundle_id="io.systemprompt.ui.spike.ios"
derived="$spike/build/derived"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ui/target}"
# Why: full debug info makes the simulator target directory about 7 GB and the
# static library close to 1 GB; line tables keep panic locations and
# backtraces at a fraction of that.
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-line-tables-only}"

if [ "$config" = "Release" ]; then profile=release; else profile=debug; fi

rust() {
    local libs=() flags=()
    [ "$profile" = release ] && flags=(--release)
    for target in $targets; do
        (cd "$ui" && cargo build --locked -p systemprompt-ui-ios --target "$target" ${flags[@]+"${flags[@]}"})
        libs+=("$CARGO_TARGET_DIR/$target/$profile/libsystemprompt_ui_ios.a")
    done
    local out="$spike/build/rust/iphonesimulator/$profile"
    mkdir -p "$out"
    if [ "${#libs[@]}" -eq 1 ]; then
        # Why: a debug library is close to 1 GB; a hard link costs no disk.
        ln -f "${libs[0]}" "$out/libsystemprompt_ui_ios.a" 2> /dev/null || cp "${libs[0]}" "$out/libsystemprompt_ui_ios.a"
    else
        lipo -create "${libs[@]}" -output "$out/libsystemprompt_ui_ios.a"
    fi
    echo "ios-spike: $out/libsystemprompt_ui_ios.a ($targets, $profile)"
}

xcode() {
    # Why: Xcode does not track the Rust static library as an input, so a
    # rebuilt library alone would not relink the app; dropping the linked
    # executable forces the link step.
    rm -f "$derived/Build/Products/$config-iphonesimulator/RuneSpike.app/RuneSpike"
    xcodebuild -project "$spike/RuneSpike.xcodeproj" -scheme RuneSpike -configuration "$config" \
        -destination "id=$sim" -derivedDataPath "$derived" \
        ARCHS="$archs" ONLY_ACTIVE_ARCH=YES "$@"
}

boot() {
    xcrun simctl bootstatus "$sim" -b > /dev/null
}

verb="${1:?$usage}"
shift
case "$verb" in
    rust) rust ;;
    build)
        rust
        xcode build
        ;;
    test)
        rust
        boot
        rm -rf "$spike/build/RuneSpike.xcresult" "$spike/build/attachments"
        status=0
        xcode test -resultBundlePath "$spike/build/RuneSpike.xcresult" "$@" || status=$?
        mkdir -p "$spike/build/attachments"
        xcrun xcresulttool export attachments --path "$spike/build/RuneSpike.xcresult" \
            --output-path "$spike/build/attachments" > /dev/null 2>&1 || true
        echo "ios-spike: result bundle $spike/build/RuneSpike.xcresult, attachments $spike/build/attachments"
        exit "$status"
        ;;
    run)
        rust
        xcode build
        boot
        app="$derived/Build/Products/$config-iphonesimulator/RuneSpike.app"
        xcrun simctl install "$sim" "$app"
        log="$spike/build/run.log"
        mkdir -p "$spike/build"
        xcrun simctl launch --terminate-running-process --stdout="$log" --stderr="$log" "$sim" "$bundle_id" "$@"
        sleep "${RUN_SECONDS:-8}"
        xcrun simctl io "$sim" screenshot "$spike/build/run.png" > /dev/null
        cat "$log"
        echo "ios-spike: log $log, screenshot $spike/build/run.png"
        ;;
    *)
        echo "$usage" >&2
        exit 2
        ;;
esac
