"use client";
import type { Point } from "@/stage/desk";
import { Pointer } from "@/stage/Pointer";
import { useScript, type Step } from "@/stage/script";
import { Coloured, Combo, Down, Glyph, Group, Lines, Tool } from "@/windows/Ribbon";
import styles from "./reads.module.css";

type Name = "Bold" | "Align Center";
type State = { read: number; looking: boolean; on: Name[]; told: string; pointer: Point };

const lines: { id: number; kind: string; name: string; keys?: string; value?: string }[] = [
  { id: 41, kind: "combo", name: "Font", value: "Calibri" },
  { id: 42, kind: "combo", name: "Font Size", value: "12" },
  { id: 43, kind: "button", name: "Bold", keys: "Ctrl+B" },
  { id: 44, kind: "button", name: "Italic", keys: "Ctrl+I" },
  { id: 45, kind: "button", name: "Align Center", keys: "Ctrl+E" },
];

/** Where each of them is on the ribbon. */
const places = [
  { x: 14, y: 11, width: 128, height: 28 },
  { x: 141, y: 11, width: 47, height: 28 },
  { x: 14, y: 42, width: 30, height: 30 },
  { x: 40, y: 42, width: 30, height: 30 },
  { x: 276, y: 42, width: 30, height: 30 },
];
const middle = (i: number) => ({ x: places[i].x + places[i].width / 2, y: places[i].y + places[i].height / 2 });

const start: State = { read: 0, looking: false, on: [], told: "", pointer: { x: 352, y: 84 } };
const steps: Step<State>[] = [
  { after: 800, set: { read: 1, looking: true } },
  ...[2, 3, 4, 5].map((read) => ({ after: 380, set: { read } })),
  { after: 620, set: { looking: false } },
  { after: 700, set: { told: "press 43" } },
  { after: 420, set: { pointer: middle(2) } },
  { after: 170, set: { on: ["Bold"] } },
  { after: 1200, set: { told: "press 45" } },
  { after: 420, set: { pointer: middle(4) } },
  { after: 170, set: { on: ["Bold", "Align Center"] } },
];

/** A piece of the ribbon read into words, and the answer that presses it. */
export function Reads() {
  const { view, state } = useScript(start, steps, { hold: 3200 });
  const on = (name: string) => state.on.some((n) => n === name);
  const told = (id: number) => state.told === `press ${id}`;
  const eye = places[Math.max(state.read, 1) - 1];
  return (
    <div ref={view} className={styles.reads}>
      <div className={styles.ribbon}>
        <Group name="Font" width={232}>
          <Combo at={[8, 3]} width={124}>Calibri</Combo>
          <Combo at={[135, 3]} width={43}>12</Combo>
          <Tool at={[182, 2]}><big>A</big></Tool>
          <Tool at={[206, 2]}>A</Tool>
          <Tool at={[8, 34]} on={on("Bold")}><b>B</b></Tool>
          <Tool at={[34, 34]}><i>I</i></Tool>
          <Tool at={[60, 34]}><u>U</u><Down /></Tool>
          <Tool at={[98, 34]}><s>ab</s></Tool>
          <Tool at={[134, 34]}><Coloured colour="#ffee00"><Glyph d="m9 2 4 4-5 5H5V8zM3 13h3" /></Coloured><Down /></Tool>
          <Tool at={[176, 34]}><Coloured colour="#e3000b">A</Coloured><Down /></Tool>
        </Group>
        <Group name="Paragraph" width={160}>
          <Tool at={[10, 2]}><Glyph d="M6 3h8M6 8h8M6 13h8M2.5 3h.1M2.5 8h.1M2.5 13h.1" /><Down /></Tool>
          <Tool at={[60, 2]}><Glyph d="M7 4h7M7 8h7M7 12h7M4 6 2 8l2 2" /></Tool>
          <Tool at={[90, 2]}><Glyph d="M7 4h7M7 8h7M7 12h7M2 6l2 2-2 2" /></Tool>
          <Tool at={[10, 34]} on={!on("Align Center")}><Lines to="left" /></Tool>
          <Tool at={[38, 34]} on={on("Align Center")}><Lines to="middle" /></Tool>
          <Tool at={[66, 34]}><Lines to="right" /></Tool>
          <Tool at={[94, 34]}><Lines to="full" /></Tool>
        </Group>
        <i className={styles.eye} data-on={state.looking} style={{ width: eye.width, height: eye.height, translate: `${eye.x}px ${eye.y}px` }} />
        <Pointer at={state.pointer} trail />
      </div>
      <ul className={styles.words}>
        <li className={styles.window} data-read>window “Document1 - Word”</li>
        {lines.map((l, i) => (
          <li key={l.id} data-read={i < state.read} data-now={(state.looking && i === state.read - 1) || told(l.id)}>
            {l.keys && <em>{l.keys}</em>}
            <span>{l.id}</span> {l.kind} “{l.name}” {l.value ? `= “${l.value}”` : <b key={String(on(l.name))} data-on={on(l.name)}>{on(l.name) ? "on" : "off"}</b>}
          </li>
        ))}
        <li className={styles.answer} data-read={state.told !== ""}><span>Your AI</span> <strong key={state.told}>{state.told}</strong></li>
      </ul>
    </div>
  );
}
