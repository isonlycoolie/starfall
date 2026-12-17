"use client";
import { useEffect, useState, type ReactNode, type RefObject } from "react";
import { Icon } from "@/components/Icon";
import type { AppName } from "@/windows/AppIcon";
import { Companion } from "./Companion";
import { HEIGHT, WIDTH, type Desk, type Point } from "./desk";
import { Pointer } from "./Pointer";
import { Icons, Taskbar } from "./Taskbar";
import styles from "./stage.module.css";

type Props = {
  view: RefObject<HTMLDivElement | null>;
  state: Desk;
  playing: boolean;
  toggle: () => void;
  app: AppName;
  /** The colour of the card the screen sits in. Without one, the screen stands alone. */
  mat?: "sky" | "coral" | "sun" | "orchid" | "lime" | "mint" | "rose";
  /** What the scene shows, for those who cannot see it. */
  label: string;
  /** Where a narrow screen looks. Follows the pointer when left out. */
  focus?: Point;
  /** How close a narrow screen looks. */
  close?: number;
  /** starfall's own window. While it is open the small one is away. */
  home?: ReactNode;
  /** Whether that window is open. */
  atHome?: boolean;
  children: ReactNode;
};

const NARROW = 640;
const BAR = 48;
/** The small window stands in the middle, this far above the taskbar, as the app puts it. */
const ABOVE = 18;

/** Never shows what lies beyond the screen. */
const pan = (from: number, most: number) => -Math.min(Math.max(from, 0), Math.max(most, 0));

/** A Windows screen, scaled to where it is shown. A phone shows a part of it, so that small print stays readable. */
export function Stage({ view, state, playing, toggle, app, mat, label, focus, close = 0.74, home, atHome = false, children }: Props) {
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [live, setLive] = useState(false);
  useEffect(() => {
    if (!view.current) return;
    const watch = new ResizeObserver(([e]) => setSize({ width: e.contentRect.width, height: e.contentRect.height }));
    watch.observe(view.current);
    return () => watch.disconnect();
  }, [view]);

  // The first size is taken at once. Only what comes after it moves.
  const ready = size.width > 0;
  useEffect(() => {
    if (!ready) return;
    const frame = requestAnimationFrame(() => setLive(true));
    return () => cancelAnimationFrame(frame);
  }, [ready]);

  const narrow = ready && size.width < NARROW;
  const whole = size.width / WIDTH;
  const onBar = state.pointer.y > HEIGHT - BAR;
  let scale = whole;
  let shift = { x: 0, y: 0 };
  if (narrow) {
    const at = onBar ? state.pointer : (focus ?? (state.open ? state.pointer : { x: 0, y: 0 }));
    scale = Math.max(close, size.height / (HEIGHT - BAR));
    shift = { x: pan(at.x * scale - size.width / 2, WIDTH * scale - size.width), y: pan(at.y * scale - size.height * 0.42, (onBar ? HEIGHT : HEIGHT - BAR) * scale - size.height) };
  }

  return (
    <figure className={styles.figure} data-mat={mat}>
      <div className={styles.box}>
      <div ref={view} className={styles.frame} role="img" aria-label={label}>
        <div className={styles.screen} data-ready={ready} data-live={live} style={{ transform: `translate(${shift.x}px, ${shift.y}px) scale(${scale})` }} aria-hidden>
          <Icons />
          <Layer on={state.open}>{children}</Layer>
          {home && <Layer on={atHome}>{home}</Layer>}
          <Taskbar app={app} open={state.open} dark={state.dark} />
          <Pointer at={state.pointer} trail={state.step !== ""} />
        </div>
        <div
          className={styles.companion}
          data-away={atHome}
          style={{ scale: narrow ? 0.82 : Math.max(whole, 0.7), bottom: narrow ? (onBar ? BAR * scale + 12 : 14) : (BAR + ABOVE) * whole }}
          aria-hidden
        >
          <Companion {...state} />
        </div>
      </div>
      <button type="button" className={styles.pause} onClick={toggle} aria-label={playing ? "Pause the example" : "Play the example"}>
        <Icon name={playing ? "pause" : "play"} size={16} />
      </button>
      </div>
    </figure>
  );
}

/** A window that opens and closes the way Windows does it. */
export function Layer({ on, children }: { on: boolean; children: ReactNode }) {
  return (
    <div className={styles.window} data-open={on}>
      {children}
    </div>
  );
}
