#!/usr/bin/env bash
# Packs dist/Kaleido.app in a disk image with a shortcut to Applications. Usage: dmg-macos.sh <output.dmg>
set -euo pipefail
OUT="${1:?usage: dmg-macos.sh <output.dmg>}"
APP="${APP:-$(dirname "$0")/../dist/Kaleido.app}"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
ditto "$APP" "$STAGE/Kaleido.app"
ln -s /Applications "$STAGE/Applications"
hdiutil create -quiet -ov -volname Kaleido -fs HFS+ -format UDZO -srcfolder "$STAGE" "$OUT"
if [[ -n "${SIGN_IDENTITY:-}" ]]; then
  codesign --force --sign "$SIGN_IDENTITY" "$OUT"
  codesign --verify --strict "$OUT"
fi
hdiutil verify -quiet "$OUT"
echo "Built $OUT"
