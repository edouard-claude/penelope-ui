#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
./tools/rtc.sh
rtc="$PWD/target/rtc/WebRTC.xcframework/macos-x86_64_arm64"
./tools/native-swiftc.sh -D RELAY_TEST -F "$rtc" -Xlinker -rpath -Xlinker "$rtc" mac/QR.swift mac/MacBridge.swift ios/Host/Voice/Wire.swift ios/Host/Link/*.swift tools/relay-test/main.swift -o target/rtc/check
export PENELOPE_ADMIN="$(openssl rand -hex 32)"
export PUBLIC_IPV4=127.0.0.1
relay=${PENELOPE_RELAY:-"$PWD/../penelope-relay"}
if [ "${RELAY_PREBUILT:-0}" != 1 ]; then (cd "$relay" && cargo build --locked); fi
"$relay/target/debug/penelope-relay" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true' EXIT
sleep 1
kill -0 "$pid"
if [ "${RELAY_ONLY:-0}" != 1 ]; then
  WEBRTC_TEST=1 python3 tools/voice-test/check.py
  LEGACY_PAIR=1 WEBRTC_TEST=1 python3 tools/voice-test/check.py
fi
TURN_ONLY=1 WEBRTC_TEST=1 python3 tools/voice-test/check.py
