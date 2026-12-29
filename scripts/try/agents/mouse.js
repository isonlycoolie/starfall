// Presses in, or scrolls, a window of starfall: its name, then "click" with a place counted from its left and bottom, or "down", or "some" for less of it.
ObjC.import("CoreGraphics");
function run([name, what, x, y]) {
  const w = Application("System Events").processes.byName("starfall").windows().find((w) => w.name() === name);
  if (!w) return "no window " + name;
  const [left, top] = w.position(), [wide, tall] = w.size();
  const at = what === "click" ? { x: left + +x, y: top + tall - +y } : { x: left + 60, y: top + tall / 2 };
  const send = (kind) => { $.CGEventPost(0, $.CGEventCreateMouseEvent(null, kind, at, 0)); delay(0.15) };
  send(5);
  if (what === "click") { send(1); send(2) } else for (let i = 0; i < (what === "some" ? 5 : 10); i++) { $.CGEventPost(0, $.CGEventCreateScrollWheelEvent(null, 0, 1, -60)); delay(0.05) }
  return what + " " + JSON.stringify(at);
}
