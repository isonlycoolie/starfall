//! Amounts of money as they stand on a screen: "$20.00", "TZS 45,000", "1.250,00 €".
use crate::rates::{per_dollar, CURRENCIES};
use std::fmt;

const SIGNS: [(&str, &str); 12] = [
    ("us$", "USD"),
    ("ca$", "CAD"),
    ("a$", "AUD"),
    ("r$", "BRL"),
    ("$", "USD"),
    ("€", "EUR"),
    ("£", "GBP"),
    ("₹", "INR"),
    ("₦", "NGN"),
    ("tsh", "TZS"),
    ("ksh", "KES"),
    ("ush", "UGX"),
];

/// The rates are old by some months, and banks take their part.
const CAREFUL: f64 = 1.08;

/// Hundredths of one currency.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Money {
    pub cents: u64,
    pub currency: String,
}

impl Money {
    pub fn new(cents: u64, currency: &str) -> Money {
        Money { cents, currency: currency.into() }
    }
    /// About as much in another money, and rather too much than too little: a limit has to hold. None if nobody knows
    /// what this one is worth.
    pub fn counted_in(&self, currency: &str) -> Option<u64> {
        if self.currency == currency {
            return Some(self.cents);
        }
        let worth = self.cents as f64 / per_dollar(&self.currency)? * per_dollar(currency)?;
        Some((worth * CAREFUL).ceil() as u64)
    }
    /// The same limit in another money, as a round number.
    pub fn round_in(&self, currency: &str) -> Option<u64> {
        if self.currency == currency {
            return Some(self.cents);
        }
        let whole = self.cents as f64 / 100.0 / per_dollar(&self.currency)? * per_dollar(currency)?;
        let step = 10f64.powi((whole.max(1.0).log10().floor() as i32 - 1).max(0));
        Some(((whole / step).round() * step).max(1.0) as u64 * 100)
    }
}

/// "12,500" or "12.50": hundredths only where there are any.
pub(crate) fn plain(cents: u64) -> String {
    let digits = (cents / 100).to_string();
    let mut whole = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            whole.push(',')
        }
        whole.push(d)
    }
    if cents.is_multiple_of(100) {
        whole
    } else {
        format!("{whole}.{:02}", cents % 100)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = match self.currency.as_str() {
            "USD" => "$",
            "EUR" => "€",
            "GBP" => "£",
            _ => return write!(f, "{} {}", self.currency, plain(self.cents)),
        };
        write!(f, "{sign}{}", plain(self.cents))
    }
}

/// A number as one writes it, in hundredths. Where it could be read in two ways it is the larger one: a limit has to
/// hold. Parts of a hundredth count as a whole one.
pub(crate) fn cents(number: &str) -> Option<u64> {
    let marks: Vec<(usize, char)> = number.char_indices().filter(|(_, c)| matches!(c, '.' | ',')).collect();
    let point = marks.last().and_then(|(at, mark)| {
        let (before, after) = (&number[..*at], number.len() - at - 1);
        let alone = marks.iter().filter(|m| m.1 == *mark).count() == 1;
        let small = !before.is_empty() && before.bytes().all(|b| b == b'0');
        (alone && (after != 3 || small)).then_some(*at)
    });
    let (whole, part) = number.split_at(point.unwrap_or(number.len()));
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let (whole, part) = (digits(whole), digits(part));
    if whole.is_empty() || whole.len() > 12 {
        return None;
    }
    let rest = part.bytes().skip(2).any(|b| b != b'0');
    let two: u64 = format!("{part:0<2}")[..2].parse().ok()?;
    Some(whole.parse::<u64>().ok()? * 100 + two + u64::from(rest))
}

/// The currency these small letters begin with, and how long it is written.
fn currency(s: &str) -> Option<(&'static str, usize)> {
    let sign = SIGNS.iter().find(|(sign, _)| s.starts_with(sign)).map(|(sign, code)| (*code, sign.len()));
    // USDT before USD.
    let code = CURRENCIES.iter().rev().find(|c| s.starts_with(&c.to_lowercase())).map(|c| (*c, c.len()));
    code.or(sign).filter(|(_, long)| {
        let word = s[..*long].ends_with(|c: char| c.is_alphabetic());
        !word || !s[*long..].starts_with(|c: char| c.is_alphabetic())
    })
}

/// Every amount in these words that says which money it is.
pub fn amounts(text: &str) -> Vec<Money> {
    let text = text.to_lowercase().replace(['\u{a0}', '\u{202f}'], " ");
    let mut found = vec![];
    // The currency right before the number that comes next.
    let (mut before, mut at) = (None, 0);
    while at < text.len() {
        let rest = &text[at..];
        let starts = at == 0 || !text[..at].ends_with(|c: char| c.is_alphanumeric());
        if rest.starts_with(|c: char| c.is_ascii_digit()) {
            let long = rest.find(|c: char| !c.is_ascii_digit() && c != '.' && c != ',').unwrap_or(rest.len());
            let number = rest[..long].trim_end_matches(['.', ',']);
            let after = rest[number.len()..].trim_start_matches(' ');
            let after = currency(after).filter(|_| before.is_none());
            if let (Some(code), Some(cents)) = (before.or(after.map(|a| a.0)), cents(number)) {
                found.push(Money::new(cents, code))
            }
            (before, at) = (None, at + long);
            continue;
        }
        if let Some((code, long)) = currency(rest).filter(|_| starts) {
            (before, at) = (Some(code), at + long);
            continue;
        }
        let c = rest.chars().next().unwrap_or(' ');
        // "TSh. 45,000" and "Tsh 45,000" are one, "USD, 3 items" is not.
        if !matches!(c, ' ' | '.') {
            before = None
        }
        at += c.len_utf8()
    }
    found
}

/// A limit as the person writes it, in hundredths: a number, with or without its currency. None if it is none, or 0.
pub fn limit(text: &str) -> Option<u64> {
    let number: String = text.chars().filter(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).collect();
    let more = text.chars().any(|c| c == '-') || number.is_empty();
    cents(number.trim_end_matches(['.', ','])).filter(|c| *c > 0 && !more)
}
