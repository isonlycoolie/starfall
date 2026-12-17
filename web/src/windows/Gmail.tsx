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

const Sending = ({ on }: { on: boolean }) => (
  <div className={styles.sending}>
    <span data-on={on}>Send<i><Symbol name="arrow_drop_down" size={18} /></i></span>
    <Symbol name="format_color_text" /><Symbol name="ink_pen" /><Symbol name="attach_file" /><Symbol name="link" /><Symbol name="mood" /><Symbol name="add_to_drive" /><Symbol name="image" /><Symbol name="lock_clock" /><Symbol name="more_vert" />
    <em><Symbol name="delete" /></em>
  </div>
);

function Composer({ to, chosen, subject, body, at, sending }: Compose & { sending: boolean }) {
  return (
    <div className={styles.composer}>
      <div className={styles.bar}>{subject || "New Message"}<Symbol name="minimize" size={18} /><Symbol name="open_in_full" size={16} /><Symbol name="close" size={18} /></div>
      <div className={styles.line}>
        {(to || at === "to") && <small>To</small>}
        {chosen ? <span className={styles.chip}><i>J</i>Jonas Weber</span> : to}
        {at === "to" && <><u /><span className={styles.copies}>Cc Bcc</span></>}
      </div>
      <div className={styles.line}>{subject || (at === "to" && <em>Subject</em>)}{at === "subject" && <u />}</div>
      <p>{body}{at === "body" && <u />}</p>
      <Sending on={sending} />
    </div>
  );
}

const Spark = () => (
  <svg width="22" height="22" viewBox="0 0 24 24">
    <defs><linearGradient id="gmail-spark" x1="0" y1="1" x2="1" y2="0"><stop stopColor="#217bfe" /><stop offset="1" stopColor="#a7c5ff" /></linearGradient></defs>
    <path d="M12 1c.700 6.200 4.800 10.300 11 11-6.200.700-10.300 4.800-11 11-.700-6.200-4.800-10.300-11-11 6.200-.700 10.300-4.800 11-11Z" fill="url(#gmail-spark)" />
  </svg>
);

/** Calendar, Keep, Tasks and Contacts, down the right side. */
const Panel = () => (
  <div className={styles.panel}>
    <svg viewBox="0 0 20 20"><rect x="1" y="1" width="18" height="18" rx="2.500" fill="#4285f4" /><path d="M4.500 4.500h11v11h-11z" fill="#fff" /><path d="M15.500 15.500H19V17a2 2 0 0 1-2 2h-1.500z" fill="#ea4335" /><path d="M4.500 15.500h11V19h-11z" fill="#34a853" /><path d="M15.500 4.500H19v11h-3.500z" fill="#fbbc04" /><text x="10" y="13" textAnchor="middle" fontSize="8" fontWeight="600" fill="#1a73e8">17</text></svg>
    <svg viewBox="0 0 20 20"><path d="M3.500 1h9L17.500 6v11.500A1.500 1.500 0 0 1 16 19H4a1.500 1.500 0 0 1-1.500-1.500v-15A1.500 1.500 0 0 1 4 1Z" fill="#fbbc04" /><path d="M12.500 1v5h5z" fill="#e37400" /><path d="M8.300 15h3.400v-1H8.300zM10 6.800a3.200 3.200 0 0 0-1.700 5.900v.600h3.400v-.600A3.200 3.200 0 0 0 10 6.800Z" fill="#fff" /></svg>
    <svg viewBox="0 0 20 20"><circle cx="10" cy="10" r="9" fill="#4285f4" /><path d="m5.800 10.300 3 3 8-8" fill="none" stroke="#fff" strokeWidth="2.200" /><circle cx="17" cy="4" r="2" fill="#fbbc04" /></svg>
    <svg viewBox="0 0 20 20"><circle cx="10" cy="5.500" r="4.300" fill="#1a73e8" /><path d="M2 18.500V16c0-3 3.500-4.500 8-4.500s8 1.500 8 4.500v2.500z" fill="#1967d2" /></svg>
    <hr />
    <Symbol name="add" />
  </div>
);
