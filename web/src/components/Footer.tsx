import { footer, site } from "@/content/site";
import { Icon } from "./Icon";
import { Mark } from "./Mark";
import styles from "./footer.module.css";

export function Footer() {
  return (
    <footer className={styles.footer}>
      <div className="wrap">
        <div className={styles.columns}>
          {footer.map((column) => (
            <nav key={column.title} aria-labelledby={`footer-${column.title}`}>
              <h2 id={`footer-${column.title}`}>{column.title}</h2>
              <ul>
                {column.links.map((link) => (
                  <li key={link.label}>
                    <a href={link.href}>{link.label}</a>
                  </li>
                ))}
              </ul>
            </nav>
          ))}
        </div>
        <div className={styles.end}>
          <span className={styles.name}>
            <Mark size={22} />
            {site.name} © 2026
          </span>
          <p>
            starfall is an independent open source project. It is not made or endorsed by OpenAI, Anthropic, Microsoft, Apple, Google, Booking.com or any other company named here. Skydive and ChatGPT are products of OpenAI. All names and marks belong to their owners. People, sites and figures in the examples are fictional.
          </p>
          <a className={styles.code} href={site.repo}>
            <Icon name="github" size={20} />
            GitHub
          </a>
        </div>
      </div>
    </footer>
  );
}
