#!/usr/bin/env node
// Pretends to be Claude Code, Codex if it is called so, or with "serve PORT" a service with a key.
// It answers by the number in "task 3, ...".
const words = process.argv.slice(2);
const say = (o) => process.stdout.write(JSON.stringify(o) + "\n");
const TASKS = {
  1: ['done "Hello, I am here."'],
  2: ['open "Calculator"\nwait "Calculator"\npress "7"\npress "Multiply"\npress "8"\nkey "enter"\nlook', 'done "It is 56."'],
  3: ['open "TextEdit"\nwait "TextEdit|Open|Untitled"\nlook', 'key "cmd+n"\nwait "Untitled"\ntype "Line one\\nLine two é\\n"\nlook',
    "wait 3000\nlook", "wait 3000\nlook", "wait 3000\nlook", 'done "Notes written."'],
  4: ['type "And this\\n"\nlook', 'done "Added."'],
  5: [...Array(30).keys()].map((n) => `wait ${3000 + n}\nlook`).concat( 'done "Never stopped."'),
  6: ['ask "Which account should I sign in to?"', 'ask "Which account should I sign in to?"', 'done "Good choice."'],
  8: ['open "Safari"\nwait "Safari|Start Page|Favourites|Favorites"\nkey "cmd+l"\ntype "https://example.com\\n"\nwait "Example Domain"\nscroll -3\nlook',
    'done "The page is open."'],
  9: ['open "Calculator"\nwait "Calculator"\nsee', 'press @60,60\nlook', 'done "I saw it."'],
  7: [...Array(3).fill("wait 300\nlook"), 'done "' + "A long answer, with é, 日本語 and 🎉. ".repeat(60) + '"'],
  10: ['plan "Open the calculator" "Clear it"\nopen "Calculator"\nstep 1 done\nlook', 'key "esc"\nstep 2 done\ndone "Both steps are done."'],
};
let task = 0, part = 0;
function answer(told) {
  told = told.replaceAll("(?)", "");
  const newest = Math.max(0, ...[...told.matchAll(/\btask (\d+)/gi)].map((m) => +m[1]));
  if (newest > task) [task, part] = [newest, 0];
  if (task >= 100) return `wait ${300 + part++}\nlook\n`; // never the same twice, until they stop it
  if (task >= 20 && task % 10 === 7) return 'done "' + "A long answer, with é, 日本語 and 🎉. ".repeat(60) + '"\n';
  const parts = TASKS[task] ?? [`done "Task ${task} is done."`];
  return parts[Math.min(part++, parts.length - 1)] + "\n"; // told to say it again, it does
}
const codex = require("path").basename(process.argv[1]) === "codex";
const later = (f) => setTimeout(f, task >= 100 ? 5 : 700); // a real one thinks

if (words.includes("--version")) console.log(codex ? "codex-cli 0.160.0" : "2.1.351 (Claude Code)");
else if (words[0] === "login") console.log("Logged in using ChatGPT");
else if (words[0] === "auth") console.log('{"loggedIn": true}');
else if (words[0] === "serve") {
  require("http").createServer((ask, reply) => {
    let body = "";
    ask.on("data", (d) => (body += d)).on("end", () => {
      if (ask.url.endsWith("/models")) return reply.end(JSON.stringify({ data: [{ id: "pretend" }] }));
      const content = answer(JSON.stringify(JSON.parse(body).messages.at(-1).content));
      reply.setHeader("content-type", "text/event-stream");
      later(() => reply.end(`data: ${JSON.stringify({ choices: [{ delta: { content } }] })}\n\ndata: [DONE]\n\n`));
    });
  }).listen(+words[1], "127.0.0.1");
} else if (codex) {
  require("readline").createInterface({ input: process.stdin }).on("line", (line) => {
    const { id, method, params } = JSON.parse(line);
    const result = {
      "model/list": { data: [{ id: "pretend", model: "pretend", isDefault: true }] },
      "thread/start": { thread: { id: "one" } }, "turn/start": { turn: { id: "t" } }, "config/read": { config: {} },
    }[method] ?? {};
    if (id) say({ id, result });
    if (method !== "turn/start") return;
    const delta = answer(JSON.stringify(params.input));
    later(() => {
      say({ method: "item/agentMessage/delta", params: { itemId: "m" + delta.length, delta } });
      say({ method: "turn/completed", params: { turn: { status: "completed" } } });
    });
  });
} else {
  say({ type: "system", subtype: "init" });
  require("readline").createInterface({ input: process.stdin }).on("line", (line) => {
    const text = answer(line);
    later(() => {
      say({ type: "stream_event", event: { delta: { text } } });
      say({ type: "result", is_error: false, result: text });
    });
  });
}
