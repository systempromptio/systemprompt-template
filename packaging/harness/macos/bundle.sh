#!/usr/bin/env bash
# bundle.sh: assembles the macOS app bundle of one (brand, channel) build of the harness.
#
#   dist/<Display name>.app                         the bundle, ad-hoc signed with the hardened runtime
#   dist/<scheme>-<version>-macos-<arch>.zip        the bundle, zipped with ditto (resource forks and signature kept)
#   dist/SHA256SUMS                                 the zip's SHA-256, in sha256sum format
#   dist/release-manifest.json                      version, channel, platform slug, release asset name, sha256, size
#
# The release asset name is <scheme>-macos.zip, without the version: gateway.harness_releases.assets maps the update
# feed's platform slug ("macos") to one fixed file name, and .github/workflows/harness.yml publishes the zip under it.
# The updater unpacks the zip with ditto and takes the .app inside it (core's systemprompt-update, install/bundle.rs).
#
# The binary is the Rune desktop host (crate systemprompt-ui-desktop in the extensions/ui workspace, binary harness).
# The cargo build turns on the systemprompt-ui-desktop feature of the channel, and the built binary
# prints the bundle's Info.plist (harness --info-plist, extensions/ui/hosts/desktop/src/platform/info_plist.rs): display
# name, bundle identifier, version, URL scheme (CFBundleURLTypes, so LaunchServices routes <scheme>:// links to the
# bundle), icon, minimum system and category all come from the identity compiled into that binary. MIN_MACOS below is
# the build's MACOSX_DEPLOYMENT_TARGET and equals the plist's LSMinimumSystemVersion.
#
# The signature is ad hoc (codesign -s -) with the hardened runtime and harness.entitlements: enough for Apple
# silicon to run it and for the login keychain to tell builds apart, not a Developer ID; nothing is notarised. The
# icon is extensions/ui/hosts/desktop/assets/icons/icon-<brand>-<channel>.icns when present, else icon.icns; a bundle
# without one is refused.
#
# Usage:
#   packaging/harness/macos/bundle.sh [--brand systemprompt] [--channel internal|canary|dev]
#                                     [--skip-build] [--dry-run]
#
# --dry-run assembles nothing: it prints the bundle it would assemble from the built binary and lints its Info.plist.
set -euo pipefail

MIN_MACOS="11.0"
EXE="harness"

brand="systemprompt"
channel="internal"
skip_build=0
dry_run=0

usage() {
    sed -n '/^# Usage:/,/^# --dry-run/p' "$0" | sed 's/^# \{0,1\}//' >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --brand) [ "$#" -ge 2 ] || usage; brand="$2"; shift 2 ;;
        --channel) [ "$#" -ge 2 ] || usage; channel="$2"; shift 2 ;;
        --skip-build) skip_build=1; shift ;;
        --dry-run) dry_run=1; shift ;;
        -h | --help) usage ;;
        *) echo "bundle.sh: unknown argument '$1'" >&2; usage ;;
    esac
done

case "$brand" in
    systemprompt) brand_feature="" ;;
    *) echo "bundle.sh: brand '$brand' is not systemprompt" >&2; exit 2 ;;
esac
case "$channel" in
    internal) channel_feature="" ;;
    canary) channel_feature="channel-canary" ;;
    dev) channel_feature="channel-dev" ;;
    *) echo "bundle.sh: channel '$channel' is not internal, canary or dev" >&2; exit 2 ;;
esac

root="$(cd "$(dirname "$0")/../../.." && pwd)"
workspace="$root/extensions/ui"
dist="$root/dist"
# Why: scripts/ui/cargo.sh and the workflows may point cargo at another target directory.
target="${CARGO_TARGET_DIR:-$workspace/target}"
release="$target/release"
icon_dir="$workspace/hosts/desktop/assets/icons"
entitlements="$root/packaging/harness/macos/harness.entitlements"

case "$(uname -m)" in
    arm64) arch="arm64" ;;
    x86_64) arch="x64" ;;
    *) echo "bundle.sh: unsupported host architecture $(uname -m)" >&2; exit 1 ;;
esac

