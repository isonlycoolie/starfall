"use client";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, type Step } from "@/stage/script";
import { Stage } from "@/stage/Stage";
import { pinned } from "@/stage/Taskbar";
import { cellAt, Excel, tools, type Cell, type Sheet } from "@/windows/Excel";

type State = Desk & Sheet;

const items = [
  { name: "Flights", count: 2, price: 240 },
  { name: "Hotel nights", count: 4, price: 110 },
  { name: "Meals, a day", count: 5, price: 45 },
  { name: "Museum tickets", count: 2, price: 18 },
];
const total = items.reduce((sum, i) => sum + i.count * i.price, 0);
const money = (n: number) => `$${n.toLocaleString("en-US")}`;

const typed: { text: string; number?: boolean; formula?: string }[][] = [
  ["Item", "How many", "Price", "Total"].map((text) => ({ text })),
  ...items.map((i, r) => [
    { text: i.name },
    { text: String(i.count), number: true },
    { text: String(i.price), number: true },
    { text: String(i.count * i.price), number: true, formula: `=B${r + 2}*C${r + 2}` },
  ]),
  [{ text: "Total" }, { text: "" }, { text: "" }, { text: String(total), number: true, formula: "=SUM(D2:D5)" }],
];

const start: State = {
  ...desk,
  cells: [],
  selected: { column: 0, row: 0 },
  formula: "",
  bold: [],
  filled: [],
  fits: false,
  pressed: "",
};

const typing: Step<State>[] = [];
const soFar: Cell[][] = typed.map(() => []);
typed.forEach((line, row) =>
  line.forEach((cell, column) => {
    soFar[row] = [...soFar[row], { text: cell.text, number: cell.number }];
    typing.push({ after: 88, set: { cells: [...soFar], selected: { column, row }, formula: cell.formula ?? cell.text } });
  }),
);

const inDollars = typed.map((line, row) => line.map((c, column) => (row > 0 && column > 1 && c.number ? { text: money(Number(c.text)), number: true } : c)));

const steps: Step<State>[] = [
  { after: 900, set: { mood: "listening", heard: "Listening" } },
  { after: 500, set: { heard: "" } },
  ...speaking<State>("Make a budget in Excel for a trip to Lisbon", (heard) => ({ heard })),
  { after: 700, set: { heard: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1900, set: { mood: "working", step: "Opening Excel", pointer: pinned("excel") } },
    { after: 1500, set: { open: true, step: "Waiting for Book1" } },
    { after: 900, set: { step: "Typing Item How many Price Total", pointer: cellAt(0, 0) } },
    ...typing,
    { after: 400, set: { step: "Making the columns fit", fits: true } },
    { after: 800, set: { step: "Pressing Bold", pointer: cellAt(1, 0), selected: { column: 0, row: 0, columns: 4 }, formula: "Item" } },
    { after: 560, set: { pointer: tools.bold, pressed: "bold", bold: [0] } },
    { after: 760, set: { step: "Pressing Fill Color", pointer: tools.fill, pressed: "fill", filled: [0] } },
    { after: 860, set: { step: "Pressing D6", pointer: cellAt(3, 5), pressed: "", selected: { column: 2, row: 1, columns: 2, rows: 5 }, formula: "240" } },
    { after: 700, set: { step: "Pressing Currency", pointer: tools.money, pressed: "money", cells: inDollars } },
    { after: 900, set: { step: "Pressing Total", pointer: cellAt(0, 5), pressed: "", selected: { column: 0, row: 5, columns: 4 }, formula: "Total" } },
    { after: 560, set: { pointer: tools.bold, pressed: "bold", bold: [0, 5] } },
    { after: 800, set: { step: "Making sure", pressed: "", pointer: cellAt(3, 5), selected: { column: 3, row: 5 }, formula: "=SUM(D2:D5)" } },
  ]),
  { after: 900, set: { mood: "resting", step: "", said: `The trip comes to ${money(total)}. Flights and the hotel are ${money(920)} of it.` } },
];

export function ExcelScene() {
  const { view, state, playing, toggle } = useScript(start, steps, { hold: 6000 });
  // A phone shows the whole table while the pointer is in it.
  const inSheet = state.open && state.pointer.y > 250;
  return (
    <Stage close={0.6} focus={inSheet ? { x: 395, y: 0 } : undefined} view={view} state={state} playing={playing} toggle={toggle} app="excel" mat="rose" label={`Someone says “Make a budget in Excel for a trip to Lisbon”. starfall opens Excel, types a table with formulas, formats it and answers: the trip comes to ${money(total)}.`}>
      <Excel {...state} />
    </Stage>
  );
}
