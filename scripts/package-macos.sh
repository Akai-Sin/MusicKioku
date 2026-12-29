#!/usr/bin/env bash
set -euo pipefail

VERSION=""
ARCH="$(uname -m)"
BIN_PATH="target/release/musickioku"
EXT_DIR=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --version) VERSION="$2"; shift 2 ;;
    --arch) ARCH="$2"; shift 2 ;;
    --bin) BIN_PATH="$2"; shift 2 ;;
    --ext-dir) EXT_DIR="$2"; shift 2 ;;
    *) echo "Unknown arg: $1" >&2; exit 1 ;;
  esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
cd "$REPO_ROOT"

if [[ -z "$VERSION" ]]; then
  VERSION="$(cargo xtask version)"
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Binary not found: $BIN_PATH" >&2
  exit 1
fi

case "$ARCH" in
  aarch64|arm64) ARCH="arm64" ;;
  x86_64|amd64) ARCH="x86_64" ;;
esac

DIST_DIR="$REPO_ROOT/dist"
STAGE="$DIST_DIR/_stage_macos_${ARCH}"
APP_NAME="MusicKioku.app"
APP_DIR="$STAGE/$APP_NAME"
rm -rf "$STAGE"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp -f "$BIN_PATH" "$APP_DIR/Contents/MacOS/musickioku"
chmod 0755 "$APP_DIR/Contents/MacOS/musickioku"
cp LICENSE docs/legal/NOTICE.md "$APP_DIR/Contents/Resources/"

# Generate AppIcon.icns cleanly from assets/icon/icon.png using native macOS tools.
ICONSET="$STAGE/AppIcon.iconset"
mkdir -p "$ICONSET"
SRC_PNG="$REPO_ROOT/assets/icon/icon.png"
for sz in 16 32 128 256 512; do
  sips -z "$sz" "$sz" "$SRC_PNG" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
  dbl=$((sz * 2))
  sips -z "$dbl" "$dbl" "$SRC_PNG" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP_DIR/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

if [[ -n "$EXT_DIR" ]]; then
  cargo xtask package-extensions "$EXT_DIR" "$APP_DIR/Contents/Resources/starter_extensions"
fi

cat > "$APP_DIR/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>MusicKioku</string>
  <key>CFBundleExecutable</key>
  <string>musickioku</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>io.github.akaisin.musickioku</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>MusicKioku</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.music</string>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>CFBundleURLTypes</key>
  <array>
    <dict>
      <key>CFBundleURLName</key>
      <string>musickioku Jam</string>
      <key>CFBundleURLSchemes</key>
      <array>
        <string>musickioku</string>
      </array>
    </dict>
  </array>
</dict>
</plist>
PLIST

# Ad-hoc signature required on Apple Silicon macOS so binaries are allowed to launch cleanly.
codesign --force --deep --sign - "$APP_DIR"

if [[ $ARCH == universal ]]; then
  lipo "$APP_DIR/Contents/MacOS/musickioku" -verify_arch arm64 x86_64
  DMG_OUT="$DIST_DIR/MusicKioku-macOS.dmg"
else
  DMG_OUT="$DIST_DIR/MusicKioku-macos-${ARCH}.dmg"
  ZIP_OUT="$DIST_DIR/MusicKioku-macos-${ARCH}.app.zip"
  rm -f "$ZIP_OUT"
  ditto -c -k --sequesterRsrc --keepParent "$APP_DIR" "$ZIP_OUT"
  echo "Created $ZIP_OUT"
fi

DMG_STAGE="$STAGE/dmg_root"
mkdir -p "$DMG_STAGE"
cp -R "$APP_DIR" "$DMG_STAGE/"
ln -s /Applications "$DMG_STAGE/Applications"

rm -f "$DMG_OUT"
hdiutil create -volname "MusicKioku" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_OUT" >/dev/null
rm -rf "$STAGE"
echo "Created $DMG_OUT"
