# What the visit in mac-session.sh is made of.
reports="$HOME/Library/Logs/DiagnosticReports"; faults=0; n=0; now=""; quit=""
note() { echo "$*"; echo "$*" >> "${GITHUB_STEP_SUMMARY:-/dev/null}"; }
fault() { faults=$((faults + 1)); note "- FAULT in \"$now\": $*"; picture fault; }
running() { pgrep -x starfall > /dev/null; }
picture() { screencapture -x "$out/$(printf %02d $n)-${1:-seen}-$(echo "$now" | tr ' ,' '--').png"; }
said() { cat "$home"/log/*.txt 2>/dev/null; }
key() { osascript -e "tell application \"System Events\" to key code $1"; }
shortcut() { osascript -e 'tell application "System Events" to keystroke " " using {control down, shift down}'; }
press() { osascript -l JavaScript scripts/try/mac-press.js "$1" 2>&1 | cut -c1-900; }
type_in() { osascript -e "tell application \"System Events\" to keystroke \"$1\""; sleep "${2:-0.5}"; key 36; }
start() { open --env RUST_BACKTRACE=1 --stderr "$out/said-$n.txt" "$app"; sleep 8; alive; }

install_app() {
  sw_vers; uname -m
  hdiutil attach -quiet -nobrowse -mountpoint /tmp/starfall-image /tmp/starfall-mac.dmg || exit 2
  cp -R /tmp/starfall-image/starfall.app "$app" && hdiutil detach -quiet /tmp/starfall-image
}
# What a person allows in the settings. Only on this machine, which is thrown away afterwards.
permit() { # the list, the service
  sudo sqlite3 "$1/Library/Application Support/com.apple.TCC/TCC.db" "INSERT OR REPLACE INTO access
    (service, client, client_type, auth_value, auth_reason, auth_version, indirect_object_identifier, flags)
    VALUES ('$2', 'app.starfall.desktop', 0, 2, 3, 1, 'UNUSED', 0);"
}
allow() { permit "" kTCCServiceAccessibility; sudo pkill tccd; }
allow_more() { permit "" kTCCServiceScreenCapture; permit "$HOME" kTCCServiceMicrophone; sudo pkill tccd; }

# Is it still there? If not, its report is shown and it is opened again.
alive() {
  running && return 0
  sleep 15 # the system takes a moment to write its report
  fault "it closed itself"
  cat "$out"/said-*.txt | tail -n 40
  for report in "$reports"/starfall*.ips; do
    [ -f "$report" ] && python3 scripts/try/mac-report.py "$report" && mv "$report" "$out/"
  done
  open --env RUST_BACKTRACE=1 --stderr "$out/said-$n-again.txt" "$app"; sleep 8
  running || { note "- it does not open again"; finish; }
  return 1
}
step() { n=$((n + 1)); now="$1"; echo; echo "== $n $now"; mark=$(said | wc -l); }
ask() { mark=$(said | wc -l); open "$app"; sleep 1; type_in "$1" "${2:-0.5}"; }
expect() { # words in its log since they asked, seconds
  for _ in $(seq "$2"); do
    said | tail -n "+$((mark + 1))" | grep -q "$1" && { alive && echo "ok"; return; }
    running || { alive; return; }
    sleep 1
  done
  fault "no \"$1\" after $2 seconds"; said | tail -n 12 | cut -c1-300
}
finish() {
  ls "$reports"/starfall*.ips 2>/dev/null && { fault "a crash report was left"; for r in "$reports"/starfall*.ips; do python3 scripts/try/mac-report.py "$r"; mv "$r" "$out/"; done; }
  [ -n "$quit" ] && running && fault "it did not end when told to"
  echo; echo "== its log"; said | cut -c1-260 | tail -n 150; cp -R "$home/log" "$out/" 2>/dev/null
  note "$how on macOS $(sw_vers -productVersion): $n steps, $faults faults"
  exit $((faults > 0))
}
