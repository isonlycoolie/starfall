#!/bin/bash
# Stopped while it works, and something else is asked for in the bubble.
cd "$(dirname "$0")/../.."
out="$PWD/${1:?where to}"; how=change; app=/Applications/starfall.app; bin="$HOME/.local/bin"
home="$HOME/Library/Application Support/starfall"; mkdir -p "$out" "$home" "$bin"
. scripts/try/mac-helpers.sh
install_app; install -m 755 scripts/try/session-ai.js "$bin/claude"; echo '{"agreed":true}' > "$home/settings.json"; allow; allow_more
start
step "stopped"; ask "task 5, take very long"; sleep 5; press Stop; expect "end  Stopped" 20; picture
step "and something else"; mark=$(said | wc -l); press Change; sleep 1; type_in "task 19, rather this"; expect "job  .*task 19, rather this" 20; expect "end  Done" 40; picture
finish
