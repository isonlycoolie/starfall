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
