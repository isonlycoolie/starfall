"use client";
import { Icon } from "@/components/Icon";
import { Mark, type Mood } from "@/components/Mark";
import { speaking, useScript, writing, type Step } from "@/stage/script";
import { Composer } from "@/windows/Starfall";
import keys from "./keys.module.css";
import styles from "./says.module.css";

type State = { down: number; open: boolean; mood: Mood; words: string; typing: boolean; sent: boolean };

const SAID = "Find the invoice from the plumber";
const TYPED = " and put the amount in my budget";

const start: State = { down: 0, open: false, mood: "resting", words: "", typing: false, sent: false };
const steps: Step<State>[] = [
  { after: 900, set: { down: 1 } },
  { after: 130, set: { down: 2 } },
  { after: 130, set: { down: 3 } },
  { after: 240, set: { down: 0, open: true } },
  { after: 800, set: { mood: "listening" } },
  { after: 650, set: {} },
  ...speaking<State>(SAID, (words) => ({ words })),
  { after: 650, set: { mood: "resting", typing: true } },
  { after: 350, set: {} },
  ...writing<State>(TYPED, 42, 1, (more) => ({ words: SAID + more })),
  { after: 550, set: { sent: true, typing: false } },
  { after: 170, set: { sent: false, mood: "thinking" } },
];

/** The shortcut, then starfall's own window: half of it said, half of it typed. */
export function Says() {
  const { view, state } = useScript(start, steps, { hold: 2400 });
  return (
    <div ref={view} className={styles.says} data-open={state.open}>
      <p className={`${keys.keys} ${styles.shortcut}`}>
        {["Ctrl", "Shift", "Space"].map((key, i) => <kbd key={key} data-on={i < state.down}>{key}</kbd>)}
      </p>
      <div className={styles.window}>
        <div className={styles.bar}>
          <Icon name="settings" />
          <Icon name="minimise" />
          <Icon name="close" />
        </div>
        <div className={styles.welcome}>
          <Mark mood={state.mood} size={56} />
          <b>What should we do?</b>
        </div>
        <div className={styles.field}><Composer mood={state.mood} words={state.words} typing={state.typing} sent={state.sent} /></div>
      </div>
    </div>
  );
}
