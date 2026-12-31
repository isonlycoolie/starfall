#!/usr/bin/env node
// Pretends to be Claude Code and gives one lesson beside a page, then an exam, piece after piece.
const say = (o) => process.stdout.write(JSON.stringify(o) + "\n");
const words = process.argv.slice(2);
const board = (...lines) => ["board", ...lines, "end board"].join("\n") + "\n";
const LESSON = [
  'use "notes"\nlesson "How plants eat" with notes\n',
  board('title "How plants eat"', 'page "light, water and air" highlight', "draw 50", 'sun 16,14 "Light"', 'plant 50,26 size 30 "Plant"',
    'drop 84,14 "Water"', "arrow 24,18 38,24", "arrow 76,18 62,24", "end draw", 'page "photosynthesis" circle red',
    'text "Light, water and air become food."', 'choose "What comes out of the leaves?" "*Oxygen" "Smoke"'),
  board('say "Look up again, at the light"', 'back "Light"', 'mark "Light" circle red', 'text "Without light no food."', "break 5"),
  board('exam "Small test" 2', 'choose 1 "What do plants need?" "*Light" "Sugar"', 'write 2 "Why?" "It gives them energy" lines 2'),
  'done "Plants make their food from light."\n',
];
let n = 0;
if (words.includes("--version")) console.log("2.1.351 (Claude Code)");
else if (words[0] === "auth") console.log('{"loggedIn": true}');
else {
  say({ type: "system", subtype: "init" });
  require("readline").createInterface({ input: process.stdin }).on("line", (line) => {
    const text = /Teach me/.test(line) || n ? LESSON[Math.min(n++, LESSON.length - 1)] : 'done "Hello."\n';
    setTimeout(() => {
      say({ type: "stream_event", event: { delta: { text } } });
      say({ type: "result", is_error: false, result: text });
    }, 500);
  });
}
