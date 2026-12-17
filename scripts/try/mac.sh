#!/bin/bash
# Tries starfall on a Mac with real programs and a pretend AI. Everything it saw is left in the folder given.
cd "$(dirname "$0")/../.."
target="${CARGO_TARGET_DIR:-target}"
cli="$target/dist/starfall-cli"
app="$target/package/starfall.app"
out="${1:?where to}"
mkdir -p "$out"
sw_vers
pretend() { # the jobs, the file for what the AI was told
  [ -n "${ai:-}" ] && kill "$ai" && wait "$ai" 2>/dev/null
  node scripts/try/ai.js "$1" 1234 > "$2" 2>&1 & ai=$!
  sleep 1
}
picture() { screencapture -x "$out/$1.png"; }
keys() { osascript -e "tell application \"System Events\" to $1"; }
close_all() { pkill -x TextEdit; pkill -x Calculator; pkill -x Safari; sleep 1; }

echo "== voice"
ln -sfn "$PWD/$target/package/voice" "$target/voice"
test=$(cargo test --profile dist --locked --lib --no-run 2>&1 | sed -n 's/.*(\(.*\)).*/\1/p' | tail -1)
cp "$test" "$target/dist/tests"
mkdir -p "$out/said"
say -o "$out/said/1.wav" --data-format=LEI16@16000 "Scroll down to the end of the page."
say -v Daniel -o "$out/said/2.wav" --data-format=LEI16@16000 "Open the calculator and multiply twelve by three."
STARFALL_WAVS="$PWD/$out/said" "$target/dist/tests" --ignored --nocapture recordings 2>&1 | grep -v "^$"

echo "== menu"
pretend scripts/try/mac-menu.txt "$out/told-menu.txt"
"$cli" go --at http://127.0.0.1:1234/v1 -m pretend "open a menu"
picture menu
"$cli" places Untitled | grep -E "Menu|Check"
"$cli" see Untitled "$out/bold.png"
close_all

echo "== job"
pretend scripts/try/mac.txt "$out/told.txt"
"$cli" go --at http://127.0.0.1:1234/v1 -m pretend "try everything" > "$out/job.txt" 2>&1 & job=$!
( sleep 120; kill $job 2>/dev/null ) & wait $job
cat "$out/job.txt"
picture after-job
"$cli" state Untitled
close_all

echo "== without the AI"
"$cli" go --at http://127.0.0.1:1234/v1 -m pretend "Wait, open Calculator, click 7, click Multiply, click 6 and then press enter."
"$cli" state Calculator
close_all

echo "== the app, new"
open "$app"; sleep 5
picture app-new
pkill -x starfall; sleep 1

echo "== the app, allowed"
# Started from here it may do what this terminal may do.
home="$HOME/Library/Application Support/starfall"
mkdir -p "$home"
echo '{"plan":"api","agreed":true,"api":{"address":"http://127.0.0.1:1234/v1","model":"pretend"}}' > "$home/settings.json"
pretend scripts/try/mac.txt "$out/told-app.txt"
"$app/Contents/MacOS/starfall" > "$out/app.txt" 2>&1 & sleep 5
picture app-home
top -l 2 -s 3 -pid "$(pgrep -x starfall)" -stats pid,cpu,mem | tail -1
sample starfall 2 -file "$out/sample.txt" >/dev/null 2>&1
keys 'keystroke "try everything"'; sleep 1
picture app-written
keys 'key code 36'; sleep 3
picture app-working; sleep 4
picture app-working-2; sleep 25
picture app-done
"$cli" state starfall | head -60
picture app-after
keys 'keystroke " " using {control down, shift down}'; sleep 1; picture app-shortcut
open "$app"; sleep 2; picture app-opened-again
cat "$out/app.txt" "$home/settings.json"
pkill -x starfall; kill "$ai"; close_all
ls ~/Library/Logs/DiagnosticReports 2>/dev/null | grep -i starfall && head -150 ~/Library/Logs/DiagnosticReports/starfall*
exit 0
