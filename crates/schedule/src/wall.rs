//! What the clock on the wall says, in minutes. People mean this one: 9:00 stays 9:00 when summer time begins.
use std::fmt;

pub const DAY: i64 = 24 * 60;

/// Minutes on the wall since 1970 began.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Wall(pub i64);

impl Wall {
    /// None if there is no such date.
    pub fn new(year: i64, month: i64, day: i64, minute: i64) -> Option<Wall> {
        let start = Wall(days(year, month, day) * DAY);
        let real = (1..=12).contains(&month) && start.date() == (year, month, day);
        real.then_some(Wall(start.0 + minute))
    }
    /// Days since 1970 began.
    pub fn day(self) -> i64 {
        self.0.div_euclid(DAY)
    }
    pub fn minute(self) -> i64 {
        self.0.rem_euclid(DAY)
    }
    /// From Sunday, which is 0.
    pub fn weekday(self) -> usize {
        (self.day() + 4).rem_euclid(7) as usize
    }
    pub fn date(self) -> (i64, i64, i64) {
        // Counted from March, so that the day that comes and goes is the last one of a year.
        let z = self.day() + 719_468;
        let era = z.div_euclid(146_097);
        let of_era = z.rem_euclid(146_097);
        let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year + year / 4 - year / 100);
        let m = (5 * of_year + 2) / 153;
        let month = if m < 10 { m + 3 } else { m - 9 };
        (year + era * 400 + i64::from(month <= 2), month, of_year - (153 * m + 2) / 5 + 1)
    }
}

/// Days from 1970 to this date.
fn days(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era = y.rem_euclid(400);
    y.div_euclid(400) * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

impl fmt::Display for Wall {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ((y, m, d), at) = (self.date(), self.minute());
        write!(f, "{y:04}-{m:02}-{d:02} {:02}:{:02}", at / 60, at % 60)
    }
}
