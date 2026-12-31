#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
dest="${PENELOPE_COMPANION:-$HOME/Library/Application Support/PenelopeV2Sync}"
mkdir -p "$dest"
swiftc -O -parse-as-library -swift-version 5 tools/Inspect.swift -o "$dest/penelope-inspect.new"
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$dest/penelope-inspect.new"
chmod 700 "$dest/penelope-inspect.new"
mv -f "$dest/penelope-inspect.new" "$dest/penelope-inspect"
