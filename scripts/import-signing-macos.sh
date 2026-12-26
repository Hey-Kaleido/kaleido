#!/usr/bin/env bash
# Puts the signing identity in a temporary keychain. Needs SIGNING_P12 (base64) and SIGNING_PASSWORD. Meant for CI.
set -euo pipefail
umask 077
DIR="$(mktemp -d)"
trap 'rm -rf "$DIR"' EXIT
KEYCHAIN="${RUNNER_TEMP:?only for CI}/signing.keychain-db"
SECRET="$(openssl rand -hex 24)"
printf %s "$SIGNING_P12" | base64 --decode > "$DIR/identity.p12"
security create-keychain -p "$SECRET" "$KEYCHAIN"
security set-keychain-settings -lut 3600 "$KEYCHAIN"
security unlock-keychain -p "$SECRET" "$KEYCHAIN"
security import "$DIR/identity.p12" -k "$KEYCHAIN" -P "$SIGNING_PASSWORD" -T /usr/bin/codesign >/dev/null
security set-key-partition-list -S apple-tool:,apple: -s -k "$SECRET" "$KEYCHAIN" >/dev/null
security list-keychains -d user -s "$KEYCHAIN" login.keychain-db
echo "Signing identity ready"
