#!/bin/bash
# Somebody allowed an older starfall and puts a new one in its place. The yes stays in the list, switched on, but the
# system does not count it any more. They must not be stuck there.
cd "$(dirname "$0")/../../.."
out="$PWD/${1:?where to}"; how=permission; app=/Applications/starfall.app
home="$HOME/Library/Application Support/starfall"; mkdir -p "$out" "$home"
. scripts/try/mac-helpers.sh
db="/Library/Application Support/com.apple.TCC/TCC.db"
of() { codesign -d -r- "$1" 2>/dev/null | sed -n 's/.*designated => //p'; }
yes_for() { # what the system writes down when somebody switches on the starfall with this seal
  csreq -r="$1" -b /tmp/seal && sudo sqlite3 "$db" "INSERT OR REPLACE INTO access
    (service, client, client_type, auth_value, auth_reason, auth_version, csreq, indirect_object_identifier, flags)
    VALUES ('kTCCServiceAccessibility', 'app.starfall.desktop', 0, 2, 4, 1, X'$(xxd -p /tmp/seal | tr -d '\n')', 'UNUSED', 0);"
  sudo pkill tccd; sleep 2
}
row() { sudo sqlite3 "$db" "SELECT auth_value, hex(csreq) FROM access WHERE client = 'app.starfall.desktop' AND service = 'kTCCServiceAccessibility';"; }
there() { # the first question only makes a program begin to describe itself
  for _ in 1 2 3 4 5; do osascript -l JavaScript scripts/try/mac-press.js "nothing has this name" > /tmp/there 2>&1; grep -q "among: ." /tmp/there && break; sleep 1; done
  cat /tmp/there
}
# The system's own question is a window of another program.
question() { osascript -l JavaScript scripts/try/mac-press.js "$1" universalAccessAuthWarn 2>&1 | cut -c1-300; }
asks() { there | grep -q "mouse and keyboard for you"; }
is() { "${@:2}" && note "- ok: $1" || fault "$1"; }
not() { ! "$@"; }
echo '{"plan":"api","picked":true,"agreed":true,"api":{"address":"http://127.0.0.1:1234/v1","model":"pretend"}}' > "$home/settings.json"

hdiutil attach -quiet -nobrowse -mountpoint /tmp/image /tmp/starfall-mac.dmg; cp -R /tmp/image/starfall.app "$app"
old=$(of "$app"); cp -R "$app" /tmp/new.app
install -m 755 /tmp/fixed/starfall /tmp/new.app/Contents/MacOS/starfall; codesign --force --sign - /tmp/new.app; new=$(of /tmp/new.app)
echo "old: $old"; echo "new: $new"; [ "$old" != "$new" ] || fault "both have one seal"

step "0.1.8, allowed"; yes_for "$old"; start; is "it does not ask again" not asks; picture
step "0.1.8 with the yes of another version"; pkill -x starfall; sleep 1; yes_for "$new"; start; is "it asks" asks
before=$(row); press Allow; sleep 5; picture; is "0.1.8 leaves them stuck: still switched on, still not counted" [ "$(row)" = "$before" ]
osascript -e 'tell application "System Settings" to quit'
step "the new one with the yes of 0.1.8"; pkill -x starfall; sleep 1; yes_for "$old"; rm -rf "$app"; cp -R /tmp/new.app "$app"; start; picture; is "it asks" asks
press Allow; sleep 5; picture
is "the old yes is gone" not grep -q "^2" <(row)
is "nothing covers the question" not pgrep -x "System Settings"
is "it offers to open again" grep -q "Open again" <(there)
question "Open System Settings"; sleep 6; picture; echo "in the list: $(row | cut -c1-200)"
is "starfall is in the list, switched off" grep -q "^0" <(row)
step "they switch it on"
sudo sqlite3 "$db" "UPDATE access SET auth_value = 2 WHERE client = 'app.starfall.desktop' AND service = 'kTCCServiceAccessibility';"; sudo pkill tccd; sleep 5
osascript -e 'tell application "System Settings" to quit'; open "$app"; sleep 2; picture
if there | grep -q "Open again"; then note "- it was not told, so it is opened again"; press "Open again"; sleep 9; else note "- it was told at once"; press Start; sleep 2; fi
picture; is "it works again" grep -q "Do anything\|Connect an AI" <(there); is "and does not ask" not asks; alive
step "somebody new"; pkill -x starfall; sleep 1; sudo sqlite3 "$db" "DELETE FROM access WHERE client = 'app.starfall.desktop';"; sudo pkill tccd; rm "$home/settings.json"; start
press Allow; sleep 5; picture; is "nothing covers the question" not pgrep -x "System Settings"
question "Open System Settings"; sleep 6; is "starfall is in the list, switched off" grep -q "^0" <(row); osascript -e 'tell application "System Settings" to quit'
step "Allow twice does not take the new yes away"; pkill -x starfall; sleep 1; sudo sqlite3 "$db" "DELETE FROM access WHERE client = 'app.starfall.desktop';"; sudo pkill tccd; start
press Allow; sleep 3; yes_for "$new"; press Allow; sleep 3; is "it is still there" grep -q "^2" <(row); finish
