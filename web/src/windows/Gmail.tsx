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

/** Gmail in Chrome, as Google shows it in late 2026. */
export function Gmail({ address, page, letter, answer, compose, toast, pressed }: GmailState) {
  const loaded = page !== "new";
  const open = letters[letter];
  return (
    <Chrome
      at={GMAIL}
      title={!loaded ? "New tab" : page === "letter" ? `${open.subject} - ada@example.com` : "Inbox (4) - ada@example.com - Gmail"}
      icon={loaded ? <img src="/apps/gmail.svg" alt="" width="16" height="13" /> : undefined}
      address={loaded ? `mail.google.com/mail/u/0/#inbox${page === "letter" ? "/FMfcgzQdzmWkSxVbL" : ""}` : address}
      typing={!loaded}
    >
      {!loaded && <NewTab />}
      {loaded && (
        <div className={styles.gmail} style={{ width: 1280, height: HEIGHT, scale: K }}>
          <div className={styles.rail}>
            <Symbol name="menu" size={22} />
            <span data-on><i><Symbol name="mail_fill" /></i>Mail</span>
            <span><i><Symbol name="chat_bubble" /></i>Chat</span>
            <span><i><Symbol name="videocam" /></i>Meet</span>
          </div>

          <div className={styles.logo}><img src="/apps/gmail.svg" alt="" width="31" height="25" />Gmail</div>
          <div className={styles.search}><Symbol name="search" size={22} /><span>Search mail</span><Symbol name="tune" size={22} /></div>
          <div className={styles.corner}>
            <Symbol name="help" size={22} /><Symbol name="settings" size={22} /><Spark /><Symbol name="apps" size={22} /><Person size={32} />
          </div>

          <div className={styles.side}>
            <div className={styles.compose} data-on={pressed === "compose"}><Symbol name="edit" size={22} />Compose</div>
            {folders.map(([icon, name, count], i) => (
              <div key={name} className={styles.folder} data-on={i === 0}><Symbol name={icon} />{name}<em>{count}</em></div>
            ))}
            <h5>Labels<Symbol name="add" /></h5>
            {labels.map(([name, colour]) => (
              <div key={name} className={styles.folder}><i style={{ color: colour }}><Symbol name="label_fill" /></i>{name}</div>
            ))}
          </div>

          <div className={styles.card}>
            {page === "inbox" ? <Inbox /> : <Reading letter={letter} answer={answer} pressed={pressed} />}
          </div>
          <Panel />
          {compose && <Composer {...compose} sending={pressed === "send"} />}
          {toast && (
            <div className={styles.toast}>
              {toast}
              {toast === "Message sent" && <><b>Undo</b><b>View message</b></>}
              <Symbol name="close" size={18} />
            </div>
          )}
        </div>
      )}
    </Chrome>
  );
}

function Inbox() {
  return (
    <>
      <div className={styles.tools}>
        <span className={styles.check}><Symbol name="check_box_outline_blank" /><Symbol name="arrow_drop_down" size={18} /></span>
        <Symbol name="refresh" /><Symbol name="more_vert" />
        <span className={styles.count}>1–50 of 1,204</span><Symbol name="chevron_left" /><Symbol name="chevron_right" />
      </div>
      <div className={styles.kinds}>
        <span data-on><Symbol name="inbox_fill" />Primary</span>
        <span><Symbol name="sell" />Promotions<small>2 new</small></span>
        <span><Symbol name="group" />Social</span>
      </div>
      {letters.map((l) => (
        <div key={l.subject} className={styles.row} data-new={l.unread}>
          <Symbol name="check_box_outline_blank" />
          <i data-on={l.starred}><Symbol name={l.starred ? "star_fill" : "star"} /></i>
          <span className={styles.from}>{l.from}</span>
          <span className={styles.about}><b>{l.subject}</b> - {l.text}</span>
          <span className={styles.time}>{l.time}</span>
        </div>
      ))}
    </>
  );
}

function Reading({ letter, answer, pressed }: { letter: number; answer: string | null; pressed: string }) {
  const l = letters[letter];
  return (
    <>
      <div className={styles.tools}>
        <span className={styles.back}><Symbol name="arrow_back" /></span>
        <span className={styles.group}><Symbol name="archive" /><Symbol name="report" /><Symbol name="delete" /></span>
        <span className={styles.group}><Symbol name="mark_email_unread" /><Symbol name="schedule" /><Symbol name="add_task" /></span>
        <Symbol name="drive_file_move" /><Symbol name="label" /><Symbol name="more_vert" />
        <span className={styles.count}>{letter + 1} of 1,204</span><Symbol name="chevron_left" /><Symbol name="chevron_right" />
      </div>
      <h4>{l.subject}<small>Inbox ×</small><span><Symbol name="print" /><Symbol name="open_in_new" /></span></h4>
      <div className={styles.sender}>
        <i style={{ background: l.colour }}>{l.from[0]}</i>
        <span><b>{l.from}</b> <small>&lt;{l.address}&gt;</small><br /><small>to me <Symbol name="arrow_drop_down" size={16} /></small></span>
        <small>{l.time}</small>
        <Symbol name="star" /><Symbol name="mood" /><Symbol name="reply" /><Symbol name="more_vert" />
      </div>
      <p className={styles.body}>{l.body}</p>
      {answer === null ? (
        <div className={styles.answers}>
          <span data-on={pressed === "reply"}><Symbol name="reply" />Reply</span>
          <span><Symbol name="forward" />Forward</span>
          <i><Symbol name="mood" /></i>
        </div>
      ) : (
        <div className={styles.answer}>
          <Person size={40} />
          <div>
            <p className={styles.towards}><Symbol name="reply" /><Symbol name="arrow_drop_down" size={18} /><span>{l.from} ({l.address})</span><Symbol name="picture_in_picture" /></p>
            <p className={styles.writing}>{answer}<u /></p>
            <Sending on={pressed === "send"} />
          </div>
        </div>
      )}
    </>
  );
}

