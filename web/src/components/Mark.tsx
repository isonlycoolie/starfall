import styles from "./mark.module.css";

export type Mood = "still" | "resting" | "listening" | "thinking" | "working";

/** The mark, moving as ui/logo.slint moves it: an open ring with a star in its gap. */
export function Mark({ mood = "still", size = 24 }: { mood?: Mood; size?: number }) {
  return (
    <svg className={styles.mark} data-mood={mood} width={size} height={size} viewBox="0 0 100 100" aria-hidden>
      <g className={styles.swell}>
        <g className={styles.turn}>
          <path className={styles.ring} d="M87.22 45.43A37.5 37.5 0 1 1 54.57 12.78" />
          <g className={styles.star}>
            <path transform="translate(54.5 1.5) scale(1.833)" d="M12 .6C13.9 7.6 16.4 10.1 23.4 12 16.4 13.9 13.9 16.4 12 23.4 10.1 16.4 7.6 13.9.6 12 7.6 10.1 10.1 7.6 12 .6Z" />
          </g>
        </g>
      </g>
    </svg>
  );
}
