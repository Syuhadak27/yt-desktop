#!/usr/bin/env bash
# Assemble a universal macOS .app from the two cargo release binaries.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="$ROOT/build"
APP="$BUILD_DIR/SyTubeDesktop.app"
BIN_X86="$ROOT/target/x86_64-apple-darwin/release/sytube-desktop"
BIN_ARM="$ROOT/target/aarch64-apple-darwin/release/sytube-desktop"
PLIST="$ROOT/Info.plist"
PNG="$ROOT/assets/icon.png"
ICONSET="$BUILD_DIR/AppIcon.iconset"

for req in "$BIN_X86" "$BIN_ARM" "$PLIST" "$PNG"; do
  if [ ! -f "$req" ]; then
    echo "missing required file: $req" >&2
    exit 1
  fi
done

rm -rf "$APP" "$ICONSET"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$ICONSET"

# One executable containing both slices.
lipo -create -output "$APP/Contents/MacOS/SyTubeDesktop" "$BIN_X86" "$BIN_ARM"
chmod +x "$APP/Contents/MacOS/SyTubeDesktop"

echo "universal binary architectures:"
lipo -archs "$APP/Contents/MacOS/SyTubeDesktop"

cp "$PLIST" "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"

# Build AppIcon.icns from reference PNG.
sips -z 16 16     "$PNG" --out "$ICONSET/icon_16x16.png"     >/dev/null
sips -z 32 32     "$PNG" --out "$ICONSET/icon_16x16@2x.png"  >/dev/null
sips -z 32 32     "$PNG" --out "$ICONSET/icon_32x32.png"     >/dev/null
sips -z 64 64     "$PNG" --out "$ICONSET/icon_32x32@2x.png"  >/dev/null
sips -z 128 128   "$PNG" --out "$ICONSET/icon_128x128.png"   >/dev/null
sips -z 256 256   "$PNG" --out "$ICONSET/icon_128x128@2x.png" >/dev/null
sips -z 256 256   "$PNG" --out "$ICONSET/icon_256x256.png"   >/dev/null
sips -z 512 512   "$PNG" --out "$ICONSET/icon_256x256@2x.png" >/dev/null
sips -z 512 512   "$PNG" --out "$ICONSET/icon_512x512.png"   >/dev/null
sips -z 1024 1024 "$PNG" --out "$ICONSET/icon_512x512@2x.png" >/dev/null
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

# Ad-hoc signature: the app launches locally. Notarization / Developer ID
# signing is a later step (it needs Apple credentials in the repository).
codesign --force --deep --sign - "$APP"

# Distribution artifacts.
ZIP_PATH="$BUILD_DIR/SyTubeDesktop-universal.zip"
DMG_PATH="$BUILD_DIR/SyTubeDesktop-universal.dmg"

rm -f "$ZIP_PATH" "$DMG_PATH" "$BUILD_DIR/checksums.txt"
ditto -c -k --keepParent "$APP" "$ZIP_PATH"
hdiutil create -volname "SyTube Desktop" -srcfolder "$APP" -ov -format UDZO "$DMG_PATH" >/dev/null

(
  cd "$BUILD_DIR"
  shasum -a 256 \
    "SyTubeDesktop-universal.zip" \
    "SyTubeDesktop-universal.dmg" \
    > "checksums.txt"
)

echo "packaged:"
ls -lh "$ZIP_PATH" "$DMG_PATH" "$BUILD_DIR/checksums.txt"
