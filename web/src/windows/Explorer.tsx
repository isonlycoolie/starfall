import { Caption, Frame } from "./Frame";
import { Down, Glyph } from "./Ribbon";
import styles from "./explorer.module.css";

export type Kind = "Pictures" | "Documents" | "Installers";
type File = { name: string; day: string; size: string; kind: Kind; type: string };

export const files: File[] = [
  { name: "beach-01.jpg", day: "12/14/2026 6:12 PM", size: "3,204 KB", kind: "Pictures", type: "JPG File" },
  { name: "beach-02.jpg", day: "12/14/2026 6:12 PM", size: "2,981 KB", kind: "Pictures", type: "JPG File" },
  { name: "invoice-november.pdf", day: "12/1/2026 9:04 AM", size: "184 KB", kind: "Documents", type: "PDF Document" },
  { name: "lease-signed.pdf", day: "11/28/2026 3:40 PM", size: "642 KB", kind: "Documents", type: "PDF Document" },
  { name: "logo-final.png", day: "12/9/2026 11:20 AM", size: "96 KB", kind: "Pictures", type: "PNG File" },
  { name: "notes-from-call.docx", day: "12/10/2026 4:31 PM", size: "22 KB", kind: "Documents", type: "Word Document" },
  { name: "photo-editor-setup.exe", day: "11/19/2026 8:15 PM", size: "88,410 KB", kind: "Installers", type: "Application" },
  { name: "printer-driver.msi", day: "10/30/2026 1:02 PM", size: "41,006 KB", kind: "Installers", type: "Installer" },
  { name: "receipt-1182.pdf", day: "12/15/2026 7:55 AM", size: "71 KB", kind: "Documents", type: "PDF Document" },
  { name: "screen-recording.mp4", day: "12/11/2026 2:18 PM", size: "51,220 KB", kind: "Pictures", type: "MP4 File" },
  { name: "video-call-setup.exe", day: "9/22/2026 10:47 AM", size: "12,700 KB", kind: "Installers", type: "Application" },
];

export type Folder = { folders: Kind[]; moved: Kind[]; selected: Kind | "" };

export const EXPLORER = { x: 120, y: 30, width: 1040, height: 618 };
const ROW = 30;
const at = (x: number, y: number) => ({ x: EXPLORER.x + x, y: EXPLORER.y + y });
export const fresh = at(52, 104);
export const line = (row: number) => at(330, 158 + 15 + row * ROW);

const shapes: Record<string, string> = {
  Home: "M2.500 7.500 8 3l5.500 4.500V13h-11zM6.500 13V9.500h3V13",
  Gallery: "M2 3h12v10H2zM2 11l4-4 3.500 3.500L11 9l3 2.500",
  Downloads: "M8 2v8M4.500 7 8 10.500 11.500 7M3 13.500h10",
  Music: "M6 12V3l7-1.500v9M6 12a2 1.700 0 1 1-4 0 2 1.700 0 0 1 4 0ZM13 10.500a2 1.700 0 1 1-4 0 2 1.700 0 0 1 4 0Z",
  Videos: "M2 3.500h12v9H2zM6.500 6v4L10 8z",
  "This PC": "M2 3h12v8H2zM6 13.500h4M8 11v2.500",
  Network: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12ZM2 8h12M8 2c-4 4-4 8 0 12M8 2c4 4 4 8 0 12",
};

/** File Explorer, in Downloads. */
export function Explorer({ folders, moved, selected }: Folder) {
  const left = files.filter((f) => !moved.includes(f.kind));
  return (
    <Frame at={EXPLORER}>
      <div className={styles.tabs}><span><Glyph d="M8 2v8M4.500 7 8 10.500 11.500 7M3 13.500h10" />Downloads</span><b>+</b><Caption /></div>
      <div className={styles.bar}>
        <Glyph d="M14 8H2M7 3 2 8l5 5" />
        <Glyph d="M2 8h12M9 3l5 5-5 5" dim />
        <Glyph d="M8 14V2M3 7l5-5 5 5" />
        <span className={styles.path}>This PC <em>›</em> Downloads</span>
        <span className={styles.find}>Search Downloads</span>
      </div>
      <div className={styles.commands}>
        <span><Glyph d="M8 4v8M4 8h8M8 14.500a6.500 6.500 0 1 0 0-13 6.500 6.500 0 0 0 0 13Z" />New <Down /></span><i />
        <Glyph d="m4 2 6 9M11 2 5 11M4 14a1.800 1.800 0 1 0 0-3.600A1.800 1.800 0 0 0 4 14ZM11 14a1.800 1.800 0 1 0 0-3.600 1.800 1.800 0 0 0 0 3.600Z" />
        <Glyph d="M3 2h7v9H3zM6 5h7v9H6z" fill="#fff" />
        <Glyph d="M4 3h8v11H4zM6.500 2h3v2h-3z" />
        <Glyph d="M3 5h10M5 5l.600 9h4.800L11 5M6.500 5V3h3v2" /><i />
        <span>Sort <Down /></span><span>View <Down /></span>
      </div>
      <div className={styles.body}>
        <div className={styles.side}>
          {["Home", "Gallery", "", "Desktop", "Downloads", "Documents", "Pictures", "Music", "Videos", "", "This PC", "Network"].map((name, i) =>
            name ? <span key={i} data-on={name === "Downloads"}>{shapes[name] ? <b><Glyph d={shapes[name]} /></b> : <FolderIcon />}{name}</span> : <hr key={i} />,
          )}
        </div>
        <div className={styles.list}>
          <div className={styles.head}><span>Name</span><span>Date modified</span><span>Type</span><span>Size</span></div>
          {folders.map((name) => (
            <div key={name} className={styles.file}><span><FolderIcon />{name}</span><span>12/17/2026 9:41 AM</span><span>File folder</span><span /></div>
          ))}
          {left.map((f) => (
            <div key={f.name} className={styles.file} data-on={selected === f.kind}><span><FileIcon kind={f.kind} type={f.type} />{f.name}</span><span>{f.day}</span><span>{f.type}</span><span>{f.size}</span></div>
          ))}
        </div>
      </div>
      <div className={styles.status}>{folders.length + left.length} items{selected && `    ${left.filter((f) => f.kind === selected).length} items selected`}</div>
    </Frame>
  );
}

const FolderIcon = () => (
  <svg width="16" height="16" viewBox="0 0 16 16"><path d="M1 4c0-.600.400-1 1-1h4l1.500 1.500H14c.600 0 1 .400 1 1V7H1V4Z" fill="#dba02a" /><rect x="1" y="5.500" width="14" height="8" rx="1" fill="#ffd35c" /></svg>
);

const colours: Record<string, string> = { "PDF Document": "#d93a2b", "Word Document": "#185abd", Application: "#5b6b7f", Installer: "#5b6b7f" };
const FileIcon = ({ kind, type }: { kind: Kind; type: string }) =>
  kind === "Pictures" ? (
    <svg width="16" height="16" viewBox="0 0 16 16"><rect x="1" y="2.500" width="14" height="11" rx="1" fill="#bfe0fb" /><path d="m1 12 4.500-5 3.500 4 2-2 4 4H2a1 1 0 0 1-1-1Z" fill="#2f8f5b" /><circle cx="11.500" cy="5.500" r="1.300" fill="#ffc83d" /></svg>
  ) : (
    <svg width="16" height="16" viewBox="0 0 16 16"><path d="M3 1h7l3 3v11H3z" fill="#fff" stroke="#9aa3ad" strokeWidth=".8" /><rect x="1.500" y="7" width="9" height="5.500" rx="1" fill={colours[type]} /></svg>
  );
