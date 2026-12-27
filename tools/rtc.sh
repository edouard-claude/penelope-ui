#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p target/rtc
cd target/rtc
sum=34c3be7fbb40818e1f56215d58998811771692c8324d4583a1237ecc6fbaffa7
if [ ! -f rtc.zip ]; then
  curl -fsSL --retry 3 https://github.com/stasel/WebRTC/releases/download/159.0.0/WebRTC-M159.xcframework.zip -o rtc.tmp
  mv rtc.tmp rtc.zip
fi
echo "$sum  rtc.zip" | shasum -a 256 -c -
if [ ! -e ".$sum" ] || [ ! -d WebRTC.xcframework ]; then
  unzip -qo rtc.zip
  touch ".$sum"
fi
