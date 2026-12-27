#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
rtc="$PWD/target/rtc/WebRTC.xcframework/macos-x86_64_arm64"
folder="$PWD/target/test-admin/Contents"
mkdir -p "$folder/Helpers/Test.app/Contents/MacOS" "$folder/MacOS"
cp target/Penelope.app/Contents/MacOS/penelope-ui "$folder/MacOS/"
cp target/Penelope.app/Contents/Helpers/Voix.app/Contents/Info.plist "$folder/Helpers/Test.app/Contents/"
bin="$folder/Helpers/Test.app/Contents/MacOS/Voix"
swiftc -D RELAY_TEST -F "$rtc" -Xlinker -rpath -Xlinker "$rtc" mac/MacSettings.swift ios/Host/Link/*.swift tools/settings-test/main.swift -o "$bin"
export PENELOPE_ADMIN="$(openssl rand -hex 32)"
export PUBLIC_IPV4=127.0.0.1
../penelope-relay/target/debug/penelope-relay &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true' EXIT
sleep 1
kill -0 "$pid"
"$bin"
