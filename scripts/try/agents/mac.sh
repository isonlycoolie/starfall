#!/bin/bash
# A visit to the agents on a Mac, as a person would: pasting, calling one with @, correcting it, coming back later.
cd "$(dirname "$0")/../../.."
out="$PWD/${1:?where to}"; how=agents; app=/Applications/starfall.app
home="$HOME/Library/Application Support/starfall"; mkdir -p "$out" "$home"
. scripts/try/mac-helpers.sh
install_app; allow; allow_more
node scripts/try/agents/ai.js > "$out/told.txt" & sleep 2
echo '{"plan":"api","picked":true,"agreed":true,"api":{"address":"http://127.0.0.1:1234/v1","model":"pretend"}}' > "$home/settings.json"
mouse() { osascript -l JavaScript scripts/try/agents/mouse.js "$@"; }
# As a hand does it: the one key goes down, then the other.
paste_in() { osascript -e 'tell application "System Events"
  key down command
  delay 0.1
  key code 9
  delay 0.1
  key up command
end tell'; sleep 0.7; }
# As a program for the clipboard does it: one key that says the other is down.
paste_for_them() { osascript -e 'tell application "System Events" to keystroke "v" using {command down}'; sleep 0.7; }
again() { pkill -x starfall; sleep 2; start; }
# In what the AI was told with these words: there is, or there is not, this.
told() {
  python3 - "$out/told.txt" "$@" <<'PY' && echo "ok: $*" || fault "$*"
import json, sys
file, words, how, what = sys.argv[1:]
all = [json.loads(l) for l in open(file)]
it = [a["told"] for a in all if words in a.get("words", "")]
sys.exit(not it or (what in it[-1]) != (how == "has"))
PY
}
step "pasted right after opening"; echo -n "pasted words" | pbcopy; start; paste_in; picture; key 36; expect "end  Done" 40; told "pasted words" has "JOB"
step "pasted by a clipboard program"; again; echo -n "from a program" | pbcopy; paste_for_them; picture; key 36; expect "end  Done" 40; told "from a program" has "JOB"
again
step "called with @"; osascript -e 'tell application "System Events" to keystroke "@"'; sleep 1; picture; key 51; type_in "@re"; picture; type_in "what does it cost"; expect "end  Done" 40; picture; told "what does it cost" has "YOU WORK AS Researcher"
step "corrected"; ask "no, in Tanzanian shillings"; expect "end  Done" 40; open "$app"; sleep 1; picture
grep -q shillings "$home/agents.json" && fault "anybody can read what it learned"; ls -l "$home"
step "it goes on later"; again; type_in "@Researcher"; sleep 1; picture; type_in "go on"; expect "end  Done" 40
told "go on" has "1. Prices in Tanzanian shillings"; told "go on" has "LAST TIME"; told "go on" "has not" "0712"
step "it starts new"; again; type_in "@Researcher"; sleep 1; mouse starfall click 269 160; sleep 1; picture; mouse starfall click 269 204; sleep 1; picture; open "$app"; type_in "begin anew"; expect "end  Done" 40
told "begin anew" has "1. Prices in Tanzanian shillings"; told "begin anew" "has not" "LAST TIME"
step "pasted into the small bar while it works"; ask "slowly"; sleep 5; picture; echo -n "from the bar" | pbcopy
mouse "starfall bubble" click 280 53; sleep 1; paste_in; picture; key 36; expect "from the bar" 20; expect "end  " 40; picture
step "its page"; open "$app"; sleep 1; press Settings; mouse starfall some; press Agents; sleep 1; picture; press Researcher; sleep 1; picture; press "What it learned"; sleep 1; picture
step "a new one"; press Back; sleep 1; press "New agent"; sleep 1; picture; osascript -e 'tell application "System Events" to keystroke "Bank"'; press "Create agent"; sleep 1; picture
osascript -e 'tell application "System Events" to keystroke "Counts the money."'; sleep 0.5; press "Create agent"; sleep 1; picture; press "Try it"; sleep 1; picture
type_in "hello"; expect "end  Done" 40; told "hello" has "YOU WORK AS Bank"; open "$app"; sleep 1; picture
step "still there"; alive; finish
