import { Hands, Keys, Menus, Weeks } from "@/art/People";
import { people } from "@/content/copy";
import styles from "./people.module.css";

const art = [Hands, Keys, Menus, Weeks];

export function People() {
  return (
    <section id="people" className="section">
      <div className="wrap">
        <div className="heading">
          <h2>Where it makes the difference</h2>
        </div>
        <ul className={styles.people}>
          {people.map((p, i) => {
            const Art = art[i];
            return (
            <li key={p.title} className="rise">
              <Art />
              <h3>{p.title}</h3>
              <p>{p.text}</p>
            </li>
            );
          })}
        </ul>
      </div>
    </section>
  );
}
