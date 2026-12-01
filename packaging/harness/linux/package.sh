#!/usr/bin/env bash
# package.sh: packs the Linux tarball of one (brand, channel) build of the harness.
#
#   dist/<scheme>-<version>-linux-<arch>.tar.gz     one directory, <scheme>-<version>-linux-<arch>/, holding:
#       harness                                     the Rune desktop host (crate systemprompt-ui-desktop, binary harness)
#       <app id>.desktop                            harness.desktop.in filled for this build, Exec=harness
#       <app id>.png                                extensions/ui/hosts/desktop/assets/icons/icon.png
#   dist/SHA256SUMS                                 the tarball's SHA-256, in sha256sum format
#   dist/release-manifest.json                      version, channel, platform slug, release asset name, sha256, size
#
# The updater (core's systemprompt-update, install/tarball.rs) unpacks the tarball with tar -xzf and searches it, the
# subdirectory included, for the executable named like the running one, so the binary keeps the name harness. The
# desktop entry and the icon ride along for a first install by hand; the app writes its own entry at start anyway.
#
# The release asset name is <scheme>-linux-<arch>.tar.gz, without the version: gateway.harness_releases.assets maps the
# update feed's platform slug (linux-x86_64 or linux-aarch64) to one fixed file name, and
# .github/workflows/harness.yml publishes the tarball under it.
#
# Display name, app id, URL scheme and version come from the built binary (harness --info-plist), the identity
# compiled into it, so the tarball always matches the binary it carries.
#
# Usage:
#   packaging/harness/linux/package.sh [--brand systemprompt] [--channel internal|canary|dev] [--skip-build]
set -euo pipefail

EXE="harness"

brand="systemprompt"
channel="internal"
skip_build=0

usage() {
    sed -n '/^# Usage:/,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//' >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --brand) [ "$#" -ge 2 ] || usage; brand="$2"; shift 2 ;;
        --channel) [ "$#" -ge 2 ] || usage; channel="$2"; shift 2 ;;
        --skip-build) skip_build=1; shift ;;
        -h | --help) usage ;;
        *) echo "package.sh: unknown argument '$1'" >&2; usage ;;
    esac
done

case "$brand" in
    systemprompt) brand_feature="" ;;
    *) echo "package.sh: brand '$brand' is not systemprompt" >&2; exit 2 ;;
esac
case "$channel" in
    internal) channel_feature="" ;;
    canary) channel_feature="channel-canary" ;;
    dev) channel_feature="channel-dev" ;;
    *) echo "package.sh: channel '$channel' is not internal, canary or dev" >&2; exit 2 ;;
esac

root="$(cd "$(dirname "$0")/../../.." && pwd)"
workspace="$root/extensions/ui"
dist="$root/dist"
# Why: scripts/ui/cargo.sh and the workflows may point cargo at another target directory.
target="${CARGO_TARGET_DIR:-$workspace/target}"
release="$target/release"
icon="$workspace/hosts/desktop/assets/icons/icon.png"
desktop_in="$root/packaging/harness/linux/harness.desktop.in"

# Why: the names are the update feed's platform slugs (platform_slug() in systemprompt-update).
case "$(uname -m)" in
    x86_64) arch="x86_64" ;;
    aarch64 | arm64) arch="aarch64" ;;
    *) echo "package.sh: unsupported host architecture $(uname -m)" >&2; exit 1 ;;
esac
[ -f "$icon" ] || { echo "package.sh: no icon.png at $icon" >&2; exit 1; }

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
    (cd "$workspace" && CARGO_TARGET_DIR="$target" cargo "${cargo_args[@]}")
fi

built="$release/$EXE"
[ -f "$built" ] || { echo "package.sh: missing $built; build first or drop --skip-build" >&2; exit 1; }

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
"$built" --info-plist >"$scratch/Info.plist"
plist_value() {
    python3 -I -c 'import plistlib, sys
value = plistlib.load(open(sys.argv[1], "rb"))
for key in sys.argv[2].split("."):
    value = value[int(key)] if isinstance(value, list) else value[key]
print(value)' "$scratch/Info.plist" "$1"
}
display_name="$(plist_value CFBundleName)"
app_id="$(plist_value CFBundleIdentifier)"
scheme="$(plist_value CFBundleURLTypes.0.CFBundleURLSchemes.0)"
version="$(plist_value CFBundleShortVersionString)"

name="$scheme-$version-linux-$arch"
archive="$name.tar.gz"
stage="$scratch/$name"
mkdir -p "$stage" "$dist"
cp "$built" "$stage/$EXE"
chmod 755 "$stage/$EXE"
cp "$icon" "$stage/$app_id.png"
grep -v '^#' "$desktop_in" \
    | sed -e "s|@NAME@|$display_name|g" -e "s|@EXEC@|$EXE|g" \
          -e "s|@APP_ID@|$app_id|g" -e "s|@SCHEME@|$scheme|g" >"$stage/$app_id.desktop"
if grep -q '@[A-Z_]*@' "$stage/$app_id.desktop"; then
    echo "package.sh: unfilled keys left in $app_id.desktop" >&2
    exit 1
fi

rm -f "$dist/$archive"
tar -C "$scratch" -czf "$dist/$archive" "$name"
(cd "$dist" && sha256sum "$archive" >SHA256SUMS)
sha256="$(cut -d' ' -f1 "$dist/SHA256SUMS")"
size="$(wc -c <"$dist/$archive" | tr -d ' ')"
cat >"$dist/release-manifest.json" <<EOF
{
  "version": "$version",
  "channel": "$channel",
  "platform": "linux-$arch",
  "file": "$archive",
  "asset": "$scheme-linux-$arch.tar.gz",
  "sha256": "$sha256",
  "size": $size
}
EOF
echo "$archive  $sha256"
