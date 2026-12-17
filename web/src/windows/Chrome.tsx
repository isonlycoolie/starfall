import type { ReactNode } from "react";
import { Caption, Frame } from "./Frame";
import { Person } from "./Person";
import { Symbol } from "./Symbol";
import styles from "./chrome.module.css";

/** Height of the tabs and the address bar together. */
export const CHROME_TOP = 87;

type Place = { x: number; y: number; width: number | string; height: number | string };
type Props = { at: Place; title: string; icon?: ReactNode; address: string; typing: boolean; children: ReactNode };

/** Google Chrome on Windows 11, measured from a fresh window. */
export function Chrome({ at, title, icon, address, typing, children }: Props) {
  return (
    <Frame at={at}>
      <div className={styles.tabs}>
        <span className={styles.search}><Symbol name="keyboard_arrow_down" size={18} /></span>
        <span className={styles.tab}>
          {icon ?? <img src="/apps/chrome.svg" alt="" width="16" height="16" className={styles.blank} />}
          <span>{title}</span>
          <Symbol name="close" size={15} />
        </span>
        <span className={styles.add}><Symbol name="add" size={18} /></span>
        <Caption />
      </div>
      <div className={styles.bar}>
        <Symbol name="arrow_back" size={19} />
        <span className={styles.forward}><Symbol name="arrow_forward" size={19} /></span>
        <Symbol name="refresh" size={19} />
        <span className={styles.address} data-typing={typing}>
          {typing ? <img src="/apps/g.svg" alt="" width="16" height="16" /> : <i><Symbol name="tune" size={15} /></i>}
          <span>{address || <em>Search Google or type a URL</em>}{typing && address && <b />}</span>
          {!typing && <Symbol name="star" size={18} />}
        </span>
        <Person size={26} />
        <Symbol name="more_vert" size={19} />
      </div>
      <div className={styles.page}>{children}</div>
    </Frame>
  );
}

/** The page a new tab opens with. */
export function NewTab() {
  return (
    <div className={styles.new}>
      <div className={styles.corner}><span>Gmail</span><span>Images</span><Symbol name="apps" size={22} /><Person size={32} /></div>
      <img src="/apps/google.svg" alt="" width="272" height="92" />
      <div className={styles.ask}><Symbol name="search" size={20} /><span>Search Google or type a URL</span><Symbol name="mic" size={20} /></div>
      <div className={styles.shortcuts}>
        <span><i><img src="/apps/gmail.svg" alt="" width="22" height="18" /></i>Gmail</span>
        <span><i><img src="/apps/booking-b.svg" alt="" width="22" height="22" /></i>Booking.com</span>
        <span><i><Symbol name="add" size={22} /></i>Add shortcut</span>
      </div>
    </div>
  );
}
