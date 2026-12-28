#!/usr/bin/env bash
# Writes legal/third-party.txt again: the Rust crates, and the Swift libraries of the voice helper. Run it after a dependency changes.
set -euo pipefail
cd "$(dirname "$0")/.."
SOURCES="target/voice-engine/SourcePackages/checkouts"
[[ -d "$SOURCES" ]] || ./scripts/build-voice-macos.sh
cargo about generate about.hbs -o legal/third-party.txt
for library in "$SOURCES"/*/; do
  name="$(basename "$library")"
  # Only the speech to text of the same library uses it, and the helper does not have it.
  [[ "$name" != zstd ]] || continue
  for file in "$library"LICENSE* "$library"NOTICE*; do
    [[ -f "$file" ]] || continue
    printf '\n------------------------------------------------------------\n%s, in the voice helper for macOS (%s)\n------------------------------------------------------------\n\n' "$name" "$(basename "$file")"
    /bin/cat "$file"
  done
done >> legal/third-party.txt
