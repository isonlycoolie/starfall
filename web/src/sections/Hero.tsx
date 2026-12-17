import { Downloads } from "@/components/Button";
import { Mark } from "@/components/Mark";
import { InboxScene } from "@/scenes/InboxScene";
import styles from "./hero.module.css";

export function Hero() {
  return (
    <section className={styles.hero}>
      <div className={`wrap ${styles.words}`}>
        <Mark mood="resting" size={104} />
        <h1>Your AI, <span>at the controls.</span></h1>
        <p className="lead">
          The open source alternative to OpenAI’s Skydive. starfall operates your apps by voice, with the Claude or ChatGPT plan you already have.
        </p>
        <Downloads />
        <p className="quiet">For Windows 11, and macOS 13 or later on Apple silicon</p>
      </div>
      <div className={styles.stage}>
        <InboxScene />
        <p className="quiet">Simulated example. The people are fictional.</p>
      </div>
    </section>
  );
}
