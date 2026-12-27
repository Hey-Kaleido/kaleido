#!/usr/bin/env bash
# Checks, builds, signs and packs both versions for macOS in dist/. Run it from a clean, pushed commit.
# With "publish", it then tags the commit and publishes the release with docs/releases/v<version>.md.
set -euo pipefail
cd "$(dirname "$0")/.."

export SIGN_IDENTITY="${SIGN_IDENTITY:-Eduardo Gonzalez Gonzalez (heykaleido.com)}"
TAG="v$(plutil -extract CFBundleShortVersionString raw apps/macos/Info.plist)"
NOTES="docs/releases/$TAG.md"
REPO="Hey-Kaleido/kaleido"
fail() { echo "$1" >&2; exit 1; }

[[ -f "$NOTES" ]] || fail "Write $NOTES first"
[[ -z "$(git status --porcelain)" ]] || fail "Commit your changes first"
if [[ "${1:-}" == publish ]]; then
  git fetch -q origin main
  [[ "$(git rev-parse HEAD)" == "$(git rev-parse origin/main)" ]] || fail "Publish only from what main has"
  ! gh release view "$TAG" --repo "$REPO" >/dev/null 2>&1 || fail "$TAG is already published"
fi

rm -rf dist/release && mkdir -p dist/release
# The computer's own processor goes last, so its core is the one left in place for the checks.
[[ "$(uname -m)" == arm64 ]] && archs=(x86_64 arm64) || archs=(arm64 x86_64)
for ARCH in "${archs[@]}"; do
  export ARCH
  ./scripts/build-core-macos.sh
  ./scripts/bundle-macos.sh
  codesign --verify --deep --strict dist/Kaleido.app
  codesign -d -r- dist/Kaleido.app 2>/dev/null | /usr/bin/grep -q 'certificate root' || fail "Not signed with a certificate, so nobody could update to it"
  ./scripts/dmg-macos.sh "dist/release/Kaleido-macos-$ARCH.dmg"
done
unset ARCH
./scripts/check.sh
(cd dist/release && shasum -a 256 -- *.dmg > SHA256SUMS.txt)
[[ -z "$(git status --porcelain)" ]] || fail "Building changed files of the repository"
echo "Built $TAG in dist/release"
[[ "${1:-}" == publish ]] || exit 0

git tag -s "$TAG" -m "Kaleido ${TAG#v}"
git push origin "$TAG"
gh release create "$TAG" dist/release/* --repo "$REPO" --verify-tag --latest --title "Kaleido ${TAG#v}" --notes-file "$NOTES"
