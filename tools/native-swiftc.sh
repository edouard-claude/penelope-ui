#!/bin/sh
# Compilation des auxiliaires et tests macOS. L'archive est liée statiquement.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
"$root/tools/native.sh" mac
lib="$root/target/native"
exec swiftc -I "$lib/swift" "$lib/swift/penelope_apple.swift" "$@" "$lib/release/libpenelope_apple.a"
