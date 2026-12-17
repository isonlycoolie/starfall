import { Caption, Frame } from "./Frame";
import { Glyph } from "./Ribbon";
import { Person } from "./Person";
import styles from "./settings.module.css";

export type SettingsPage = { page: "home" | "personal" | "colours"; menu: boolean; dark: boolean };

export const SETTINGS = { x: 130, y: 24, width: 1020, height: 624 };
const at = (x: number, y: number) => ({ x: SETTINGS.x + x, y: SETTINGS.y + y });
export const places = { personal: at(110, 286), colours: at(560, 238), mode: at(910, 178), darkOption: at(910, 214) };

const sections = [
  ["Home", "#3b8ede", "M2.500 7.500 8 3l5.500 4.500V13h-11zM6.500 13V9.500h3V13"],
  ["System", "#3a7bd5", "M2 3h12v8H2zM6 13.500h4M8 11v2.500"],
  ["Bluetooth & devices", "#1d7fd6", "m4.500 5 7 6L8 14V2l3.500 3-7 6"],
  ["Network & internet", "#2aa5c9", "M1.500 6.500a9 9 0 0 1 13 0M4 9.200a5.600 5.600 0 0 1 8 0M6.400 11.700a2.200 2.200 0 0 1 3.200 0"],
  ["Personalization", "#c2613b", "M13.500 2.500 7 9M6.500 8.500c-2 0-2.500 1.500-2.500 3S2.500 13.500 2 13.500c2 1 6 .5 6-2.500 0-1-.5-2-1.500-2.500Z"],
  ["Apps", "#5a6b86", "M2.500 2.500h4.500v4.500H2.500zM9 2.500h4.500v4.500H9zM2.500 9h4.500v4.500H2.500zM9 9h4.500v4.500H9z"],
  ["Accounts", "#2f9e6e", "M8 8a2.800 2.800 0 1 0 0-5.600A2.800 2.800 0 0 0 8 8ZM2.500 14c0-3 2.500-4.500 5.500-4.500s5.500 1.500 5.500 4.500"],
  ["Time & language", "#4a77b8", "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12ZM8 4.500V8l2.500 1.500"],
  ["Gaming", "#6d7784", "M5 5h6c2 0 3 2 3 5 0 2-2 2.500-3 1l-1-1.500H6L5 11c-1 1.500-3 1-3-1 0-3 1-5 3-5ZM5.500 6.500v2M4.500 7.500h2"],
  ["Accessibility", "#2c83c9", "M8 4.200a1.200 1.200 0 1 0 0-2.400 1.200 1.200 0 0 0 0 2.400ZM3 6l3.500.800V10L5 14M13 6l-3.500.800V10l1.500 4M6.500 6.800h3"],
  ["Privacy & security", "#7a828c", "M8 2 3 3.800v4C3 11 5 13 8 14.200 11 13 13 11 13 7.800v-4z"],
  ["Windows Update", "#1f8fd0", "M13.500 8A5.500 5.500 0 0 1 3.200 10.700M2.500 8a5.500 5.500 0 0 1 10.300-2.700M13 2.500v3h-3M3 13.500v-3h3"],
];

const pages = {
  home: { title: ["Home"], rows: [["Wi-Fi", "Connected"], ["Bluetooth", "On"], ["Display", "Brightness, night light"], ["Sound", "Volume, output"], ["Storage", "312 GB free"]] },
  personal: { title: ["Personalization"], rows: [["Background", "Image, color, slideshow"], ["Colors", "Accent color, transparency effects"], ["Themes", "Install, create, manage"], ["Lock screen", "Images, apps, animations"], ["Start", "Recent apps and items, folders"], ["Taskbar", "Behaviors, system pins"]] },
  colours: { title: ["Personalization", "Colors"], rows: [["Choose your mode", "Change the colors that appear in Windows and your apps"], ["Transparency effects", "Windows and surfaces appear translucent"], ["Accent color", "Automatic"], ["Show accent color on Start and taskbar", ""], ["Show accent color on title bars and borders", ""], ["Contrast themes", "For low vision and light sensitivity"]] },
};

/** Windows Settings. */
export function Settings({ page, menu, dark }: SettingsPage) {
  const { title, rows } = pages[page];
  return (
    <Frame at={SETTINGS} dark={dark}>
      <div className={styles.top}>
        <svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor"><path d="M13 7H1.500M6 2 1.500 7 6 12" /></svg>
        Settings
        <Caption />
      </div>
      <div className={styles.body} data-dark={dark}>
        <div className={styles.side}>
          <div className={styles.person}><Person size={50} /><span><b>Ada Lind</b><br />Local account</span></div>
          <div className={styles.find}>Find a setting</div>
          {sections.map(([name, colour, shape]) => (
            <div key={name} className={styles.section} data-on={page === "home" ? name === "Home" : name === "Personalization"}>
              <i style={{ color: colour }}><Glyph d={shape} /></i>
              {name}
            </div>
          ))}
        </div>
        <div className={styles.main}>
          <h4>{title.map((t, i) => <span key={t} data-dim={i < title.length - 1}>{t}</span>)}</h4>
          {rows.map(([name, about], i) => (
            <div key={name} className={styles.row}>
              <span>{name}{about && <><br /><small>{about}</small></>}</span>
              {page !== "colours" && <em>›</em>}
              {page === "colours" && i === 0 && <b className={styles.drop}>{dark ? "Dark" : "Light"}<em>⌄</em></b>}
              {page === "colours" && i > 0 && i < 5 && i !== 2 && <b className={styles.switch} data-on={i === 1} />}
              {page === "colours" && (i === 2 || i === 5) && <em>›</em>}
              {menu && page === "colours" && i === 0 && (
                <div className={styles.menu}><span data-on>Light</span><span data-near>Dark</span><span>Custom</span></div>
              )}
            </div>
          ))}
        </div>
      </div>
    </Frame>
  );
}
