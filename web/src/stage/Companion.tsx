"use client";
import { useLayoutEffect, useRef, useState } from "react";
import { Icon } from "@/components/Icon";
import { Mark } from "@/components/Mark";
import type { Desk } from "./desk";
import styles from "./companion.module.css";

type Shown = Pick<Desk, "mood" | "heard" | "step" | "clock" | "said" | "asks" | "reply"> & { dark?: boolean; still?: boolean };

/** starfall on the screen, with the sizes of ui/companion.slint. */
export function Companion({ mood, heard, step, clock, said, asks, reply, dark, still }: Shown) {
  const inside = useRef<HTMLDivElement>(null);
  const [size, setSize] = useState<{ width: number; height: number }>();
  const busy = step !== "";
  const tells = heard || step || (mood === "listening" ? "Listening" : "");

  useLayoutEffect(() => {
    if (inside.current) setSize({ width: inside.current.offsetWidth, height: inside.current.offsetHeight });
  }, [tells, clock, said, reply]);

  return (
    <div
      className={styles.card}
      data-open={said !== ""}
      data-tells={tells !== ""}
      data-asks={asks}
      data-dark={dark}
      style={still ? undefined : size && { width: size.width + 2, height: size.height + 2 }}
    >
      <div ref={inside} className={styles.inside}>
        {said && <p className={styles.said}>{said}</p>}
        <div className={styles.row}>
          <Mark mood={mood} size={28} />
          {said ? (
            <>
              <span className={reply ? styles.words : styles.hint}>{reply || (asks ? "Answer" : "Tell it more")}</span>
              <Icon name="expand" />
              <Icon name="mic" />
              <Icon name={busy ? "stop" : "close"} size={16} />
            </>
          ) : (
            tells && (
              <>
                <span className={heard ? styles.heard : styles.words}>{tells}</span>
                {busy && <span className={styles.clock}>{clock ?? 0} s</span>}
                {busy && <Icon name="stop" size={15} />}
              </>
            )
          )}
        </div>
      </div>
    </div>
  );
}
