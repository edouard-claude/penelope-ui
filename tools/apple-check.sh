#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
./tools/decision-test/check.sh
swiftc ios/Shared/ChatStatus.swift tools/chat-test/main.swift -o target/chat-test
target/chat-test
./tools/rtc.sh
lib="$PWD/target/rtc/WebRTC.xcframework"
rtc="$lib/macos-x86_64_arm64"
xcrun swift-format lint --strict mac/LocalTrust.swift mac/MacHost.swift ios/Host/Voice/PhoneCall.swift ios/Host/Link/SignedRequest.swift tools/relay-test/TrustChecks.swift
swiftc -typecheck -swift-version 5 -F "$rtc" mac/*.swift ios/Host/Link/*.swift ios/Host/Voice/Wire.swift ios/Host/Voice/Duplex.swift
xcrun --sdk iphonesimulator swiftc -swift-version 5 -target arm64-apple-ios27.0-simulator -typecheck -F "$lib/ios-x86_64_arm64-simulator" ios/Host/*.swift ios/Host/*/*.swift ios/Shared/*.swift
xcrun --sdk iphonesimulator swiftc -swift-version 5 -target arm64-apple-ios27.0-simulator -typecheck -application-extension ios/Activity/*.swift ios/Shared/*.swift
swiftc -D RELAY_TEST -F "$rtc" -Xlinker -rpath -Xlinker "$rtc" mac/LocalTrust.swift ios/Host/Link/*.swift tools/relay-test/TrustChecks.swift -o target/rtc/trust
target/rtc/trust
