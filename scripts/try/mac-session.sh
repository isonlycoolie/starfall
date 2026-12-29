#!/bin/bash
# A long visit to starfall on a Mac, with the app people download: many requests, waits, stops, windows coming and going.
# When it closes itself the report is kept, it is opened again, and the visit goes on: so all faults show in one run.
cd "$(dirname "$0")/../.."
out="$PWD/${1:?where to}"; how="${2:?claude, codex, service, new, signed-out, image, other, many, race, quick or voice}"
app=/Applications/starfall.app; bin="$HOME/.local/bin"
home="$HOME/Library/Application Support/starfall"
mkdir -p "$out" "$home" "$bin"
. scripts/try/mac-helpers.sh
mouse() { osascript -l JavaScript scripts/try/agents/mouse.js "$@"; sleep 0.5; }
install_app
[ "$how" = signed-out ] && npm install --silent --prefix "$HOME/.local" -g @anthropic-ai/claude-code
case "$how" in
  codex) install -m 755 scripts/try/session-ai.js "$bin/codex" ;;
  service | signed-out) ;;
  *) install -m 755 scripts/try/session-ai.js "$bin/claude" ;;
esac
[ "$how" = image ] && from_the_image
[ "$how" = other ] && as_someone_else
[ "$how" = voice ] && a_microphone
if [ "$how" = service ]; then
  node scripts/try/session-ai.js serve 1234 & sleep 2
  echo '{"plan":"api","picked":true,"agreed":true,"api":{"address":"http://127.0.0.1:1234/v1","model":"pretend"}}'
elif [ "$how" != new ]; then echo '{"agreed":true}'; fi > "$home/settings.json"

if [ "$how" = new ]; then
  rm "$home/settings.json"
  step "opened for the very first time"; start; picture
  step "allowed while it is open"; press Allow; sleep 2; picture; allow; sleep 5; press Start; sleep 2; alive
  if ! grep -q '"agreed": true' "$home/settings.json"; then
    # macOS did not tell it, so the person opens it once more.
    step "opened again after it was allowed"; pkill -x starfall; sleep 2; start; picture; press Start; sleep 2; picture
    grep -q '"agreed": true' "$home/settings.json" || fault "it does not begin"
  fi
else
  allow; [ "$how" = voice ] || allow_more
  step "opened"; start; press "" ; picture
fi
if [ "$how" = signed-out ]; then
  step "a request without being signed in"; ask "task 1, say hello"; expect "end  Failed" 60; picture
  step "asked again"; ask "task 1, say hello"; expect "end  Failed" 60; finish
fi
[ "$how" = voice ] && . scripts/try/mac-voice.sh
if [ "$how" = race ]; then
  # Our own window is in front and changes all the time while the AI looks again and again.
  for i in $(seq 100 107); do
    step "window and AI at once, $((i - 99))"
    ask "task $i, look and look"; sleep 1; picture; expect "job " 10
    for _ in $(seq 8); do
      open "$app"; running || break
      osascript -e 'tell application "System Events" to keystroke "all of these letters change the window again and again "'
    done
    alive; key 53; sleep 1
  done
  finish
fi
if [ "$how" = many ]; then
  size
  for i in $(seq 20 59); do
    step "request $i of many"
    ask "task $i, again" 0.2; [ $((i % 3)) = 0 ] && shortcut; [ $((i % 5)) = 0 ] && key 53
    expect "end  " 40
  done
  size; finish
fi
if [ "$how" = quick ]; then
  # Somebody who does not wait: right after a short answer, and right after a very long one. Every request must be read.
  everything() { # numbers
    for t in "$@"; do said | grep -q "task $t[,. ]" && echo "taken $t" || fault "task $t was lost"; done
  }
  for round in 1 2 3; do
    r=$((round * 20))
    step "three requests after a short answer, $round"; ask "task $r, first"; expect "end  " 40; sleep 4
    for n in 1 2 3; do ask "task $((r + n)), quickly" 0.2; done; sleep 10; picture; everything $r $((r + 1)) $((r + 2)) $((r + 3))
    step "three requests after a long answer, $round"; ask "task $((r + 7)), long"; expect "end  " 40; sleep 4
    for n in 11 12 13; do ask "task $((r + n)), quickly" 0.2; done; sleep 10; picture; everything $((r + 7)) $((r + 11)) $((r + 12)) $((r + 13))
    step "written at once after a long answer, $round"; ask "task $((r + 17)), long"; expect "end  " 40
    open "$app"; type_in "task $((r + 18)), quickly" 0.2; sleep 10; picture; everything $((r + 18))
  done
  finish
