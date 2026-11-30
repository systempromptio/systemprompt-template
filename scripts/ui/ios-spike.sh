#!/usr/bin/env bash
# The iOS gate spike's commands, kept for the spike's record
# (docs/ui/ios-spike.md): the spike's shell is the iOS app now
# (extensions/mobile/ios), so each verb is the app's build script
# (extensions/mobile/shared/build-ios.sh, docs/ui/ios-app.md).
#
#   scripts/ui/ios-spike.sh rust              the Rust host library and the Swift bindings
#   scripts/ui/ios-spike.sh build             library + app (Debug), for the simulator
#   scripts/ui/ios-spike.sh test              library + app + XCTest and XCUITest on the simulator;
#                                             the result bundle and its screenshots land in
#                                             extensions/mobile/ios/build/
#   scripts/ui/ios-spike.sh run [args...]     build, install and launch on the simulator, print the
#                                             app's log (first-frame time) and save a screenshot;
#                                             `run -spike` mounts the spike's view
#
# Environment, as build-ios.sh reads it: IOS_SIM_ID (default the iPhone 17 Pro,
# iOS 26.3), IOS_SIM_TARGETS (default x86_64-apple-ios; add
# aarch64-apple-ios-sim on Apple silicon), CONFIG (Debug or Release),
# CARGO_TARGET_DIR (default extensions/ui/target).
set -euo pipefail
usage="usage: scripts/ui/ios-spike.sh rust|build|test|run [args]"
build="$(cd "$(dirname "$0")/../.." && pwd)/extensions/mobile/shared/build-ios.sh"
export IOS_SIM_ID="${IOS_SIM_ID:-E0EDA364-76F6-49FC-8CB3-8D94E807DA69}"
verb="${1:?$usage}"
shift
case "$verb" in
    rust) exec bash "$build" library ;;
    build | test | run) exec bash "$build" "$verb" "$@" ;;
    *)
        echo "$usage" >&2
        exit 2
        ;;
esac
