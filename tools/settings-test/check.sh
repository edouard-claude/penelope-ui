#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
core=${PENELOPE_SOURCE:-"$PWD/../penelope"}
relay=${PENELOPE_RELAY:-"$PWD/../penelope-relay"}
./tools/rtc.sh
rtc="$PWD/target/rtc/WebRTC.xcframework/macos-x86_64_arm64"
folder="$PWD/target/test-admin/Contents"
mkdir -p "$folder/Helpers/Test.app/Contents/MacOS"
cp "${PENELOPE_TEST_COMPANION:-$core/target/debug/penelope-companion}" "$folder/Helpers/Test.app/Contents/MacOS/penelope-companion"
cat >"$folder/Helpers/Test.app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Voix</string>
<key>CFBundleIdentifier</key><string>local.penelope.testing</string>
<key>CFBundlePackageType</key><string>APPL</string>
</dict></plist>
PLIST
bin="$folder/Helpers/Test.app/Contents/MacOS/Voix"
./tools/native-swiftc.sh -D RELAY_TEST -F "$rtc" -Xlinker -rpath -Xlinker "$rtc" mac/MacSettings.swift ios/Host/Link/*.swift tools/settings-test/main.swift -o "$bin"
export PENELOPE_ADMIN="$(openssl rand -hex 32)"
export PUBLIC_IPV4=127.0.0.1
"$relay/target/debug/penelope-relay" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true' EXIT
sleep 1
kill -0 "$pid"
./tools/settings-test/disposable.sh "$bin"
