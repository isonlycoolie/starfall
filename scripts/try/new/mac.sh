#!/bin/bash
# What is new in this version, with real programs, a page that tells by itself what happened to it, and a pretend AI.
cd "$(dirname "$0")/../../.."
out="$PWD/${1:?where to}"; cli="${2:?starfall-cli}"; mkdir -p "$out"
(cd scripts/try/new && python3 -m http.server 8000 >/dev/null 2>&1) & node scripts/try/ai.js scripts/try/new/mac.txt 1234 > "$out/told.txt" 2>&1 &
sleep 2; open -a "${3:-Safari}" http://127.0.0.1:8000/page.html
for _ in $(seq 40); do "$cli" state "starfall test page" 2>/dev/null | grep -q "Load the report" && break; sleep 1; done; screencapture -x "$out/before.png"
"$cli" go --at http://127.0.0.1:1234/v1 -m pretend "try everything" > "$out/job.txt" 2>&1 & job=$!
( sleep 150; kill $job 2>/dev/null ) & wait $job
cat "$out/job.txt"; screencapture -x "$out/after.png"
echo "== told"; cut -c1-1500 "$out/told.txt" | head -400
for round in 1 2 3; do
  echo "== menus, again and again, $round"; pkill -x TextEdit; sleep 1; port=$((1234 + round))
  node scripts/try/ai.js scripts/try/new/menus-mac.txt $port > "$out/told-menus-$round.txt" 2>&1 & again=$!; sleep 1
  "$cli" go --at http://127.0.0.1:$port/v1 -m pretend "try menus" 2>&1 | grep -v "first word"; kill $again
done
