"use client";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, type Step } from "@/stage/script";
import { Stage } from "@/stage/Stage";
import { pinned } from "@/stage/Taskbar";
import { places, Settings, type SettingsPage } from "@/windows/Settings";

type State = Desk & SettingsPage;

const start: State = { ...desk, page: "home", menu: false };

const steps: Step<State>[] = [
  { after: 900, set: { mood: "listening" } },
  ...speaking<State>("It’s too bright, turn on dark mode", (heard) => ({ heard })),
  { after: 600, set: { heard: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1100, set: { mood: "working", step: "Opening Settings", pointer: pinned("settings") } },
    { after: 560, set: { open: true } },
    { after: 460, set: { step: "Pressing Personalization", pointer: places.personal } },
    { after: 160, set: { page: "personal" } },
    { after: 460, set: { step: "Pressing Colors", pointer: places.colours } },
    { after: 160, set: { page: "colours" } },
    { after: 480, set: { step: "Choosing Dark", pointer: places.mode, menu: true } },
    { after: 520, set: { pointer: places.darkOption } },
    { after: 200, set: { menu: false, dark: true, step: "Making sure" } },
  ]),
  { after: 900, set: { mood: "resting", step: "", said: "Dark mode is on, for Windows and for your apps." } },
];

export function SettingsScene() {
  const { view, state, playing, toggle } = useScript(start, steps);
  return (
    <Stage view={view} state={state} playing={playing} toggle={toggle} app="settings" mat="sun" label="Someone says it is too bright. starfall opens Windows Settings, goes to Colors and turns on dark mode.">
      <Settings {...state} />
    </Stage>
  );
}
