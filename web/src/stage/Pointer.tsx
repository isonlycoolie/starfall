"use client";
import { useEffect, useRef, useState } from "react";
import type { Point } from "./desk";
import styles from "./stage.module.css";

type Trail = { from: Point; to: Point; n: number };

/** The real pointer. Each move leaves a falling star, gone in under half a second, as the app draws it. */
export function Pointer({ at, trail: leaves }: { at: Point; trail: boolean }) {
  const last = useRef(at);
  const [trail, setTrail] = useState<Trail | null>(null);
  useEffect(() => {
    const from = last.current;
    last.current = at;
    if (leaves && Math.hypot(at.x - from.x, at.y - from.y) > 24) setTrail((t) => ({ from, to: at, n: (t?.n ?? 0) + 1 }));
  }, [at, leaves]);

  return (
    <>
      {trail && <Streak key={trail.n} {...trail} />}
      <svg className={styles.pointer} style={{ translate: `${at.x}px ${at.y}px` }} width="20" height="28" viewBox="0 0 20 28" aria-hidden>
        <path d="M1 1v21.2l5-4.7 3.2 7.8 4-1.7-3.2-7.6h7L1 1Z" fill="#fff" stroke="#111" strokeWidth="1.3" strokeLinejoin="round" />
      </svg>
    </>
  );
}

function Streak({ from, to }: Trail) {
  const length = Math.hypot(to.x - from.x, to.y - from.y);
  const angle = Math.atan2(to.y - from.y, to.x - from.x);
  return (
    <>
      <span className={styles.streak} style={{ left: from.x, top: from.y, width: length, rotate: `${angle}rad` }}>
        <i />
      </span>
      <svg className={styles.burst} style={{ left: to.x, top: to.y }} viewBox="0 0 24 24" aria-hidden>
        <path d="M12 .6C13.1 8.6 15.4 10.9 23.4 12 15.4 13.1 13.1 15.4 12 23.4 10.9 15.4 8.6 13.1.6 12 8.6 10.9 10.9 8.6 12 .6Z" />
      </svg>
    </>
  );
}
