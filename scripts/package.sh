#!/bin/bash
# Makes what people get on a Mac: starfall.app with its voice inside, in a disk image. Nothing is downloaded later.
# Without IDENTITY (a Developer ID) it is signed for this machine only, and others have to allow it by hand.
set -euo pipefail
cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
out="$target/package"
app="$out/starfall.app"
cargo build --profile dist --locked --bin starfall
rm -rf "$app" "$out/starfall-mac.dmg" "$out/image"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out/star.iconset"
cp "$target/dist/starfall" "$app/Contents/MacOS/starfall"
sed "s/VERSION/$version/g" scripts/Info.plist > "$app/Contents/Info.plist"
for size in 16 32 128 256 512; do
  sips -z $size $size assets/star-large.png --out "$out/star.iconset/icon_${size}x$size.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) assets/star-large.png --out "$out/star.iconset/icon_${size}x$size@2x.png" >/dev/null
done
iconutil -c icns "$out/star.iconset" -o "$app/Contents/Resources/star.icns"
bash scripts/voice.sh "$out/voice"
cp -R "$out/voice" "$app/Contents/Resources/voice"

sign() {
  if [ -n "${IDENTITY:-}" ]; then
    codesign --force --timestamp --options runtime --entitlements scripts/entitlements.plist --sign "$IDENTITY" "$1"
  else
    codesign --force --sign - "$1"
  fi
}
for library in "$app"/Contents/Resources/voice/*.dylib; do sign "$library"; done
sign "$app"
codesign --verify --strict --verbose=2 "$app"

# For those who have starfall already: everything but the voice models, which stay as they are.
tar -czf "$out/starfall-mac-update.tar.gz" --exclude '*.onnx' --exclude tokens.txt -C "$app/Contents" .

mkdir "$out/image"
cp -R "$app" "$out/image/"
ln -s /Applications "$out/image/Applications"
hdiutil create -quiet -volname starfall -srcfolder "$out/image" -format UDZO "$out/starfall-mac.dmg"
rm -rf "$out/image"
ls -lh "$out/starfall-mac.dmg"
