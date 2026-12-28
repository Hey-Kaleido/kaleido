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
PRODUCTS="$(swift build -c "$CONFIG" --arch "$ARCH" --package-path apps/macos --show-bin-path)"
WIDGETS="$APP/Contents/PlugIns/KaleidoWidgets.appex"
rm -rf "$APP"
mkdir -p "$WIDGETS/Contents/MacOS" "$WIDGETS/Contents/Resources" "$APP/Contents/MacOS" "$APP/Contents/Resources" "$APP/Contents/Helpers" "$APP/Contents/Resources/Legal"
cp "$PRODUCTS/Kaleido" "$APP/Contents/MacOS/"
cp "$PRODUCTS/KaleidoWidgets" "$WIDGETS/Contents/MacOS/"
cp apps/macos/Info.plist "$APP/Contents/"
cp apps/macos/Widgets/Info.plist "$WIDGETS/Contents/"
# The system ignores an extension whose version is not the one of its app.
for key in CFBundleShortVersionString CFBundleVersion; do
  plutil -insert "$key" -string "$(plutil -extract "$key" raw apps/macos/Info.plist)" "$WIDGETS/Contents/Info.plist"
done
# Xcode does this by itself: without the metadata, the buttons of the widgets do nothing.
LISTS="$(mktemp -d)"
/usr/bin/find "$PWD/apps/macos/Sources/KaleidoWidgets" -name '*.swift' > "$LISTS/sources"
/usr/bin/find "$(dirname "$(dirname "$PRODUCTS")")/Intermediates.noindex/Kaleido.build/$(basename "$PRODUCTS")/KaleidoWidgets-p.build/Objects-normal/$ARCH" -name '*.swiftconstvalues' > "$LISTS/values"
xcrun appintentsmetadataprocessor --output "$WIDGETS/Contents/Resources" --toolchain-dir "$(xcode-select -p)/Toolchains/XcodeDefault.xctoolchain" \
  --module-name KaleidoWidgets --sdk-root "$(xcrun --show-sdk-path)" --xcode-version "$(xcodebuild -version | awk '/Build/ {print $3}')" \
  --platform-family macOS --deployment-target 26.0 --target-triple "$ARCH-apple-macos26.0" \
  --source-file-list "$LISTS/sources" --swift-const-vals-list "$LISTS/values" --force
rm -rf "$LISTS"
[[ -d "$WIDGETS/Contents/Resources/Metadata.appintents" ]] || { echo "The buttons of the widgets have no metadata" >&2; exit 1; }
cp brand/out/AppIcon.icns "$APP/Contents/Resources/"
cp legal/*.md legal/third-party.txt LICENSE "$APP/Contents/Resources/Legal/"
cp "target/${ARCH/arm64/aarch64}-apple-darwin/release/kaleido-hook" "$APP/Contents/Helpers/"
# The large voices need the graphics of Apple silicon.
if [[ "$ARCH" == arm64 ]]; then
  ./scripts/build-voice-macos.sh
  ditto target/voice-engine/KaleidoVoice.app "$APP/Contents/Helpers/KaleidoVoice.app"
  codesign --force --sign "$IDENTITY" --options runtime "$APP/Contents/Helpers/KaleidoVoice.app"
fi
STRINGS="$(mktemp -d)"
./scripts/strings.py build "$STRINGS"
for table in "$STRINGS"/*.xcstrings; do
  xcrun xcstringstool compile "$table" --output-directory "$APP/Contents/Resources"
  xcrun xcstringstool compile "$table" --output-directory "$WIDGETS/Contents/Resources"
done
rm -rf "$STRINGS"
codesign --force --sign "$IDENTITY" --options runtime "$APP/Contents/Helpers/kaleido-hook"
codesign --force --sign "$IDENTITY" --options runtime --entitlements apps/macos/Widgets/KaleidoWidgets.entitlements "$WIDGETS"
codesign --force --sign "$IDENTITY" --options runtime --entitlements apps/macos/Kaleido.entitlements "$APP"
echo "Built $APP for $(lipo -archs "$APP/Contents/MacOS/Kaleido")"
