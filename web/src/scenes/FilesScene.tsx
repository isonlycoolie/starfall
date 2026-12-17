"use client";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, type Step } from "@/stage/script";
import { Stage } from "@/stage/Stage";
import { Explorer, files, fresh, line, type Folder, type Kind } from "@/windows/Explorer";

type State = Desk & Folder;

const start: State = { ...desk, open: true, folders: [], moved: [], selected: "" };
const kinds: Kind[] = ["Documents", "Installers", "Pictures"];

/** The row a kind begins at, below the folders, once the others have gone. */
const row = (kind: Kind, gone: Kind[]) => kinds.length + files.filter((f) => !gone.includes(f.kind)).findIndex((f) => f.kind === kind);

const steps: Step<State>[] = [
  { after: 900, set: { mood: "listening" } },
  ...speaking<State>("Sort my Downloads into folders", (heard) => ({ heard })),
  { after: 600, set: { heard: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1200, set: { mood: "working", step: "Going to Downloads" } },
    ...kinds.flatMap((kind, i): Step<State>[] => [
      { after: 440, set: { step: `Making a folder called ${kind}`, pointer: fresh } },
      { after: 260, set: { folders: kinds.slice(0, i + 1), pointer: line(i) } },
    ]),
    ...kinds.flatMap((kind, i): Step<State>[] => [
      { after: 520, set: { step: `Choosing the ${kind.toLowerCase()}`, pointer: line(row(kind, kinds.slice(0, i))), selected: kind } },
      { after: 560, set: { step: `Moving them to ${kind}`, pointer: line(i) } },
      { after: 180, set: { moved: kinds.slice(0, i + 1), selected: "" } },
    ]),
    { after: 420, set: { step: "Making sure" } },
  ]),
  { after: 900, set: { mood: "resting", step: "", said: `All ${files.length} files are in three folders: Documents, Installers and Pictures. Nothing was deleted.` } },
];

export function FilesScene() {
  const { view, state, playing, toggle } = useScript(start, steps);
  return (
    <Stage view={view} state={state} playing={playing} toggle={toggle} app="explorer" mat="coral" label="Someone asks to sort Downloads. starfall makes three folders in File Explorer and moves eleven files into them.">
      <Explorer {...state} />
    </Stage>
  );
}
