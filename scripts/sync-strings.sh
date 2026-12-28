#!/usr/bin/env bash
# Updates locale/languages/en/interface.json with the strings the compiler finds, and lists what to translate.
set -euo pipefail
cd "$(dirname "$0")/../apps/macos"

DATA=".build/strings"
rm -rf "$DATA" && mkdir -p "$DATA"
# Unchanged files would emit nothing, and their strings would look stale.
rm -rf .build/strings-build
for target in Kaleido KaleidoWidgets; do
  swift build --scratch-path .build/strings-build --target "$target" \
    -Xswiftc -emit-localized-strings -Xswiftc -emit-localized-strings-path -Xswiftc "$PWD/$DATA"
done
CATALOG="$DATA/Localizable.xcstrings"
echo '{"sourceLanguage":"en","strings":{},"version":"1.0"}' > "$CATALOG"
files=()
while IFS= read -r file; do files+=(--stringsdata "$file"); done < <(/usr/bin/find "$PWD/$DATA" -name '*.stringsdata')
xcrun xcstringstool sync "$CATALOG" "${files[@]}"
../../scripts/strings.py sync "$CATALOG"
