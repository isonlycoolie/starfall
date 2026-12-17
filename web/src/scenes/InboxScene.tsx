"use client";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, writing, type Step } from "@/stage/script";
import { Stage } from "@/stage/Stage";
import { pinned } from "@/stage/Taskbar";
import { Gmail, gmailSpots as spots, mail, type Compose, type GmailState } from "@/windows/Gmail";

type State = Desk & GmailState;

const start: State = { ...desk, ...mail };
const address = "jonas@example.com";
const subject = "Friday dinner is now 7:30";
const body = "Hi Jonas,\n\nMaya moved the table on Friday to 7:30. It’s still Casa da Praia, by the river.\n\nSee you there,\nAda";

const empty: Compose = { to: "", chosen: false, subject: "", body: "", at: "to" };
const chosen: Compose = { ...empty, to: address, chosen: true, at: "subject" };
const titled: Compose = { ...chosen, subject, at: "body" };

const steps: Step<State>[] = [
  { after: 900, set: { mood: "listening", heard: "Listening" } },
  { after: 500, set: { heard: "" } },
  ...speaking<State>("Read Maya’s email and tell Jonas the new time", (heard) => ({ heard })),
  { after: 700, set: { heard: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1400, set: { mood: "working", step: "Opening Chrome", pointer: pinned("chrome") } },
    { after: 700, set: { open: true, step: "Waiting for New tab" } },
    { after: 700, set: { step: "Typing mail.google.com", pointer: spots.address } },
    ...writing<State>("mail.google.com", 40, 2, (typed) => ({ address: typed })),
    { after: 420, set: { page: "inbox", step: "Reading the inbox" } },
    { after: 1200, set: { step: "Pressing Friday dinner, new time", pointer: spots.letter(0) } },
    { after: 480, set: { page: "letter", step: "Reading Maya’s email" } },
    { after: 1900, set: { step: "Pressing Compose", pointer: spots.compose } },
    { after: 480, set: { pressed: "compose" } },
    { after: 180, set: { pressed: "", compose: empty } },
    { after: 520, set: { step: "Filling in To", pointer: spots.to } },
    ...writing<State>(address, 36, 2, (to) => ({ compose: { ...empty, to } })),
    { after: 260, set: { compose: chosen } },
    { after: 320, set: { step: "Filling in Subject", pointer: spots.subject } },
    ...writing<State>(subject, 36, 2, (typed) => ({ compose: { ...chosen, subject: typed } })),
    { after: 260, set: { step: "Typing Hi Jonas, Maya moved the table…", pointer: spots.body, compose: titled } },
    ...writing<State>(body, 38, 2, (typed) => ({ compose: { ...titled, body: typed } })),
    { after: 420, set: { step: "Making sure" } },
  ]),
  { after: 900, set: { mood: "resting", step: "", said: "The email to Jonas is ready. Shall I send it?", asks: true } },
  { after: 2200, set: { reply: "Y" } },
  { after: 110, set: { reply: "Ye" } },
  { after: 110, set: { reply: "Yes" } },
  { after: 500, set: { said: "", asks: false, reply: "", mood: "working", step: "Pressing Send", clock: 12 } },
  { after: 520, set: { pointer: spots.send } },
  { after: 480, set: { pressed: "send" } },
  { after: 260, set: { pressed: "", compose: null, toast: "Message sent", step: "Making sure" } },
  { after: 1000, set: { mood: "resting", step: "", said: "Sent. Jonas knows it’s 7:30 now." } },
];

/** Opens Chrome, reads one email and writes another. */
export function InboxScene() {
  const { view, state, playing, toggle } = useScript(start, steps, { hold: 6000, endFirst: true });
  const focus = state.compose ? { x: 900, y: 460 } : state.page === "letter" ? { x: 640, y: 300 } : state.page === "inbox" ? { x: 640, y: 320 } : undefined;
  return (
    <Stage
      view={view}
      state={state}
      playing={playing}
      toggle={toggle}
      app="chrome"
      close={0.66}
      focus={focus}
      label="Someone says “Read Maya’s email and tell Jonas the new time”. starfall opens Chrome, goes to Gmail, reads the email, writes a new one to Jonas, asks before sending and sends it after a yes."
    >
      <Gmail {...state} />
    </Stage>
  );
}
