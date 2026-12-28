#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
core=${PENELOPE_SOURCE:-"$PWD/../penelope"}
(cd "$core" && cargo build --release --locked -p penelope-cli -p penelope-sync -p penelope-companion --features penelope-companion/host)
./tools/rtc.sh
helper="${PENELOPE_APP_STAGE:-$PWD/target/Penelope.app}/Contents/Helpers/Voix.app"
mkdir -p "$(dirname "$helper")"
if [ -e "$helper" ] || [ -L "$helper" ]; then
  previous=$(mktemp -d "$PWD/target/previous-voice.XXXXXXXX")
  mv "$helper" "$previous/"
  trap 'rm -rf "$previous"' EXIT
fi
bin="$helper/Contents/MacOS"
mkdir -p "$bin" "$helper/Contents/Resources"
relay="$helper/Contents/Resources/RelayHost.txt"
if [ -f ios/Host/RelayHost.txt ]; then
  cp ios/Host/RelayHost.txt "$relay"
else
  rm -f "$relay"
fi
cp assets/ruban.svg "$helper/Contents/Resources/ruban.svg"
cp assets/Ruban.icns "$helper/Contents/Resources/Ruban.icns"
cp "$core/target/release/penelope-companion" "$bin/penelope-companion.new"
mv -f "$bin/penelope-companion.new" "$bin/penelope-companion"
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$bin/penelope-companion"
cp "$core/target/release/penelope-sync" "$bin/penelope-sync.new"
mv -f "$bin/penelope-sync.new" "$bin/penelope-sync"
cp "$core/target/release/penelope" "$bin/penelope.new"
mv -f "$bin/penelope.new" "$bin/penelope"
cp ios/Host/WebRTC-LICENSE.txt "$helper/Contents/Resources/"
rtc="$PWD/target/rtc/WebRTC.xcframework/macos-x86_64_arm64"
mkdir -p "$helper/Contents/Frameworks"
ditto "$rtc/WebRTC.framework" "$helper/Contents/Frameworks/WebRTC.framework"
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$helper/Contents/Frameworks/WebRTC.framework"
./tools/native-swiftc.sh -O -swift-version 5 -F "$rtc" -Xlinker -rpath -Xlinker @executable_path/../Frameworks mac/*.swift ios/Host/Link/*.swift ios/Host/Voice/Wire.swift ios/Host/Voice/Duplex.swift -o "$bin/Voix.new"
mv -f "$bin/Voix.new" "$bin/Voix"
cat >"$helper/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>LSUIElement</key><true/>
<key>CFBundleName</key><string>Pénélope Accès iPhone</string>
<key>CFBundleExecutable</key><string>Voix</string>
<key>CFBundleIdentifier</key><string>local.penelope.atelier.voix</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>Ruban.icns</string>
<key>CFBundleVersion</key><string>1</string>
<key>NSMicrophoneUsageDescription</key><string>Dialoguer avec Pénélope et interrompre une réponse en parlant.</string>
<key>NSLocalNetworkUsageDescription</key><string>Autoriser le dialogue avec ton iPhone appairé.</string>
</dict></plist>
PLIST
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$bin/penelope-sync"
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$bin/penelope"
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$helper"
