//! What agents may pay: the page with the limits, and the small window for one app.
use super::apart::{kind, WEB};
use super::home::{on_window, Home};
use super::{Item, Page, PaidRow, Purse, SpendApp};
use crate::brain::{Kind, Trouble};
use crate::crew::site_of;
use crate::schedule::{self, Wall};
use crate::spending::{self, limit, App, Money, Paid, Spending, CURRENCIES};
use slint::{ModelRc, VecModel};

/// Payments nobody can see the price of: how many a day, for each choice.
const UNSEEN: [u32; 3] = [0, 5, 20];
/// So many of the last payments are shown.
const LATELY: usize = 8;
const DAY: i64 = 24 * 60;

/// A place in Kinds.icons. A website is one, whatever its name.
fn icon(name: &str) -> i32 {
    if site_of(name) == name {
        WEB
    } else {
        kind(name)
    }
}
fn plain(cents: u64) -> String {
    Money::new(cents, "").to_string().trim().into()
}
fn note(s: &Spending, a: &App, day: i64) -> String {
    let most = match a.cap {
        Some(cap) => format!("Up to {} a day", Money::new(cap, &s.currency)),
        None => "Within the limit for all".into(),
    };
    match s.spent_at(&a.name, day) {
        0 => most,
        spent => format!("{most} · {} today", Money::new(spent, &s.currency)),
    }
}
fn paid(p: &Paid, now: Wall) -> PaidRow {
    let when = Wall(p.day * DAY + p.minute).near(now);
    let price = p.price.as_ref().map_or("Price not shown".into(), Money::to_string);
    PaidRow { place: p.place.as_str().into(), note: format!("{} · {when}", p.agent).into(), price: price.into() }
}

impl Home {
    pub fn connect_spending(&self) {
        let app = &self.app;
        app.on_open_spending(|| {
            on_window(|h| {
                h.show_spending();
                h.show_cap();
                h.app.set_page(Page::Spending)
            })
        });
        app.on_flip_spending(|| on_window(|h| h.change_spending(|s| s.on = !s.on)));
        app.on_spend_limit(|words| {
            on_window(move |h| {
                if let Some(cap) = limit(&words) {
                    h.change_spending(|s| s.cap = cap)
                }
            })
        });
        app.on_spend_limit_done(|| on_window(|h| h.show_cap()));
        app.on_spend_currency(|i| {
            on_window(move |h| {
                h.change_spending(|s| s.count_in(CURRENCIES[i as usize % CURRENCIES.len()]));
                h.show_cap()
            })
        });
        app.on_spend_add(|| on_window(|h| h.find_app(true)));
        app.on_spend_edit(|name| on_window(move |h| h.edit_spending(&name)));
        app.on_spend_one_limit(|words| {
            on_window(move |h| {
                // Nothing written is the limit for all.
                let cap = limit(&words);
                if cap.is_some() || words.trim().is_empty() {
                    h.change_one(|a| a.cap = cap)
                }
            })
        });
        app.on_spend_one_unseen(|i| on_window(move |h| h.change_one(|a| a.unseen = UNSEEN[i as usize % 3])));
        app.on_spend_one_remove(|| {
            on_window(|h| {
                let name = h.app.get_spend_one().name;
                h.app.set_spend_one(SpendApp::default());
                h.change_spending(|s| s.apps.retain(|a| name != a.name.as_str()))
            })
        });
        app.on_spend_one_done(|| on_window(|h| h.app.set_spend_one(SpendApp::default())));
        let names = CURRENCIES.iter().map(|c| Item { name: (*c).into(), ..Item::default() });
        app.set_currencies(ModelRc::new(VecModel::from(names.collect::<Vec<_>>())))
    }
    pub fn change_spending(&self, how: impl FnOnce(&mut Spending)) {
        if let Err(e) = spending::change(how) {
            self.notice(Trouble::new(Kind::Unsaved, e.to_string()))
        }
        self.show_spending()
    }
    fn change_one(&self, how: impl FnOnce(&mut App)) {
        let name = self.app.get_spend_one().name;
        self.change_spending(|s| {
            if let Some(a) = s.app_mut(&name) {
                how(a)
            }
        });
        self.show_one(&name)
    }
    /// The page, and what the settings say about it.
    pub fn show_spending(&self) {
        let (s, now, app) = (spending::now(), schedule::now(), &self.app);
        let money = |cents| Money::new(cents, &s.currency).to_string();
        let spent = s.spent(now.day());
        // Other money is counted with rough rates.
        let other = |p: &Paid| p.day == now.day() && p.price.as_ref().is_some_and(|m| m.currency != s.currency);
        let rough = s.paid.iter().any(other);
        app.set_purse(Purse {
            on: s.on,
            currency: CURRENCIES.iter().position(|c| *c == s.currency).unwrap_or(0) as i32,
            most: money(s.cap).into(),
            today: format!("{}{} of {}", if rough { "About " } else { "" }, money(spent), money(s.cap)).into(),
            share: (spent as f32 / s.cap.max(1) as f32).min(1.0),
        });
        let one = |a: &App| SpendApp {
            name: a.name.as_str().into(),
            kind: icon(&a.name),
            note: note(&s, a, now.day()).into(),
            ..SpendApp::default()
        };
        app.set_spend_apps(ModelRc::new(VecModel::from(s.apps.iter().rev().map(one).collect::<Vec<_>>())));
        let lately = s.paid.iter().rev().take(LATELY).map(|p| paid(p, now)).collect::<Vec<_>>();
        app.set_spend_paid(ModelRc::new(VecModel::from(lately)))
    }
    /// Not while they write in it.
    fn show_cap(&self) {
        self.app.set_spend_cap(plain(spending::now().cap).into())
    }
    fn show_one(&self, name: &str) {
        let s = spending::now();
        let Some(a) = s.apps.iter().find(|a| a.name == name) else { return };
        self.app.set_spend_one(SpendApp {
            name: name.into(),
            kind: icon(name),
            unseen: UNSEEN.iter().rposition(|n| *n <= a.unseen).unwrap_or(0) as i32,
            note: format!("Same as for all, {}", Money::new(s.cap, &s.currency)).into(),
        })
    }
    pub fn edit_spending(&self, name: &str) {
        let cap = spending::now().apps.iter().find(|a| a.name == name).and_then(|a| a.cap);
        self.app.set_spend_one_cap(cap.map(plain).unwrap_or_default().into());
        self.show_one(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_is_told_as_one_says_it() {
        let mut s = Spending::default();
        let mut a = App { name: "shop.com".into(), ..App::default() };
        assert_eq!(note(&s, &a, 1), "Within the limit for all");
        a.cap = Some(500);
        let price = Some(Money::new(250, "USD"));
        s.add(Paid { day: 1, minute: 570, agent: "Buyer".into(), place: "shop.com".into(), price });
        assert_eq!(note(&s, &a, 1), "Up to $5 a day · $2.50 today");
        let row = paid(&s.paid[0], Wall(DAY + 600));
        assert_eq!((row.note.as_str(), row.price.as_str()), ("Buyer · today 09:30", "$2.50"));
        assert!(icon("shop.com") == WEB && icon("Steam") != WEB);
        assert_eq!(plain(123_456), "1,234.56");
    }
}
