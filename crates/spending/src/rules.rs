//! What the person allows. At first nothing: agents cannot pay. Once it is on there is always a limit, and they pay by
//! themselves only in the apps the person chose.
use crate::money::Money;

/// What the limit begins with, in hundredths of a dollar a day.
const FIRST: u64 = 20_00;
/// So many payments back are kept. All of today always are.
const KEPT: usize = 60;

#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct App {
    /// A program, or a website by its address.
    pub name: String,
    /// Its own limit for a day, within the one for all.
    pub cap: Option<u64>,
    /// Where no price can be seen it asks, or may go on so many times a day.
    pub unseen: u32,
}

/// One payment. Without a price nobody could see what it cost.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Paid {
    /// Days since 1970, and the minute of the day, on the wall.
    pub day: i64,
    pub minute: i64,
    pub agent: String,
    pub place: String,
    pub price: Option<Money>,
}

/// Where the press would be made.
#[derive(Clone, Copy, Default, Debug)]
pub struct Where<'a> {
    pub program: &'a str,
    pub title: &'a str,
    /// The address of the page, if it is one.
    pub site: &'a str,
}

/// Why the person has to be asked.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Why {
    /// They did not choose this app for it.
    Elsewhere,
    /// Nobody can tell what it costs, and there were enough of those today.
    NoPrice,
    /// More than what is left for today, here or for all.
    Over(Money),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// What is written down, if the press is made.
    Goes(Option<Money>),
    Asks(Why),
    /// Agents do not pay at all.
    Off,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Spending {
    pub on: bool,
    pub currency: String,
    /// For a day, all apps together.
    pub cap: u64,
    pub apps: Vec<App>,
    /// The newest last.
    pub paid: Vec<Paid>,
}

impl Default for Spending {
    fn default() -> Spending {
        Spending { on: false, currency: "USD".into(), cap: FIRST, apps: vec![], paid: vec![] }
    }
}
