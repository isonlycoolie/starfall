#!/bin/bash
# Words typed straight onto the bubble, without opening anything: none may be lost.
cd "$(dirname "$0")/../.."
out="$PWD/${1:?where to}"; how=onto; app=/Applications/starfall.app; bin="$HOME/.local/bin"
home="$HOME/Library/Application Support/starfall"; mkdir -p "$out" "$home" "$bin"
. scripts/try/mac-helpers.sh
install_app; install -m 755 scripts/try/session-ai.js "$bin/claude"; echo '{"agreed":true}' > "$home/settings.json"; allow; allow_more
who() { osascript -e 'tell application "System Events" to tell process "starfall" to get {frontmost, name of every window, value of attribute "AXMain" of every window, value of attribute "AXFocused" of every window}' 2>&1 | cut -c1-300; }
taken() { said | grep -q "job  task $1," && echo "taken $1" || { fault "task $1 was lost"; who; said | tail -n 3 | cut -c1-200; }; }
start; n=20
for round in 1 2 3 4; do
  step "opened, and asked, $round"; ask "task $n, first"; expect "end  " 30; sleep $((round)); who; picture before
  step "straight onto the bubble, $round"; type_in "task $((n + 1)), onto the bubble" 0.2; sleep 1; picture; sleep 4; taken $((n + 1))
  step "onto it once more, $round"; type_in "task $((n + 2)), onto the bubble" 0.2; sleep 5; taken $((n + 2))
  step "opened the moment it is sent, $round"; ask "task $((n + 3)), and open" 0; open "$app"; sleep 0.8; who; sleep 0.2; type_in "task $((n + 4)), at once" 0.2; sleep 1; picture; sleep 4; taken $((n + 3)); taken $((n + 4))
  key 53; n=$((n + 6))
done
finish
