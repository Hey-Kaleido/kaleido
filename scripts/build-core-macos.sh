#!/usr/bin/env bash
# Builds the Rust core and regenerates the Swift bindings used by apps/macos.
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=26.0

OUT="apps/macos/Generated"
cargo build -q --release -p kaleido-ffi --lib
cargo build -q --release -p kaleido-agents --bin kaleido-hook
rm -rf "$OUT" && mkdir -p "$OUT/headers" "$OUT/KaleidoCore"
cargo run -q --release -p kaleido-ffi --bin uniffi-bindgen -- generate \
  --library target/release/libkaleido_core.dylib --language swift --out-dir "$OUT/raw"
mv "$OUT"/raw/*.swift "$OUT/KaleidoCore/"
mv "$OUT"/raw/*.h "$OUT/headers/"
cat "$OUT"/raw/*.modulemap > "$OUT/headers/module.modulemap"
rm -rf "$OUT/raw"
xcodebuild -create-xcframework -library target/release/libkaleido_core.a \
  -headers "$OUT/headers" -output "$OUT/KaleidoCoreFFI.xcframework" >/dev/null
rm -rf "$OUT/headers"
echo "Core ready in $OUT"
