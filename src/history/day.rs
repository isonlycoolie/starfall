//! When something was, as one says it.
use crate::machine::clock::local;
use std::time::{SystemTime, UNIX_EPOCH};

const WEEK: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const YEAR: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Days from a fixed one, so that two dates can be compared.
fn day([year, month, day, ..]: [i32; 6]) -> i32 {
    // Counted from March, so that the day that comes every four years is the last.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (m * 153 + 2) / 5 + day
}

/// The part of the list it belongs to, and its time as it is written there.
pub fn when(at: u64, now: u64) -> (&'static str, String) {
    told(local(at), local(now))
}
fn told(at: [i32; 6], now: [i32; 6]) -> (&'static str, String) {
    let time = format!("{:02}:{:02}", at[4], at[5]);
    match day(now) - day(at) {
        ..=0 => ("Today", time),
        1 => ("Yesterday", time),
        2..=6 => ("This week", WEEK[at[3].rem_euclid(7) as usize].into()),
        _ => {
            let date = format!("{} {}", at[2], YEAR[(at[1] - 1).rem_euclid(12) as usize]);
            ("Earlier", if at[0] == now[0] { date } else { format!("{date} {}", at[0]) })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_told_as_one_says_it() {
        // Tuesday, 29 December 2026.
        let now = [2026, 12, 29, 2, 9, 5];
        assert_eq!(told([2026, 12, 29, 2, 8, 7], now), ("Today", "08:07".into()));
        assert_eq!(told([2026, 12, 28, 1, 23, 59], now), ("Yesterday", "23:59".into()));
        assert_eq!(told([2026, 12, 26, 6, 9, 0], now), ("This week", "Sat".into()));
        assert_eq!(told([2026, 12, 12, 6, 9, 0], now), ("Earlier", "12 Dec".into()));
        assert_eq!(told([2025, 12, 31, 3, 9, 0], [2026, 1, 1, 4, 9, 0]), ("Yesterday", "09:00".into()));
        assert_eq!(told([2024, 2, 29, 4, 9, 0], [2026, 1, 1, 4, 9, 0]), ("Earlier", "29 Feb 2024".into()));
    }
    #[test]
    fn the_clock_of_the_computer_is_read() {
        let [year, month, day, week, hour, minute] = local(now());
        assert!((2026..2100).contains(&year) && (1..=12).contains(&month) && (1..=31).contains(&day));
        assert!((0..7).contains(&week) && (0..24).contains(&hour) && (0..60).contains(&minute));
    }
}
