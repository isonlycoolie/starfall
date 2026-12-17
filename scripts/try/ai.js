// Pretends to be an AI: answers every question with the next part of a file. Parts are separated by "---".
// What it was told is printed, so one can see what a real one would have had to go by.
const [file, port] = process.argv.slice(2);
const parts = require("fs").readFileSync(file, "utf8").split(/^---\r?\n/m);
let next = 0;
require("http").createServer((ask, answer) => {
  let body = "";
  ask.on("data", (d) => (body += d)).on("end", () => {
    if (ask.url.endsWith("/models")) return answer.end(JSON.stringify({ data: [{ id: "pretend" }] }));
    const told = JSON.parse(body).messages.at(-1).content;
    console.log("TOLD\n" + (typeof told === "string" ? told : JSON.stringify(told)).slice(0, 6000));
    const content = parts[next++] ?? 'done "there was nothing left to say"\n';
    console.log("SAYS\n" + content);
    answer.setHeader("content-type", "text/event-stream");
    answer.end(`data: ${JSON.stringify({ choices: [{ delta: { content } }] })}\n\ndata: [DONE]\n\n`);
  });
}).listen(+port, "127.0.0.1");
