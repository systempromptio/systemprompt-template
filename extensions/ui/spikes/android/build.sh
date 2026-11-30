#!/usr/bin/env bash
# Builds the Android spike's debug APK: the Rust host for arm64-v8a and x86_64
# with the NDK's clang, then the Gradle module with Rune's Kotlin host and the
# spike's own activity.
#   extensions/ui/spikes/android/build.sh
# SPIKE_PROFILE=debug builds debug native code (default release); SPIKE_ABIS
# narrows the ABIs when disk is short.
# Needs ANDROID_HOME with platform 36, build tools 36.0.0 and NDK
# 29.0.14206865 (the mobile app's pins), a JDK 17, and the Rust targets
# aarch64-linux-android and x86_64-linux-android for extensions/ui's toolchain.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
ui="$(cd "$here/../.." && pwd)"
gradlew="$ui/../mobile/android/gradlew"
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
[ -d "$sdk" ] || { echo "ANDROID_HOME is not set" >&2; exit 1; }
ndk="$sdk/ndk/29.0.14206865"
[ -d "$ndk" ] || { echo "NDK 29.0.14206865 is not installed under $sdk" >&2; exit 1; }
bin="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
api=26
# Why: release is the default because it is what ships. A debug build keeps
# debug assertions everywhere but wgpu-types: there they turn on wgpu's
# InstanceFlags::DEBUG (InstanceFlags::from_build_config), wgpu-hal then names
# every Vulkan object, and the emulator's Vulkan driver crashes in
# vkSetDebugUtilsObjectNameEXT. Rune builds its instance without with_env(), so
# WGPU_DEBUG=0 cannot turn the flag off at run time.
profile="${SPIKE_PROFILE:-release}"
case "$profile" in
    release) profile_flag=(--release) ;;
    debug) profile_flag=(--config 'profile.dev.package.wgpu-types.debug-assertions=false') ;;
    *) echo "SPIKE_PROFILE is release or debug, not $profile" >&2; exit 1 ;;
esac
abis="${SPIKE_ABIS:-arm64-v8a:aarch64-linux-android x86_64:x86_64-linux-android}"

for pair in $abis; do
    abi="${pair%%:*}" target="${pair#*:}"
    env_target="${target//-/_}"
    upper="$(printf '%s' "$env_target" | tr '[:lower:]' '[:upper:]')"
    export "CC_${env_target}=$bin/${target}${api}-clang" "AR_${env_target}=$bin/llvm-ar"
    export "CARGO_TARGET_${upper}_LINKER=$bin/${target}${api}-clang"
    (cd "$ui" && cargo build --locked "${profile_flag[@]}" --target "$target" -p systemprompt-ui-android)
    out="$here/build/jniLibs/$abi"
    mkdir -p "$out"
    cp "${CARGO_TARGET_DIR:-$ui/target}/$target/$profile/libsystemprompt_ui_android.so" "$out/"
done

manifest="$(cd "$ui" && cargo metadata --format-version 1 --locked \
    | python3 -c 'import json,sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "rune"))')"
rune_src="$(dirname "$manifest")/android/src/main/java"
[ -d "$rune_src/dev/rune" ] || { echo "Rune's Kotlin host is not at $rune_src" >&2; exit 1; }

"$gradlew" -p "$here" --offline -Prune.android.src="$rune_src" assembleDebug
echo "APK: $here/build/outputs/apk/debug/ui-android-spike-debug.apk"
