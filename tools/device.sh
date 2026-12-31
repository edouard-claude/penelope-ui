#!/bin/sh
# Utiliser l'équipe passée à cette compilation, sans la stocker dans le projet.
set -eu
cd "$(dirname "$0")/.."
: "${TEAM_ID:?Identifiant de l’équipe de signature requis}"
: "${DEVICE_ID:?UDID de l’iPhone requis}"
CARGO_TARGET_DIR="$PWD/target/apple" "$HOME/.cargo/bin/dx" build --release --platform web --no-default-features --features apple-shell --locked
mkdir -p ios/Web
rsync -a --delete target/apple/dx/penelope-ui/release/web/public/ ios/Web/
./tools/rtc.sh
./tools/native.sh device
xcodegen generate --spec ios/project.yml
xcodebuild -quiet -project ios/Penelope.xcodeproj -scheme Penelope -configuration Release \
  -destination "platform=iOS,id=$DEVICE_ID" -derivedDataPath "$PWD/target/device" \
  DEVELOPMENT_TEAM="$TEAM_ID" -allowProvisioningUpdates -allowProvisioningDeviceRegistration build
xcrun devicectl device install app --device "$DEVICE_ID" target/device/Build/Products/Release-iphoneos/Penelope.app
xcrun devicectl device process launch --device "$DEVICE_ID" app.penelope.v2.companion
