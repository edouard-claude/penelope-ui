#!/bin/bash
# Chaque exécution a son propre simulateur et son propre trousseau.
set -euo pipefail
cd "$(dirname "$0")/.."
./tools/rtc.sh
if [[ ${SKIP_WEB:-0} != 1 ]]; then
  CARGO_TARGET_DIR="$PWD/target/apple" "$HOME/.cargo/bin/dx" build --platform web --no-default-features --features apple-shell --locked
  mkdir -p ios/Web
  rsync -a --delete target/apple/dx/penelope-ui/debug/web/public/ ios/Web/
fi
test -s ios/Web/index.html
./tools/native.sh simulator
xcodegen generate --spec ios/project.yml
runtime=$(xcrun simctl list runtimes -j | python3 -c 'import json,sys
available = [r for r in json.load(sys.stdin)["runtimes"]
             if r["isAvailable"] and r["name"].startswith("iOS 27.")]
if not available:
    sys.exit("Aucun simulateur iOS 27 disponible. Vérifier la sélection de Xcode.")
print(max(available, key=lambda r: tuple(map(int, r["version"].split("."))))["identifier"])')
sim=$(xcrun simctl create Penelope-Consent com.apple.CoreSimulator.SimDeviceType.iPhone-17 "$runtime")
trap 'xcrun simctl delete "$sim"' EXIT
xcrun simctl bootstatus "$sim" -b
xcodebuild -quiet -project ios/Penelope.xcodeproj -scheme Penelope \
  -destination "platform=iOS Simulator,id=$sim" -derivedDataPath "$PWD/target/consent" \
  -parallel-testing-enabled NO -only-testing:VoiceConsentTests -only-testing:PenelopeUITests/VoiceTests test
