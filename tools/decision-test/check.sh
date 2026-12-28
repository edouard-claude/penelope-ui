#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mkdir -p target
./tools/native-swiftc.sh ios/Host/Link/DecisionProof.swift tools/decision-test/main.swift -o target/decision-test
target/decision-test
