#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"
export CARGO="$(which cargo)"

if [[ ! -d "$ROOT_DIR/vendor/vlc/plugins" ]]; then
  "$ROOT_DIR/scripts/stage-vlc.sh"
fi

echo "Building release binary..."
cargo build --release

echo "Packaging self-contained macOS .app bundle via rune bundle..."
rune bundle --format app --bin-path "$ROOT_DIR/target/release/ansuz" "$@"

APP_DIR="$ROOT_DIR/target/bundle/Ansuz.app"
if [[ ! -d "$APP_DIR" ]]; then
  APP_DIR="$(find "$ROOT_DIR/target" -maxdepth 4 -name "Ansuz.app" -type d | head -n 1)"
fi

if [[ -z "${APP_DIR:-}" || ! -d "$APP_DIR" ]]; then
  echo "Error: Could not find generated Ansuz.app" >&2
  exit 1
fi

# Preserve exact plugin mtimes so VLC's plugins.dat cache remains valid inside the .app bundle
echo "Preserving VLC plugins.dat timestamps inside $APP_DIR..."
rm -rf "$APP_DIR/Contents/Resources/vlc/plugins"
cp -pR "$ROOT_DIR/vendor/vlc/plugins" "$APP_DIR/Contents/Resources/vlc/plugins"

# Include both Dark and Light Magic Rune .icns icons inside Resources for inspection/customization
cp -p "$ROOT_DIR/assets/AppIcon-dark.icns" "$APP_DIR/Contents/Resources/AppIcon-dark.icns"
cp -p "$ROOT_DIR/assets/AppIcon-light.icns" "$APP_DIR/Contents/Resources/AppIcon-light.icns"

echo "Ad-hoc signing $APP_DIR..."
codesign --force --deep --sign - "$APP_DIR"
codesign --verify --deep --strict "$APP_DIR"

echo "Bundle ready: $APP_DIR ($(du -sh "$APP_DIR" | awk '{print $1}'))"
