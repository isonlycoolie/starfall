"use client";
import { startTransition, useCallback, useEffect, useState } from "react";
import { AcrossScene } from "@/scenes/AcrossScene";
import { ExcelScene } from "@/scenes/ExcelScene";
import { FilesScene } from "@/scenes/FilesScene";
import { HotelScene } from "@/scenes/HotelScene";
import { MailScene } from "@/scenes/MailScene";
import { SettingsScene } from "@/scenes/SettingsScene";
import { WordScene } from "@/scenes/WordScene";
import styles from "./uses.module.css";

const uses = [
  { id: "use-mail", title: "Reply to an email", text: "Say it in a sentence. It drafts, and asks before sending.", Scene: MailScene },
  { id: "use-excel", title: "Build a budget", text: "It enters the figures, writes the formulas and adds them up.", Scene: ExcelScene },
  { id: "use-across", title: "Work across apps", text: "It reads the invoice in Gmail and fills in your spreadsheet.", Scene: AcrossScene },
  { id: "use-word", title: "Draft a document", text: "A Word document with proper headings, ready for you to edit.", Scene: WordScene },
  { id: "use-web", title: "Compare hotels", text: "It compares the results and recommends one, with the price.", Scene: HotelScene },
  { id: "use-settings", title: "Change a setting", text: "Ask for the result. It finds the right page in Windows.", Scene: SettingsScene },
  { id: "use-files", title: "Organize a folder", text: "Describe the order you want. It asks before deleting.", Scene: FilesScene },
];

/** A scene on the pile. The newest fades in over the one before it, which leaves once it is covered. */
type Layer = { use: number; at: number };

export function Uses() {
  const [chosen, setChosen] = useState(0);
  const [layers, setLayers] = useState<Layer[]>([{ use: 0, at: 0 }]);

  const choose = useCallback((use: number) => {
    setChosen(use);
    // The list answers at once. The screen, which is more work to build, follows without holding it up.
    startTransition(() =>
      setLayers((pile) => {
        const top = pile[pile.length - 1];
        return top.use === use ? pile : [...pile.slice(-2), { use, at: top.at + 1 }];
      }),
    );
  }, []);
  const covered = (by: number) => setLayers((pile) => pile.filter((l) => l.at >= by));

  // The footer leads to each of these by name.
  useEffect(() => {
    const follow = () => {
      const i = uses.findIndex((u) => `#${u.id}` === location.hash);
      if (i >= 0) choose(i);
    };
    follow();
    addEventListener("hashchange", follow);
    return () => removeEventListener("hashchange", follow);
  }, [choose]);

  return (
    <section id="use" className={`section ${styles.uses}`}>
      {uses.map((u) => <span key={u.id} id={u.id} className={styles.place} />)}
      <div className="wrap">
        <div className="heading">
          <h2>Everyday work, from a single request</h2>
          <p>Seven tasks in the software you already use.</p>
        </div>
      </div>
      <div className={styles.both}>
        <div className={styles.list} role="group" aria-label="Examples">
          {uses.map((u, i) => (
            // One is always open. Finding a word on the page can open one too, so the list listens for that.
            <details key={u.id} name="use" open={i === chosen} onToggle={(e) => e.currentTarget.open && i !== chosen && choose(i)}>
              <summary
                aria-disabled={i === chosen}
                onClick={(e) => {
                  e.preventDefault();
                  choose(i);
                }}
              >
                {u.title}
              </summary>
              <div className={styles.more}><p>{u.text}</p></div>
            </details>
          ))}
        </div>
        <div className={styles.panel}>
          <div className={styles.pile}>
            {layers.map(({ use, at }, i) => {
              const { Scene } = uses[use];
              return (
                <div
                  key={at}
                  className={styles.layer}
                  data-fresh={at > 0}
                  inert={i < layers.length - 1}
                  onAnimationEnd={(e) => e.target === e.currentTarget && covered(at)}
                >
                  <Scene />
                </div>
              );
            })}
          </div>
          <p className={`quiet ${styles.note}`}>Simulated examples. People, sites and figures are fictional.</p>
        </div>
      </div>
    </section>
  );
}
