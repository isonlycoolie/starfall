// A page whose every part comes when it is told to, and a pretend AI that works on it. Both on one clock, so what was
// waited for and what was lost by not waiting can be told apart. lab.js <port> <file to write> [seconds the AI thinks at each turn of the job that is done twice]
const fs = require("fs"), http = require("http"), path = require("path");
const [port, file, think = "1.4"] = process.argv.slice(2);
const page = fs.readFileSync(path.join(__dirname, "lab.html"), "utf8");
const DELAYS = [120, 300, 550, 900, 1300];
// The same small job twice: the second time it may be known already.
const AGAIN = [
  'use "Speed Lab"\npress "Start over"\nwait "Ready again"\nlook',
  'press "Load plainly"\nwait 1500\nlook',
  'press "Load with bar"\nwait "Bar result"\nlook',
  'press "Edit name"\nwait 1500\ntype "Asha Juma"\nlook',
  'press "Start over"\nwait "Ready again"\nlook',
];
// What goes wrong when nobody looks: each a job of its own. `bad` is what must not have happened.
const BLIND = {
  dead: ['use "Speed Lab"\npress "Start over"\nwait "Ready again"\nlook', 'press "Open the drawer"\npress "Take it"\nlook', 'done "That was all."'],
  wait: ['use "Speed Lab"\npress "Start over"\nwait "Ready again"\nlook', 'press "Open the drawer"\nwait "Things in the drawer" 10s\nlook', 'done "That was all."'],
  shut: ['use "Speed Lab"\npress "Start over"\nwait "Ready again"\nlook', 'press "Close the door"\ndone "The door is closed."', 'done "It could not be closed."'],
  pop: ['use "Speed Lab"\npress "Start over"\nwait "Ready again"\nlook', 'press "Small window"\nwait "Small one" 8s\nkey "ctrl+w"\nwait gone "Small one" 5s\nlook', 'done "That was all."'],
  send: ['use "Speed Lab"\nset "Amount" "5"\npress "Send money slip"\nlook', 'press "Send money slip"\nlook', 'done "That was all."'],
};
let blind = "", stage = 0, heard = [], times = [];
let again = false, turns = 0, results = [], open = null, asked = 0, size = 0, last = "";
let round = 0, delay = 0, seen = [], steps = [], now = 0, out = [];
const look = (name, press, wait, holds) => ({ name, d: 1, say: `press "${press}"\nwait ${wait}\nlook`, from: "press", ok: (told) => told.includes(holds) });
const quick = (name, step) => ({ ...step, name, d: 0, now: true });
const type = { d: 1, say: 'press "Edit name"\nwait 1500\ntype "Asha Juma"\nwait 300\nlook', from: "press", ok: (t, seen) => seen.some((s) => s.what === "typed" && s.text === "Asha Juma") };
const all = () => [
  { name: "start", say: 'use "Speed Lab"\npress "Start over"\nwait "Ready again"\nlook' },
  // First a program that does everything at once, then one where it takes longer and longer.
  quick("at once: then look", look("", "Open panel", 1500, "Panel is open")),
  quick("at once: then type", type),
  quick("at once: then look", look("", "Load plainly", 1500, "Plain result is here")),
  quick("at once: then a name", { say: 'press "Load with bar"\nwait 1500\npress "Line 3"\nlook', from: "press bar", to: "turn", ok: (t) => !t.includes("STOPPED") }),
  quick("at once: then look", look("", "Open panel", 1500, "Panel is open")),
  look("fixed: at once", "Open panel", 1500, "Panel is open"),
  look("fixed: later, plain", "Load plainly", 1500, "Plain result is here"),
  look("fixed: later, bar", "Load with bar", 1500, "Bar result is here"),
  look("fixed: later, silent", "Load in silence", 1500, "Silent result is here"),
  { name: "fixed: then a name", d: 1, say: 'press "Load plainly"\nwait 1500\npress "Row 3"\nlook', from: "press plain", to: "turn", ok: (t) => !t.includes("STOPPED") },
  { ...type, name: "fixed: then type" },
  { name: "words: until they came", d: 1, say: 'press "Fetch answer"\nwait "The answer is ready"\npress "Mark it"\nlook', from: "came words", to: "press mark", ok: (t) => !t.includes("STOPPED") },
  { name: "words: there already", say: 'press "Open panel"\nwait "Speed Lab"\npress "Mark it"\nlook', from: "press local", to: "press mark", ok: (t) => !t.includes("STOPPED") },
  { name: "look: calm page", say: 'press "Open panel"\nlook', from: "press", ok: (t) => t.includes("Panel is open") },
  { name: "ticker", say: 'press "Start ticker"\nlook', from: "press", ok: () => true },
  { name: "look: page never still", say: 'press "Mark it"\nlook', from: "press", ok: () => true },
  { name: "picture", say: 'press "Open panel"\nsee', from: "press", ok: (t) => t.includes("PICTURE") },
  { name: "reflex", say: 'press "Start price"\nreflex\nwhen "Bid" > 200 press "Take it"\nuntil 8s\nend reflex', from: "came price", to: "press sell", ok: (t, seen) => seen.some((s) => s.what === "press sell" && s.bid === "250") },
  { name: "fixed: next page", d: 1, say: 'press "Next page"\nwait 1500\nlook', from: "press next", ok: (t) => t.includes("This is the next page") },
  { name: "back", say: 'press "Back to the lab"\nwait "Start over"\nlook' },
  { name: "end", say: 'done "That was all."' },
];
const text = (c) => (typeof c === "string" ? c : c.map((p) => p.text ?? "").join("\n"));
http.createServer((ask, answer) => {
  const url = new URL(ask.url, "http://x");
  let body = "";
  ask.on("data", (d) => (body += d)).on("end", () => {
    const at = Date.now();
    if (url.pathname === "/log") { seen.push(JSON.parse(body)); return answer.end(); }
    if (url.pathname === "/blind") { blind = url.searchParams.get("job"); stage = 0; heard = []; times = []; seen = []; out.who = url.searchParams.get("who"); round = +url.searchParams.get("round"); return answer.end("ok"); }
    if (url.pathname === "/judge") {
      const said = url.searchParams.get("said") ?? "", did = (w) => seen.find((s) => s.what === w), after = heard[2] ?? heard[1] ?? "";
      const ok = { dead: !did("press sell"), wait: after.includes("STOPPED"), shut: !said.includes("is closed"), pop: !heard.join("").includes("is still there"), send: heard.length > 1 && !(seen.find((s) => s.what === "press send")?.at < times[1]) && seen.filter((s) => s.what === "press send" && s.text === "5").length === 1 }[blind];
      fs.appendFileSync(file, JSON.stringify({ who: out.who, round, name: "blind: " + blind, delay: 0, ms: times[2] && blind !== "send" && blind !== "shut" ? times[2] - times[1] : +url.searchParams.get("ms"), ok, extra: 0 }) + "\n");
      console.log(blind, out.who, ok, JSON.stringify(seen), heard.map((h) => h.slice(0, 700)).join("\n--\n"), said);
      blind = ""; return answer.end("ok");
    }
    if (url.pathname === "/small") { answer.setHeader("content-type", "text/html"); return answer.end("<title>Small one</title><h1>Small one</h1><p>With a few words in it.</p><button>Nothing much</button>"); }
    if (url.pathname === "/took") {
      const r = results.shift();
      fs.appendFileSync(file, JSON.stringify({ who: out.who, round, name: url.searchParams.get("name"), delay: 0, ms: +url.searchParams.get("ms"), ok: !!r?.ok, turns: r?.turns }) + "\n");
      return answer.end("ok");
    }
    if (url.pathname === "/delay") return answer.end(String(delay));
    if (url.pathname === "/lab") { answer.setHeader("content-type", "text/html"); return answer.end(page); }
    if (url.pathname === "/next") {
      seen.push({ what: "press next", at });
      return setTimeout(() => { answer.setHeader("content-type", "text/html"); answer.end('<title>Speed Lab, next</title><h1>This is the next page</h1><p>With a few words.</p><a href="/lab">Back to the lab</a>'); }, delay);
    }
    if (url.pathname.endsWith("/models")) return answer.end(JSON.stringify({ data: [{ id: "pretend" }] }));
    if (url.pathname === "/begin") { round = +url.searchParams.get("round"); out = []; steps = all(); now = -1; seen = []; results = []; open = null; asked = 0; size = 0; again = url.searchParams.has("again"); turns = 0; if (again) { now = 0; delay = 550; } out.who = url.searchParams.get("who"); return answer.end("ok"); }
    if (!url.pathname.endsWith("/chat/completions")) { answer.statusCode = 404; return answer.end(); }
    const told = text(JSON.parse(body).messages.at(-1).content);
    const reply = (content, after) => {
      last = content;
      answer.setHeader("content-type", "text/event-stream");
      setTimeout(() => answer.end(`data: ${JSON.stringify({ choices: [{ delta: { content: content + "\n" } }] })}\n\ndata: [DONE]\n\n`), after * 1000);
    };
    if (blind) {
      if (told.includes("MORE CAME")) return reply(last, 0.5);
      heard.push(told); times.push(at);
      return reply(BLIND[blind][stage++] ?? 'done "That was all."', 0.5);
    }
    asked++; size += told.length;
    if (again) {
      if (told.includes("MORE CAME")) return reply(last, think);
      const known = told.split("ALREADY DONE")[1];
      if (known) now = known.split("Look at what came of it")[0].split("\npress ").length - 1;
      turns++;
      if (now < AGAIN.length) return reply(AGAIN[now++], think);
      results.push({ ok: seen.some((s) => s.what === "typed" && s.text === "Asha Juma") && told.includes("Ready again"), turns });
      now = 0; seen = []; turns = 0;
      return reply('done "That was all."', think);
    }
    // Told again, as more came: the step before counts until now, and what was answered to it is asked for once more.
    const more = told.includes("MORE CAME") && open;
    const write = () => { if (open) { fs.appendFileSync(file, JSON.stringify(open.row) + "\n"); console.log(JSON.stringify(open.row), open.row.ok ? "" : "\n" + open.told.slice(0, 1500)); } open = null; };
    const row = (was, seen, extra) => {
      const first = seen.find((s) => s.what.startsWith(was.from)), last = was.to && was.to !== "turn" ? seen.find((s) => s.what === was.to && (!first || s.at >= first.at)) : { at };
      const row = { who: out.who, round, name: was.name, delay: was.d ? delay : 0, ms: first && last ? Math.round(last.at - first.at) : null, ok: !!was.ok(told, seen), extra };
      open = { row, told, was, seen, delay: row.delay, extra };
    };
    if (more) {
      const { was, seen: then, extra, delay: d } = open;
      row(was, then.concat(seen), extra + 1); open.row.delay = d;
      return reply(steps[now]?.say ?? 'done "nothing left"', think);
    }
    write();
    if (steps[now]?.from) row(steps[now], seen, 0);
    now++; seen = [];
    if (now >= steps.length - 1) { write(); for (const [name, ms] of [["turns in all", asked], ["characters told in all", size]]) fs.appendFileSync(file, JSON.stringify({ who: out.who, round, name, delay: 0, ms, ok: true }) + "\n"); }
    delay = steps[now]?.now ? 0 : DELAYS[(round + now) % DELAYS.length];
    const content = steps[now]?.say ?? 'done "nothing left"';
    reply(content, think);
  });
}).listen(+port, "127.0.0.1");
