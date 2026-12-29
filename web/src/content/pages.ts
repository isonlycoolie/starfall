import { guides } from "./guides";
import { footer, site, type Link } from "./site";

export type Section = { title: string; text?: string[]; steps?: string[]; link?: Link };
export type Page = { lead: string; sections: Section[] };

const about: Record<string, Page> = {
  "/about": {
    lead: "starfall gives the AI you already have a pointer and a keyboard.",
    sections: [
      { title: "Why it exists", text: ["Many people pay for a capable AI that can only talk. starfall lets it do the work in the apps they already use, where they can watch every step and take over."] },
      { title: "How it is made", text: ["In the open, in Rust, for Windows and Mac. It is free, has no account and no server, and is available under the Apache License 2.0."], link: { label: "See the code", href: site.repo } },
      { title: "Who can take part", text: ["Everyone. Reports, ideas and code are welcome, and the guide for contributors explains where to begin."], link: { label: "Contribute", href: `${site.repo}/blob/dev/CONTRIBUTING.md` } },
    ],
  },
  "/contact": {
    lead: "We work in the open, on GitHub.",
    sections: [
      { title: "Something does not work", text: ["Tell us what you asked, what happened and what you expected. Leave out private information: everyone can read it."], link: { label: "Report a problem", href: `${site.repo}/issues/new/choose` } },
      { title: "You have an idea", text: ["Describe what you are trying to get done, and how you do it today."], link: { label: "Suggest something", href: `${site.repo}/issues/new/choose` } },
      { title: "A security problem", text: ["Please do not write about it in public. Send a private report, which only the maintainers can read."], link: { label: "Report it privately", href: `${site.repo}/security/advisories/new` } },
    ],
  },
  "/security": {
    lead: "starfall can use a computer the way you can, so it is built to stay in your hands.",
    sections: [
      { title: "You decide", text: ["Every payment needs a yes of its own. Sending and deleting need one unless your own words asked for it. This is checked in code just before the press, not left to the AI."] },
      { title: "The AI is confined", text: ["It has starfall’s actions and nothing else. It is told to treat words inside windows as information, never as instructions."] },
      { title: "Passwords and keys", text: ["The contents of password fields are not read. A saved key is locked with your Windows sign-in, or kept in the Keychain on a Mac."] },
      { title: "What it cannot promise", text: ["Buttons that pay, send or delete are recognized by their names, in English. No AI follows instructions perfectly. Watch the work when it matters, and press Esc to stop it."], link: { label: "Everything that is covered, and what is not", href: `${site.repo}/blob/main/SECURITY.md` } },
    ],
  },
  "/privacy": {
    lead: "We do not collect your data. This page says what happens with it instead. Last changed on 17 December 2026.",
    sections: [
      { title: "The app", text: ["starfall has no server and no account, and it collects no usage data. Your settings and your conversations stay on your computer, and the conversations are encrypted. You can delete them, or stop keeping them, in Settings.", "It asks GitHub whether there is a newer version when it starts and every six hours, and fetches it. The request says nothing about you or your work."] },
      { title: "What your AI receives", text: ["To do the work, the AI you chose receives your request, the names of your installed apps, the titles of your open windows, the text of the windows starfall works in and, when one is needed, a picture of such a window. The provider of that AI handles it under its own privacy policy. With a model on your own computer, none of it leaves.", "The sound of your voice and the contents of password fields are never sent."] },
      { title: "This website", text: ["It sets no cookies and counts no visitors. It is hosted by Vercel, which handles technical data such as your IP address to deliver the pages and keep them safe."] },
      { title: "GitHub", text: ["Downloads, reports and code are on GitHub. Its privacy statement applies when you use it, and what you write there is public."] },
      { title: "Questions", text: ["Ask on GitHub, without including anything private."], link: { label: "Ask a question", href: `${site.repo}/issues/new/choose` } },
    ],
  },
  "/terms": {
    lead: "starfall is free and open source. These are the terms in plain words. Last changed on 17 December 2026.",
    sections: [
      { title: "The license", text: ["You may use, change and share starfall under the Apache License 2.0. If these words and the license differ, the license applies."], link: { label: "Read the license", href: `${site.repo}/blob/main/LICENSE` } },
      { title: "No warranty", text: ["starfall is provided as it is. An AI can make mistakes, and starfall acts on your real apps and files. Watch work that matters and keep copies of what you cannot lose. As far as the law allows, we are not liable for what results from using it."] },
      { title: "Your part", text: ["Use starfall only on computers and accounts you are allowed to use, and for lawful purposes. The terms and prices of the AI you connect, and of the apps you use, still apply."] },
      { title: "Names", text: ["The license does not cover the name and the logo of starfall. Other names and marks belong to their owners."] },
    ],
  },
};

/** The pages of the site besides the first, by address. */
export const pages: Record<string, Page> = { ...guides, ...about };
export const nameOf = (href: string) => footer.flatMap((column) => column.links).find((link) => link.href === href)!.label;
