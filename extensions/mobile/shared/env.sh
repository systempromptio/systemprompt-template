# shellcheck shell=bash
# Sourced by the mobile scripts: loads toolchain.env and finds the Android SDK.
# Sets MOBILE_ROOT (extensions/mobile), every MOBILE_* pin, and ANDROID_HOME
# when it is unset and the SDK sits in its default place for this system, and
# defines the native step of each platform's build. MOBILE_INSTANCE_PORT
# is where the scripted instance (scripts/mobile/scripted-instance.sh) listens;
# set it to move it.
MOBILE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
set -a
# shellcheck source=toolchain.env
source "$MOBILE_ROOT/shared/toolchain.env"
set +a

if [ -z "${ANDROID_HOME:-}" ]; then
    for candidate in "${ANDROID_SDK_ROOT:-}" "$HOME/Android/Sdk" "$HOME/Library/Android/sdk"; do
        if [ -n "$candidate" ] && [ -d "$candidate" ]; then
            export ANDROID_HOME="$candidate"
            break
        fi
    done
fi

# The one native library and where the Android build puts what it makes of it.
# The Rune host (extensions/ui/hosts/android, crate systemprompt-ui-android, in
# the UI workspace) links the binding crate (core/, an ordinary Rust library
# there) and so carries the whole UniFFI surface; Rune's Kotlin activity loads
# it by name. The :bindings Gradle module (android/bindings) packages the
# library per ABI, the Kotlin generated from it and Rune's Kotlin at the rev
# the UI workspace pins, all under that module's build/ and never tracked. The
# generator is the binding crate's own uniffi-bindgen, built for this machine.
# Every feature slice the binding crate offers is linked: the host depends on
# it with its default features, so there is no per-build selection.
MOBILE_CORE="$MOBILE_ROOT/core"
MOBILE_UI="$(cd "$MOBILE_ROOT/../ui" && pwd)"
MOBILE_HOST_CRATE=systemprompt-ui-android
MOBILE_LIBRARY=systemprompt_ui_android
MOBILE_ANDROID_JNILIBS="$MOBILE_ROOT/android/bindings/build/rust/jniLibs"
MOBILE_ANDROID_BINDINGS="$MOBILE_ROOT/android/bindings/build/generated/uniffi/kotlin"
MOBILE_ANDROID_RUNE_KOTLIN="$MOBILE_ROOT/android/bindings/build/rune/kotlin"
MOBILE_INSTANCE_PORT="${MOBILE_INSTANCE_PORT:-8765}"

mobile_fail() {
    echo "mobile: $1" >&2
    exit 1
}

# mobile_sha256 FILE: the file's SHA-256 in lower-case hex, with sha256sum
# (Linux) or shasum (macOS), whichever this machine has.
mobile_sha256() {
    if command -v sha256sum > /dev/null; then
        sha256sum "$1" | cut -d ' ' -f 1
    elif command -v shasum > /dev/null; then
        shasum -a 256 "$1" | cut -d ' ' -f 1
    else
        mobile_fail "neither sha256sum nor shasum is installed"
    fi
}

# mobile_no_stale_jni: refuses native libraries under app/src/main/jniLibs.
# Nothing writes there now; one left by an older layout is packaged ahead of
# the library :bindings builds, and every test fails with UnsatisfiedLinkError.
mobile_no_stale_jni() {
    local dir="$MOBILE_ROOT/android/app/src/main/jniLibs" stale
    [ -d "$dir" ] || return 0
    stale="$(find "$dir" -name '*.so' | head -n 5)"
    [ -z "$stale" ] || mobile_fail "remove $dir: its native libraries shadow the one :bindings builds (UnsatisfiedLinkError at run time): $(echo "$stale" | tr '\n' ' ')"
}

# mobile_gradle_resolve: resolves the Android build's plugins and dependencies
# before a build, retrying (3 attempts, 10 s then 20 s apart) only when the
# output names a repository fault; any other failure ends at once with its
# status, and a fault that persists fails after the third attempt.
mobile_gradle_resolve() {
    local attempt=1 status log
    log="$(mktemp)"
    while :; do
        status=0
        (cd "$MOBILE_ROOT/android" && ./gradlew --console=plain -q :app:dependencies --configuration debugRuntimeClasspath) \
            > "$log" 2>&1 || status=$?
        if [ "$status" -eq 0 ]; then
            rm -f "$log"
            return 0
        fi
        if [ "$attempt" -ge 3 ] || ! grep -qE 'was not found|Could not resolve|Could not GET|Could not HEAD|timed out|Connection reset' "$log"; then
            cat "$log" >&2
            rm -f "$log"
            mobile_fail "Gradle could not resolve the build's plugins and dependencies (attempt $attempt, status $status)"
        fi
        echo "mobile: dependency resolution hit a repository fault (attempt $attempt of 3); retrying in $((attempt * 10)) s" >&2
        grep -E 'was not found|Could not resolve|Could not GET|Could not HEAD|timed out|Connection reset' "$log" | head -n 3 >&2
        sleep $((attempt * 10))
        attempt=$((attempt + 1))
    done
}

