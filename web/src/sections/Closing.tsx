import { Icon } from "@/components/Icon";
import { Mark } from "@/components/Mark";
import { downloads } from "@/content/site";
import styles from "./closing.module.css";

const ready = downloads.some((d) => d.href);

export function Closing() {
  return (
    <section id="get" className={`section ${styles.get}`}>
      <div className="wrap">
        <div className={styles.card}>
          <Mark mood="resting" size={88} />
          <h2 className="display">Put your AI to work</h2>
          <p>
            {ready
              ? "Sign in to Claude Code or Codex once, or bring your own key."
              : "Open source, for Windows and Mac. Downloads will be available here."}
          </p>
          <ul className={styles.systems}>
            {downloads.map(({ icon, name, needs, href }) => {
              const inside = (
                <>
                  <Icon name={icon} size={30} />
                  <span>
                    <b>{href ? `Download for ${name}` : name}</b>
                    <small>{needs}</small>
                  </span>
                </>
              );
              return <li key={name}>{href ? <a href={href}>{inside}</a> : <div>{inside}</div>}</li>;
            })}
          </ul>
          {ready && <a className={styles.first} href="/guides/getting-started">How to open it the first time</a>}
        </div>
      </div>
    </section>
  );
}
