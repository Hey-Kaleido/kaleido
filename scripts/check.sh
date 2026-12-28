#!/usr/bin/env bash
# Runs every lint and test. Core bindings must be current: see build-core-macos.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

pids=()
cargo clippy -q --workspace --all-targets && cargo test -q --workspace & pids+=($!)
xcrun swift-format lint --strict --recursive --configuration .swift-format apps/macos/Sources apps/macos/Tests apps/macos/VoiceEngine/Sources & pids+=($!)
swift test --package-path apps/macos & pids+=($!)
for pid in "${pids[@]}"; do wait "$pid"; done
echo "All checks passed"
