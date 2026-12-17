import { hotels, type Hotel } from "@/content/hotels";
import { Chrome, CHROME_TOP, NewTab } from "./Chrome";
import { Symbol } from "./Symbol";
import styles from "./booking.module.css";

export type Site = {
  address: string;
  loaded: boolean;
  /** Where to, as far as it is written. */
  place: string;
  /** What hangs below the search: places to choose from, or the days. */
  below: "" | "places" | "days";
  /** Days chosen: none, the first, or both. */
  days: 0 | 1 | 2;
  found: "" | "looking" | "yes";
  breakfast: boolean;
  chosen: string;
  pressed: "" | "search";
};

export const site: Site = { address: "", loaded: false, place: "", below: "", days: 0, found: "", breakfast: false, chosen: "", pressed: "" };

const BOOKING = { x: 90, y: 18, width: 1100, height: 630 };
/** The page is laid out 1280 wide, as Booking.com lays it out, then fitted to the window. */
const K = BOOKING.width / 1280;
const at = (x: number, y: number, scrolled = 0) => ({ x: BOOKING.x + x * K, y: BOOKING.y + CHROME_TOP + (y - scrolled) * K });
const TO_DAYS = 190;
const TO_LIST = 330;

export const bookingSpots = {
  address: { x: BOOKING.x + 440, y: BOOKING.y + 64 },
  place: at(300, 414),
  lisbon: at(230, 534),
  first: at(985, 706, TO_DAYS),
  last: at(1065, 706, TO_DAYS),
  search: at(1140, 414, TO_DAYS),
  breakfast: at(112, 507),
  hotel: at(690, 632, TO_LIST),
};

/** Booking.com in Chrome, measured from its public pages. */
export function Booking({ address, loaded, place, below, days, found, breakfast, chosen, pressed }: Site) {
  const list = found !== "";
  const scrolled = list ? (breakfast && found === "yes" ? TO_LIST : 0) : below === "days" ? TO_DAYS : 0;
  return (
    <Chrome
      at={BOOKING}
      title={!loaded ? "New tab" : list ? "Booking.com: Hotels in Lisbon" : "Booking.com | Official site"}
      icon={loaded ? <img src="/apps/booking-b.svg" alt="" width="16" height="16" /> : undefined}
      address={!loaded ? address : list ? "booking.com/searchresults.en-gb.html?ss=Lisbon&checkin=2027-01-15&checkout=2027-01-17&group_adults=2" : "booking.com"}
      typing={!loaded}
    >
      {!loaded && <NewTab />}
      {loaded && (
        <div className={styles.fit} style={{ scale: K }}>
          <div key={list ? "list" : "home"} className={styles.page} style={{ translate: `0 ${-scrolled}px` }}>
            <div className={styles.header} data-home={!list}>
              <div className={styles.top}>
                <img src="/apps/booking.svg" alt="" width="145" height="25" />
                <span>USD</span><Flag /><Symbol name="help" size={26} /><span>List your property</span>
                <b>Register</b><b>Sign in</b>
              </div>
              <div className={styles.kinds}>
                <span data-on><Symbol name="bed" size={22} />Stays</span>
                <span><Symbol name="flight" size={22} />Flights</span>
                <span><Symbol name="luggage" size={22} />Flight + Hotel</span>
                <span><Symbol name="directions_car" size={22} />Car rental</span>
                <span><Symbol name="attractions" size={22} />Attractions</span>
                <span><Symbol name="local_taxi" size={22} />Airport taxis</span>
              </div>
              {!list && <div className={styles.welcome}><h4>Find your next stay</h4><p>Search low prices on hotels, homes and much more...</p></div>}
              <Search place={place} below={below} days={days} pressed={pressed} />
            </div>
            {list ? <Results waiting={found === "looking"} breakfast={breakfast} chosen={chosen} /> : <Kinds />}
          </div>
        </div>
      )}
    </Chrome>
  );
}

const places = [
  ["location_on", "Lisbon", "Portugal"],
  ["flight", "Lisbon Airport (LIS)", "Lisbon, Portugal"],
  ["location_on", "Baixa", "Lisbon, Portugal"],
  ["location_on", "Alfama", "Lisbon, Portugal"],
] as const;

