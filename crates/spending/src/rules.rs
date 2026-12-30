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

/// The page in them counts. Where it cannot be told, no name fits.
const BROWSERS: [&str; 10] =
    ["chrome", "edge", "msedge", "firefox", "safari", "opera", "brave", "vivaldi", "arc", "chromium"];
const MAKERS: [&str; 4] = ["microsoft ", "google ", "adobe ", "mozilla "];

/// Selling spends nothing, so its price is no spending. It cannot be taken back all the same.
fn sells(button: &str) -> bool {
    button.trim().to_lowercase().strip_prefix("sell").is_some_and(|r| !r.starts_with(char::is_alphanumeric))
}

impl App {
    fn is_at(&self, at: &Where) -> bool {
        let name = self.name.to_lowercase();
        let site = at.site.to_lowercase();
        if name.contains('.') || !site.is_empty() {
            // A page may call itself what it likes: only its address counts, and never the browser it is open in.
            return site == name || site.strip_suffix(name.as_str()).is_some_and(|r| r.ends_with('.'));
        }
        let is_browser = |w: &str| BROWSERS.contains(&w);
        if at.program.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(is_browser) {
            return false;
        }
        let (program, title) = (at.program.to_lowercase(), at.title.to_lowercase());
        let short = MAKERS.iter().find_map(|m| name.strip_prefix(m)).unwrap_or(&name);
        !short.is_empty() && (program.trim_end_matches(".exe").contains(short) || title.contains(short))
    }
}

impl Spending {
    /// The app the person chose that this is. The longest name counts: there may be a Shop and a Shop Pro.
    pub fn app_at(&self, at: &Where) -> Option<&App> {
        self.apps.iter().filter(|a| a.is_at(at)).max_by_key(|a| a.name.len())
    }
    pub fn app_mut(&mut self, name: &str) -> Option<&mut App> {
        self.apps.iter_mut().find(|a| a.name.eq_ignore_ascii_case(name))
    }
    fn sum<'a>(&self, all: impl Iterator<Item = &'a Paid>) -> u64 {
        all.filter_map(|p| p.price.as_ref()?.counted_in(&self.currency)).sum()
    }
    /// So much today, in the money of the limits.
    pub fn spent(&self, day: i64) -> u64 {
        self.sum(self.paid.iter().filter(|p| p.day == day))
    }
    pub fn spent_at(&self, name: &str, day: i64) -> u64 {
        self.sum(self.paid.iter().filter(|p| p.day == day && p.place.eq_ignore_ascii_case(name)))
    }
    fn unseen_at(&self, name: &str, day: i64) -> u32 {
        let here = |p: &&Paid| p.day == day && p.price.is_none() && p.place.eq_ignore_ascii_case(name);
        self.paid.iter().filter(here).count() as u32
    }
    pub fn judge(&self, at: &Where, button: &str, price: Option<Money>, day: i64) -> Verdict {
        if !self.on {
            return Verdict::Off;
        }
        let Some(app) = self.app_at(at) else { return Verdict::Asks(Why::Elsewhere) };
        let price = price.filter(|_| !sells(button));
        let counted = price.as_ref().and_then(|p| p.counted_in(&self.currency));
        let Some(counted) = counted else {
            let may = self.unseen_at(&app.name, day) < app.unseen;
            return if may { Verdict::Goes(None) } else { Verdict::Asks(Why::NoPrice) };
        };
        let all = self.cap.saturating_sub(self.spent(day));
        let left = app.cap.map_or(all, |c| all.min(c.saturating_sub(self.spent_at(&app.name, day))));
        if counted > left {
            return Verdict::Asks(Why::Over(Money::new(left, &self.currency)));
        }
        Verdict::Goes(price)
    }
    pub fn add(&mut self, paid: Paid) {
        let today = paid.day;
        self.paid.push(paid);
        while self.paid.len() > KEPT && self.paid[0].day != today {
            self.paid.remove(0);
        }
    }
    /// The limits stay about as high.
    pub fn count_in(&mut self, currency: &str) {
        let was = std::mem::replace(&mut self.currency, currency.into());
        let same = |cents: u64| Money::new(cents, &was).round_in(currency).unwrap_or(cents);
        for cap in self.apps.iter_mut().filter_map(|a| a.cap.as_mut()).chain([&mut self.cap]) {
            *cap = same(*cap)
        }
    }
}
