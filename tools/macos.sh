#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked
stage=$(mktemp -d "$PWD/target/bundle.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
app="$stage/Penelope.app"
PENELOPE_APP_STAGE="$app" ./tools/voice.sh
mkdir -p "$app/Contents/MacOS"
mkdir -p "$app/Contents/Resources"
swiftc -O -parse-as-library tools/Camera.swift -o "$app/Contents/MacOS/Camera"
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$app/Contents/MacOS/Camera"
cp assets/Ruban.icns "$app/Contents/Resources/Ruban.icns"
cp target/release/penelope-ui "$app/Contents/MacOS/penelope-ui.new"
mv -f "$app/Contents/MacOS/penelope-ui.new" "$app/Contents/MacOS/penelope-ui"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Pénélope</string>
<key>CFBundleExecutable</key><string>penelope-ui</string>
<key>CFBundleIdentifier</key><string>local.penelope.atelier</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>Ruban.icns</string>
<key>CFBundleVersion</key><string>2</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>NSCameraUsageDescription</key><string>Prendre une photo à joindre au chat.</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --options runtime --sign "${PENELOPE_MAC_SIGN_IDENTITY:--}" "$app"
codesign --verify --deep --strict "$app"
./tools/inspect.sh
if [ -e target/Penelope.app ] || [ -L target/Penelope.app ]; then
  mv target/Penelope.app "$stage/previous.app"
fi
if ! mv "$app" target/Penelope.app; then
  if [ -e "$stage/previous.app" ]; then mv "$stage/previous.app" target/Penelope.app; fi
  exit 1
fi
