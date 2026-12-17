export const site = {
  name: "starfall",
  line: "Your AI, at the controls.",
  description:
    "The open source alternative to OpenAI’s Skydive. starfall operates the apps on your PC or Mac by voice or text, with the Claude or ChatGPT plan you already have.",
  url: process.env.NEXT_PUBLIC_SITE_URL ?? "http://localhost:3130",
  repo: "https://github.com/isonlycoolie/starfall",
  /** Shown once the repository has one, such as "MIT". */
  licence: "Apache 2.0" as string | null,
};

export type Download = { icon: "windows" | "apple"; name: string; needs: string; href: string | null };

/** Where each file is. While an address is missing, its button leads to #get, which says so. */
export const downloads: Download[] = [
  { icon: "windows", name: "Windows", needs: "Version 11", href: null },
  { icon: "apple", name: "Mac", needs: "macOS 13 or later, Apple silicon", href: null },
];

export type Link = { label: string; href: string };

export const nav: Link[] = [
  { label: "How it works", href: "/#how" },
  { label: "Open source", href: "/#open-source" },
  { label: "Examples", href: "/#use" },
  { label: "Control", href: "/#control" },
  { label: "Questions", href: "/#questions" },
];

export const footer: { title: string; links: Link[] }[] = [
  {
    title: "Product",
    links: [
      { label: "How it works", href: "/#how" },
      { label: "Hands-free use", href: "/#hands-free" },
      { label: "The companion", href: "/#companion" },
      { label: "Control", href: "/#control" },
      { label: "Download", href: "/#get" },
    ],
  },
  {
    title: "Open source",
    links: [
      { label: "Compared with Skydive", href: "/#open-source" },
      { label: "Source code", href: site.repo },
      { label: "Build from source", href: `${site.repo}#build` },
      { label: "Releases", href: `${site.repo}/releases` },
      { label: "Report an issue", href: `${site.repo}/issues` },
    ],
  },
  {
    title: "Examples",
    links: [
      { label: "Email", href: "/#use-mail" },
      { label: "Budgets in Excel", href: "/#use-excel" },
      { label: "Documents in Word", href: "/#use-word" },
      { label: "Hotel search", href: "/#use-web" },
      { label: "Windows settings", href: "/#use-settings" },
      { label: "File organization", href: "/#use-files" },
    ],
  },
  {
    title: "Guides",
    links: [
      { label: "Getting started", href: "/guides/getting-started" },
      { label: "Claude", href: "/guides/claude" },
      { label: "ChatGPT", href: "/guides/chatgpt" },
      { label: "Google Gemini", href: "/guides/gemini" },
      { label: "OpenRouter", href: "/guides/openrouter" },
      { label: "Ollama", href: "/guides/ollama" },
      { label: "LM Studio", href: "/guides/lm-studio" },
    ],
  },
  {
    title: "Support",
    links: [
      { label: "Questions", href: "/#questions" },
      { label: "Voice", href: "/guides/voice" },
      { label: "Shortcuts", href: "/guides/shortcuts" },
      { label: "Where your data goes", href: "/#leaves" },
      { label: "Security", href: "/security" },
      { label: "Contact", href: "/contact" },
    ],
  },
  {
    title: "Company",
    links: [
      { label: "About", href: "/about" },
      { label: "Privacy policy", href: "/privacy" },
      { label: "Terms of use", href: "/terms" },
    ],
  },
];

/** Pages the footer names that are still to be written. They answer plainly instead of with an error. */
export const planned = footer
  .flatMap((column) => column.links)
  .filter((link) => link.href.startsWith("/") && !link.href.includes("#"));
