#!/usr/bin/env bash
# Opens the built app on Windows or Linux, sees that it stays open and leaves pictures of it. Usage: try-desktop.sh <folder>
set -euo pipefail
OUT="${1:?usage: try-desktop.sh <folder>}"
APP="${APP:-target/release/kaleido-desktop}"
SECONDS_OPEN=12
mkdir -p "$OUT"

if [[ "$(uname -s)" == Linux && -z "${DISPLAY:-}" ]]; then
  exec xvfb-run -a -s "-screen 0 1440x900x24" dbus-run-session -- "$0" "$OUT"
fi

"$APP" --snapshots "$OUT/views" es
test -n "$(ls "$OUT/views")"

"$APP" > "$OUT/log.txt" 2>&1 & pid=$!
sleep "$SECONDS_OPEN"
if ! kill -0 "$pid" 2>/dev/null; then
  cat "$OUT/log.txt" >&2
  echo "It closed by itself" >&2
  exit 1
fi
if [[ "$(uname -s)" == Linux ]]; then
  import -window root "$OUT/screen.png"
else
  powershell -NoProfile -Command "
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    \$area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    \$picture = New-Object System.Drawing.Bitmap \$area.Width, \$area.Height
    [System.Drawing.Graphics]::FromImage(\$picture).CopyFromScreen(\$area.Location, [System.Drawing.Point]::Empty, \$area.Size)
    \$picture.Save((Join-Path (Resolve-Path '$OUT') 'screen.png'))"
fi
kill "$pid"
cat "$OUT/log.txt"
echo "It opened and stayed open"
