#!/bin/bash
# Tries starfall on a Mac with real programs and a pretend AI. Everything it saw is left in the folder given.
cd "$(dirname "$0")/../.."
cli="${CARGO_TARGET_DIR:-target}/dist/starfall-cli"
app="${CARGO_TARGET_DIR:-target}/package/starfall.app"
out="${1:?where to}"
mkdir -p "$out"
sw_vers; system_profiler SPDisplaysDataType | grep -i resolution
echo "== programs"; "$cli" programs | tr '\n' ',' | cut -c1-600; echo
node scripts/try/ai.js scripts/try/jobs.txt 1234 > "$out/told.txt" 2>&1 & ai=$!
sleep 1
echo "== job"; "$cli" go --at http://127.0.0.1:1234/v1 -m pretend "try everything" > "$out/job.txt" 2>&1 & job=$!
( sleep 100; kill $job 2>/dev/null ) & wait $job
cat "$out/job.txt"
screencapture -x "$out/after-job.png"
echo "== states"
for w in Untitled Calculator; do "$cli" state "$w"; "$cli" see "$w" "$out/see-$w.png"; done
kill $ai
osascript -e 'tell application "TextEdit" to close every document saving no' -e 'quit app "Calculator"' >/dev/null 2>&1
echo "== the app"
open "$app"; sleep 6
screencapture -x "$out/app.png"
"$cli" state starfall | head -40
pgrep -l starfall; ps -o rss=,%cpu= -p "$(pgrep -x starfall | head -1)"
osascript -e 'tell application "System Events" to keystroke " " using {control down, shift down}'; sleep 2
screencapture -x "$out/app-shortcut.png"
ls ~/Library/Logs/DiagnosticReports 2>/dev/null | grep -i starfall && cat ~/Library/Logs/DiagnosticReports/starfall* | head -150
killall starfall
exit 0
