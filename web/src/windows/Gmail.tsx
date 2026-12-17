import { letters } from "@/content/letters";
import { Chrome, CHROME_TOP, NewTab } from "./Chrome";
import { Person } from "./Person";
import { Symbol, type SymbolName } from "./Symbol";
import styles from "./gmail.module.css";

export type Compose = { to: string; chosen: boolean; subject: string; body: string; at: "to" | "subject" | "body" };

export type GmailState = {
  address: string;
  page: "new" | "inbox" | "letter";
  letter: number;
  /** The answer being written under a letter. */
  answer: string | null;
  compose: Compose | null;
  toast: string;
  pressed: "" | "compose" | "reply" | "send";
};

export const mail: GmailState = { address: "", page: "new", letter: 0, answer: null, compose: null, toast: "", pressed: "" };

export const GMAIL = { x: 90, y: 18, width: 1100, height: 630 };
/** Gmail is laid out for a window 1280 wide, and shown a little smaller. */
const K = GMAIL.width / 1280;
const HEIGHT = (GMAIL.height - CHROME_TOP) / K;
const at = (x: number, y: number) => ({ x: GMAIL.x + x * K, y: GMAIL.y + CHROME_TOP + y * K });

const lines = (letter: number) => Math.max(letters[letter].body?.split("\n").length ?? 1, 4);

export const gmailSpots = {
  address: { x: GMAIL.x + 420, y: GMAIL.y + 66 },
  letter: (i: number) => at(700, 194 + i * 40),
  compose: at(190, 104),
  /** Reply stands under the letter, so it depends on how long that is. */
  reply: (letter: number) => at(474, 236 + lines(letter) * 20 + 48),
  answer: at(860, HEIGHT - 110),
  sendAnswer: at(414, HEIGHT - 52),
  to: at(900, HEIGHT - 424),
  subject: at(900, HEIGHT - 386),
  body: at(1010, HEIGHT - 150),
  send: at(744, HEIGHT - 26),
};

const folders: [SymbolName, string, string?][] = [
  ["inbox_fill", "Inbox", "4"],
  ["star", "Starred"],
  ["schedule", "Snoozed"],
  ["send", "Sent"],
  ["draft", "Drafts", "1"],
  ["sell", "Purchases", "2"],
  ["keyboard_arrow_down", "More"],
];
const labels = [["Family", "#a4c2f4"], ["Home", "#9a7fb5"], ["Travel", "#f6c5a0"], ["Receipts", "#e07a8b"]];