icon=""
for candidate in "$icon_dir/icon-$brand-$channel.icns" "$icon_dir/icon.icns"; do
    if [ -f "$candidate" ]; then
        icon="$candidate"
        break
    fi
done
[ -n "$icon" ] || { echo "bundle.sh: no icon-$brand-$channel.icns or icon.icns in $icon_dir" >&2; exit 1; }

if [ "$skip_build" -eq 0 ]; then
    features=()
    for feature in "$brand_feature" "$channel_feature"; do
        if [ -n "$feature" ]; then
            features+=("systemprompt-ui-desktop/$feature")
        fi
    done
    cargo_args=(build --release --locked -p systemprompt-ui-desktop --bin harness)
    if [ "${#features[@]}" -gt 0 ]; then
        cargo_args+=(--features "$(IFS=,; echo "${features[*]}")")
    fi
    echo "cargo ${cargo_args[*]}"
    # Why: rustup reads the toolchain from the working directory, so cargo runs inside extensions/ui.
    (cd "$workspace" && CARGO_TARGET_DIR="$target" MACOSX_DEPLOYMENT_TARGET="$MIN_MACOS" cargo "${cargo_args[@]}")
fi

built="$release/$EXE"
[ -f "$built" ] || { echo "bundle.sh: missing $built; build first or drop --skip-build" >&2; exit 1; }

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
"$built" --info-plist >"$scratch/Info.plist"
plutil -lint "$scratch/Info.plist" >/dev/null
plist_value() {
    plutil -extract "$1" raw -o - "$scratch/Info.plist"
}
display_name="$(plist_value CFBundleName)"
app_id="$(plist_value CFBundleIdentifier)"
scheme="$(plist_value CFBundleURLTypes.0.CFBundleURLSchemes.0)"
version="$(plist_value CFBundleShortVersionString)"
minimum="$(plist_value LSMinimumSystemVersion)"
[ "$minimum" = "$MIN_MACOS" ] || { echo "bundle.sh: the binary's LSMinimumSystemVersion $minimum is not $MIN_MACOS" >&2; exit 1; }

bundle="$dist/$display_name.app"
zip_name="$scheme-$version-macos-$arch.zip"

if [ "$dry_run" -eq 1 ]; then
    echo "dry run: $brand/$channel $version ($arch)"
    echo "  bundle      $bundle"
    echo "  identifier  $app_id"
    echo "  URL scheme  $scheme://"
    echo "  executable  $release/$EXE -> Contents/MacOS/$EXE"
    echo "  icon        $icon"
    echo "  entitlements $entitlements"
    echo "  archive     $dist/$zip_name"
    echo "  Info.plist (lint ok):"
    sed 's/^/    /' "$scratch/Info.plist"
    exit 0
fi

mkdir -p "$dist"
rm -rf "$bundle"
mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp "$built" "$bundle/Contents/MacOS/$EXE"
chmod 755 "$bundle/Contents/MacOS/$EXE"
cp "$scratch/Info.plist" "$bundle/Contents/Info.plist"
printf 'APPL????' >"$bundle/Contents/PkgInfo"
cp "$icon" "$bundle/Contents/Resources/app.icns"
plutil -lint "$bundle/Contents/Info.plist" >/dev/null

codesign --force --sign - --timestamp=none --options runtime --entitlements "$entitlements" "$bundle"
codesign --verify --strict --verbose=2 "$bundle"

rm -f "$dist/$zip_name"
ditto -c -k --sequesterRsrc --keepParent "$bundle" "$dist/$zip_name"
(cd "$dist" && shasum -a 256 "$zip_name" >SHA256SUMS)
sha256="$(cut -d' ' -f1 "$dist/SHA256SUMS")"
size="$(wc -c <"$dist/$zip_name" | tr -d ' ')"
cat >"$dist/release-manifest.json" <<EOF
{
  "version": "$version",
  "channel": "$channel",
  "platform": "macos",
  "file": "$zip_name",
  "asset": "$scheme-macos.zip",
  "sha256": "$sha256",
  "size": $size
}
EOF
echo "$(basename "$bundle")  $zip_name  $sha256"
