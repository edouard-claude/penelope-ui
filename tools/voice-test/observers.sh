#!/bin/bash
set -eu
cd "$(dirname "$0")/../.."
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
src=ios/Host/Voice/Duplex.swift
{
  printf 'import AVFoundation\nimport CoreAudio\n'
  sed -n '/^final class SessionObservers/,$p' "$src"
  cat <<'SWIFT'
let observers = SessionObservers()
var hits = 0
func route() { NotificationCenter.default.post(name: AVCaptureDevice.wasDisconnectedNotification, object: nil) }
try observers.begin { hits += 1 }
route()
try observers.begin { hits += 1 }
route()
precondition(hits == 2)
observers.end()
route()
precondition(hits == 2)
try observers.begin { hits += 1 }
route()
precondition(hits == 3)
observers.end()
SWIFT
} >"$d/main.swift"
swiftc "$d/main.swift" -o "$d/test"
"$d/test"
mute=$(sed -n '/func toggleMic()/,/^  }/p' "$src")
grep -q 'clearCaptureObserver()' <<< "$mute"
if grep -q sessionObservers <<< "$mute"; then exit 1; fi
grep -q 'sessionObservers.end()' "$src"
