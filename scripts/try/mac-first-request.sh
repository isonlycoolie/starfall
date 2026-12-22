#!/bin/bash
# The first request on a Mac, with the app people download. Fails if starfall closes itself.
cd "$(dirname "$0")/../.."
out="${1:?where to}"; ai="${2:?connected or none}"
app=/Applications/starfall.app
home="$HOME/Library/Application Support/starfall"
reports="$HOME/Library/Logs/DiagnosticReports"
mkdir -p "$out" "$home"
sw_vers; uname -m
hdiutil attach -quiet -nobrowse -mountpoint /tmp/starfall-image /tmp/starfall-mac.dmg || exit 2
cp -R /tmp/starfall-image/starfall.app "$app" && hdiutil detach -quiet /tmp/starfall-image

# What a person allows in the settings. Only for this machine, which is thrown away afterwards.
sudo sqlite3 "/Library/Application Support/com.apple.TCC/TCC.db" "INSERT OR REPLACE INTO access
  (service, client, client_type, auth_value, auth_reason, auth_version, indirect_object_identifier, flags)
  VALUES ('kTCCServiceAccessibility', 'app.starfall.desktop', 0, 2, 3, 1, 'UNUSED', 0);"
sudo pkill tccd
if [ "$ai" = connected ]; then
  echo '{"plan":"api","picked":true,"agreed":true,"api":{"address":"http://127.0.0.1:1234/v1","model":"pretend"}}'
  node scripts/try/ai.js scripts/try/mac.txt 1234 > "$out/told.txt" 2>&1 &
else
  echo '{"agreed":true}'
fi > "$home/settings.json"

alive() { pgrep -x starfall > /dev/null; }
picture() { screencapture -x "$out/$1.png"; }
open --env RUST_BACKTRACE=1 --stderr "$PWD/$out/said.txt" "$app"
sleep 8; picture 1-opened
alive || echo "CLOSED before the request"
osascript -e 'tell application "System Events" to keystroke "open the calculator"'
sleep 1; picture 2-written
osascript -e 'tell application "System Events" to key code 36'
for second in $(seq 40); do
  alive || { echo "CLOSED $second seconds after the request"; closed=1; break; }
  [ "$second" = 3 ] && picture 3-asked
  sleep 1
done
picture 4-end
echo "== what it said"; cat "$out/said.txt"
echo "== its log"; tail -n 30 "$home"/log/*.txt
[ -n "${closed:-}" ] && sleep 20 # the system takes a moment to write its report
cp "$reports"/starfall* "$out/" 2>/dev/null
for report in "$out"/starfall*.ips; do [ -f "$report" ] && python3 scripts/try/mac-report.py "$report"; done
[ -z "${closed:-}" ]
