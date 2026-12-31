#!/bin/bash
# Paquet local signé ad hoc, sans installation du worker ou du relais historique.
set -eu
umask 077
cd "$(dirname "$0")/.."
root="$HOME/.penelope-v2-local"
base="$HOME/.local/penelope-v2"
test "$(cat "$root/.penelope-v2")" = 2
app="${DEST_V2:-$HOME/Applications/Pénélope V2.app}"
test ! -e "$app" || { echo "Destination déjà occupée"; exit 1; }
build="${UI_BUILD:-$PWD/target/debug}"
rtc="$PWD/target/rtc/WebRTC.xcframework/macos-x86_64_arm64"
test -x "$build/penelope-ui"
test -x "$base/bin/penelope-v2"
./tools/rtc.sh
mkdir -p "$app/Contents/"{Resources,MacOS}
helper="$app/Contents/Helpers/Voix.app"
bin="$helper/Contents/MacOS"
mkdir -p "$bin" "$helper/Contents/"{Resources,Frameworks}
ditto "$rtc/WebRTC.framework" "$helper/Contents/Frameworks/WebRTC.framework"
cp ios/Host/WebRTC-LICENSE.txt assets/ruban.svg assets/Ruban.icns "$helper/Contents/Resources/"
cp "$base/bin/penelope-v2" "$bin/penelope"
cp "$base/bin/penelope-companion" "$bin/"
swiftc -I target/native/swift target/native/swift/penelope_apple.swift -swift-version 5 -F "$rtc" -Xlinker -rpath -Xlinker @executable_path/../Frameworks mac/*.swift ios/Host/Link/*.swift ios/Host/Voice/Wire.swift ios/Host/Voice/Duplex.swift target/native/release/libpenelope_apple.a -o "$bin/Voix"
cp assets/Ruban.icns "$app/Contents/Resources/"
cp "$build/penelope-ui" "$app/Contents/MacOS/penelope-ui-v2"
swiftc -parse-as-library tools/Camera.swift -o "$app/Contents/MacOS/Camera"
python3 - "$app" "$helper" "$root" <<'PY'
import plistlib,sys,pathlib
app,helper,root=sys.argv[1:]
for path,name,exe,suffix in [(app,'Pénélope V2','penelope-ui-v2',''),(helper,'Voix Pénélope V2','Voix','.voix')]:
    p=dict(CFBundleName=name,CFBundleDisplayName=name,CFBundleIdentifier='local.penelope.atelier.v2'+suffix,
        CFBundleExecutable=exe,CFBundlePackageType='APPL',CFBundleShortVersionString='2.0.0',CFBundleVersion='7',
        CFBundleIconFile='Ruban.icns',LSUIElement=bool(suffix),NSHighResolutionCapable=True,
        NSCameraUsageDescription='Joindre une photo au chat local.',
        NSMicrophoneUsageDescription='Dialoguer avec Pénélope V2 sur ce Mac.',
        NSLocalNetworkUsageDescription='Accepter un appel vocal depuis l’iPhone.',
        LSEnvironment=dict(PENELOPE_V2_HOME=root,PENELOPE_HOME=root))
    (pathlib.Path(path)/'Contents/Info.plist').write_bytes(plistlib.dumps(p))
PY
for file in "$helper/Contents/Frameworks/WebRTC.framework" "$bin/"* "$app/Contents/MacOS/"*; do
  codesign --force --options runtime --sign - "$file"
done
# Les autorisations TCC restent demandées au premier usage. WebRTC est signé
# ad hoc, sans Team ID commun avec le processus qui le charge.
sign_local() {
  local target="$1" rights
  shift
  rights="$(mktemp)"
  python3 - "$rights" "$@" <<'PYRIGHTS'
import sys,plistlib
with open(sys.argv[1], "wb") as out:
    plistlib.dump({"com.apple.security." + item: True for item in sys.argv[2:]},out)
PYRIGHTS
  codesign --force --options runtime --entitlements "$rights" --sign - "$target"
  rm "$rights"
}
sign_local "$helper" device.audio-input cs.disable-library-validation
sign_local "$app/Contents/MacOS/Camera" device.camera
sign_local "$app" device.camera device.audio-input
codesign --verify --deep --strict "$app"
