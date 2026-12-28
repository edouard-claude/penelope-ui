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
# Le runtime le plus récent de l’image peut dépasser le SDK de Xcode actif.
sdk=$(xcrun --sdk iphonesimulator --show-sdk-version)
sim=$(xcrun simctl list runtimes -j | python3 -c '
import json, subprocess, sys
def version(value):
    return tuple(map(int, value.split(".")))[:2]

sdk = version(sys.argv[1])
runtimes = [r for r in json.load(sys.stdin)["runtimes"] if r["isAvailable"]
            and r["name"].startswith("iOS 27.") and version(r["version"]) <= sdk]
for runtime in sorted(runtimes, key=lambda r: version(r["version"]), reverse=True):
    for device in runtime["supportedDeviceTypes"]:
        if device["productFamily"] != "iPhone":
            continue
        print(runtime["name"], device["name"], file=sys.stderr)
        result = subprocess.run(["xcrun", "simctl", "create", "Penelope-Consent",
                                 device["identifier"], runtime["identifier"]],
                                stdout=subprocess.PIPE, text=True)
        if result.returncode == 0:
            print(result.stdout.strip())
            sys.exit(0)
sys.exit("Aucun simulateur iPhone compatible avec iOS 27 et le SDK " + sys.argv[1])
' "$sdk")
trap 'xcrun simctl delete "$sim"' EXIT
xcrun simctl bootstatus "$sim" -b
xcodebuild -quiet -project ios/Penelope.xcodeproj -scheme Penelope \
  -destination "platform=iOS Simulator,id=$sim" -derivedDataPath "$PWD/target/consent" \
  -parallel-testing-enabled NO -only-testing:VoiceConsentTests -only-testing:PenelopeUITests/VoiceTests test
