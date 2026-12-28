#!/usr/bin/env bash
# Builds the Rust core and regenerates the Swift bindings used by apps/macos.
# ARCH=arm64 or ARCH=x86_64 picks the processor; the default is this Mac's.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=26.0

OUT="apps/macos/Generated"
HOST="$(uname -m)"
ARCH="${ARCH:-$HOST}"
TARGET="${ARCH/arm64/aarch64}-apple-darwin"
BUILD="target/$TARGET/release"
cargo build -q --release --target "$TARGET" -p kaleido-ffi --lib
cargo build -q --release --target "$TARGET" -p kaleido-agents --bin kaleido-hook
rm -rf "$OUT" && mkdir -p "$OUT/headers" "$OUT/KaleidoCore"
cargo run -q --release --target "${HOST/arm64/aarch64}-apple-darwin" -p kaleido-ffi --bin uniffi-bindgen -- generate \
  --library "$BUILD/libkaleido_core.dylib" --language swift --out-dir "$OUT/raw"
perl -0pi scripts/sendable-bindings.pl "$OUT"/raw/*.swift
mv "$OUT"/raw/*.swift "$OUT/KaleidoCore/"
mv "$OUT"/raw/*.h "$OUT/headers/"
cat "$OUT"/raw/*.modulemap > "$OUT/headers/module.modulemap"
rm -rf "$OUT/raw"
xcodebuild -create-xcframework -library "$BUILD/libkaleido_core.a" \
  -headers "$OUT/headers" -output "$OUT/KaleidoCoreFFI.xcframework" >/dev/null
rm -rf "$OUT/headers"
echo "Core ready in $OUT for $ARCH"
