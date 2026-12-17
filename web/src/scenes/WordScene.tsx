"use client";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, writing, type Step } from "@/stage/script";
import { Stage } from "@/stage/Stage";
import { pinned } from "@/stage/Taskbar";
import { heading, page, Word, type Document } from "@/windows/Word";

type State = Desk & Document;

const title = "Customer Newsletter Plan";
const body = [
  "We propose a monthly newsletter for existing customers, starting in February. Each issue is one page: three short articles and one clear next step.",
  "Support answers the same ten questions every week. The newsletter answers them once, for everyone, and links to the full guide for those who need more.",
  "It takes about six hours a month: four to write, one to review and one to send. After three issues we compare replies and support requests, and decide whether to continue.",
].join("\n");

const start: State = { ...desk, title: "", text: "", heading: false };

const steps: Step<State>[] = [
  { after: 700, set: { mood: "listening", heard: "" } },
  ...speaking<State>("Draft a one-page plan in Word for a customer newsletter", (heard) => ({ heard })),
  { after: 600, set: { heard: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1200, set: { mood: "working", step: "Opening Word", pointer: pinned("word") } },
    { after: 620, set: { open: true, step: "Waiting for Document1" } },
    { after: 560, set: { step: "Pressing Heading 1", pointer: heading, heading: true } },
    { after: 360, set: { step: `Typing ${title}`, pointer: page } },
    ...writing<State>(title, 34, 3, (title) => ({ title })),
    { after: 200, set: { step: "Typing We propose a monthly newsletter for…" } },
    ...writing<State>(body, 34, 4, (text) => ({ text })),
    { after: 300, set: { step: "Making sure" } },
  ]),
  { after: 800, set: { mood: "resting", step: "", said: "The plan is in a new document, titled Customer Newsletter Plan." } },
];

export function WordScene() {
  const { view, state, playing, toggle } = useScript(start, steps);
  return (
    <Stage close={0.64} focus={state.title ? { x: 640, y: 300 } : undefined} view={view} state={state} playing={playing} toggle={toggle} app="word" mat="sky" label="Someone asks for a one-page plan. starfall opens Word, picks a heading style and types the plan into a new document.">
      <Word {...state} />
    </Stage>
  );
}
