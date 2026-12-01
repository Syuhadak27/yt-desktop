#!/usr/bin/env bash
# Assemble a universal macOS .app from the two cargo release binaries.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP="$ROOT/build/SyTubeDesktop.app"
BIN_X86="$ROOT/target/x86_64-apple-darwin/release/sytube-desktop"
BIN_ARM="$ROOT/target/aarch64-apple-darwin/release/sytube-desktop"
PNG="$ROOT/assets/icon.png"
ICONSET="$ROOT/build/AppIcon.iconset"

for bin in "$BIN_X86" "$BIN_ARM"; do
  if [ ! -f "$bin" ]; then
    echo "missing build output: $bin" >&2
    exit 1
  fi
done

rm -rf "$APP" "$ICONSET"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$ICONSET"

# One executable containing both slices.
lipo -create -output "$APP/Contents/MacOS/SyTubeDesktop" "$BIN_X86" "$BIN_ARM"
chmod +x "$APP/Contents/MacOS/SyTubeDesktop"

cp "$ROOT/Info.plist" "$APP/Contents/Info.plist"
printf 'APPL????' > "$APP/Contents/PkgInfo"

# Build AppIcon.icns from the reference PNG (512x512 source).
sips -z 16 16 "$PNG" --out "$ICONSET/icon_16x16.png" >/dev/null
sips -z 32 32 "$PNG" --out "$ICONSET/icon_16x16@2x.png" >/dev/null
sips -z 32 32 "$PNG" --out "$ICONSET/icon_32x32.png" >/dev/null
sips -z 64 64 "$PNG" --out "$ICONSET/icon_32x32@2x.png" >/dev/null
sips -z 128 128 "$PNG" --out "$ICONSET/icon_128x128.png" >/dev/null
sips -z 256 256 "$PNG" --out "$ICONSET/icon_128x128@2x.png" >/dev/null
sips -z 256 256 "$PNG" --out "$ICONSET/icon_256x256.png" >/dev/null
sips -z 512 512 "$PNG" --out "$ICONSET/icon_256x256@2x.png" >/dev/null
sips -z 512 512 "$PNG" --out "$ICONSET/icon_512x512.png" >/dev/null
sips -z 1024 1024 "$PNG" --out "$ICONSET/icon_512x512@2x.png" >/dev/null
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

# Ad-hoc signature: the app launches locally. Notarization / Developer ID
# signing is a later step (it needs Apple credentials in the repository).
codesign --force --deep --sign - "$APP"

# Distribution artifacts.
ditto -c -k --keepParent "$APP" "$ROOT/build/SyTubeDesktop-universal.zip"
hdiutil create -volname "SyTube Desktop" -srcfolder "$APP" -ov -format UDZO \
  "$ROOT/build/SyTubeDesktop-universal.dmg"
shasum -a 256 \
  "$ROOT/build/SyTubeDesktop-universal.zip" \
  "$ROOT/build/SyTubeDesktop-universal.dmg" \
  > "$ROOT/build/checksums.txt"

echo "packaged:"
ls -lh "$ROOT/build/SyTubeDesktop-universal.zip" \
      "$ROOT/build/SyTubeDesktop-universal.dmg" \
      "$ROOT/build/checksums.txt"
