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

# The Rust library step of the iOS build. Not wired yet: the binding crate
# (core/) builds a static library, but nothing compiles it for the iOS targets,
# assembles the XCFramework or generates the Swift, so the app builds alone.
mobile_rust_library_ios() {
    echo "mobile: the iOS app does not link the binding library yet ($MOBILE_RUST_TARGETS_IOS): the static libraries, the XCFramework and the generated Swift are not built, so the app is built alone"
}
