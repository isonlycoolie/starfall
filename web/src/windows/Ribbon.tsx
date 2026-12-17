import type { ReactNode } from "react";
import { Caption } from "./Frame";
import { Person } from "./Person";
import styles from "./ribbon.module.css";

type HeadProps = { title: string; tabs: string[]; colour: string; children: ReactNode };

/** The top of an Office window: title bar, tabs and the Home ribbon. Measured from the real programs. */
export function Ribbon({ title, tabs, colour, children }: HeadProps) {
  return (
    <div className={styles.head} style={{ "--app": colour } as React.CSSProperties}>
      <div className={styles.bar}>
        <span>AutoSave</span>
        <span className={styles.switch}>Off</span>
        <Glyph d="M2 2h10l2 2v10H2zM5 2v4h6V2M4.500 14V9h7v5" />
        <Glyph d="M3 3v4h4M3 7a5.500 5.500 0 1 1 2 6" />
        <Glyph d="M13 3v4H9M13 7a5.500 5.500 0 1 0-2 6" dim />
        <span className={styles.title}>{title}</span>
        <span className={styles.search}>
          <Glyph d="M10.500 10.500 14 14M6.800 12a5.200 5.200 0 1 1 0-10.400 5.200 5.200 0 0 1 0 10.400Z" />
          Search
        </span>
        <span className={styles.person}><Person size={26} /></span>
        <Caption />
      </div>
      <div className={styles.tabs}>
        {tabs.map((tab) => (
          <span key={tab} data-on={tab === "Home"}>
            {tab}
          </span>
        ))}
        <b className={styles.comments}>Comments</b>
        <b className={styles.share}>Share</b>
      </div>
      <div className={styles.ribbon}>{children}</div>
    </div>
  );
}

export function Group({ name, width, children }: { name: string; width: number; children: ReactNode }) {
  return (
    <div className={styles.group} style={{ width }}>
      <div className={styles.tools}>{children}</div>
      <span className={styles.name}>{name}</span>
    </div>
  );
}

export function Glyph({ d, dim, fill }: { d: string; dim?: boolean; fill?: string }) {
  return (
    <svg width="16" height="16" viewBox="0 0 16 16" fill={fill ?? "none"} stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" opacity={dim ? 0.45 : 1}>
      <path d={d} />
    </svg>
  );
}

/** A small tool that can be on. */
export function Tool({ at, on, wide, children }: { at: [number, number]; on?: boolean; wide?: number; children: ReactNode }) {
  return (
    <span className={styles.tool} data-on={on} style={{ left: at[0], top: at[1], width: wide }}>
      {children}
    </span>
  );
}

export function Combo({ at, width, children }: { at: [number, number]; width: number; children: ReactNode }) {
  return (
    <span className={styles.combo} style={{ left: at[0], top: at[1], width }}>
      {children}
      <Down />
    </span>
  );
}

export const Down = () => (
  <svg className={styles.down} width="8" height="8" viewBox="0 0 8 8" fill="none" stroke="currentColor">
    <path d="m1 2.500 3 3 3-3" />
  </svg>
);

/** Letters with a bar of colour under them. */
export function Coloured({ colour, children }: { colour: string; children: ReactNode }) {
  return (
    <span className={styles.coloured} style={{ borderColor: colour }}>
      {children}
    </span>
  );
}

/** Lines of text, set to one side or the middle. */
export function Lines({ to }: { to: "left" | "middle" | "right" | "full" }) {
  const short = { left: "M2 6h8M2 12h8", middle: "M4 6h8M4 12h8", right: "M6 6h8M6 12h8", full: "M2 6h12M2 12h12" }[to];
  return <Glyph d={`M2 3h12M2 9h12${short}`} />;
}

export function Clipboard() {
  return (
    <Group name="Clipboard" width={110}>
      <Tool at={[14, 2]} wide={40}>
        <span className={styles.big}>
          <svg width="28" height="30" viewBox="0 0 28 30" fill="none">
            <rect x="3" y="4" width="19" height="23" rx="1.500" fill="#fff" stroke="#c98a2b" strokeWidth="2" />
            <rect x="8" y="1.500" width="9" height="5" rx="1.500" fill="#fff" stroke="#555" />
            <path d="M12 11h13v17H12z" fill="#fff" stroke="#444" />
          </svg>
          Paste
          <Down />
        </span>
      </Tool>
      <Tool at={[66, 2]}><Glyph d="m4 2 6 9M11 2 5 11M4 14a1.800 1.800 0 1 0 0-3.600A1.800 1.800 0 0 0 4 14ZM11 14a1.800 1.800 0 1 0 0-3.600 1.800 1.800 0 0 0 0 3.600Z" /></Tool>
      <Tool at={[66, 26]}><Glyph d="M3 2h6v9H3zM6 5h6.500v9H6z" fill="#fff" /></Tool>
      <Tool at={[66, 50]}><Glyph d="m9 2 5 4-2 2-5-4zM7 5l-5 6 4 3 4-6" fill="#ffd79b" /></Tool>
    </Group>
  );
}
