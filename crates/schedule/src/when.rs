//! The times one plan is for.
use crate::wall::{Wall, DAY};

/// Closer together than this, one run would not be over before the next.
pub const LEAST: i64 = 5;

/// Days of the week, one bit each from Sunday.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Days(pub u8);

impl Days {
    pub const ALL: Days = Days(0b111_1111);
    pub const WORK: Days = Days(0b011_1110);
    pub const END: Days = Days(0b100_0001);

    pub fn has(self, weekday: usize) -> bool {
        self.0 >> weekday & 1 == 1
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum When {
    Once(Wall),
    /// At these minutes of the day, in order.
    At(Days, Vec<i64>),
    /// Every so many minutes, from one minute of the day to another. That may be on the next day.
    Every {
        days: Days,
        minutes: i64,
        from: i64,
        to: i64,
    },
}

impl When {
    /// Those that begin on this day.
    fn on(&self, day: i64) -> Vec<Wall> {
        let start = Wall(day * DAY);
        let here = |days: &Days| days.has(start.weekday());
        match self {
            When::Once(at) if at.day() == day => vec![*at],
            When::At(days, times) if here(days) => times.iter().map(|t| Wall(start.0 + t)).collect(),
            When::Every { days, minutes, from, to } if here(days) => {
                let end = if to > from { *to } else { to + DAY };
                (*from..=end).step_by((*minutes).max(LEAST) as usize).map(|t| Wall(start.0 + t)).collect()
            }
            _ => vec![],
        }
    }
    /// The first one after this.
    pub fn next(&self, after: Wall) -> Option<Wall> {
        if let When::Once(at) = self {
            return Some(*at).filter(|at| *at > after);
        }
        // From the day before: what began then may go on past midnight.
        let found = |day| self.on(day).into_iter().filter(|t| *t > after).min();
        (after.day() - 1..=after.day() + 7).filter_map(found).min()
    }
    /// The last one up to this.
    pub fn last(&self, until: Wall) -> Option<Wall> {
        if let When::Once(at) = self {
            return Some(*at).filter(|at| *at <= until);
        }
        let found = |day| self.on(day).into_iter().filter(|t| *t <= until).max();
        (until.day() - 8..=until.day()).rev().filter_map(found).max()
    }
    /// How late it may still begin, if the computer was off or busy. What comes often only counts until the next.
    pub fn patience(&self) -> i64 {
        match self {
            When::Every { minutes, .. } => *minutes,
            _ => 2 * 60,
        }
    }
}
