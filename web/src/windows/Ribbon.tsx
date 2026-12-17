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

