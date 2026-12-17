import { Mark, type Mood } from "@/components/Mark";
import styles from "./moods.module.css";

const moods: { mood: Mood; name: string; text: string }[] = [
  { mood: "resting", name: "Resting", text: "Ready when needed" },
  { mood: "listening", name: "Listening", text: "Responds to your voice" },
  { mood: "thinking", name: "Thinking", text: "Plans the next step" },
  { mood: "working", name: "Working", text: "Reports each step" },
];

export function Moods() {
  return (
    <section id="companion" className="section">
      <div className="wrap">
        <div className="heading">
          <h2>Its status, at a glance</h2>
          <p>starfall stays on screen while it works, and its motion shows what it is doing. Place it anywhere, or click it to add instructions.</p>
        </div>
        <ul className={styles.moods}>
          {moods.map((m) => (
            <li key={m.mood} className="rise">
              <div><Mark mood={m.mood} size={112} /></div>
              <h3>{m.name}</h3>
              <p>{m.text}</p>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}
