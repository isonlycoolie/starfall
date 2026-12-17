"use client";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, writing, type Step } from "@/stage/script";
import { Stage } from "@/stage/Stage";
import { Gmail, gmailSpots as spots, mail, type GmailState } from "@/windows/Gmail";

type State = Desk & GmailState;

const INES = 1;
const answer = "Hi Ines,\n\nThursday works, and the place on the square sounds lovely.\nWhat time should I be there?\n\nAda";
const start: State = { ...desk, ...mail, open: true, page: "inbox", letter: INES };

const steps: Step<State>[] = [
  { after: 900, set: { mood: "listening" } },
  ...speaking<State>("Tell Ines yes to Thursday, and ask what time", (heard) => ({ heard })),
  { after: 600, set: { heard: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1200, set: { mood: "working", step: "Pressing Lunch on Thursday?", pointer: spots.letter(INES) } },
    { after: 480, set: { page: "letter", step: "Reading Ines’s email" } },
    { after: 1200, set: { step: "Pressing Reply", pointer: spots.reply(INES) } },
    { after: 480, set: { pressed: "reply" } },
    { after: 180, set: { pressed: "", answer: "" } },
    { after: 620, set: { step: "Typing Hi Ines, Thursday works…", pointer: spots.answer } },
    ...writing<State>(answer, 38, 2, (typed) => ({ answer: typed })),
    { after: 700, set: { step: "Making sure" } },
  ]),
  { after: 1000, set: { mood: "resting", step: "", said: "The reply to Ines is ready. Shall I send it?", asks: true } },
  { after: 2200, set: { reply: "Y" } },
  { after: 110, set: { reply: "Ye" } },
  { after: 110, set: { reply: "Yes" } },
  { after: 500, set: { said: "", asks: false, reply: "", mood: "working", step: "Pressing Send", clock: 6 } },
  { after: 460, set: { pointer: spots.sendAnswer } },
  { after: 460, set: { pressed: "send" } },
  { after: 260, set: { pressed: "", answer: null, toast: "Message sent", step: "Making sure" } },
  { after: 900, set: { mood: "resting", step: "", said: "Sent to Ines." } },
];

export function MailScene() {
  const { view, state, playing, toggle } = useScript(start, steps);
  return (
    <Stage
      view={view}
      state={state}
      playing={playing}
      toggle={toggle}
      app="chrome"
      mat="orchid"
      close={0.66}
      focus={state.page === "letter" ? { x: 660, y: state.answer === null ? 300 : 460 } : { x: 660, y: 320 }}
      label="Someone asks for a reply to Ines. starfall opens the email in Gmail, writes the reply, asks before sending, and sends it after a yes. The people are made up."
    >
      <Gmail {...state} />
    </Stage>
  );
}
