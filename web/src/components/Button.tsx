import type { ReactNode } from "react";
import { downloads } from "@/content/site";
import { Icon } from "./Icon";
import styles from "./button.module.css";

export function Button({ href, quiet, small, children }: { href: string; quiet?: boolean; small?: boolean; children: ReactNode }) {
  return (
    <a className={styles.button} data-quiet={quiet} data-small={small} href={href}>
      {children}
    </a>
  );
}

/** One button for each system. */
export function Downloads() {
  return (
    <div className={styles.both}>
      {downloads.map(({ icon, name, href }) => (
        <Button key={name} href={href ?? "#get"}>
          <Icon name={icon} size={20} />
          Download for {name}
        </Button>
      ))}
    </div>
  );
}
