"use client";
import { Companion } from "@/stage/Companion";
import { desk, type Point } from "@/stage/desk";
import { Pointer } from "@/stage/Pointer";
import { useScript, writing, type Step } from "@/stage/script";
import { cellAt, Excel, EXCEL } from "@/windows/Excel";
import { Explorer, EXPLORER, line, type Kind } from "@/windows/Explorer";
import { Gmail, GMAIL, gmailSpots, mail } from "@/windows/Gmail";
import { page, Word, WORD } from "@/windows/Word";
import styles from "./apps.module.css";

type State = { front: number; pointer: Point; step: string; clock: number; total: string; opened: boolean; title: string; picked: Kind | "" };

const TITLE = "Notes for Monday";
const start: State = { front: 0, pointer: cellAt(1, 5), step: "Pressing D6", clock: 8, total: "", opened: false, title: "", picked: "" };

/** How long one program stays after its job is done. */
const REST = 1300;

const steps: Step<State>[] = [
  { after: 1100, set: { pointer: cellAt(3, 5) } },
  { after: 520, set: { step: "Adding the total", clock: 9, total: "$1,181" } },
  { after: REST, set: { front: 1, step: "Pressing Lunch on Thursday?", clock: 2 } },
  { after: 900, set: { pointer: gmailSpots.letter(1) } },
  { after: 520, set: { step: "Reading Ines’s email", clock: 3, opened: true } },
  { after: REST, set: { front: 2, step: `Typing ${TITLE}`, clock: 3, pointer: { x: page.x - 220, y: page.y - 60 } } },
  { after: 800, set: {} },
  ...writing<State>(TITLE, 50, 1, (title) => ({ title })),
  { after: REST, set: { front: 3, step: "Choosing the pictures", clock: 4 } },
  { after: 900, set: { pointer: line(0) } },
  { after: 520, set: { picked: "Pictures", clock: 5 } },
  { after: REST, set: { front: 0, step: "Pressing D6", clock: 8, total: "", opened: false, title: "", picked: "", pointer: cellAt(1, 5) } },
];

const rows = [
  ["Item", "How many", "Price", "Total"],
  ["Flights", "2", "$240", "$480"],
  ["Hotel nights", "4", "$110", "$440"],
  ["Meals, a day", "5", "$45", "$225"],
  ["Museum tickets", "2", "$18", "$36"],
];

/** One program at a time, running off the corner of the card. */
export function Apps() {
  const { view, state } = useScript(start, steps, { hold: 0 });
  const cells = [...rows, ["Total", "", "", state.total]].map((row, r) => row.map((text, c) => ({ text, number: r > 0 && c > 0 })));
  const windows = [
    { at: EXCEL, show: <Excel title="Trip to Lisbon" cells={cells} selected={{ column: 3, row: 5 }} formula={state.total && "=SUM(D2:D5)"} bold={[0, 5]} filled={[0]} fits pressed="" /> },
    { at: GMAIL, show: <Gmail {...mail} page={state.opened ? "letter" : "inbox"} letter={1} /> },
    { at: WORD, show: <Word title={state.title} text="" heading /> },
    { at: EXPLORER, show: <Explorer folders={[]} moved={[]} selected={state.picked} /> },
  ];
  return (
    <div ref={view} className={styles.apps}>
      {windows.map(({ at, show }, i) => (
        <div key={i} className={styles.app} data-front={state.front === i}>
          <div style={{ translate: `${-at.x}px ${-at.y}px` }}>
            {show}
            {state.front === i && <Pointer at={state.pointer} trail />}
          </div>
        </div>
      ))}
      <div className={styles.companion}><Companion {...desk} mood="working" step={state.step} clock={state.clock} /></div>
    </div>
  );
}
