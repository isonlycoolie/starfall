# What the visit in mac-session.sh is made of.
reports="$HOME/Library/Logs/DiagnosticReports"; faults=0; n=0; now=""; quit=""
note() { echo "$*"; echo "$*" >> "${GITHUB_STEP_SUMMARY:-/dev/null}"; }
fault() { faults=$((faults + 1)); note "- FAULT in \"$now\": $*"; picture fault; }
running() { pgrep -x starfall > /dev/null; }
picture() { screencapture -x "$out/$(printf %02d $n)-${1:-seen}-$(echo "$now" | tr ' ,' '--').png"; }
# A lesson that runs is not yet one that can be seen.
drawn() {
  screencapture -x -t bmp /tmp/board.bmp; python3 scripts/try/mac-drawn.py /tmp/board.bmp || fault "the board is empty or garbled"
}
said() { cat "$home"/log/*.txt 2>/dev/null; }
key() { osascript -e "tell application \"System Events\" to key code $1"; }
shortcut() { osascript -e 'tell application "System Events" to keystroke " " using {control down, shift down}'; }
press() { # twice, as the first question only makes a program begin to describe itself
  for _ in 1 2 3; do osascript -l JavaScript scripts/try/mac-press.js "$@" > /tmp/pressed 2>&1; grep -q "^pressed" /tmp/pressed && break; sleep 1; done
  cut -c1-500 /tmp/pressed
}
type_in() { osascript -e "tell application \"System Events\" to keystroke \"$1\""; sleep "${2:-0.5}"; key 36; }
start() { open --env RUST_BACKTRACE=1 --stderr "$out/said-$n.txt" "$app"; sleep 8; alive; }

install_app() {
  sw_vers; uname -m
  hdiutil attach -quiet -nobrowse -mountpoint /tmp/starfall-image /tmp/starfall-mac.dmg || exit 2
  cp -R /tmp/starfall-image/starfall.app "$app" && hdiutil detach -quiet /tmp/starfall-image
  if [ -f /tmp/fixed/starfall ]; then # the app people have, with a new program inside
    install -m 755 /tmp/fixed/starfall "$app/Contents/MacOS/starfall" && codesign --force --sign - "$app"
  fi
}
# Many open it in the disk image and never move it. That is a place nobody can write to.
from_the_image() {
  mkdir /tmp/image && mv "$app" /tmp/image/ && hdiutil create -quiet -volname starfall -srcfolder /tmp/image -format UDZO /tmp/this.dmg
  hdiutil attach -quiet -nobrowse -readonly -mountpoint /Volumes/starfall /tmp/this.dmg
  app=/Volumes/starfall/starfall.app
}
# Another language, another way to write numbers, a dark screen, less motion, larger letters.
as_someone_else() {
  defaults write -g AppleLanguages -array de fr sw; defaults write -g AppleLocale -string de_DE
  defaults write -g AppleInterfaceStyle -string Dark
  sudo defaults write com.apple.universalaccess reduceMotion -bool true
  sudo defaults write com.apple.universalaccess reduceTransparency -bool true
}
size() { note "- starfall uses $(ps -o rss= -p "$(pgrep -x starfall)" | awk '{print int($1 / 1024)}') MB and $(ps -M -p "$(pgrep -x starfall)" | wc -l) threads"; }
# A microphone that hears what this Mac says.
a_microphone() {
  brew install --quiet --cask blackhole-2ch > /dev/null; brew install --quiet switchaudio-osx > /dev/null
  sudo killall coreaudiod; sleep 3
  SwitchAudioSource -t input -s "BlackHole 2ch"; SwitchAudioSource -t output -s "BlackHole 2ch"
  # A room is never perfectly still, and starfall takes perfect silence for a microphone that is off.
  python3 -c '
import random, struct, wave
w = wave.open("/tmp/room.wav", "wb"); w.setnchannels(1); w.setsampwidth(2); w.setframerate(16000)
w.writeframes(b"".join(struct.pack("<h", random.randint(-12, 12)) for _ in range(16000 * 1500)))'
  afplay /tmp/room.wav &
}
speak() { mark=$(said | wc -l); say "$1"; }
# A window that stopped answering is as bad as one that is gone.
answers() { perl -e 'alarm 12; exec @ARGV' osascript -e 'tell application "System Events" to count windows of process "starfall"' > /dev/null 2>&1; }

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
  running && { answers || { fault "its window does not answer"; sample starfall 2 -file "$out/$n-stuck.txt" > /dev/null; }; return 0; }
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
