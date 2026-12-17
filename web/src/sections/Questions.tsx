import { questions } from "@/content/copy";
import styles from "./questions.module.css";

export function Questions() {
  return (
    <section id="questions" className="section" aria-labelledby="questions-title">
      <div className={`wrap ${styles.questions}`}>
        <h2 id="questions-title" className="display">Common questions</h2>
        <div>
          {questions.map(({ q, a }, i) => (
            <details key={q} open={i === 0}>
              <summary>{q}</summary>
              <p>{a}</p>
            </details>
          ))}
        </div>
      </div>
    </section>
  );
}
