#!/bin/bash
# Tries an update on a Mac: an older starfall finds the package that was just made, and becomes it.
# Everything is signed with a key that is made here and thrown away. Run it after package.sh.
set -euo pipefail
cd "$(dirname "$0")/../.."
target="${CARGO_TARGET_DIR:-target}"
out="$(mkdir -p "${1:?where to}" && cd "$1" && pwd)"
work="$(mktemp -d)"
app=/Applications/starfall.app
export PATH="$(brew --prefix openssl@3)/bin:$PATH"
picture() { screencapture -x "$out/$1.png"; }
number() { defaults read "$app/Contents/Info" CFBundleShortVersionString; }

mkdir "$work/site"
cp "$target/package/starfall-mac-update.tar.gz" "$work/site/"
cp "$target/package/starfall-mac-update.tar.gz" "$work/site/starfall-windows-update.tar.gz"
openssl genpkey -algorithm ed25519 -out "$work/key.pem"
key=$(openssl pkey -in "$work/key.pem" -pubout -outform DER | tail -c 32 | base64)
STARFALL_PUBLIC="$key" bash scripts/sign-update.sh "$work/site" "$work/key.pem"
python3 -m http.server 4188 --bind 127.0.0.1 --directory "$work/site" > "$out/update-asked.txt" 2>&1 & server=$!

echo "== an older one"
cp Cargo.toml Cargo.lock "$work/"
trap 'cp "$work/Cargo.toml" "$work/Cargo.lock" .; kill $server' EXIT
sed -i '' '1,/^version = /s/^version = .*/version = "0.0.1"/' Cargo.toml
STARFALL_UPDATES=http://127.0.0.1:4188 STARFALL_UPDATE_KEY="$key" cargo build --profile dist --bin starfall
rm -rf "$app"
cp -R "$target/package/starfall.app" "$app"
cp "$target/dist/starfall" "$app/Contents/MacOS/starfall"
plutil -replace CFBundleShortVersionString -string 0.0.1 "$app/Contents/Info.plist"
codesign --force --sign - "$app"
home="$HOME/Library/Application Support/starfall"
mkdir -p "$home"
echo '{"plan":"claude","agreed":true}' > "$home/settings.json"
# Started from here it may do what this terminal may do.
"$app/Contents/MacOS/starfall" > "$out/update.txt" 2>&1 & old=$!
sleep 12
number
picture update-offered

echo "== the new one"
osascript -e 'tell application "System Events" to key code 36'
for _ in $(seq 60); do kill -0 $old 2>/dev/null || break; sleep 0.5; done
kill -0 $old 2>/dev/null && { picture update-stuck; cat "$out/update.txt"; echo "the old one still runs"; exit 1; }
sleep 6
picture update-done
cat "$out/update.txt" "$out/update-asked.txt"
number
codesign --verify --strict --verbose=2 "$app"
ls -A /Applications | grep -i starfall
pgrep -fl "$app/Contents/MacOS/starfall"
[ "$(number)" = "$(sed -n 's/^version = "\(.*\)"/\1/p' "$work/Cargo.toml" | head -1)" ]
pkill -x starfall || true
rm -rf "$app"