# The native step of the Android build: the host crate compiled for every ABI
# in MOBILE_RUST_TARGETS_ANDROID into the :bindings module's jniLibs; the
# Kotlin generated from one of those libraries by the binding crate's
# generator (both annotated surfaces it links: uniffi.systemprompt_mobile and
# uniffi.systemprompt_mobile_app, loading lib$MOBILE_LIBRARY.so); and Rune's
# Kotlin host copied from the checkout cargo resolved for the UI workspace, so
# the activity and the Rust side come from the same rev.
# MOBILE_RUST_PROFILE picks the cargo profile: dev (the default) or phone (the
# UI workspace's small build for the phone, [profile.phone] in
# extensions/ui/Cargo.toml). cargo-ndk copies each library from the path cargo
# reports for it (target/<triple>/<profile>/), and the generator reads that
# copy, so no path here names the profile directory.
mobile_native_android() {
    local profile="${MOBILE_RUST_PROFILE:-dev}" ndk target manifest rune_src library
    local -a targets=() flags=(--locked -p "$MOBILE_HOST_CRATE")
    [ -n "${ANDROID_HOME:-}" ] || mobile_fail "no Android SDK found: set ANDROID_HOME"
    ndk="$ANDROID_HOME/ndk/$MOBILE_ANDROID_NDK"
    [ -d "$ndk" ] || mobile_fail "the NDK $MOBILE_ANDROID_NDK is not installed (just mobile-android-sdk --ndk)"
    [ "$(cargo ndk --version 2> /dev/null)" = "cargo-ndk $MOBILE_CARGO_NDK" ] \
        || mobile_fail "cargo-ndk $MOBILE_CARGO_NDK is not installed (cargo install cargo-ndk --version $MOBILE_CARGO_NDK --locked)"
    command -v python3 > /dev/null || mobile_fail "python3 is needed to find Rune's Kotlin host"
    case "$profile" in
        # Why: debug assertions in wgpu-types turn on wgpu's InstanceFlags::DEBUG,
        # wgpu-hal then names every Vulkan object, and the emulator's Vulkan
        # driver crashes doing it (docs/ui/android-spike.md); every other crate
        # keeps its debug assertions.
        dev) flags+=(--config 'profile.dev.package.wgpu-types.debug-assertions=false') ;;
        phone) flags+=(--profile phone) ;;
        *) mobile_fail "MOBILE_RUST_PROFILE is '$profile'; it is dev or phone" ;;
    esac
    for target in $(printf '%s' "$MOBILE_RUST_TARGETS_ANDROID" | tr ',' ' '); do
        targets+=(--target "$target")
    done
    rm -rf "$MOBILE_ANDROID_JNILIBS" "$MOBILE_ANDROID_BINDINGS" "$MOBILE_ANDROID_RUNE_KOTLIN"
    (
        cd "$MOBILE_UI"
        export CARGO_TARGET_DIR="$MOBILE_UI/target" ANDROID_NDK_HOME="$ndk"
        cargo ndk "${targets[@]}" --platform "$MOBILE_ANDROID_MIN_SDK" --output-dir "$MOBILE_ANDROID_JNILIBS" \
            build "${flags[@]}"
    )
    library="$(find "$MOBILE_ANDROID_JNILIBS" -name "lib$MOBILE_LIBRARY.so" | sort | head -1)"
    [ -n "$library" ] || mobile_fail "the build left no lib$MOBILE_LIBRARY.so under $MOBILE_ANDROID_JNILIBS"
    (
        cd "$MOBILE_CORE"
        export CARGO_TARGET_DIR="$MOBILE_CORE/target"
        cargo run --locked --quiet --features cli --bin uniffi-bindgen -- \
            generate --library --language kotlin --no-format --config "$MOBILE_CORE/uniffi-android.toml" \
            --out-dir "$MOBILE_ANDROID_BINDINGS" "$library"
    ) || mobile_fail "the Kotlin bindings could not be generated from $library"
    manifest="$(cd "$MOBILE_UI" && cargo metadata --format-version 1 --locked \
        | python3 -I -c 'import json, sys; print(next(p["manifest_path"] for p in json.load(sys.stdin)["packages"] if p["name"] == "rune"))')" \
        || mobile_fail "cargo metadata names no rune package in the UI workspace"
    rune_src="$(dirname "$manifest")/android/src/main/java"
    [ -d "$rune_src/dev/rune" ] || mobile_fail "Rune's Kotlin host is not at $rune_src/dev/rune"
    mkdir -p "$MOBILE_ANDROID_RUNE_KOTLIN"
    cp -R "$rune_src/dev" "$MOBILE_ANDROID_RUNE_KOTLIN/"
    find "$MOBILE_ANDROID_JNILIBS" -name "lib$MOBILE_LIBRARY.so" | sort | while read -r library; do
        echo "mobile: $library ($(wc -c < "$library" | tr -d ' ') bytes, $profile)"
    done
    echo "mobile: Kotlin bindings generated into $MOBILE_ANDROID_BINDINGS"
    echo "mobile: Rune's Kotlin host copied from $rune_src into $MOBILE_ANDROID_RUNE_KOTLIN"
}