fi
step "first request"; ask "task 1, say hello"; expect "end  Done..Hello" 40; picture
step "a job in the calculator"; ask "task 2, how much is it"; expect "end  Done..It is 56" 60; picture
step "more is said while it works"; ask "task 3, make some notes"; sleep 6; ask "task 4, one more line"; expect "end  " 80; picture
step "stopped with escape"; ask "task 5, take very long"; sleep 7; picture; key 53; expect "end  Stopped" 20
step "stopped with its button"; ask "task 5, take very long"; sleep 5; press Stop; expect "end  Stopped" 20
step "stopped, and it goes on"; ask "task 5, take very long"; sleep 5; press Stop; expect "end  Stopped" 20; sleep 1; picture
step "on again"; press "Go on"; sleep 6; picture; key 53; expect "end  Stopped" 20
step "it asks, they answer"; ask "task 6, paint it"; expect "end  Asks" 40; picture; sleep 3; type_in "blue"; expect "end  Done" 40
step "a very long request, and a long answer"; ask "task 7, $(printf 'please read all of this and more. %.0s' $(seq 25))"; expect "end  Done" 60; picture
[ "$how" = image ] && finish
step "a page in the browser"; ask "task 8, show me the page"; expect "end  " 80; picture
step "a picture of a window"; ask "task 9, look at it"; expect "end  " 80; picture
step "a job with a plan"; ask "task 10, in two steps"; expect "end  Done" 60
step "nothing for a while"; sleep 30; ask "task 11, still there"; expect "end  Done" 40
step "the shortcut, many times"; for _ in 1 2 3 4 5 6 7 8 9 10; do shortcut; sleep 0.3; done; sleep 2; alive
step "three requests at once"; for n in 12 13 14; do ask "task $n, quickly" 0.2; done; expect "end  " 60; sleep 5
step "opened and closed while it works"; ask "task 15, slowly"; for _ in 1 2 3 4; do open "$app"; sleep 0.6; press Close; done; expect "end  " 60
step "its settings"; open "$app"; sleep 1; press Settings; sleep 2; picture; mouse starfall down; press "Falling star"; mouse starfall down; press "Pictures"; picture; press Back; sleep 1; alive
step "what it stays out of"; press Settings; mouse starfall down; mouse starfall down; mouse starfall down; press "Stays out of"; sleep 1; picture; press Banking; sleep 1; picture; press Back; press Back; sleep 1; alive
step "what was said before"; press History; sleep 1; picture; press "Hide history"; sleep 1; alive
step "the agents, and a new one"; press Settings; mouse starfall some; press Agents; sleep 1; picture; press "New agent"; sleep 1; picture; press Cancel; sleep 1; press Back; press Back; sleep 1; alive
step "a new conversation"; open "$app"; sleep 1; press "New conversation"; ask "task 16, begin anew"; expect "end  Done" 40
step "its AI ends in the middle"; ask "task 17, go"; sleep 0.4; pkill -f "session-ai|bin/claude"; sleep 12; picture
[ "$how" = service ] && { node scripts/try/session-ai.js serve 1234 & sleep 2; }
ask "task 18, once more"; expect "end  Done" 60
step "stopped, and something else"; ask "task 100, look and look"; sleep 3; press Stop; sleep 2; press Change; sleep 1; picture; type_in "task 219, rather this"; sleep 3; picture; key 53; expect "end  Stopped" 20
step "it listens"; open "$app"; sleep 1; press Speak; sleep 6; picture; press "Stop listening"; sleep 2; alive
step "ended by the person"; open "$app"; sleep 1; osascript -e 'tell application "System Events" to keystroke "q" using command down'; sleep 4; quit=1
finish
