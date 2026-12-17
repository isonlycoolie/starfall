import type { Metadata } from "next";
import { Button } from "@/components/Button";
import { Footer } from "@/components/Footer";
import { Header } from "@/components/Header";
import { planned, site } from "@/content/site";
import styles from "./planned.module.css";

type Props = { params: Promise<{ path: string[] }> };

export const dynamicParams = false;
export const generateStaticParams = () => planned.map((link) => ({ path: link.href.slice(1).split("/") }));

const find = async ({ params }: Props) => {
  const href = `/${(await params).path.join("/")}`;
  return planned.find((link) => link.href === href)!;
};

export async function generateMetadata(props: Props): Promise<Metadata> {
  return { title: `${(await find(props)).label} | ${site.name}`, robots: { index: false } };
}

/** Holds the place of a page that is still to be written. */
export default async function Planned(props: Props) {
  const { label } = await find(props);
  return (
    <>
      <Header />
      <main id="main" className={styles.planned}>
        <h1 className="display">{label}</h1>
        <p className="lead">This page is in preparation.</p>
        <Button href="/">Back to starfall</Button>
      </main>
      <Footer />
    </>
  );
}
