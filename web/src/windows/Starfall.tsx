import { Icon } from "@/components/Icon";
import { Mark, type Mood } from "@/components/Mark";
import styles from "./starfall.module.css";

const ideas = [
  { icon: "note", text: "Write a short story in Word" },
  { icon: "table", text: "Make a budget for a trip in Excel" },
  { icon: "web", text: "Find a hotel in Lisbon for January" },
] as const;

const PLACE = { x: 290, y: 100 };

/** Where its send button is. */
export const sendSpot = { x: PLACE.x + 643, y: PLACE.y + 490 };

/** starfall's own window, with the sizes of ui/app.slint. */
export function Starfall({ mood, words }: { mood: Mood; words: string }) {
  return (
    <div className={styles.window} style={{ left: PLACE.x, top: PLACE.y }}>
      <div className={styles.bar}>
        <Icon name="settings" />
        <Icon name="minimise" />
        <Icon name="close" />
      </div>
      <div className={styles.welcome}>
        <Mark mood={mood} size={56} />
        <b>What should we do?</b>
      </div>
      <ul className={styles.ideas}>
        {ideas.map((idea) => (
          <li key={idea.text}><Icon name={idea.icon} />{idea.text}</li>
        ))}
      </ul>
      <Composer mood={mood} words={words} />
    </div>
  );
}

/** The field to write or speak in. */
export function Composer({ mood, words, typing = false, sent = false }: { mood: Mood; words: string; typing?: boolean; sent?: boolean }) {
  return (
    <div className={styles.composer}>
      <p data-empty={!words}>
        {words ? words.split(/(?<= )/).map((word, i) => <span key={i} className={styles.word}>{word}</span>) : mood === "listening" ? "Listening" : "Do anything"}
        {typing && <u />}
      </p>
      <div>
        <span className={styles.model}>Sonnet <em>Quick</em> <Icon name="down" size={14} /></span>
        <i data-on={mood === "listening"}><Icon name="mic" /></i>
        <i className={styles.send} data-ready={words !== ""} data-sent={sent}><Icon name="send" /></i>
      </div>
    </div>
  );
}