# The release signing input the Gradle build reads (app/build.gradle.kts): the
# four MOBILE_ANDROID_* variables, or android/keystore.properties. Fails
# naming what to set, before any native build starts.
mobile_release_signing() {
    local name missing=()
    if [ -f "$MOBILE_ROOT/android/keystore.properties" ]; then return 0; fi
    for name in MOBILE_ANDROID_KEYSTORE MOBILE_ANDROID_KEYSTORE_PASSWORD MOBILE_ANDROID_KEY_ALIAS MOBILE_ANDROID_KEY_PASSWORD; do
        [ -n "${!name:-}" ] || missing+=("$name")
    done
    [ "${#missing[@]}" -eq 0 ] && [ -f "$MOBILE_ANDROID_KEYSTORE" ] && return 0
    mobile_fail "the release build has no signing input: set MOBILE_ANDROID_KEYSTORE (an existing keystore file), MOBILE_ANDROID_KEYSTORE_PASSWORD, MOBILE_ANDROID_KEY_ALIAS and MOBILE_ANDROID_KEY_PASSWORD, or write extensions/mobile/android/keystore.properties (scripts/mobile/release-keystore.sh makes a throwaway keystore and that file)"
}

# Formatting and clippy over the binding crate, every warning an error.
# Clippy runs for one Android target, so the JNI module is linted too.
mobile_rust_lint() {
    local ndk target
    [ -n "${ANDROID_HOME:-}" ] || mobile_fail "no Android SDK found: set ANDROID_HOME"
    ndk="$ANDROID_HOME/ndk/$MOBILE_ANDROID_NDK"
    [ -d "$ndk" ] || mobile_fail "the NDK $MOBILE_ANDROID_NDK is not installed (just mobile-android-sdk --ndk)"
    target="${MOBILE_RUST_TARGETS_ANDROID##*,}"
    (
        cd "$MOBILE_CORE"
        export CARGO_TARGET_DIR="$MOBILE_CORE/target" ANDROID_NDK_HOME="$ndk"
        cargo fmt --all -- --check
        cargo ndk --target "$target" --platform "$MOBILE_ANDROID_MIN_SDK" clippy --locked -- -D warnings
    )
}

# The Rust library step of the iOS build, all of it under ios/build/rust and
# never tracked: the binding crate compiled as a static library for every
# target in MOBILE_RUST_TARGETS_IOS with the MOBILE_FEATURES slices; the Swift
# the crate's own generator writes from it, compiled into the
# MOBILE_IOS_MODULE module for each target (Swift 5 language mode, so the
# generated code is never held to the app's Swift 6 checks); each target's
# Rust and Swift archived together; and one XCFramework, a device slice and a
# simulator slice holding every simulator architecture (an Intel Mac's
# simulator runs x86_64), each with the C headers, the module map and the
# Swift module in its Headers. MOBILE_IOS_XCCONFIG, written beside it, is what
# xcodebuild is given (-xcconfig): the app target force-loads the slice of
# the SDK it builds for, so the app carries the whole surface its tests call,
# and every target finds the module. MOBILE_RUST_PROFILE picks the cargo
# profile: dev (the default) or release.
MOBILE_IOS_MODULE=SystempromptMobile
MOBILE_IOS_RUST="$MOBILE_ROOT/ios/build/rust"
MOBILE_IOS_XCFRAMEWORK="$MOBILE_IOS_RUST/$MOBILE_IOS_MODULE.xcframework"
MOBILE_IOS_XCCONFIG="$MOBILE_IOS_RUST/Rust.xcconfig"

