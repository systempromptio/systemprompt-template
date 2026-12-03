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
        # driver crashes doing it; every other crate keeps its debug assertions.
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
# Clippy runs for one Android target, so the JNI module is linted too, and
# again over the Rune host in the UI workspace for that target, so its JNI
# export and the Android halves of its device and GPU code are linted as the
# library is built, not only on the host's own target.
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
    (
        cd "$MOBILE_UI"
        export CARGO_TARGET_DIR="$MOBILE_UI/target" ANDROID_NDK_HOME="$ndk"
        cargo ndk --target "$target" --platform "$MOBILE_ANDROID_MIN_SDK" \
            clippy -p systemprompt-ui-android --locked -- -D warnings
    )
}

# The Rust library step of the iOS build, all of it under ios/build/rust and
# never tracked. The app's one native library is the Rune iOS host
# (extensions/ui/hosts/ios, crate systemprompt-ui-ios, in the UI workspace): it
# mounts the phone shell and links core's systemprompt-mobile with every
# feature slice, so it carries the whole UniFFI surface, as the Android host
# does. It is built as a static library for each target mobile_ios_targets
# names. The Swift the binding crate's own generator writes from that library
# is compiled into the MOBILE_IOS_MODULE module (Swift 5 language mode, so the
# generated code is never held to the app's Swift 6 checks) as a Swift-only
# archive: it calls the host library's symbols and carries no Rust of its own,
# so one copy of systemprompt-mobile is linked. Per SDK, under
# build/rust/<sdk>: lib$MOBILE_IOS_HOST_LIBRARY.a (the host, a hard link to
# cargo's output when there is one target), lib$MOBILE_IOS_MODULE.a and
# include/ (the C header, its module map and the Swift module). The Xcode
# project reads them from there (MOBILE_RUST_DIR): the app links the host and
# force-loads the Swift archive, and its tests reach the bindings through the
# app (BUNDLE_LOADER). MOBILE_RUST_PROFILE picks the cargo profile: dev (the
# default, line tables only: full debug info makes the debug library close to
# 1 GB) or release. CARGO_TARGET_DIR defaults to the UI workspace's target/.
MOBILE_IOS_MODULE=SystempromptMobile
MOBILE_IOS_HOST_CRATE=systemprompt-ui-ios
MOBILE_IOS_HOST_LIBRARY=systemprompt_ui_ios
MOBILE_IOS_RUST="$MOBILE_ROOT/ios/build/rust"

# mobile_ios_targets: the Rust targets the iOS build compiles, one per line:
# IOS_SIM_TARGETS (space- or comma-separated; default x86_64-apple-ios, an
# Intel Mac's simulator; add aarch64-apple-ios-sim on Apple silicon), plus
# aarch64-apple-ios when MOBILE_IOS_DEVICE=1.
mobile_ios_targets() {
    printf '%s\n' "${IOS_SIM_TARGETS:-x86_64-apple-ios}" | tr ', ' '\n\n' | sed '/^$/d'
    [ "${MOBILE_IOS_DEVICE:-0}" = 1 ] && echo aarch64-apple-ios
    return 0
}

# mobile_ios_target_facts TARGET: prints the Swift target triple, the SDK and
# the Xcode architecture of one Rust iOS target.
mobile_ios_target_facts() {
    case "$1" in
        aarch64-apple-ios) echo "arm64-apple-ios$MOBILE_IOS_MIN iphoneos arm64" ;;
        aarch64-apple-ios-sim) echo "arm64-apple-ios$MOBILE_IOS_MIN-simulator iphonesimulator arm64" ;;
        x86_64-apple-ios) echo "x86_64-apple-ios$MOBILE_IOS_MIN-simulator iphonesimulator x86_64" ;;
        *) mobile_fail "IOS_SIM_TARGETS names '$1'; the iOS targets are aarch64-apple-ios, aarch64-apple-ios-sim and x86_64-apple-ios" ;;
    esac
}

# mobile_ios_archs SDK: the Xcode ARCHS for SDK (iphonesimulator or
# iphoneos), the architectures the Rust step built for it.
mobile_ios_archs() {
    local target sdk arch archs=""
    for target in $(mobile_ios_targets); do
        read -r _ sdk arch < <(mobile_ios_target_facts "$target")
        [ "$sdk" = "$1" ] && archs="$archs $arch"
    done
    echo "${archs# }"
}

