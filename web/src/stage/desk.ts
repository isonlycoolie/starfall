import type { Mood } from "@/components/Mark";

export type Point = { x: number; y: number };

/** The screen every scene is drawn on, in its own pixels. */
export const WIDTH = 1280;
export const HEIGHT = 800;

/** What every scene shows besides its window. */
export type Desk = {
  pointer: Point;
  mood: Mood;
  /** What the person is saying. */
  heard: string;
  /** What starfall is doing. */
  step: string;
  clock: number | null;
  /** What it says when it is done, or asks. */
  said: string;
  asks: boolean;
  /** What the person writes back. */
  reply: string;
  open: boolean;
  dark: boolean;
};

export const desk: Desk = {
  pointer: { x: 700, y: 470 },
  mood: "resting",
  heard: "",
  step: "",
  clock: null,
  said: "",
  asks: false,
  reply: "",
  open: false,
  dark: false,
};