# mobile_ios_target_facts TARGET: prints the Swift target triple, the SDK and
# the XCFramework slice (device or simulator) of one Rust iOS target.
mobile_ios_target_facts() {
    case "$1" in
        aarch64-apple-ios) echo "arm64-apple-ios$MOBILE_IOS_MIN iphoneos device" ;;
        aarch64-apple-ios-sim) echo "arm64-apple-ios$MOBILE_IOS_MIN-simulator iphonesimulator simulator" ;;
        x86_64-apple-ios) echo "x86_64-apple-ios$MOBILE_IOS_MIN-simulator iphonesimulator simulator" ;;
        *) mobile_fail "MOBILE_RUST_TARGETS_IOS names '$1'; the iOS targets are aarch64-apple-ios, aarch64-apple-ios-sim and x86_64-apple-ios" ;;
    esac
}

mobile_rust_library_ios() {
    local profile="${MOBILE_RUST_PROFILE:-dev}" dir swift_opt flag target triple sdk slice out library module
    local generated="$MOBILE_IOS_RUST/generated" headers="$MOBILE_IOS_RUST/headers"
    local -a flags=(--locked) features=() sources=() slice_args=() slice_libs=()
    [ "$(uname -s)" = Darwin ] || mobile_fail "the iOS library builds only on macOS (this is $(uname -s))"
    case "$profile" in
        dev) dir=debug swift_opt=-Onone ;;
        release) flags+=(--release) dir=release swift_opt=-O ;;
        *) mobile_fail "MOBILE_RUST_PROFILE is '$profile'; it is dev or release" ;;
    esac
    # Why: run once in this shell first, so a bad MOBILE_FEATURES stops the
    # build instead of failing inside the process substitution.
    mobile_feature_flags > /dev/null
    while IFS= read -r flag; do
        [ -n "$flag" ] && features+=("$flag")
    done < <(mobile_feature_flags)
    local installed
    installed="$(cd "$MOBILE_CORE" && rustup target list --installed)"
    for target in $(printf '%s' "$MOBILE_RUST_TARGETS_IOS" | tr ',' ' '); do
        mobile_ios_target_facts "$target" > /dev/null
        printf '%s\n' "$installed" | grep -qxF "$target" \
            || mobile_fail "the Rust target $target is not installed for the pinned toolchain (just mobile-rust-targets ios)"
    done
    rm -rf "$MOBILE_IOS_RUST"
    mkdir -p "$generated" "$headers"
    (
        cd "$MOBILE_CORE"
        # Why: three targets' incremental caches are near a gigabyte each and
        # buy nothing for a crate that only re-exports.
        export CARGO_TARGET_DIR="$MOBILE_CORE/target" IPHONEOS_DEPLOYMENT_TARGET="$MOBILE_IOS_MIN" CARGO_INCREMENTAL=0
        for target in $(printf '%s' "$MOBILE_RUST_TARGETS_IOS" | tr ',' ' '); do
            cargo rustc "${flags[@]}" --lib --crate-type staticlib --target "$target" ${features[@]+"${features[@]}"}
        done
        library="$MOBILE_CORE/target/${MOBILE_RUST_TARGETS_IOS%%,*}/$dir/lib$MOBILE_LIBRARY.a"
        [ -f "$library" ] || mobile_fail "the build left no $library"
        cargo run --locked --quiet --features cli --bin uniffi-bindgen -- \
            generate --language swift --no-format --config "$MOBILE_CORE/uniffi-ios.toml" \
            --out-dir "$generated" "$library"
    )
    cp "$generated"/*.h "$headers/"
    cat "$generated"/*.modulemap > "$headers/module.modulemap"
    for flag in "$generated"/*.swift; do sources+=("$flag"); done
    [ "${#sources[@]}" -gt 0 ] || mobile_fail "the generator wrote no Swift into $generated"
    for target in $(printf '%s' "$MOBILE_RUST_TARGETS_IOS" | tr ',' ' '); do
        read -r triple sdk slice < <(mobile_ios_target_facts "$target")
        out="$MOBILE_IOS_RUST/$target"
        module="$MOBILE_IOS_RUST/$slice/Headers/$MOBILE_IOS_MODULE.swiftmodule/${triple%"$MOBILE_IOS_MIN"*}${triple##*"$MOBILE_IOS_MIN"}"
        mkdir -p "$out" "${module%/*}"
        # Why: xcodebuild -create-xcframework refuses a Swift module without
        # its textual interface, which only library evolution emits.
        xcrun --sdk "$sdk" swiftc -target "$triple" -module-name "$MOBILE_IOS_MODULE" \
            -parse-as-library -swift-version 5 "$swift_opt" -g -I "$headers" \
            -enable-library-evolution -emit-library -static -o "$out/libswift.a" \
            -emit-module -emit-module-path "$module.swiftmodule" \
            -emit-module-interface-path "$module.swiftinterface" \
            "${sources[@]}"
        xcrun libtool -static -no_warning_for_no_symbols -o "$out/lib$MOBILE_IOS_MODULE.a" \
            "$MOBILE_CORE/target/$target/$dir/lib$MOBILE_LIBRARY.a" "$out/libswift.a"
    done
    for slice in device simulator; do
        slice_libs=()
        for target in $(printf '%s' "$MOBILE_RUST_TARGETS_IOS" | tr ',' ' '); do
            [ "$(mobile_ios_target_facts "$target" | cut -d' ' -f3)" = "$slice" ] \
                && slice_libs+=("$MOBILE_IOS_RUST/$target/lib$MOBILE_IOS_MODULE.a")
        done
        [ "${#slice_libs[@]}" -gt 0 ] || continue
        cp "$headers"/* "$MOBILE_IOS_RUST/$slice/Headers/"
        xcrun lipo -create "${slice_libs[@]}" -output "$MOBILE_IOS_RUST/$slice/lib$MOBILE_IOS_MODULE.a"
        rm -f "${slice_libs[@]}"
        slice_args+=(-library "$MOBILE_IOS_RUST/$slice/lib$MOBILE_IOS_MODULE.a" -headers "$MOBILE_IOS_RUST/$slice/Headers")
    done
    xcodebuild -create-xcframework "${slice_args[@]}" -output "$MOBILE_IOS_XCFRAMEWORK" > /dev/null
    # Why: a debug archive is a quarter of a gigabyte per architecture; only
    # the XCFramework's copies are kept.
    for target in $(printf '%s' "$MOBILE_RUST_TARGETS_IOS" | tr ',' ' '); do
        rm -rf "${MOBILE_IOS_RUST:?}/$target"
    done
    rm -rf "$MOBILE_IOS_RUST/device" "$MOBILE_IOS_RUST/simulator"
    mobile_ios_xcconfig
    find "$MOBILE_IOS_XCFRAMEWORK" -name "lib$MOBILE_IOS_MODULE.a" | sort | while read -r library; do
        echo "mobile: $library ($(xcrun lipo -archs "$library"), $(wc -c < "$library" | tr -d ' ') bytes, $profile, features $MOBILE_FEATURES)"
    done
    echo "mobile: Swift bindings generated into $generated and compiled as the $MOBILE_IOS_MODULE module; xcodebuild settings in $MOBILE_IOS_XCCONFIG"
}

# mobile_ios_xcconfig: writes MOBILE_IOS_XCCONFIG for the XCFramework just
# built. The slice is chosen by the SDK being built for; only the app target
# (Mobile) links it, and its tests reach it through the app (BUNDLE_LOADER),
# so the library is in the process once.
mobile_ios_xcconfig() {
    local device simulator
    device="$(find "$MOBILE_IOS_XCFRAMEWORK" -mindepth 1 -maxdepth 1 -type d -name 'ios-*' ! -name '*-simulator' | head -1)"
    simulator="$(find "$MOBILE_IOS_XCFRAMEWORK" -mindepth 1 -maxdepth 1 -type d -name 'ios-*-simulator' | head -1)"
    # Why: the $(…) in the single-quoted lines are xcconfig references that
    # xcodebuild expands, not shell.
    # shellcheck disable=SC2016
    {
        echo "// Written by extensions/mobile/shared/env.sh (mobile_rust_library_ios); never tracked."
        [ -n "$device" ] && echo "MOBILE_RUST_SLICE[sdk=iphoneos*] = $device"
        [ -n "$simulator" ] && echo "MOBILE_RUST_SLICE[sdk=iphonesimulator*] = $simulator"
        echo 'SWIFT_INCLUDE_PATHS = $(inherited) $(MOBILE_RUST_SLICE)/Headers'
        echo "MOBILE_RUST_LINK_Mobile = -force_load \$(MOBILE_RUST_SLICE)/lib$MOBILE_IOS_MODULE.a -framework Security -framework SystemConfiguration"
        echo 'OTHER_LDFLAGS = $(inherited) $(MOBILE_RUST_LINK_$(TARGET_NAME))'
    } > "$MOBILE_IOS_XCCONFIG"
}
