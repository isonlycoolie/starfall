// Presses a control of starfall, or of another program, by its name, as VoiceOver would. Without a name it tells all there are.
function run([name, program]) {
  const app = Application("System Events").processes.byName(program ?? "starfall");
  const seen = [];
  const look = (e, deep) => {
    let inside = []; // what moves may be gone before it is asked
    try { inside = deep < 12 ? e.uiElements() : [] } catch {}
    for (const c of inside) {
      const said = [c.name, c.description, c.title].map((f) => { try { return f() } catch { return "" } }).filter(Boolean);
      seen.push(said.join(" / "));
      if (name && said.includes(name)) { c.actions.byName("AXPress").perform(); return true }
      if (look(c, deep + 1)) return true;
    }
    return false;
  };
  const pressed = app.windows().some((w) => look(w, 0));
  return pressed ? "pressed " + name : `no "${name ?? ""}" among: ` + seen.filter(Boolean).join(", ").slice(0, 4000);
}
