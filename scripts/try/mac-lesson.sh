#!/bin/bash
# A lesson on the board beside a page, an answer, a break, an exam, and the board again from the history.
cd "$(dirname "$0")/../.."
out="$PWD/${1:?where to}"; how=lesson; app=/Applications/starfall.app; bin="$HOME/.local/bin"
home="$HOME/Library/Application Support/starfall"; mkdir -p "$out" "$home" "$bin"
. scripts/try/mac-helpers.sh
install_app; install -m 755 scripts/try/lesson-ai.js "$bin/claude"; echo '{"agreed":true}' > "$home/settings.json"; allow; allow_more
printf 'How plants eat\n\nPlants make their food from light, water and air.\nThis is called photosynthesis.\nIt happens in the leaves, and gives us oxygen.\n' > /tmp/notes.txt
open -a TextEdit /tmp/notes.txt; sleep 4; start
step "a lesson beside the page"; ask "Teach me this page"; expect "teaches How plants eat" 20; sleep 14; picture early; sleep 48; picture question; drawn
step "answered"; press Oxygen; expect "THEIR ANSWER .*RIGHT" 20; sleep 7; picture back; sleep 16; picture break
step "back from the break"; press "Go on now"; sleep 10; picture covered; press Start; sleep 28; picture exam; drawn; size
step "handed in"; press Light; sleep 1; press "Hand in"; sleep 1; picture sure; press "Hand in anyway"; expect "THE EXAM IS OVER" 10; sleep 9; picture marks
now="the end"; expect "end  Done" 60; step "the end"; sleep 2; press Larger; sleep 2; picture larger; press "Save as PDF"; sleep 4; picture saving; press Cancel "$(osascript -e 'tell application "System Events" to get name of first process whose frontmost is true')"; key 53; sleep 1; press Smaller; sleep 2; picture smaller; press "Close the board"; sleep 2; picture closed
step "the board again"; open "$app"; sleep 2; press "Open the board"; sleep 3; picture again
finish
