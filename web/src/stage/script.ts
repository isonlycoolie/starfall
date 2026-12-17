"use client";
import { useCallback, useEffect, useReducer, useRef, useState, type RefObject } from "react";

/** One moment of a scene: wait, then change these things. */
export type Step<S> = { after: number; set: Partial<S> };

/** Writes a text bit by bit. */
export function writing<S>(text: string, every: number, bit: number, set: (soFar: string) => Partial<S>): Step<S>[] {
  const steps: Step<S>[] = [];
  for (let i = bit; i < text.length + bit; i += bit) steps.push({ after: every, set: set(text.slice(0, i)) });
  return steps;
}

/** Speaks a text word by word. */
export function speaking<S>(text: string, set: (soFar: string) => Partial<S>): Step<S>[] {
  const words = text.split(" ");
  return words.map((word, i) => ({ after: 110 + word.length * 22, set: set(words.slice(0, i + 1).join(" ")) }));
}

/** Lets the seconds count through a run, at the speed it is really shown. */
export function timed<S extends { clock: number | null }>(steps: Step<S>[]): Step<S>[] {
  const out: Step<S>[] = [];
  let spent = 0;
  let next = 1000;
  for (const step of steps) {
    let left = step.after;
    while (spent + left >= next) {
      const wait = next - spent;
      out.push({ after: wait, set: { clock: next / 1000 } as Partial<S> });
      spent = next;
      left -= wait;
      next += 1000;
    }
    spent += left;
    out.push({ after: left, set: step.set });
  }
  return out;
}

type Run<S> = { at: number; state: S; fresh?: boolean };

type Options = {
  /** How long the end stays. */
  hold?: number;
  /** Shows how it ends first, so that the page never opens on an empty screen. */
  endFirst?: boolean;
};

const GLANCE = 2800;

/** Plays a scene over and over while it is in view. With reduced motion it shows how the scene ends. */
export function useScript<S>(start: S, steps: Step<S>[], { hold = 4500, endFirst = false }: Options = {}) {
  const end = (): Run<S> => ({ at: steps.length, state: steps.reduce((s, step) => ({ ...s, ...step.set }), start) });
  const view = useRef<HTMLDivElement>(null);
  const inView = useInView(view);
  const [wanted, want] = useState(true);
  const [run, dispatch] = useReducer(
    (now: Run<S>, what: "next" | "end"): Run<S> => {
      if (what === "end") return end();
      if (now.at >= steps.length) return { at: 0, state: start };
      return { at: now.at + 1, state: { ...now.state, ...steps[now.at].set } };
    },
    null,
    (): Run<S> => (endFirst ? { ...end(), fresh: true } : { at: 0, state: start }),
  );
  const playing = wanted && inView;

  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) {
      want(false);
      dispatch("end");
    }
  }, []);

  useEffect(() => {
    if (!playing) return;
    const timer = setTimeout(() => dispatch("next"), steps[run.at]?.after ?? (run.fresh ? GLANCE : hold));
    return () => clearTimeout(timer);
  }, [playing, run.at, run.fresh, steps, hold]);

  return { view, state: run.state, playing: wanted, toggle: useCallback(() => want((w) => !w), []) };
}

export function useInView(of: RefObject<HTMLElement | null>) {
  const [inView, setInView] = useState(false);
  useEffect(() => {
    if (!of.current) return;
    const watch = new IntersectionObserver(([e]) => setInView(e.isIntersecting), { rootMargin: "80px" });
    watch.observe(of.current);
    return () => watch.disconnect();
  }, [of]);
  return inView;
}
