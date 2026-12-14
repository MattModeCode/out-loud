#!/bin/sh
# Let macOS mask the corners without showing a border behind the artwork.
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
sed 's|<rect .*night.*|<rect width="1024" height="1024" fill="url(#night)"/>|' assets/logo.svg > "$work/mac.svg"
node_modules/.bin/tauri icon "$work/mac.svg" -o "$work/icons"
cp "$work/icons/icon.icns" src-tauri/icons/out-loud.icns
