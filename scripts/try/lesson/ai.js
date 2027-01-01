// Pretends to be an AI on a server and gives one lesson beside a page. ai.js <port>: writes what it is told.
const http = require("http");
const board = (...lines) => ["board", ...lines, "end board"].join("\n") + "\n";
const LESSON = [
  'use "notes"\nlesson "How plants eat" with notes\n',
  board('title "How plants eat"', 'page "light, water and air" highlight', "draw 50", 'sun 16,14 "Light"', 'plant 50,26 size 30 "Plant"',
    'drop 84,14 "Water"', "arrow 24,18 38,24", "arrow 76,18 62,24", "end draw", 'text "Light, water and air become food."',
    'choose "What comes out of the leaves?" "*Oxygen" "Smoke"'),
  board('back "Light"', 'mark "Light" circle red', 'text "Without light no food."'),
  'done "Plants make their food from light."\n',
];
const NOTES = '<!doctype html><title>notes</title><body style="font:22px system-ui;margin:40px"><h1>How plants eat</h1><p>Plants make their food from light, water and air.</p><p>This is called photosynthesis.</p>';
let n = 0;
http.createServer((ask, answer) => {
  let body = "";
  ask.on("data", (d) => (body += d)).on("end", () => {
    if (ask.url.startsWith("/notes")) { answer.setHeader("content-type", "text/html"); return answer.end(NOTES); }
    if (ask.url.endsWith("/models")) return answer.end('{"data":[{"id":"pretend"}]}');
    if (!ask.url.endsWith("/chat/completions")) { answer.statusCode = 404; return answer.end(); }
    const last = JSON.parse(body).messages.at(-1).content, told = typeof last === "string" ? last : last.map((p) => p.text ?? "").join("\n");
    console.log(JSON.stringify({ told }));
    const content = /Teach me/.test(told) || n ? LESSON[Math.min(n++, LESSON.length - 1)] : 'done "Hello."\n';
    answer.setHeader("content-type", "text/event-stream");
    answer.end(`data: ${JSON.stringify({ choices: [{ delta: { content } }] })}\n\ndata: [DONE]\n\n`);
  });
}).listen(+process.argv[2], "127.0.0.1");
