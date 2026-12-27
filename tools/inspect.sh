#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
dest="${PENELOPE_COMPANION:-$HOME/Library/Application Support/PenelopeSync}"
mkdir -p "$dest"
swiftc -parse-as-library -swift-version 5 tools/Inspect.swift -o "$dest/penelope-inspect.new"
chmod 700 "$dest/penelope-inspect.new"
mv -f "$dest/penelope-inspect.new" "$dest/penelope-inspect"
