#!/usr/bin/env bash
# Builds dist/Kaleido.app. Set SIGN_IDENTITY to keep permissions between builds.
# ARCH=x86_64 builds for Intel, from a core built with the same ARCH.
# CONFIG=debug builds dist/debug/Kaleido.app, which can take snapshots.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ -d apps/macos/Generated ]] || ./scripts/build-core-macos.sh

CONFIG="${CONFIG:-release}"
ARCH="${ARCH:-$(uname -m)}"
IDENTITY="${SIGN_IDENTITY:--}"
APP="dist/Kaleido.app"
[[ "$CONFIG" == release ]] || APP="dist/$CONFIG/Kaleido.app"
swift build -c "$CONFIG" --arch "$ARCH" --package-path apps/macos
BIN="$(swift build -c "$CONFIG" --arch "$ARCH" --package-path apps/macos --show-bin-path)/Kaleido"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$APP/Contents/Helpers" "$APP/Contents/Resources/Legal"
cp "$BIN" "$APP/Contents/MacOS/"
cp apps/macos/Info.plist "$APP/Contents/"
cp brand/out/AppIcon.icns "$APP/Contents/Resources/"
cp legal/*.md legal/third-party.txt LICENSE "$APP/Contents/Resources/Legal/"
cp "target/${ARCH/arm64/aarch64}-apple-darwin/release/kaleido-hook" "$APP/Contents/Helpers/"
STRINGS="$(mktemp -d)"
./scripts/strings.py build "$STRINGS"
for table in "$STRINGS"/*.xcstrings; do
  xcrun xcstringstool compile "$table" --output-directory "$APP/Contents/Resources"
done
rm -rf "$STRINGS"
codesign --force --sign "$IDENTITY" --options runtime "$APP/Contents/Helpers/kaleido-hook"
codesign --force --sign "$IDENTITY" --options runtime --entitlements apps/macos/Kaleido.entitlements "$APP"
echo "Built $APP for $(lipo -archs "$APP/Contents/MacOS/Kaleido")"
