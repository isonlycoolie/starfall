#!/usr/bin/env node
// Pretends to be Claude Code, or with "serve PORT" a service with a key. It answers by the number in "task 3, ...".
const words = process.argv.slice(2);
const say = (o) => process.stdout.write(JSON.stringify(o) + "\n");
const TASKS = {
  1: ['done "Hello, I am here."'],
  2: ['open "Calculator"\nwait "Calculator"\npress "7"\npress "Multiply"\npress "8"\nkey "enter"\nlook', 'done "It is 56."'],
  3: ['open "TextEdit"\nwait "TextEdit|Open|Untitled"\nlook', 'key "cmd+n"\nwait "Untitled"\ntype "Line one\\nLine two é\\n"\nlook',
    "wait 3000\nlook", "wait 3000\nlook", "wait 3000\nlook", 'done "Notes written."'],
  4: ['type "And this\\n"\nlook', 'done "Added."'],
  5: [...Array(30).fill("wait 3000\nlook"), 'done "Never stopped."'],
  6: ['ask "Which colour do you want?"', 'done "Good choice."'],
  7: ['open "Safari"\nwait "Safari|Start Page|Favourites|Favorites"\nkey "cmd+l"\ntype "https://example.com\\n"\nwait "Example Domain"\nscroll -3\nlook',
    'done "The page is open."'],
  8: ['open "Calculator"\nwait "Calculator"\nsee', 'press @60,60\nlook', 'done "I saw it."'],
  9: ['plan "Open the calculator" "Clear it"\nopen "Calculator"\nstep 1 done\nlook', 'key "esc"\nstep 2 done\ndone "Both steps are done."'],
};
let task = 0, part = 0;
function answer(told) {
  const newest = Math.max(0, ...[...told.matchAll(/\btask (\d+)/gi)].map((m) => +m[1]));
  if (newest > task) [task, part] = [newest, 0];
  const parts = TASKS[task] ?? [`done "Task ${task} is done."`];
  return (parts[part++] ?? 'done "There was nothing left."') + "\n";
}
const later = (f) => setTimeout(f, 700); // a real one thinks

if (words.includes("--version")) console.log("2.1.351 (Claude Code)");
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
