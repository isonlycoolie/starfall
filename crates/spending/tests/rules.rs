use starfall_spending::{App, Money, Paid, Spending, Verdict, Verdict::*, Where, Why::*};

const SHOP: Where = Where { program: "chrome.exe", title: "Checkout - Google Chrome", site: "pay.shop.com" };
const DESK: Where = Where { program: "terminal64.exe", title: "MetaTrader 5 - EURUSD", site: "" };

fn usd(cents: u64) -> Option<Money> {
    Some(Money::new(cents, "USD"))
}
fn app(name: &str) -> App {
    App { name: name.into(), ..App::default() }
}
fn on(apps: &[App]) -> Spending {
    Spending { on: true, apps: apps.to_vec(), ..Spending::default() }
}
fn paid(place: &str, price: Option<Money>) -> Paid {
    Paid { day: 1, minute: 570, agent: "Trader".into(), place: place.into(), price }
}
fn pays(s: &Spending, at: &Where, cents: u64) -> Verdict {
    s.judge(at, "Pay", usd(cents), 1)
}

#[test]
fn at_first_agents_cannot_pay_at_all() {
    let s = Spending { apps: vec![app("shop.com")], ..Spending::default() };
    assert_eq!(pays(&s, &SHOP, 1), Off);
}
#[test]
fn they_pay_by_themselves_only_where_the_person_said() {
    let s = on(&[app("shop.com"), app("Google Chrome")]);
    assert_eq!(pays(&s, &SHOP, 2000), Goes(usd(2000)));
    // Not on every page of a browser, whatever the page calls itself.
    let false_one = Where { title: "shop.com - Google Chrome", site: "evil.com", ..SHOP };
    assert_eq!(pays(&s, &false_one, 1), Asks(Elsewhere));
    assert_eq!(pays(&s, &Where { site: "", ..SHOP }, 1), Asks(Elsewhere));
    assert_eq!(pays(&s, &Where { site: "myshop.com", ..SHOP }, 1), Asks(Elsewhere));
    assert_eq!(pays(&s, &DESK, 1), Asks(Elsewhere));
}
#[test]
fn the_limit_for_all_holds_for_a_day_and_an_app_can_have_less() {
    let mut s = on(&[app("shop.com"), App { cap: Some(500), ..app("MetaTrader 5") }]);
    assert_eq!(pays(&s, &DESK, 501), Asks(Over(Money::new(500, "USD"))));
    s.add(paid("shop.com", usd(1700)));
    assert_eq!(pays(&s, &SHOP, 301), Asks(Over(Money::new(300, "USD"))));
    assert_eq!(pays(&s, &DESK, 301), Asks(Over(Money::new(300, "USD"))));
    assert_eq!(s.judge(&SHOP, "Pay", usd(2000), 2), Goes(usd(2000)));
    // More for one app is not more for all.
    s.apps[1].cap = Some(100_000);
    assert_eq!(s.judge(&DESK, "Pay", usd(2001), 2), Asks(Over(Money::new(2000, "USD"))));
}
#[test]
fn a_price_in_another_money_counts_against_the_same_limit() {
    let mut s = on(&[app("shop.com")]);
    let tzs = |whole: u64| Some(Money::new(whole * 100, "TZS"));
    assert_eq!(s.judge(&SHOP, "Pay", tzs(50_000), 1), Goes(tzs(50_000)));
    s.add(paid("shop.com", tzs(28_000)));
    assert_eq!(s.spent(1), 1080);
    assert_eq!(s.judge(&SHOP, "Pay", tzs(28_000), 1), Asks(Over(Money::new(920, "USD"))));
    assert_eq!(s.judge(&SHOP, "Pay", None, 1), Asks(NoPrice));
}
#[test]
fn without_a_price_it_asks_or_goes_so_many_times_a_day() {
    let mut s = on(&[App { unseen: 2, ..app("MetaTrader 5") }, app("shop.com")]);
    assert_eq!(s.judge(&SHOP, "Buy", None, 1), Asks(NoPrice));
    // Selling is no spending, whatever price stands there.
    for (button, price) in [("Buy by Market", None), ("Sell $900", usd(90_000))] {
        assert_eq!(s.judge(&DESK, button, price, 1), Goes(None));
        s.add(paid("MetaTrader 5", None));
    }
    assert_eq!(s.judge(&DESK, "Buy", None, 1), Asks(NoPrice));
    assert_eq!((s.spent(1), s.judge(&DESK, "Buy", None, 2)), (0, Goes(None)));
    assert_eq!(s.judge(&DESK, "Deposit", usd(2001), 1), Asks(Over(Money::new(2000, "USD"))));
}
#[test]
fn it_is_read_as_it_was_written_and_what_is_broken_is_off() {
    let mut s = on(&[App { cap: Some(5), unseen: 3, ..app("shop.com") }]);
    s.currency = "TZS".into();
    s.add(paid("shop.com", None));
    s.add(paid("shop.com", usd(5)));
    let mut written = s.to_json();
    assert_eq!(Spending::from(&written), s);
    written.as_object_mut().unwrap().remove("cap");
    assert!(!Spending::from(&written).on && !Spending::from(&serde_json::Value::Null).on);
}
#[test]
fn in_another_money_the_limits_stay_about_as_high() {
    let mut s = on(&[App { cap: Some(1000), ..app("shop.com") }]);
    s.add(paid("shop.com", usd(1000)));
    s.count_in("TZS");
    assert_eq!((s.cap, s.apps[0].cap), (5_600_000, Some(2_800_000)));
    assert_eq!(pays(&s, &SHOP, 1), Asks(Over(Money::new(0, "TZS"))));
}
#[test]
fn all_of_today_is_kept_and_the_rest_not_for_ever() {
    let mut s = on(&[]);
    (0..80).for_each(|_| s.add(paid("shop.com", usd(1))));
    assert_eq!((s.paid.len(), s.spent(1)), (80, 80));
    s.add(Paid { day: 2, ..paid("shop.com", usd(1)) });
    assert_eq!(s.paid.len(), 60);
}
