// The table: sum.js <rows.txt> <old> <new>
const [file, a, b] = process.argv.slice(2);
const rows = require("fs").readFileSync(file, "utf8").trim().split("\n").map((l) => JSON.parse(l));
const at = (v, q) => v[Math.min(v.length - 1, Math.floor(q * v.length))];
const of = (who, name) => { const r = rows.filter((r) => r.who === who && r.name === name), ms = r.map((r) => r.ms).filter((m) => m !== null).sort((x, y) => x - y); return { extra: r.reduce((n, r) => n + (r.extra ?? 0), 0), n: r.length, ok: r.filter((r) => r.ok).length, m: at(ms, 0.5), p: at(ms, 0.95) }; };
console.log("| What | " + a + " median | p95 | right | " + b + " median | p95 | right | told again | times faster |\n|---|---|---|---|---|---|---|---|---|");
for (const name of [...new Set(rows.map((r) => r.name))]) {
  const x = of(a, name), y = of(b, name);
  console.log(`| ${name} | ${x.m} | ${x.p} | ${x.ok}/${x.n} | ${y.m} | ${y.p} | ${y.ok}/${y.n} | ${y.extra} | ${(x.m / y.m).toFixed(1)} |`);
}
