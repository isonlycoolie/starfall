"use client";
import { best } from "@/content/hotels";
import { Companion } from "@/stage/Companion";
import { desk, type Desk } from "@/stage/desk";
import { Pointer } from "@/stage/Pointer";
import { useScript, writing, type Step } from "@/stage/script";
import styles from "./asks.module.css";
import keys from "./keys.module.css";

type State = Desk & { escape: boolean; name: string; email: string; at: "" | "name" | "email" };

const start: State = {
  ...desk,
  pointer: { x: 250, y: 60 },
  escape: false,
  name: "",
  email: "",
  at: "",
  said: `Two nights at ${best.name} come to $${best.total}. Shall I book it?`,
  asks: true,
};
const steps: Step<State>[] = [
  { after: 2300, set: { mood: "listening" } },
  { after: 500, set: { reply: "Yes" } },
  { after: 700, set: { said: "", reply: "", asks: false, mood: "working", step: "Filling in Full name", clock: 0 } },
  { after: 420, set: { pointer: { x: 120, y: 112 }, at: "name" } },
  ...writing<State>("Ada Lind", 55, 1, (name) => ({ name })),
  { after: 380, set: { step: "Filling in Email", clock: 1, pointer: { x: 276, y: 112 }, at: "email" } },
  { after: 160, set: {} },
  ...writing<State>("ada@exa", 65, 1, (email) => ({ email })),
  { after: 60, set: { escape: true } },
  { after: 130, set: { mood: "resting", step: "", clock: null, at: "", said: "Stopped. Nothing was booked." } },
  { after: 260, set: { escape: false } },
];

/** It asks before it books. Then a key stops it, halfway through a word. */
export function Asks() {
  const { view, state } = useScript(start, steps, { hold: 3000 });
  return (
    <div ref={view} className={styles.asks}>
      <div className={styles.form}>
        <div className={styles.stay}>
          <img src={`/hotels/${best.photo}.webp`} alt="" width="52" height="52" />
          <span><b>{best.name}</b>Fri 15 to Sun 17 Jan, 2 adults</span>
          <b>US${best.total}</b>
        </div>
        <div className={styles.fields}>
          <span data-on={state.at === "name"}><small>Full name</small>{state.name}{state.at === "name" && <i />}</span>
          <span data-on={state.at === "email"}><small>Email</small>{state.email}{state.at === "email" && <i />}</span>
          <strong>Book</strong>
        </div>
        <Pointer at={state.pointer} trail={state.step !== ""} />
      </div>
      <div className={styles.companion}><Companion {...state} /></div>
      <p className={`${keys.keys} ${styles.key}`}><kbd data-on={state.escape}>Esc</kbd></p>
    </div>
  );
}
