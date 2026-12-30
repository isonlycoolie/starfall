use starfall_spending::{amounts, limit, price, Money};

fn one(text: &str) -> String {
    amounts(text).iter().map(|m| format!("{} {}", m.cents, m.currency)).collect::<Vec<_>>().join("|")
}
fn shown(all: &[&str]) -> Vec<String> {
    all.iter().map(|s| s.to_string()).collect()
}

#[test]
fn amounts_are_read_as_they_are_written() {
    for (text, cents) in [
        ("Pay $20.00", "2000 USD"),
        ("Pay $20", "2000 USD"),
        ("US$1,250.50", "125050 USD"),
        ("TZS 45,000", "4500000 TZS"),
        ("TSh. 45,000/=", "4500000 TZS"),
        ("45,000 TSh", "4500000 TZS"),
        ("1.250,00 €", "125000 EUR"),
        ("9,99 €", "999 EUR"),
        ("Buy 0.005 BTC for 312.4 USDT", "31240 USDT"),
        ("£3 and £4.5", "300 GBP|450 GBP"),
        ("$0.001", "1 USD"),
        ("KES 1 200", "100 KES"),
    ] {
        assert_eq!(one(text), cents, "{text}");
    }
    for none in ["", "Pay", "3 items", "Usdollar 5", "USD, 3 items", "Step 2 of 5", "$", "Dues 5", "5 eurostars"] {
        assert_eq!(one(none), "", "{none}");
    }
}
#[test]
fn what_can_be_read_twice_is_the_larger() {
    assert_eq!(one("$1.250"), "125000 USD");
    assert_eq!(one("$1.255.000"), "125500000 USD");
}
#[test]
fn amounts_are_written_as_one_reads_them() {
    let told = |c, m| Money::new(c, m).to_string();
    assert_eq!([told(2000, "USD"), told(1250, "EUR"), told(4_500_000, "TZS")], ["$20", "€12.50", "TZS 45,000"]);
    assert_eq!([told(100_000_005, "GBP"), told(5, "USD")], ["£1,000,000.05", "$0.05"]);
}
#[test]
fn the_price_is_on_the_button_or_beside_the_total() {
    assert_eq!(price("Pay $20.00", None, &[]), Some(Money::new(2000, "USD")));
    let page = shown(&["Socks", "$8", "Subtotal", "$8", "Order total:", "$12.50"]);
    assert_eq!(price("Place your order", None, &page), Some(Money::new(1250, "USD")));
    assert_eq!(price("Buy", None, &shown(&["Socks", "$8"])), None);
}
#[test]
fn the_ai_cannot_make_it_less_or_make_it_up() {
    let page = shown(&["Socks", "$8", "Total $12.50"]);
    assert_eq!(price("Buy now", Some("$8"), &page), Some(Money::new(1250, "USD")));
    assert_eq!(price("Pay $20", Some("$8"), &page), Some(Money::new(2000, "USD")));
    assert_eq!(price("Buy", Some("$8"), &shown(&["Socks", "$8"])), Some(Money::new(800, "USD")));
    assert_eq!(price("Buy", Some("$1"), &shown(&["Socks", "$8"])), None);
    // Of two kinds of money it is the one that is worth more, not the larger number.
    assert_eq!(price("Pay $20", None, &shown(&["Total TZS 50,000"])), Some(Money::new(2000, "USD")));
}
#[test]
fn another_money_is_counted_roughly_and_never_too_low() {
    let tzs = Money::new(2_800_000, "TZS");
    assert_eq!(tzs.counted_in("TZS"), Some(2_800_000));
    assert_eq!(tzs.counted_in("USD"), Some(1080));
    assert_eq!(Money::new(100, "USDT").counted_in("USD"), Some(108));
    assert_eq!(Money::new(100, "XYZ").counted_in("USD"), None);
    assert_eq!(Money::new(2000, "USD").round_in("TZS"), Some(5_600_000));
    assert_eq!(Money::new(5_600_000, "TZS").round_in("USD"), Some(2000));
}
#[test]
fn a_limit_is_a_number_above_nothing() {
    assert_eq!([limit("20"), limit("$ 1,250.50"), limit("45,000 TZS")], [Some(2000), Some(125_050), Some(4_500_000)]);
    assert_eq!([limit(""), limit("0"), limit("-5"), limit("much"), limit(".")], [None; 5]);
}
