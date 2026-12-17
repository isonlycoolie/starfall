import type { Metadata, Viewport } from "next";
import { Carlito, Google_Sans } from "next/font/google";
import localFont from "next/font/local";
import { Glide } from "@/components/Glide";
import { site } from "@/content/site";
import "./globals.css";

// The same three files the app ships with.
const inter = localFont({
  src: [
    { path: "../fonts/Inter-Regular.ttf", weight: "400" },
    { path: "../fonts/Inter-Medium.ttf", weight: "500" },
    { path: "../fonts/Inter-SemiBold.ttf", weight: "600" },
  ],
  variable: "--font-inter",
  display: "swap",
});

// Stands in for Calibri in the Excel and Word scenes: the same widths, free to ship.
const carlito = Carlito({ weight: ["400", "700"], subsets: ["latin"], variable: "--font-sheet", preload: false });

// What Gmail is written in.
const google = Google_Sans({ subsets: ["latin"], variable: "--font-google", preload: false });

export const metadata: Metadata = {
  metadataBase: new URL(site.url),
  title: `${site.name}: ${site.line}`,
  description: site.description,
  alternates: { canonical: "/" },
  twitter: { card: "summary_large_image" },
  openGraph: { title: `${site.name}: ${site.line}`, description: site.description, type: "website", siteName: site.name, url: "/" },
};

export const viewport: Viewport = { themeColor: "#ffffff" };

export default function Layout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" className={`${inter.variable} ${carlito.variable} ${google.variable}`}>
      <body>
        <a className="skip" href="#main">
          Skip to the page
        </a>
        {children}
        <Glide />
      </body>
    </html>
  );
}
