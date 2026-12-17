import { Button } from "@/components/Button";
import { Icon } from "@/components/Icon";
import { Mark } from "@/components/Mark";
import { compared } from "@/content/copy";
import { site } from "@/content/site";
import { GitHub } from "@/windows/GitHub";
import styles from "./open-source.module.css";

const lines = (parts: string[]) => parts.map((part) => <span key={part}>{part} </span>);

export function OpenSource() {
  return (
    <section id="open-source" className={styles.open}>
      <img className={styles.sky} src="/sky/dusk.webp" alt="" width={1024} height={683} loading="lazy" decoding="async" />
      <div className={styles.inside}>
        <div className={styles.top}>
          <div className={styles.words}>
            <h2 className="display">The open source alternative to Skydive</h2>
            <p>OpenAI’s Skydive works with OpenAI’s models, on a Mac. starfall works with yours, on Windows and Mac.</p>
            <div className={styles.links}>
              <Button href={site.repo} quiet>
                <Icon name="github" size={20} />
                View on GitHub
              </Button>
              <Button href={`${site.repo}/blob/dev/CONTRIBUTING.md`}>Contribute</Button>
            </div>
            {site.licence && <small>{site.licence} license</small>}
          </div>
          <GitHub />
        </div>
        <div className={styles.compared}>
          <table>
            <caption className="sr">starfall compared with OpenAI’s Skydive</caption>
            <thead>
              <tr>
                <td />
                <th scope="col"><span><Mark size={26} />starfall</span></th>
                <th scope="col"><span><img src="/services/skydive.webp" alt="" width="26" height="26" />Skydive</span></th>
              </tr>
            </thead>
            <tbody>
              {compared.map(({ what, ours, theirs }) => (
                <tr key={what}>
                  <th scope="row">{what}</th>
                  <td>{lines(ours)}</td>
                  <td>{lines(theirs)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
}
