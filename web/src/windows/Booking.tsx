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

