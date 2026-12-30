#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
sim=${SIMULATOR_ID:-$(xcrun simctl list -j devices available | python3 -c 'import sys,json
devices=json.load(sys.stdin)["devices"]
phones=[d for r,ds in devices.items() if "iOS-27-" in r for d in ds if d["name"].startswith("iPhone")]
print(sorted(phones,key=lambda d:d["state"]!="Booted")[0]["udid"])')}
if [ "${SKIP_WEB:-0}" != 1 ]; then
  CARGO_TARGET_DIR="$PWD/target/apple" "$HOME/.cargo/bin/dx" build --platform web --no-default-features --features apple-shell --locked
  mkdir -p ios/Web
  rsync -a --delete target/apple/dx/penelope-ui/debug/web/public/ ios/Web/
fi
./tools/rtc.sh
./tools/native.sh simulator
xcodegen generate --spec ios/project.yml
xcodebuild -quiet -project ios/Penelope.xcodeproj -scheme Penelope -configuration Debug -sdk iphonesimulator -destination "platform=iOS Simulator,id=$sim" -derivedDataPath "$PWD/target/ios" CODE_SIGNING_ALLOWED=NO build
xcrun simctl bootstatus "$sim" -b
xcrun simctl install "$sim" target/ios/Build/Products/Debug-iphonesimulator/Penelope.app
xcrun simctl launch "$sim" app.penelope.v2.companion
