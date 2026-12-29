#!/usr/bin/env bash
set -euo pipefail
arch=$(uname -m)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cargo xtask package-extensions "$PWD/_exts/extensions" "$tmp/expected"
cd dist
if [[ $(uname) == Linux ]]; then
  platform=linux
  debarch=$(dpkg --print-architecture)
  files=("MusicKioku_${debarch}.deb" "MusicKioku-Portable-linux-$arch.tar.gz")
  test "$(dpkg-deb -f "${files[0]}" Architecture)" = "$debarch"
  dpkg-deb -x "${files[0]}" "$tmp/deb"
  tar xzf "${files[1]}" -C "$tmp"
  bin="$tmp/deb/usr/bin/musickioku"
  cmp "$bin" "$tmp/MusicKioku/musickioku"
  diff -r "$tmp/expected" "$tmp/deb/usr/lib/musickioku/starter_extensions"
  mv "$tmp/expected/extensions.json" "$tmp/extensions.json"
  cmp "$tmp/extensions.json" "$tmp/MusicKioku/data/extensions.json"
  diff -r "$tmp/expected" "$tmp/MusicKioku/data/extensions"
  ldd "$bin" > "$tmp/libs"
  if grep 'not found' "$tmp/libs"; then exit 1; fi
  launch=(xvfb-run -a env LIBGL_ALWAYS_SOFTWARE=1 "$bin")
else
  dmg=MusicKioku-macOS.dmg
  hdiutil verify "$dmg"
  hdiutil attach -readonly -nobrowse -mountpoint "$tmp/disk" "$dmg"
  trap 'hdiutil detach "$tmp/disk" && rm -rf "$tmp"' EXIT
  test "$(readlink "$tmp/disk/Applications")" = /Applications
  ditto "$tmp/disk/MusicKioku.app" "$tmp/MusicKioku.app"
  hdiutil detach "$tmp/disk"
  trap 'rm -rf "$tmp"' EXIT
  app="$tmp/MusicKioku.app"
  plutil -lint "$app/Contents/Info.plist"
  codesign --verify --all-architectures --deep --strict "$app"
  bin="$app/Contents/MacOS/musickioku"
  lipo "$bin" -verify_arch x86_64 arm64
  otool -arch all -L "$bin" > "$tmp/libs"
  if grep -E '^[[:space:]]+/(opt|usr/local|Users)/' "$tmp/libs"; then exit 1; fi
  diff -r "$tmp/expected" "$app/Contents/Resources/starter_extensions"
  launch=("$bin")
fi
# Exercise the packaged executable with an isolated profile and require a rendered frame.
YTM_DATA_DIR="$tmp/profile" YTM_MUTE=1 YTM_SCRIPT_DIR="$tmp" YTM_SCRIPT='4:s:smoke;16:s:smoke;40:q' "${launch[@]}" &
pid=$!
for ((i=0; i<100; i++)); do
  if ! kill -0 "$pid" 2>/dev/null; then break; fi
  sleep 1
done
if kill -0 "$pid" 2>/dev/null; then kill "$pid"; exit 1; fi
wait "$pid"
file "$tmp/smoke.png"
file -b "$tmp/smoke.png" | grep -q "PNG image data"
if [[ $(uname) == Darwin ]]; then exit 0; fi
mkdir ../verified
cp "${files[@]}" ../verified/
shasum -a 256 "${files[@]}" > "../verified/$platform-$arch.sha256"
echo "$GITHUB_SHA" > "../verified/$platform-$arch.revision"