function Search({ place, below, days, pressed }: Pick<Site, "place" | "below" | "days" | "pressed">) {
  return (
    <div className={styles.search}>
      <div className={styles.box} style={{ width: 378 }}>
        <Symbol name="search" size={30} />
        <span><small>Search in your own words</small><b data-empty={!place}>{place || "Family-friendly apartments in Paris that allow …"}{below === "places" && place && <u />}</b></span>
        {place && <Symbol name="close" size={18} />}
      </div>
      <div className={styles.box} style={{ width: 297 }}>
        <Symbol name="calendar_month" size={30} />
        <span><small>Select dates</small><b>{days > 0 ? "Fri 15 Jan" : "Check-in date"}<s>—</s>{days > 1 ? "Sun 17 Jan" : "Check-out date"}</b></span>
      </div>
      <div className={styles.box} style={{ width: 297 }}>
        <Symbol name="person" size={30} />
        <span><small>Select occupancy</small><b>2 adults · 0 children · 1 room</b></span>
        <Symbol name="keyboard_arrow_down" size={20} />
      </div>
      <strong data-on={pressed === "search"}>Search</strong>
      {below === "places" && (
        <ul className={styles.places}>
          {places.map(([icon, name, about], i) => <li key={name} data-on={i === 0}><Symbol name={icon} size={24} /><span><b>{name}</b>{about}</span></li>)}
        </ul>
      )}
      {below === "days" && (
        <div className={styles.days}>
          <p><b>Calendar</b><span>I’m flexible</span></p>
          <div>
            <Month name="December 2026" skip={1} today={17} />
            <Month name="January 2027" skip={4} from={days > 0 ? 15 : 0} to={days > 1 ? 17 : 0} />
          </div>
          <i><Symbol name="chevron_right" size={24} /></i>
        </div>
      )}
    </div>
  );
}

