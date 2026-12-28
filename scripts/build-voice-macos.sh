#!/usr/bin/env bash
# Builds the helper that speaks with the large voices, only for Apple silicon, in target/voice-engine/KaleidoVoice.app.
# Needs Xcode and its Metal compiler: xcodebuild -downloadComponent MetalToolchain.
set -euo pipefail
cd "$(dirname "$0")/.."
BUILD="$PWD/target/voice-engine"
APP="$BUILD/KaleidoVoice.app"
mkdir -p "$BUILD"
# SwiftPM alone cannot compile the shaders.
(cd apps/macos/VoiceEngine && xcodebuild build -quiet -scheme KaleidoVoice -destination 'platform=macOS,arch=arm64' -configuration Release \
  -derivedDataPath "$BUILD" -skipMacroValidation -skipPackagePluginValidation) > "$BUILD/log.txt" 2>&1 || { /usr/bin/grep 'error:' "$BUILD/log.txt" >&2; exit 1; }
PRODUCTS="$BUILD/Build/Products/Release"
rm -rf "$APP" && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$PRODUCTS/KaleidoVoice" "$APP/Contents/MacOS/"
strip -x "$APP/Contents/MacOS/KaleidoVoice"
cp -R "$PRODUCTS"/*.bundle "$APP/Contents/Resources/"
cp apps/macos/VoiceEngine/Info.plist "$APP/Contents/"
VERSION="$(plutil -extract CFBundleShortVersionString raw apps/macos/Info.plist)"
plutil -insert CFBundleShortVersionString -string "$VERSION" "$APP/Contents/Info.plist"
echo "Built $APP"
