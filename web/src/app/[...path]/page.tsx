import type { Metadata } from "next";
import { Footer } from "@/components/Footer";
import { Header } from "@/components/Header";
import { nameOf, pages } from "@/content/pages";
import { site } from "@/content/site";
import styles from "./page.module.css";

type Props = { params: Promise<{ path: string[] }> };

export const dynamicParams = false;
export const generateStaticParams = () => Object.keys(pages).map((href) => ({ path: href.slice(1).split("/") }));

const find = async ({ params }: Props) => {
  const href = `/${(await params).path.join("/")}`;
  return { href, name: nameOf(href), page: pages[href] };
};

export async function generateMetadata(props: Props): Promise<Metadata> {
  const { href, name, page } = await find(props);
  const title = `${name} | ${site.name}`;
  return { title, description: page.lead, alternates: { canonical: href }, openGraph: { title, description: page.lead, url: href } };
}

export default async function Text(props: Props) {
  const { name, page } = await find(props);
  return (
    <>
      <Header />
      <main id="main" className={styles.page}>
        <h1 className="display">{name}</h1>
        <p className={styles.lead}>{page.lead}</p>
        {page.sections.map(({ title, text, steps, link }) => (
          <section key={title}>
            <h2>{title}</h2>
            {text?.map((t) => <p key={t}>{t}</p>)}
            {steps && <ol>{steps.map((s) => <li key={s}>{s}</li>)}</ol>}
            {link && <a className={styles.link} href={link.href}>{link.label}</a>}
          </section>
        ))}
      </main>
      <Footer />
    </>
  );
}
