import type { CSSProperties, ReactNode } from "react";
import styles from "./frame.module.css";

/** A Windows 11 window. */
export function Frame({ at, children, dark }: { at: { x: number; y: number; width: number | string; height: number | string }; children: ReactNode; dark?: boolean }) {
  const style: CSSProperties = { left: at.x, top: at.y, width: at.width, height: at.height };
  return (
    <div className={styles.frame} data-dark={dark} style={style}>
      {children}
    </div>
  );
}

/** Minimise, maximise, close. */
export function Caption({ colour }: { colour?: string }) {
  return (
    <span className={styles.caption} style={{ color: colour }}>
      <svg viewBox="0 0 10 10"><path d="M0 5h10" /></svg>
      <svg viewBox="0 0 10 10"><rect x=".5" y=".5" width="9" height="9" rx="1" /></svg>
      <svg viewBox="0 0 10 10"><path d="m.5.5 9 9m0-9-9 9" /></svg>
    </span>
  );
}
