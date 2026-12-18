#!/usr/bin/env bash
# Packs a release build of Camallo as a Mac app in a zip: camallo-<version>-macos-arm64.zip, with Camallo.app inside.
#
#   packaging/macos/build-app.sh <version> [binary] [output folder]
#
# The binary is target/release/camallo and the output folder is dist/ unless said otherwise. Runs on macOS: sips and
# iconutil make the icon, codesign gives the app an ad-hoc signature (there is no developer certificate, so Gatekeeper
# asks once before the first start), ditto writes the zip so that the signature survives it. Nothing is bundled but
# the program: the built-in browser is the program itself, and yt-dlp and ffmpeg are downloaded on the first run.
set -euo pipefail

version=${1:?usage: build-app.sh <version> [binary] [output folder]}
binary=${2:-target/release/camallo}
out=${3:-dist}

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$here/../.." && pwd)
mkdir -p "$out"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/Camallo.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/camallo"
sed "s/@VERSION@/$version/g" "$here/Info.plist" >"$app/Contents/Info.plist"

# Every size macOS asks for, from the 1024 px drawing that already has Apple's margins around the tile.
iconset="$work/camallo.iconset"
mkdir "$iconset"
for s in 16 32 128 256 512; do
    sips -z "$s" "$s" "$root/assets/icon-macos-1024.png" --out "$iconset/icon_${s}x${s}.png" >/dev/null
    sips -z $((s * 2)) $((s * 2)) "$root/assets/icon-macos-1024.png" --out "$iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/camallo.icns"

codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "$out/camallo-$version-macos-arm64.zip"
echo "$out/camallo-$version-macos-arm64.zip"
