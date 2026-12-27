#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p target/Ruban.iconset
{
  echo '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">'
  echo '<rect x="98" y="102" width="828" height="828" rx="190" fill="#191822"/>'
  echo '<rect x="101" y="105" width="822" height="822" rx="188" fill="none" stroke="#363445" stroke-width="6"/>'
  echo '<g transform="translate(235 224) scale(18)">'
  sed '1d;$d' assets/ruban.svg
  echo '</g></svg>'
} > target/Ruban.svg
for size in 16 32 128 256 512; do
  rsvg-convert -w "$size" -h "$size" target/Ruban.svg > "target/Ruban.iconset/icon_${size}x${size}.png"
  rsvg-convert -w "$((size*2))" -h "$((size*2))" target/Ruban.svg > "target/Ruban.iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns target/Ruban.iconset -o assets/Ruban.icns
