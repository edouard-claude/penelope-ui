#!/bin/sh
# Construit les liaisons et la bibliothèque à partir du même contrat verrouillé.
set -eu
cd "$(dirname "$0")/../native"
export CARGO_TARGET_DIR="$PWD/../target/native"
out="$CARGO_TARGET_DIR/swift"
case "${1:-mac}" in
  mac) triple= ;;
  simulator) triple=aarch64-apple-ios-sim ;;
  device) triple=aarch64-apple-ios ;;
  *) echo "usage: $0 [mac|simulator|device]" >&2; exit 2 ;;
esac
cargo +1.98 build --locked --release --lib
mkdir -p "$out"
tmp=$(mktemp -d "$CARGO_TARGET_DIR/bindings.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
cargo +1.98 run --locked --features bindgen --bin generate-swift -- generate \
  --library "$CARGO_TARGET_DIR/release/libpenelope_apple.a" --language swift --out-dir "$tmp" --no-format
mv "$tmp/penelope_appleFFI.modulemap" "$tmp/module.modulemap"
for file in "$tmp"/*; do
  cmp -s "$file" "$out/${file##*/}" || mv "$file" "$out/"
done
if [ -n "${triple:-}" ]; then
  cargo +1.98 build --locked --release --lib --target "$triple"
fi
