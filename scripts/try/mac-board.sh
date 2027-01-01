#!/bin/bash
# The first two minutes of a lesson with one of the ways to show the board. $1: where to, $2: the way
cd "$(dirname "$0")/../.."
out="$PWD/${1:?where to}"; how="board $2"; app=/Applications/starfall.app; bin="$HOME/.local/bin"
home="$HOME/Library/Application Support/starfall"; mkdir -p "$out" "$home" "$bin"
. scripts/try/mac-helpers.sh
start() { # "plain" draws without the graphics driver
  local how_drawn=(); [ "$way" = plain ] && how_drawn=(--env SLINT_BACKEND=winit-software)
  open "${how_drawn[@]}" --env RUST_BACKTRACE=full --env STARFALL_BOARD="$way" --stderr "$out/said-$n.txt" "$app"; sleep 8; alive
}
way="$2"; system_profiler SPDisplaysDataType | head -12
install_app; install -m 755 scripts/try/lesson-ai.js "$bin/claude"; echo '{"agreed":true}' > "$home/settings.json"; allow; allow_more
printf 'How plants eat\n\nPlants make their food from light, water and air.\nThis is called photosynthesis.\nIt happens in the leaves, and gives us oxygen.\n' > /tmp/notes.txt
open -a TextEdit /tmp/notes.txt; sleep 4; start
step "$way"; ask "Teach me this page"; expect "teaches How plants eat" 20; sleep 62; picture question; drawn
step "answered"; press Oxygen; sleep 8; picture back; drawn; sleep 16; picture break; drawn
step "back from the break"; press "Go on now"; sleep 10; picture covered; drawn
finish
