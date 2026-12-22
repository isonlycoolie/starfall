// Pretends to be an AI that goes by the person's words. What it was told is printed, as one line of JSON each.
const ANSWERS = [
  ["what does it cost", 'remember "Prices in shillings"\ndone "It costs 5 dollars."'],
  ["in Tanzanian shillings", 'remember 1 "Prices in Tanzanian shillings"\nremember "Call 0712 345 678 first"\ndone "Never said."'],
  ["slowly", "wait 4000\nwait 4000\nwait 4000\nlook", 'done "Slowly done."'],
];
let now = [], part = 0;
require("http").createServer((ask, reply) => {
  let body = "";
  ask.on("data", (d) => (body += d)).on("end", () => {
    if (ask.url.endsWith("/models")) return reply.end(JSON.stringify({ data: [{ id: "pretend" }] }));
    let told = JSON.parse(body).messages.at(-1).content;
    if (typeof told !== "string") told = told.map((p) => p.text ?? "").join("\n");
    const words = /^(?:JOB|THE PERSON SAYS) (.*)$/m.exec(told)?.[1];
    if (words) [now, part] = [ANSWERS.find(([w]) => words.includes(w))?.slice(1) ?? [`done "Answer to ${words.replaceAll('"', "")}."`], 0];
    const content = (now[part++] ?? now.at(-1).split("\n").at(-1).replace("Never said", "It costs 13,000 shillings")) + "\n";
    console.log(JSON.stringify({ words, told, content }));
    reply.setHeader("content-type", "text/event-stream");
    setTimeout(() => reply.end(`data: ${JSON.stringify({ choices: [{ delta: { content } }] })}\n\ndata: [DONE]\n\n`), 300);
  });
}).listen(1234, "127.0.0.1");
