import { Icon } from "@/components/Icon";
import { site } from "@/content/site";
import { Chrome } from "./Chrome";
import styles from "./github.module.css";

// Octicons, MIT.
const shapes = {
  folder: "M1.75 1A1.75 1.75 0 0 0 0 2.75v10.5C0 14.216.784 15 1.75 15h12.5A1.75 1.75 0 0 0 16 13.25v-8.5A1.75 1.75 0 0 0 14.25 3H7.5a.25.25 0 0 1-.2-.1l-.9-1.2C6.07 1.26 5.55 1 5 1H1.75Z",
  file: "M2 1.75C2 .784 2.784 0 3.75 0h6.586c.464 0 .909.184 1.237.513l2.914 2.914c.329.328.513.773.513 1.237v9.586A1.75 1.75 0 0 1 13.25 16h-9.5A1.75 1.75 0 0 1 2 14.25Zm1.75-.25a.25.25 0 0 0-.25.25v12.5c0 .138.112.25.25.25h9.5a.25.25 0 0 0 .25-.25V6h-2.75A1.75 1.75 0 0 1 9 4.25V1.5Zm6.75.062V4.25c0 .138.112.25.25.25h2.688l-.011-.013-2.914-2.914-.013-.011Z",
  star: "M8 .25a.75.75 0 0 1 .673.418l1.882 3.815 4.21.612a.75.75 0 0 1 .416 1.279l-3.046 2.97.719 4.192a.751.751 0 0 1-1.088.791L8 12.347l-3.766 1.98a.75.75 0 0 1-1.088-.79l.72-4.194L.818 6.374a.75.75 0 0 1 .416-1.28l4.21-.611L7.327.668A.75.75 0 0 1 8 .25Zm0 2.445L6.615 5.5a.75.75 0 0 1-.564.41l-3.097.45 2.24 2.184a.75.75 0 0 1 .216.664l-.528 3.084 2.769-1.456a.75.75 0 0 1 .698 0l2.77 1.456-.53-3.084a.75.75 0 0 1 .216-.664l2.24-2.183-3.096-.45a.75.75 0 0 1-.564-.41L8 2.694Z",
  branch: "M9.5 3.25a2.25 2.25 0 1 1 3 2.122V6A2.5 2.5 0 0 1 10 8.5H6a1 1 0 0 0-1 1v1.128a2.251 2.251 0 1 1-1.5 0V5.372a2.25 2.25 0 1 1 1.5 0v1.836A2.493 2.493 0 0 1 6 7h4a1 1 0 0 0 1-1v-.628A2.25 2.25 0 0 1 9.5 3.25Zm-6 0a.75.75 0 1 0 1.5 0 .75.75 0 0 0-1.5 0Zm8.25-.75a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5ZM4.25 12a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Z",
  code: "m11.28 3.22 4.25 4.25a.75.75 0 0 1 0 1.06l-4.25 4.25a.749.749 0 0 1-1.275-.326.749.749 0 0 1 .215-.734L13.94 8l-3.72-3.72a.749.749 0 0 1 .326-1.275.749.749 0 0 1 .734.215Zm-6.56 0a.751.751 0 0 1 1.042.018.751.751 0 0 1 .018 1.042L2.06 8l3.72 3.72a.749.749 0 0 1-.326 1.275.749.749 0 0 1-.734-.215L.47 8.53a.75.75 0 0 1 0-1.06Z",
};
const Octicon = ({ name }: { name: keyof typeof shapes }) => (
  <svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor"><path d={shapes[name]} /></svg>
);

const files: { name: string; what: string; folder?: boolean }[] = [
  { name: "assets", what: "Icons and fonts", folder: true },
  { name: "scripts", what: "Builds for Windows and Mac", folder: true },
  { name: "src", what: "The engine, in Rust", folder: true },
  { name: "ui", what: "The interface, in Slint", folder: true },
  { name: "README.md", what: "Build it and use it" },
];

/** As GitHub counted them on 17 December 2026. */
const languages = [
  { name: "Rust", share: 81.6, colour: "#dea584" },
  { name: "Slint", share: 15, colour: "#2379f4" },
  { name: "Shell", share: 1.6, colour: "#89e051" },
  { name: "PowerShell", share: 1.4, colour: "#012456" },
];

/** The project's own page on GitHub, in a browser. */
export function GitHub() {
  const address = site.repo.replace("https://", "");
  const [, owner, name] = address.split("/");
  return (
    <div className={styles.window} aria-hidden>
      <Chrome at={{ x: 0, y: 0, width: "100%", height: "100%" }} title={`${owner}/${name}`} icon={<Icon name="github" size={16} />} address={address} typing={false}>
        <div className={styles.page}>
          <div className={styles.top}>
            <Icon name="github" size={24} />
            <span className={styles.name}>{owner} <i>/</i> <b>{name}</b></span>
            <span className={styles.public}>Public</span>
            <span className={styles.button}><Octicon name="star" />Star</span>
          </div>
          <p>Gives the AI you already pay for a pointer and a keyboard</p>
          <div className={styles.row}>
            <span className={styles.button}><Octicon name="branch" />main</span>
            <span className={styles.clone}><Octicon name="code" />Code</span>
          </div>
          <ul className={styles.files}>
            {files.map((f) => (
              <li key={f.name} data-folder={f.folder}>
                <Octicon name={f.folder ? "folder" : "file"} />
                <span>{f.name}</span>
                <span>{f.what}</span>
              </li>
            ))}
          </ul>
          <div className={styles.bar}>{languages.map((l) => <i key={l.name} style={{ flexGrow: l.share, background: l.colour }} />)}</div>
          <div className={styles.languages}>
            {languages.map((l) => <span key={l.name}><i style={{ background: l.colour }} /><b>{l.name}</b> {l.share.toFixed(1)}%</span>)}
          </div>
        </div>
      </Chrome>
    </div>
  );
}
