import { nav, site } from "@/content/site";
import { Button } from "./Button";
import { Icon } from "./Icon";
import { Mark } from "./Mark";
import { MenuCloser } from "./MenuCloser";
import styles from "./header.module.css";

export function Header() {
  return (
    <header className={styles.header}>
      <div className={styles.inner}>
        <a className={styles.logo} href="/" aria-label={`${site.name}, home`}>
          <Mark size={26} />
          {site.name}
        </a>
        <nav className={styles.wide} aria-label="Main">
          {nav.map((link) => (
            <a key={link.href} href={link.href}>{link.label}</a>
          ))}
        </nav>
        <div className={styles.end}>
          <a className={styles.code} href={site.repo} aria-label="Source code on GitHub">
            <Icon name="github" size={22} />
          </a>
          <Button href="/#get" small>Download</Button>
          <button type="button" className={styles.more} popoverTarget="menu" aria-label="Menu">
            <Icon name="menu" size={22} />
          </button>
          <nav id="menu" className={styles.menu} popover="auto" aria-label="Menu">
            {nav.map((link) => (
              <a key={link.href} href={link.href} data-close>{link.label}</a>
            ))}
            <a href={site.repo}>GitHub</a>
          </nav>
        </div>
      </div>
      <MenuCloser />
    </header>
  );
}