mobile_rust_library_ios() {
    local profile="${MOBILE_RUST_PROFILE:-dev}" dir target triple sdk arch out lib generator source
    local generated="$MOBILE_IOS_RUST/generated" target_dir="${CARGO_TARGET_DIR:-$MOBILE_UI/target}"
    local -a flags=(--locked -p "$MOBILE_IOS_HOST_CRATE") sources=() hosts=() swifts=()
    [ "$(uname -s)" = Darwin ] || mobile_fail "the iOS library builds only on macOS (this is $(uname -s))"
    case "$profile" in
        dev) dir=debug ;;
        release) flags+=(--release) dir=release ;;
        *) mobile_fail "MOBILE_RUST_PROFILE is '$profile'; it is dev or release" ;;
    esac
    local installed
    installed="$(cd "$MOBILE_UI" && rustup target list --installed)"
    for target in $(mobile_ios_targets); do
        mobile_ios_target_facts "$target" > /dev/null
        printf '%s\n' "$installed" | grep -qxF "$target" \
            || mobile_fail "the Rust target $target is not installed for the UI workspace's toolchain (rustup target add $target, from extensions/ui)"
    done
    (
        cd "$MOBILE_UI"
        export CARGO_TARGET_DIR="$target_dir" IPHONEOS_DEPLOYMENT_TARGET="$MOBILE_IOS_MIN"
        export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-line-tables-only}"
        for target in $(mobile_ios_targets); do
            cargo build "${flags[@]}" --target "$target"
        done
    )
    # The generator is the binding crate's, built for this machine; it runs
    # from the UI workspace so its cargo metadata names the crates the host
    # library was built from.
    (cd "$MOBILE_CORE" && CARGO_TARGET_DIR="$MOBILE_CORE/target" cargo build --locked --quiet --features cli --bin uniffi-bindgen)
    generator="$MOBILE_CORE/target/debug/uniffi-bindgen"
    source="$target_dir/$(mobile_ios_targets | head -n 1)/$dir/lib$MOBILE_IOS_HOST_LIBRARY.a"
    [ -f "$source" ] || mobile_fail "the build left no $source"
    rm -rf "$MOBILE_IOS_RUST"
    mkdir -p "$generated"
    (cd "$MOBILE_UI" && "$generator" generate --language swift --no-format \
        --config "$MOBILE_CORE/uniffi-ios.toml" --out-dir "$generated" "$source")
    for lib in "$generated"/*.swift; do sources+=("$lib"); done
    [ "${#sources[@]}" -gt 0 ] || mobile_fail "the generator wrote no Swift into $generated"
    for sdk in iphonesimulator iphoneos; do
        hosts=() swifts=()
        out="$MOBILE_IOS_RUST/$sdk"
        for target in $(mobile_ios_targets); do
            read -r triple lib arch < <(mobile_ios_target_facts "$target")
            [ "$lib" = "$sdk" ] || continue
            if [ ! -d "$out/include" ]; then
                mkdir -p "$out/include/$MOBILE_IOS_MODULE.swiftmodule"
                cp "$generated"/*.h "$out/include/"
                cat "$generated"/*.modulemap > "$out/include/module.modulemap"
            fi
            hosts+=("$target_dir/$target/$dir/lib$MOBILE_IOS_HOST_LIBRARY.a")
            swifts+=("$out/swift-$target.a")
            xcrun --sdk "$sdk" swiftc -target "$triple" -module-name "$MOBILE_IOS_MODULE" \
                -parse-as-library -swift-version 5 -g -I "$out/include" \
                -emit-library -static -o "$out/swift-$target.a" \
                -emit-module -emit-module-path \
                "$out/include/$MOBILE_IOS_MODULE.swiftmodule/${triple%"$MOBILE_IOS_MIN"*}${triple##*"$MOBILE_IOS_MIN"}.swiftmodule" \
                "${sources[@]}"
        done
        [ "${#hosts[@]}" -gt 0 ] || continue
        if [ "${#hosts[@]}" -eq 1 ]; then
            # Why: a debug library is close to 1 GB; a hard link costs no disk.
            ln -f "${hosts[0]}" "$out/lib$MOBILE_IOS_HOST_LIBRARY.a" 2> /dev/null \
                || cp "${hosts[0]}" "$out/lib$MOBILE_IOS_HOST_LIBRARY.a"
        else
            xcrun lipo -create "${hosts[@]}" -output "$out/lib$MOBILE_IOS_HOST_LIBRARY.a"
        fi
        xcrun lipo -create "${swifts[@]}" -output "$out/lib$MOBILE_IOS_MODULE.a"
        rm -f "${swifts[@]}"
        echo "mobile: $out/lib$MOBILE_IOS_HOST_LIBRARY.a ($(xcrun lipo -archs "$out/lib$MOBILE_IOS_HOST_LIBRARY.a"), $profile) and $out/lib$MOBILE_IOS_MODULE.a"
    done
    echo "mobile: Swift bindings generated from the host library into $generated and compiled as the $MOBILE_IOS_MODULE module"
}
