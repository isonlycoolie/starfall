#!/bin/bash
# Says which version is the newest and signs it, so that every starfall can tell it is ours.
# sign-update.sh <folder with the packages> <private key>. It leaves update.json and update.sig in the folder.
# The key stays with the person who publishes, and is not on GitHub: take both starfall-*-update.tar.gz from the draft
# of the version, run this, and add the two files to the draft before it is published.
set -euo pipefail
folder="${1:?folder}" key="${2:?key}"
cd "$(dirname "$0")/.."
version="${VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
voice=$(sed -n 's/^const VOICE: u64 = \(.*\);/\1/p' src/update.rs)
# The key has to be the half of the one inside starfall, or nobody could update again.
# The name is not PUBLIC, which Windows sets to C:\Users\Public.
public=$(openssl pkey -in "$key" -pubout -outform DER | tail -c 32 | base64)
[ "$public" = "${STARFALL_PUBLIC:-$(tr -d '\r\n' < src/update.pub)}" ] || { echo "this is not the key starfall knows"; exit 1; }
sign() { openssl pkeyutl -sign -rawin -inkey "$key" -in "$1" -out "$2"; }
part() { # the system
  local file="starfall-$1-update.tar.gz"
  sign "$folder/$file" "$folder/part.sig"
  printf '"%s": {"file": "%s", "signature": "%s"}' "$1" "$file" "$(base64 < "$folder/part.sig" | tr -d '\n')"
}
news=$(awk -v v="## $version" '$0 == v {on = 1; next} /^## / {on = 0} on && /^- / {print substr($0, 3)}' CHANGELOG.md |
  head -4 | sed 's/\\/\\\\/g; s/"/\\"/g; s/.*/"&"/' | paste -sd, -)
[ -n "$news" ] || { echo "CHANGELOG.md says nothing about $version"; exit 1; }
printf '{"version": "%s", "voice": %s, "news": [%s], %s, %s}\n' \
  "$version" "$voice" "$news" "$(part windows)" "$(part mac)" > "$folder/update.json"
sign "$folder/update.json" "$folder/update.sig"
rm "$folder/part.sig"
cat "$folder/update.json"
