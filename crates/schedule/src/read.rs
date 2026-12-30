//! Times as the AI writes them and as they are kept, and as a person reads them. One short form for both ways:
//! "2026-12-31 14:30", "weekdays 09:00,17:00", "mon,wed 08:15", "daily every 15m 09:30-16:00".
use crate::wall::{Wall, DAY};
use crate::when::{Days, When, LEAST};
use std::fmt;
use std::str::FromStr;

const NAMES: [&str; 7] = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
const LONG: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const SETS: [(&str, &str, Days); 3] =
    [("daily", "Every day", Days::ALL), ("weekdays", "Weekdays", Days::WORK), ("weekends", "Weekends", Days::END)];
const FORM: &str = "write a time as \"2026-12-31 14:30\", \"weekdays 09:00,17:00\", \"mon,wed 08:15\" or \"daily every 15m 09:30-16:00\"";

fn number(s: &str) -> Option<i64> {
    let plain = !s.is_empty() && s.len() <= 4 && s.bytes().all(|b| b.is_ascii_digit());
    s.parse().ok().filter(|_| plain)
}
/// "09:30" as a minute of the day.
fn minute(s: &str) -> Option<i64> {
    let (h, m) = s.split_once(':')?;
    let (h, m) = (number(h)?, number(m).filter(|_| m.len() == 2)?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}
/// A minute of the day as a clock shows it.
pub fn clock(minute: i64) -> String {
    format!("{:02}:{:02}", minute % DAY / 60, minute % 60)
}
/// A time as the person writes it: "9", "9:30", "09.30", "2 pm".
pub fn time_of_day(text: &str) -> Option<i64> {
    let small = text.trim().to_lowercase();
    let half = ["am", "pm"].iter().position(|h| small.ends_with(h));
    let digits = if half.is_some() { small[..small.len() - 2].trim_end() } else { &small };
    let (h, m) = digits.split_once([':', '.']).unwrap_or((digits, "00"));
    let at = minute(&format!("{h}:{m}"))?;
    match half {
        Some(_) if !(60..13 * 60).contains(&at) => None,
        Some(half) => Some(at % (12 * 60) + half as i64 * 12 * 60),
        None => Some(at),
    }
}
fn date(s: &str) -> Option<(i64, i64, i64)> {
    let parts: Vec<i64> = s.split('-').map(number).collect::<Option<_>>()?;
    parts[..].try_into().ok().map(|[y, m, d]: [i64; 3]| (y, m, d))
}
fn days(s: &str) -> Option<Days> {
    if let Some(set) = SETS.iter().find(|set| set.0 == s) {
        return Some(set.2);
    }
    let bit = |name: &str| NAMES.iter().position(|n| *n == name).map(|i| 1u8 << i);
    s.split(',').map(bit).try_fold(0, |all, b| Some(all | b?)).map(Days)
}
/// "15m" or "2h".
fn span(s: &str) -> Option<i64> {
    let minutes = s.strip_suffix('m').and_then(number);
    minutes.or(s.strip_suffix('h').and_then(number).map(|h| h * 60)).filter(|m| (LEAST..=DAY).contains(m))
}

fn read(s: &str) -> Option<When> {
    let small = s.trim().to_lowercase();
    match small.split_whitespace().collect::<Vec<_>>()[..] {
        [day, at] => {
            if let Some((y, m, d)) = date(day) {
                return Wall::new(y, m, d, minute(at)?).map(When::Once);
            }
            let mut times: Vec<i64> = at.split(',').map(minute).collect::<Option<_>>()?;
            times.sort();
            times.dedup();
            Some(When::At(days(day)?, times))
        }
        [day, "every", each] => Some(When::Every { days: days(day)?, minutes: span(each)?, from: 0, to: DAY - 1 }),
        [day, "every", each, hours] => {
            let (from, to) = hours.split_once('-')?;
            Some(When::Every { days: days(day)?, minutes: span(each)?, from: minute(from)?, to: minute(to)? })
        }
        _ => None,
    }
}

impl FromStr for When {
    type Err = String;
    fn from_str(s: &str) -> Result<When, String> {
        read(s).ok_or(format!("\"{s}\" is no time I know: {FORM}"))
    }
}

impl fmt::Display for When {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let days = |d: &Days| match SETS.iter().find(|s| s.2 == *d) {
            Some(set) => set.0.to_string(),
            None => (0..7).filter(|i| d.has(*i)).map(|i| NAMES[i]).collect::<Vec<_>>().join(","),
        };
        match self {
            When::Once(at) => write!(f, "{at}"),
            When::At(d, times) => {
                write!(f, "{} {}", days(d), times.iter().map(|t| clock(*t)).collect::<Vec<_>>().join(","))
            }
            When::Every { days: d, minutes, from, to } => {
                write!(f, "{} every {minutes}m {}-{}", days(d), clock(*from), clock(*to))
            }
        }
    }
}

impl Wall {
    /// "today 09:30", "Friday 09:30", or the date if it is further away.
    pub fn near(self, now: Wall) -> String {
        let at = clock(self.minute());
        match self.day() - now.day() {
            0 => format!("today {at}"),
            1 => format!("tomorrow {at}"),
            -1 => format!("yesterday {at}"),
            2..=6 => format!("{} {at}", LONG[self.weekday()]),
            _ => {
                let (year, month, day) = self.date();
                let year = if year == now.date().0 { String::new() } else { format!(" {year}") };
                format!("{day} {}{year} {at}", MONTHS[month as usize - 1])
            }
        }
    }
    pub fn name_of_day(self) -> &'static str {
        LONG[self.weekday()]
    }
}

/// "Monday to Saturday" where they follow each other. The week begins on Monday here, and Sunday is its end.
fn some_days(d: &Days) -> String {
    let all: Vec<usize> = (1..8).filter(|i| d.has(i % 7)).collect();
    let (count, first, last) = (all.len(), all.first().unwrap_or(&0), all.last().unwrap_or(&0));
    if count > 2 && last - first == count - 1 {
        return format!("{} to {}", LONG[first % 7], LONG[last % 7]);
    }
    let name = |i: &usize| if count > 2 { &LONG[i % 7][..3] } else { LONG[i % 7] };
    all.iter().map(name).collect::<Vec<_>>().join(", ")
}

impl When {
    /// For the person.
    pub fn words(&self) -> String {
        let days = |d: &Days| match SETS.iter().find(|s| s.2 == *d) {
            Some(set) => set.1.to_string(),
            None => some_days(d),
        };
        match self {
            When::Once(at) => at.to_string(),
            When::At(d, times) => {
                format!("{} at {}", days(d), times.iter().map(|t| clock(*t)).collect::<Vec<_>>().join(", "))
            }
            When::Every { days: d, minutes, from, to } => {
                let each = match minutes {
                    60 => "every hour".into(),
                    m if m % 60 == 0 => format!("every {} hours", m / 60),
                    m => format!("every {m} minutes"),
                };
                let all_day = (*from, *to) == (0, DAY - 1);
                let hours = if all_day { String::new() } else { format!(", {} to {}", clock(*from), clock(*to)) };
                format!("{}, {each}{hours}", days(d))
            }
        }
    }
}
