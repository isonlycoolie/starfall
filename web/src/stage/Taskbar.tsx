import { AppIcon, type AppName } from "@/windows/AppIcon";
import styles from "./taskbar.module.css";

/** In the order they stand, 44 px apart, from x 488. */
export const PINNED: AppName[] = ["start", "explorer", "chrome", "excel", "word", "outlook", "settings"];

/** Where an app's icon is, for the pointer. */
export function pinned(app: AppName) {
  return { x: 508 + PINNED.indexOf(app) * 44, y: 778 };
}

/** What lies on the desktop. */
export function Icons() {
  return (
    <div className={styles.desktop}>
      <span>
        <svg width="40" height="40" viewBox="0 0 40 40">
          <path d="M9 10h22l-2.600 25.500a2 2 0 0 1-2 1.800H13.600a2 2 0 0 1-2-1.800L9 10Z" fill="#e9f1f8" stroke="#9fb4c6" />
          <path d="m16 20 4-5 4 5m-9 3-1 6h5m7-6 2 6h-6" fill="none" stroke="#2b8ad6" strokeWidth="2" strokeLinejoin="round" />
        </svg>
        Recycle Bin
      </span>
      <span><AppIcon name="explorer" size={40} />Trips</span>
      <span><AppIcon name="word" size={40} />Notes</span>
      <span><AppIcon name="excel" size={40} />Rent 2026</span>
    </div>
  );
}

export function Taskbar({ app, open, dark }: { app: AppName; open: boolean; dark: boolean }) {
  return (
    <div className={styles.bar} data-dark={dark}>
      <div className={styles.icons}>
        {PINNED.map((name) => (
          <span key={name} data-open={open && name === app}>
            <AppIcon name={name} size={24} />
          </span>
        ))}
      </div>
      <div className={styles.tray}>
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeLinecap="round">
          <path d="M1.5 6a9.4 9.4 0 0 1 13 0M3.6 8.5a6.4 6.4 0 0 1 8.8 0M5.8 11a3.3 3.3 0 0 1 4.4 0" />
          <circle cx="8" cy="13" r=".6" fill="currentColor" />
        </svg>
        <svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeLinejoin="round">
          <path d="M2 6v4h2.4L8 13V3L4.4 6H2ZM10.5 5.8a3 3 0 0 1 0 4.4M12.3 4a5.6 5.6 0 0 1 0 8" strokeLinecap="round" />
        </svg>
        <svg width="20" height="16" viewBox="0 0 20 16" fill="none" stroke="currentColor">
          <rect x="1" y="4" width="15" height="8" rx="2" />
          <rect x="3" y="6" width="9" height="4" rx=".6" fill="currentColor" stroke="none" />
          <path d="M18 7v2" strokeLinecap="round" />
        </svg>
        <span className={styles.time}>
          9:41 AM
          <br />
          12/17/2026
        </span>
      </div>
    </div>
  );
}
