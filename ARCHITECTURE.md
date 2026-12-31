# Architecture

starfall connects three things: the state of the window in front of you, an AI that decides, and your pointer and keyboard.

```mermaid
flowchart LR
  W[Window] -- controls and states --> F[Feed]
  F -- what changed, as text --> A[Your AI]
  A -- actions, line by line --> C[Crew]
  C -- pointer and keyboard --> W
```

## Where things live

```
src/
  feed      reads controls as states and tells the AI only what changed
  brain     one trait, one adapter for each way to reach an AI
  crew      carries out actions, waits, checks results, asks for consent
  hand      the one pointer and keyboard, and noticing the person's own hand
  sight     pictures of a window, when words are not enough
  agents    who works with the person, and what each has learned
  desk      the board the AI writes on and the person answers on
  history   past conversations, locked on this computer
  voice     listens, finds speech and turns it into words, on the computer
  app       the windows, the settings and the falling star
  machine   everything that differs between Windows and macOS
crates/
  board     lessons and exams as strokes of a pen, on one long sheet
  answer    the words of an answer, as the parts they are drawn in
  marks     what a hand draws around something to point it out
  schedule  when an agent works by itself: due, taken, missed
  spending  what agents may pay, in any currency
ui/         the interface, in Slint
scripts/    building, packaging, the voice download and trial runs
```

Two rules hold everywhere:

- **No app is named in the engine.** It knows controls, not products. A fix for one app has to be a fix for the kind of control.
- **Only `src/machine` knows the operating system.** `windows` and `macos` offer the same names. A third system would be a third folder.

## A lesson

The AI writes lines such as `text`, `draw` and `choose`. `crates/board` lays them out on one long sheet and turns them into strokes, a player draws the strokes with the pace of a hand, and `src/app/board.rs` shows them. Everything on a sheet comes from its lines, so a lesson is kept as those lines and can be opened again and gone on with.

## Faster than the AI

An AI needs seconds for an answer. What has to be faster runs on this computer:

- **Ripple** (`src/sight/ripple.rs`) finds the few boxes in which two pictures differ.
- **Stream** (`src/crew/stream.rs`) looks at a window 15 times a second and shows the AI one picture of the moments that changed.
- **Reflex** (`src/crew/reflex.rs`) watches for what the AI wrote down beforehand, such as a price above a number, and acts when it is so. What needs a yes is asked before it starts.

## One turn

1. The AI writes actions, one per line. Each runs the moment its line is complete.
2. A worker holds the pointer for the burst and then lets go.
3. A separate thread keeps reading the window, so the new state is usually ready when it is needed.
4. Only the differences go back: `+` is new, `~` has changed and `-` is gone.

This is a whole job in one turn:

```
press "New"
wait "Untitled"
type "Minutes\n"
key "ctrl+b"
expect "Bold" on
done "The new page is titled Minutes, in bold."
```

`wait` continues as soon as something appears. `expect` proves that something is true. `done` is refused if an action or an expectation before it failed. The full set of actions is in [`src/crew/rules.txt`](src/crew/rules.txt).

## Why it is quick

An action takes about 50 milliseconds. A turn of the AI costs a second or more. The design therefore saves turns:

- The AI writes ahead, using names of things that will only appear after its earlier actions.
- Checking happens in the same turn as the work, through `expect`.
- What is in view is read first, and the rest behind it.
- On Windows, programs announce their changes, so starfall does not wait a fixed time to be sure.
- Claude Code and Codex are started with the app and kept ready.

## Without the AI

`src/crew/direct` carries out simple requests itself. It cuts a sentence into steps and runs them only if every step is clear and every name fits exactly one control. If anything is unclear, the AI receives the whole sentence. If a step fails, the AI receives what was done and what was not.

With Head start turned on in Settings, opening and scrolling may begin before the sentence ends. It is off at first. A step counts only once the person has clearly gone on to the next one and it was understood the same way twice. Words that may take it back, such as “no” or “if”, prevent it.

## Parallel work

The AI can start another worker for a separate job with `also`. Each worker has its own window and its own conversation. They share one pointer, so they take turns using it.

## By itself

An agent can have times at which it starts without being asked. `crates/schedule` decides what is due and knows nothing of windows, systems or the AI. `src/app/schedule.rs` looks at it once a second, tells the person who is about to begin, and hands over the job.

- The system has one alarm, for the next time only. It is set again whenever the schedule is saved. It starts starfall with `--wake`, which opens no window.
- A time is written down as taken before the work begins, so nothing is done twice if the computer goes off in the middle.
- What was missed is not made up for, except the last one if it is not too late.
- There is one pointer, so two agents never work at once. Whoever comes second waits, and the time it stands in line does not count as late.
- While one works, the alarm is always set a few minutes ahead. If the computer or starfall goes off in the middle, that is what brings it back. The job then goes on once, from the step that was written down, and for that run every message, deletion and payment needs a yes, because it may have been done already.
- An agent may set another look for itself, at most ten in a row, with the same rights as before.
- After three failures in a row it rests.

Times are set, listed and cancelled in the conversation (`src/crew/later.rs`). The page only shows them.

## Showing and teaching

`src/crew/teach.rs` finds where something is on the screen, `crates/marks` turns that into dots, and the falling star's clear sheet shows them. Clicks pass through it. When it is the person's turn, starfall lets go of the pointer and waits until something came of what they did.

## Spending

`crates/spending` has one question to answer: may this button be pressed, here, at this price? Agents cannot spend until the person turns it on. Then there is a limit for each day, apps and websites with limits of their own, and rough rates to count other currencies, always a little against the agent. A payment is written down before the press.

## Consent

`src/crew/consent.rs` runs immediately before a press. It recognizes buttons that pay, send or delete, and holds the press until the person has agreed. This check does not depend on the AI, which is also told to ask by itself. Its limits are described in [SECURITY.md](SECURITY.md).

## Reaching an AI

Anything that can hold a conversation and stream its words can drive starfall. The trait is one method, in `src/brain/mod.rs`:

- `claude.rs` runs the person's own Claude Code, without its tools.
- `chatgpt.rs` runs the person's own Codex, without its shell, web search and plug-ins.
- `api.rs` speaks to any address that follows the OpenAI format, including local models.

To add a service that follows that format, add one entry to `src/brain/service.rs`.
