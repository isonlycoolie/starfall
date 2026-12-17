import { Apps } from "./how/Apps";
import { Asks } from "./how/Asks";
import { Reads } from "./how/Reads";
import { Says } from "./how/Says";
import styles from "./how.module.css";

const steps = [
  { tone: "sun", Show: Says, title: "Speak or type", text: "One shortcut opens starfall over any app. Speak naturally, or type when the room calls for quiet." },
  { tone: "sky", Show: Reads, title: "It reads controls, not pixels", text: "Your system knows every control by name and state. The model receives exact text, not a guess from an image." },
  { tone: "coral", Show: Apps, title: "It works in the apps you have", text: "No plugins and no integrations. It moves your real pointer, and a trail of light marks every step." },
  { tone: "orchid", Show: Asks, title: "You approve what matters", text: "It asks before it sends, pays or deletes anything. Move the mouse and it waits. Press Esc and it stops." },
];

export function How() {
  return (
    <section id="how" className="section">
      <div className="wrap">
        <div className="heading">
          <h2>From a capable model to finished work</h2>
          <p>AI models already understand your software. starfall gives them a pointer, a keyboard and clear limits.</p>
        </div>
        <div className={styles.grid}>
          {steps.map(({ tone, Show, title, text }) => (
            <article key={title} className={`${styles.card} rise`}>
              <div className={styles.show} data-tone={tone} aria-hidden>
                <Show />
              </div>
              <h3>{title}</h3>
              <p>{text}</p>
            </article>
          ))}
        </div>
      </div>
    </section>
  );
}
