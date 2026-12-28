#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
for command in macos voice inspect; do
  for identity in '' -; do
    if PENELOPE_MAC_MODE=distribution PENELOPE_MAC_SIGN_IDENTITY="$identity" "./tools/$command.sh"; then
      exit 1
    fi
  done
done
