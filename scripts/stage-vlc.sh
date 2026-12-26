#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VLC_APP="/Applications/VLC.app"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --vlc-app)
      VLC_APP="$2"
      shift 2
      ;;
    *)
      echo "Unknown argument: $1" >&2
      exit 1
      ;;
  esac
done

SRC_FW="$VLC_APP/Contents/Frameworks"
DST_DIR="$ROOT_DIR/vendor/vlc"

if [[ ! -d "$SRC_FW" ]]; then
  echo "Error: VLC Frameworks directory not found at $SRC_FW" >&2
  exit 1
fi

LIBVLC_SRC="$(realpath "$SRC_FW/libvlc.dylib")"
LIBVLCCORE_SRC="$(realpath "$SRC_FW/libvlccore.dylib")"

if [[ ! -f "$LIBVLC_SRC" || ! -f "$LIBVLCCORE_SRC" ]]; then
  echo "Error: Missing libvlc.dylib or libvlccore.dylib in $SRC_FW" >&2
  exit 1
fi

echo "Staging self-contained VLC 4 runtime from: $VLC_APP"
rm -rf "$DST_DIR"
mkdir -p "$DST_DIR"

# Copy concrete binaries matching their @rpath/libvlc.dylib and @rpath/libvlccore.dylib IDs
cp -f "$LIBVLC_SRC" "$DST_DIR/libvlc.dylib"
cp -f "$LIBVLCCORE_SRC" "$DST_DIR/libvlccore.dylib"
chmod 755 "$DST_DIR/libvlc.dylib" "$DST_DIR/libvlccore.dylib"

# Copy plugins and lua helpers preserving exact mtimes so plugins.dat cache stays valid (26ms startup)
cp -pR "$SRC_FW/plugins" "$DST_DIR/plugins"
if [[ -d "$SRC_FW/lua" ]]; then
  cp -pR "$SRC_FW/lua" "$DST_DIR/lua"
fi

echo "Verifying staged dylib linkage:"
otool -L "$DST_DIR/libvlc.dylib" | sed 's/^/  /'
otool -L "$DST_DIR/libvlccore.dylib" | head -n 6 | sed 's/^/  /'
echo "Staged runtime size: $(du -sh "$DST_DIR" | awk '{print $1}')"
echo "Done -> $DST_DIR"
