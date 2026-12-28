#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
. ./tools/signing.sh
dest="${PENELOPE_COMPANION:-$HOME/Library/Application Support/PenelopeSync}"
mkdir -p "$dest"
swiftc -O -parse-as-library -swift-version 5 tools/Inspect.swift -o "$dest/penelope-inspect.new"
sign_component "$dest/penelope-inspect.new"
chmod 700 "$dest/penelope-inspect.new"
mv -f "$dest/penelope-inspect.new" "$dest/penelope-inspect"
