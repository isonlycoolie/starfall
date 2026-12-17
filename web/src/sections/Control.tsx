import { Ask, Mouse, Stays, Straight } from "@/art/Control";
import { control } from "@/content/copy";
import styles from "./control.module.css";

const art = [Ask, Mouse, Straight, Stays];

export function Control() {
  return (
    <section id="control" className="section">
      <div className="wrap">
        <div className="heading">
          <h2>Capable, and under your control</h2>
          <p>Access to your computer requires trust. These are the rules it follows.</p>
        </div>
        <ul className={styles.control}>
          {control.map((c, i) => {
            const Art = art[i];
            return (
            <li key={c.id} id={c.id}>
              <div className={styles.art}><Art /></div>
              <h3>{c.title}</h3>
              <p>{c.text}</p>
            </li>
            );
          })}
        </ul>
      </div>
    </section>
  );
}
