#!/usr/bin/env bash
# Captures product scenarios over staged wallpapers with invented data: stage-macos.sh <en|es> [scenario…]
# It covers the middle of the screen for about a minute. SKIP_BUILD=1 reuses the last debug build.
set -euo pipefail
cd "$(dirname "$0")/.."
LANGUAGE="${1:-en}"
shift || true
OUT="$PWD/stage/out/$LANGUAGE"
APP="$PWD/dist/debug/Kaleido.app/Contents/MacOS/Kaleido"
[[ -n "${SKIP_BUILD:-}" && -x "$APP" ]] || CONFIG=debug ./scripts/bundle-macos.sh
mkdir -p "$OUT"

INSTALLED="$(pgrep -x Kaleido >/dev/null && echo yes || true)"
restore() {
  rm -rf "$PRIVATE"
  [[ -z "$INSTALLED" ]] || open -a /Applications/Kaleido.app
}
PRIVATE="$(mktemp -d /tmp/kaleido-stage.XXXXXX)"
# Scenarios always happen at nine in the morning: the time zone moves, not the clock.
SHIFT=$(((9 - 10#$(date -u +%H) + 36) % 24 - 12))
trap restore EXIT
[[ -z "$INSTALLED" ]] || { pkill -x Kaleido; sleep 1; }
TZ="$(printf 'Etc/GMT%+d' "$((-SHIFT))")" KALEIDO_SOCKET="$PRIVATE/a.sock" "$APP" --stage "$OUT" "$PWD/stage/wallpapers" "$@" -AppleLanguages "($LANGUAGE)" </dev/null
