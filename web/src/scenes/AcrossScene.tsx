"use client";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, writing, type Step } from "@/stage/script";
import { Layer, Stage } from "@/stage/Stage";
import { pinned } from "@/stage/Taskbar";
import { cellAt, Excel, type Cell } from "@/windows/Excel";
import { Gmail, gmailSpots as spots, mail, type GmailState } from "@/windows/Gmail";
import { sendSpot, Starfall } from "@/windows/Starfall";

type State = Desk & GmailState & { front: "" | "starfall" | "chrome" | "excel"; words: string; repair: string; row: number };

const INVOICE = 2;
const REPAIRS = 5;
const bills = [["Rent", 1150], ["Electricity", 84], ["Internet", 39], ["Water", 26]] as const;
const before = bills.reduce((sum, [, n]) => sum + n, 0);
const money = (n: number) => `$${n.toLocaleString("en-US")}`;

const sheet = (repair: string): Cell[][] => [
  [{ text: "Bill" }, { text: "December" }],
  ...bills.map(([name, n]) => [{ text: name }, { text: money(n), number: true }]),
  [{ text: "Repairs" }, { text: repair, number: true }],
  [{ text: "Total" }, { text: money(before + (repair === "$180" ? 180 : 0)), number: true }],
];

const start: State = { ...desk, ...mail, page: "inbox", letter: INVOICE, open: true, front: "", words: "", repair: "", row: 0 };

const steps: Step<State>[] = [
  { after: 900, set: { front: "starfall" } },
  { after: 900, set: { mood: "listening" } },
  ...speaking<State>("Put the plumber’s invoice in my budget", (words) => ({ words })),
  { after: 700, set: { pointer: sendSpot } },
  { after: 620, set: { front: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1300, set: { mood: "working", step: "Opening Chrome", pointer: pinned("chrome") } },
    { after: 560, set: { front: "chrome" } },
    { after: 700, set: { step: "Pressing Invoice 1182", pointer: spots.letter(INVOICE) } },
    { after: 480, set: { page: "letter", step: "Reading the total" } },
    { after: 1500, set: { step: "Opening Home budget", pointer: pinned("excel") } },
    { after: 560, set: { front: "excel" } },
    { after: 900, set: { step: "Pressing B6", pointer: cellAt(1, REPAIRS), row: REPAIRS } },
    { after: 520, set: { step: "Typing 180" } },
    ...writing<State>("180", 150, 1, (repair) => ({ repair })),
    { after: 420, set: { repair: "$180", row: REPAIRS + 1, step: "Making sure" } },
  ]),
  { after: 900, set: { mood: "resting", step: "", said: `The plumber’s $180 is in your budget. December comes to ${money(before + 180)}.` } },
];

/** Starts in starfall's own window, then carries a number from one program to another. */
export function AcrossScene() {
  const { view, state, playing, toggle } = useScript(start, steps);
  const { front, repair, row } = state;
  return (
    <Stage
      view={view}
      state={{ ...state, open: front === "chrome" || front === "excel" }}
      playing={playing}
      toggle={toggle}
      app={front === "excel" ? "excel" : "chrome"}
      mat="mint"
      close={0.66}
      focus={front === "excel" ? { x: 330, y: 260 } : front === "starfall" ? { x: state.pointer === sendSpot ? 730 : 555, y: 380 } : { x: 640, y: 300 }}
      atHome={front === "starfall"}
      home={<Starfall mood={state.mood} words={state.words} />}
      label={`Someone opens starfall and says “Put the plumber’s invoice in my budget”. It finds the invoice in Gmail, reads $180, and types it into a budget in Excel. The figures are made up.`}
    >
      <Layer on={front !== "excel"}><Gmail {...state} /></Layer>
      <Layer on={front === "excel"}>
        <Excel title="Home budget" cells={sheet(repair)} selected={{ column: 1, row }} formula={row === REPAIRS + 1 ? "=SUM(B2:B6)" : repair} bold={[0, REPAIRS + 1]} filled={[0]} fits pressed="" />
      </Layer>
    </Stage>
  );
}
