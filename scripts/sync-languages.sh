#!/usr/bin/env bash
# Copies languages and voices from the kaleido-languages repository into locale/, and records its commit.
# LANGUAGES_REPO points to a checkout; the default is the folder next to this one, or a fresh clone.
# With "back", copies the English interface the other way, so translators see the new texts.
set -euo pipefail
cd "$(dirname "$0")/.."

REPO="${LANGUAGES_REPO:-../kaleido-languages}"
if [[ "${1:-}" == back ]]; then
  cp locale/languages/en/interface.json "$REPO/languages/en/interface.json"
  exit
fi
if [[ ! -d "$REPO" ]]; then
  REPO="$(mktemp -d)"
  trap 'rm -rf "${REPO:?}"' EXIT
  git clone -q --depth 1 https://github.com/Hey-Kaleido/kaleido-languages.git "$REPO"
fi
[[ -z "$(git -C "$REPO" status --porcelain)" ]] || { echo "Commit the changes in $REPO first" >&2; exit 1; }
rsync -a --delete "$REPO/languages" "$REPO/voices" locale/
git -C "$REPO" rev-parse HEAD > locale/SOURCE
echo "locale/ is at $(cat locale/SOURCE)"