function Month({ name, skip, today = 0, from = 0, to = 0 }: { name: string; skip: number; today?: number; from?: number; to?: number }) {
  const kind = (n: number) => (n === from || n === to ? "end" : n > from && n < to ? "between" : n === today ? "today" : n < today - 1 ? "past" : undefined);
  return (
    <div className={styles.month}>
      <h5>{name}</h5>
      {["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].map((d) => <small key={d}>{d}</small>)}
      {Array.from({ length: 31 }, (_, i) => i + 1).map((n) => (
        <span key={n} data-day={kind(n)} style={n === 1 ? { gridColumnStart: skip + 1 } : undefined}>{n}</span>
      ))}
    </div>
  );
}

const kinds = [["Hotels", "room-3"], ["Apartments", "room-1"], ["Resorts", "pool"], ["Guest houses", "bed-4"]];

const Kinds = () => (
  <div className={styles.browse}>
    <p><i />I’m travelling for work</p>
    <h4>Browse by property type</h4>
    <div>{kinds.map(([name, photo]) => <span key={name}><img src={`/hotels/${photo}.webp`} alt="" />{name}</span>)}</div>
  </div>
);

const popular = [["Breakfast included", "1,046"], ["Free cancellation", "2,310"], ["Very good: 8+", "1,875"], ["4 stars", "412"], ["Swimming pool", "268"], ["Double bed", "3,094"], ["Private bathroom", "2,762"]];
const scores = [["Superb: 9+", "604"], ["Very good: 8+", "1,875"], ["Good: 7+", "2,640"]];

function Results({ waiting, breakfast, chosen }: { waiting: boolean; breakfast: boolean; chosen: string }) {
  return (
    <div className={styles.results}>
      <p className={styles.crumbs}>Home <Symbol name="chevron_right" size={16} /> Portugal <Symbol name="chevron_right" size={16} /> Lisbon <Symbol name="chevron_right" size={16} /> <span>Search results</span></p>
      <div>
        <div className={styles.map}><Map /><b><Symbol name="location_on_fill" size={18} />Show on map</b></div>
        <div className={styles.filters}>
          <h5>Filter by:</h5>
          <h6>Popular filters</h6>
          {popular.map(([name, count], i) => (
            <p key={name}><i data-on={i === 0 && breakfast}>{i === 0 && breakfast && <Symbol name="check" size={18} />}</i>{name}<em>{count}</em></p>
          ))}
          <h6>Review score</h6>
          {scores.map(([name, count]) => <p key={name}><i />{name}<em>{count}</em></p>)}
        </div>
      </div>
      <div>
        <h4 className={styles.count}>Lisbon: {breakfast ? "1,046" : "3,418"} properties found<span><b>List</b>Grid</span></h4>
        <p className={styles.sort}><Symbol name="swap_vert" size={18} />Sort by: Our top picks<Symbol name="keyboard_arrow_down" size={18} /></p>
        {waiting
          ? [0, 1, 2].map((i) => <div key={i} className={styles.waiting}><i /><span /><span /><span /></div>)
          : hotels.filter((h) => !breakfast || h.breakfast).map((h) => <Card key={h.name} {...h} chosen={chosen === h.name} />)}
      </div>
    </div>
  );
}

function Card({ name, photo, stars, place, far, room, beds, breakfast, deal, score, word, reviews, total, chosen }: Hotel & { chosen: boolean }) {
  return (
    <div className={styles.card}>
      <div className={styles.photo}><img src={`/hotels/${photo}.webp`} alt="" /><i><Symbol name="favorite" size={20} /></i></div>
      <div className={styles.about}>
        <h5 data-on={chosen}>{name}<span>{Array.from({ length: stars }, (_, i) => <Symbol key={i} name="star_fill" size={15} />)}</span></h5>
        <p><u>{place}</u><u>Show on map</u>{far}</p>
        {deal && <mark>{deal}</mark>}
        <div className={styles.room}>
          <b>{room}</b>
          <span>{beds}</span>
          {breakfast && <em>Breakfast included</em>}
          <em><Symbol name="check" size={16} />Free cancellation</em>
        </div>
      </div>
      <div className={styles.worth}>
        <div><span><b>{word}</b>{reviews}</span><i>{score}</i></div>
        <p>2 nights, 2 adults<b>US${total}</b>Includes taxes and fees</p>
        <strong>See availability<Symbol name="chevron_right" size={18} /></strong>
      </div>
    </div>
  );
}

/** The flag of the language the page is in. */
const Flag = () => (
  <svg width="24" height="24" viewBox="0 0 24 24">
    <clipPath id="booking-flag"><circle cx="12" cy="12" r="12" /></clipPath>
    <g clipPath="url(#booking-flag)">
      <path fill="#012169" d="M0 0h24v24H0z" />
      <path d="m0 0 24 24M24 0 0 24" stroke="#fff" strokeWidth="5" />
      <path d="m0 0 24 24M24 0 0 24" stroke="#c8102e" strokeWidth="2" />
      <path d="M12 0v24M0 12h24" stroke="#fff" strokeWidth="7.500" />
      <path d="M12 0v24M0 12h24" stroke="#c8102e" strokeWidth="4.500" />
    </g>
  </svg>
);

/** Streets that lead nowhere in particular. */
const Map = () => (
  <svg width="273" height="150" viewBox="0 0 273 150">
    <path fill="#e8eaed" d="M0 0h273v150H0z" />
    <path fill="#c9e7cb" d="m96 0 34 62-22 16L70 0ZM18 96l40-14 12 34-44 16ZM210 12h44v30h-44zM150 110l46-8 6 48h-48z" />
    <path fill="#a9d3f2" d="M0 136c60-12 120 10 180 2s70-10 93-8v20H0Z" />
    <path d="M-4 40 280 14M-4 88 280 66M60-4l40 160M160-4l-18 160M226-4l16 160" fill="none" stroke="#fff" strokeWidth="5" />
    <path d="M-4 64 280 40M-4 112l284-18M24-4l30 160M118-4l-2 160M194-4v160M256-4l10 160" fill="none" stroke="#fff" strokeWidth="2.500" />
    <path d="M-4 20C60 40 120 90 280 108" fill="none" stroke="#fbd476" strokeWidth="5" />
  </svg>
);
