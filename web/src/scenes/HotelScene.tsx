"use client";
import { best } from "@/content/hotels";
import { desk, type Desk } from "@/stage/desk";
import { speaking, timed, useScript, writing, type Step } from "@/stage/script";
import { Stage } from "@/stage/Stage";
import { Booking, bookingSpots as spots, site, type Site } from "@/windows/Booking";

type State = Desk & Site;

const start: State = { ...desk, ...site, open: true };

const steps: Step<State>[] = [
  { after: 700, set: { mood: "listening" } },
  ...speaking<State>("Find a hotel in Lisbon, 15 to 17 January, with breakfast, under $150", (heard) => ({ heard })),
  { after: 700, set: { heard: "", mood: "thinking", step: "Thinking" } },
  ...timed<State>([
    { after: 1200, set: { mood: "working", step: "Typing booking.com", pointer: spots.address } },
    ...writing<State>("booking.com", 34, 1, (address) => ({ address })),
    { after: 500, set: { loaded: true } },
    { after: 800, set: { step: "Typing Lisbon", pointer: spots.place, below: "places" } },
    ...writing<State>("Lisbon", 70, 1, (place) => ({ place })),
    { after: 500, set: { step: "Pressing Lisbon, Portugal", pointer: spots.lisbon } },
    { after: 420, set: { below: "days" } },
    { after: 700, set: { step: "Pressing 15 January", pointer: spots.first } },
    { after: 220, set: { days: 1 } },
    { after: 480, set: { step: "Pressing 17 January", pointer: spots.last } },
    { after: 220, set: { days: 2 } },
    { after: 700, set: { step: "Pressing Search", pointer: spots.search } },
    { after: 220, set: { pressed: "search" } },
    { after: 200, set: { pressed: "", below: "", found: "looking", step: "Waiting for the hotels" } },
    { after: 900, set: { found: "yes" } },
    { after: 1100, set: { step: "Choosing Breakfast included", pointer: spots.breakfast } },
    { after: 240, set: { breakfast: true, found: "looking" } },
    { after: 700, set: { found: "yes", step: "Comparing prices and scores" } },
    { after: 1700, set: { chosen: best.name, pointer: spots.hotel, step: "Making sure" } },
  ]),
  { after: 1000, set: { mood: "resting", step: "", said: `${best.name} fits best: $${best.total / 2} a night with breakfast, rated ${best.score}. Nothing is booked yet.` } },
];

/** Where a phone looks. */
const look = ({ loaded, found, below, breakfast }: State) => {
  if (!loaded) return { x: 560, y: 100 };
  if (found) return { x: breakfast ? 720 : 440, y: 400 };
  return below === "days" ? { x: 880, y: 420 } : { x: 400, y: 380 };
};

export function HotelScene() {
  const { view, state, playing, toggle } = useScript(start, steps, { hold: 5500 });
  return (
    <Stage
      view={view}
      state={state}
      playing={playing}
      toggle={toggle}
      app="chrome"
      mat="lime"
      close={0.62}
      focus={look(state)}
      label={`Someone asks for a hotel in Lisbon with breakfast, under $150 a night. starfall opens Booking.com in Chrome, fills in the place and the days, keeps the hotels with breakfast and picks ${best.name}, at $${best.total / 2} a night. The hotels are made up.`}
    >
      <Booking {...state} />
    </Stage>
  );
}
