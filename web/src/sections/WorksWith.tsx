import { services } from "@/content/copy";
import styles from "./works-with.module.css";

export function WorksWith() {
  return (
    <section className={styles.works} aria-labelledby="works">
      <h2 id="works">Runs on the model you choose</h2>
      <ul>
        {services.map((s) => (
          <li key={s.name}>
            <img src={`/services/${s.file}.svg`} alt="" width="26" height="26" data-plain={s.plain} loading="lazy" />
            {s.name}
          </li>
        ))}
      </ul>
    </section>
  );
}
