#!/bin/bash
# Asks all the time while somebody types in our own window. The program was built with stress.py.
cd "$(dirname "$0")/../.."
out="$PWD/${1:?where to}"; how=stress; app=/Applications/starfall.app; bin="$HOME/.local/bin"
home="$HOME/Library/Application Support/starfall"; mkdir -p "$out" "$home" "$bin"
. scripts/try/mac-helpers.sh
install_app; install -m 755 scripts/try/session-ai.js "$bin/claude"
echo '{"agreed":true}' > "$home/settings.json"; allow; allow_more
for what in ${2:-front under field front under field}; do
  step "asks $what"; pkill -x starfall; sleep 1
  open --env RUST_BACKTRACE=1 --env STARFALL_ASKS=$what --stderr "$out/said-$n.txt" "$app"; sleep 8; press ""
  end=$((SECONDS + 35))
  while [ $SECONDS -lt $end ] && running; do
    perl -e 'alarm 10; exec @ARGV' osascript -e 'tell application "System Events" to keystroke "all these letters change the window "'
  done
  if running; then answers && note "- $what: still there, $(tail -1 "$out/said-$n.txt")" || fault "$what: it does not answer"
  else note "- $what: CLOSED ITSELF, $(grep asked "$out/said-$n.txt" | tail -1), $(grep -m1 -A1 "panicked at" "$out/said-$n.txt" | tr '\n' ' ' | grep -o 'subclass.*')"; faults=$((faults + 1)); fi
  picture
done
rm -f "$reports"/starfall*.ips; finish
