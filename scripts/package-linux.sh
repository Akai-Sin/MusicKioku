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
  VERSION="$(cargo metadata --no-deps --format-version=1 --locked | python3 -c 'import sys,json; print(json.load(sys.stdin)["packages"][0]["version"])')"
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Binary not found: $BIN_PATH" >&2
  exit 1
fi

case "$ARCH" in
  x86_64|amd64) ARCH="x86_64"; DEB_ARCH="amd64" ;;
  aarch64|arm64) ARCH="aarch64"; DEB_ARCH="arm64" ;;
  *) DEB_ARCH="$ARCH" ;;
esac

DIST_DIR="$REPO_ROOT/dist"
mkdir -p "$DIST_DIR"

seed_exts() {
  local dest="$1"
  mkdir -p "$dest"
  if [[ -n "$EXT_DIR" && -d "$EXT_DIR" ]]; then
    for d in "$EXT_DIR"/*; do
      [[ -d "$d" ]] || continue
      if [[ -f "$d/manifest.json" && -f "$d/main.js" ]]; then
        local id
        id="$(basename "$d")"
        mkdir -p "$dest/$id"
        cp -f "$d/manifest.json" "$dest/$id/manifest.json"
        cp -f "$d/main.js" "$dest/$id/main.js"
      fi
    done
    cat > "$dest/extensions.json" <<'JSON'
[
  {"id": "audio.lossless.flac", "enabled": true, "settings": {}},
  {"id": "community.spotiflacbridge", "enabled": true, "settings": {}},
  {"id": "aura.eclipse.tigro", "enabled": true, "settings": {}},
  {"id": "codeberg.kotazi_dev.lossless", "enabled": true, "settings": {}}
]
JSON
  fi
}

# 1. Portable tar.gz bundle
PORT_STAGE="$DIST_DIR/_stage_linux_portable"
PORT_ROOT="$PORT_STAGE/MusicKioku"
rm -rf "$PORT_STAGE"
mkdir -p "$PORT_ROOT/data/extensions"

cp -f "$BIN_PATH" "$PORT_ROOT/musickioku"
chmod 0755 "$PORT_ROOT/musickioku"
cp -f "$REPO_ROOT/assets/icon/icon.png" "$PORT_ROOT/icon.png"
printf "MusicKioku portable: settings, cache and extensions live in ./data beside this executable.\n" > "$PORT_ROOT/portable.txt"

cat > "$PORT_ROOT/README.txt" <<TXT
MusicKioku (Linux ${ARCH} Portable)

Run:
  ./musickioku

Runtime libraries required on Debian/Ubuntu:
  sudo apt install -y libgtk-3-0 libwebkit2gtk-4.1-0 libasound2 libdbus-1-3 libayatana-appindicator3-1
  (Ubuntu 24.04+: use libgtk-3-0t64 libasound2t64 if package names transitioned)
TXT

seed_exts "$PORT_ROOT/data/extensions"
if [[ -f "$PORT_ROOT/data/extensions/extensions.json" ]]; then
  mv -f "$PORT_ROOT/data/extensions/extensions.json" "$PORT_ROOT/data/extensions.json"
fi

PORT_TAR="$DIST_DIR/MusicKioku-Portable-linux-${ARCH}.tar.gz"
rm -f "$PORT_TAR"
tar -C "$PORT_STAGE" -czf "$PORT_TAR" "MusicKioku"
rm -rf "$PORT_STAGE"
echo "Created $PORT_TAR"

# 2. Debian .deb package
if command -v dpkg-deb >/dev/null 2>&1; then
  DEB_STAGE="$DIST_DIR/_stage_deb"
  rm -rf "$DEB_STAGE"
  mkdir -p \
    "$DEB_STAGE/DEBIAN" \
    "$DEB_STAGE/usr/bin" \
    "$DEB_STAGE/usr/lib/musickioku" \
    "$DEB_STAGE/usr/share/applications" \
    "$DEB_STAGE/usr/share/icons/hicolor/256x256/apps"

  cp -f "$BIN_PATH" "$DEB_STAGE/usr/lib/musickioku/musickioku"
  chmod 0755 "$DEB_STAGE/usr/lib/musickioku/musickioku"
  printf "deb\n" > "$DEB_STAGE/usr/lib/musickioku/deb.txt"
  ln -sf ../lib/musickioku/musickioku "$DEB_STAGE/usr/bin/musickioku"

  seed_exts "$DEB_STAGE/usr/lib/musickioku/starter_extensions"

  cp -f "$REPO_ROOT/assets/icon/icon.png" "$DEB_STAGE/usr/share/icons/hicolor/256x256/apps/musickioku.png"
  cat > "$DEB_STAGE/usr/share/applications/musickioku.desktop" <<'DESKTOP'
[Desktop Entry]
Name=MusicKioku
Comment=Native YouTube Music & Spotify client with Bit-Perfect audio & Lossless FLAC extensions
Exec=/usr/bin/musickioku %u
Icon=musickioku
Terminal=false
Type=Application
Categories=AudioVideo;Audio;Player;Music;
StartupWMClass=musickioku
MimeType=x-scheme-handler/musickioku;
DESKTOP

  DEB_VER="${VERSION//-nightly./~nightly.}"
  INSTALLED_KB="$(du -sk "$DEB_STAGE/usr" | awk '{print $1}')"
  cat > "$DEB_STAGE/DEBIAN/control" <<CONTROL
Package: musickioku
Version: ${DEB_VER}
Section: sound
Priority: optional
Architecture: ${DEB_ARCH}
Installed-Size: ${INSTALLED_KB}
Maintainer: vtungo7
Homepage: https://github.com/Akai-Sin/MusicKioku
Depends: libc6, libgtk-3-0t64 | libgtk-3-0, libwebkit2gtk-4.1-0, libasound2t64 | libasound2, libdbus-1-3
Recommends: libayatana-appindicator3-1 | libappindicator3-1
Description: Native YouTube Music & Spotify client with Lossless FLAC extensions
 Native music client with Spotify integration, Queue Mix modes,
 Bit-Perfect audio, AutoMix, and Lossless FLAC / HQ audio extension routing.
CONTROL

  DEB_OUT="$DIST_DIR/MusicKioku_${DEB_ARCH}.deb"
  rm -f "$DEB_OUT"
  dpkg-deb --build --root-owner-group "$DEB_STAGE" "$DEB_OUT"
  rm -rf "$DEB_STAGE"
  echo "Created $DEB_OUT"
fi
