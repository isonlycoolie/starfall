"use client";
import { useEffect, useRef, useState, type CSSProperties } from "react";
import { Icon } from "@/components/Icon";
import { Mark } from "@/components/Mark";
import { useInView } from "@/stage/script";
import styles from "./hands-free.module.css";

/** Photos: Pexels. They show models, not customers, so the words speak of a situation and never of them. `at` is what a slice shows, `look` the middle of a narrow large one. */
const reasons = [
  {
    photo: "arms", at: 66, look: 50, title: "Without the use of your hands", says: "Write to Ines and say I’ll be there",
    text: "Write email, complete forms, manage your day. You speak, and starfall does the typing.",
    alt: "A man with two prosthetic arms has one of them adjusted by an engineer.",
  },
  {
    photo: "reach", at: 70, look: 70, title: "With limited reach", says: "Open last month’s report",
    text: "Stay in the position that suits you. starfall opens apps, finds files and moves the pointer.",
    alt: "Someone in a wheelchair works on a laptop at a café table.",
  },
  {
    photo: "ache", at: 44, look: 44, title: "With pain or tremor", says: "Make everything on screen bigger",
    text: "Small targets demand a steady hand. Say what you want, and starfall presses them.",
    alt: "The hands of an older person, colouring a drawing.",
  },
  {
    photo: "screen", at: 54, look: 54, title: "When software is hard to follow", says: "Where do I turn on dark mode?",
    text: "There are no menus to memorize. Ask in your own words, and see where each step happens.",
    alt: "An older woman leans in close to her laptop.",
  },
];

const STAY = 6000;

/** What a voice opens up for people who can’t use a mouse and keyboard. One photo is large at a time. */
export function HandsFree() {
  const view = useRef<HTMLDivElement>(null);
  const inView = useInView(view);
  const [open, setOpen] = useState(0);
  const [playing, play] = useState(true);
  const [held, hold] = useState(false);

  useEffect(() => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) play(false);
  }, []);

  useEffect(() => {
    if (!playing || !inView || held) return;
    const timer = setTimeout(() => setOpen((open + 1) % reasons.length), STAY);
    return () => clearTimeout(timer);
  }, [playing, inView, held, open]);

  return (
    <section id="hands-free" className="section">
      <div className="wrap">
        <div className="heading">
          <h2>Use your computer without touching it</h2>
          <p>One press begins the session, yours or an assistant’s. From there, your voice is enough.</p>
        </div>
        <div ref={view} className={styles.all} onPointerEnter={(e) => e.pointerType === "mouse" && hold(true)} onPointerLeave={() => hold(false)}>
          <div className={styles.photos}>
            {reasons.map(({ photo, at, look, title, says, alt }, i) => (
              <button
                key={photo}
                type="button"
                className={styles.photo}
                style={{ "--at": `${at}%`, "--look": `${look}%` } as CSSProperties}
                aria-label={title}
                aria-expanded={open === i}
                aria-controls={`reason-${photo}`}
                onClick={() => setOpen(i)}
              >
                <img src={`/hands-free/${photo}.webp`} alt={alt} width={1600} height={1067} loading="lazy" decoding="async" />
                <span><Mark mood="listening" size={22} />“{says}”</span>
              </button>
            ))}
          </div>
          <div className={styles.below}>
            <div className={styles.words}>
              {reasons.map(({ photo, title, text }, i) => (
                <div key={photo} id={`reason-${photo}`} data-open={open === i}>
                  <h3>{title}</h3>
                  <p>{text}</p>
                </div>
              ))}
            </div>
            <button type="button" className={styles.pause} onClick={() => play(!playing)} aria-label={playing ? "Pause the photos" : "Play the photos"}>
              <Icon name={playing ? "pause" : "play"} size={16} />
            </button>
          </div>
        </div>
      </div>
    </section>
  );
}
