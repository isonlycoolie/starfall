//! What a dollar is worth elsewhere, roughly, as of 30 December 2026. Only good enough to hold one limit against
//! prices in another money. Nothing is asked of the internet for it: that would tell someone about a payment.

/// The person can have their limits in one of these. USDT stands after USD, which begins like it.
pub const CURRENCIES: [&str; 20] = [
    "USD", "EUR", "GBP", "TZS", "KES", "UGX", "RWF", "NGN", "GHS", "ZAR", "EGP", "INR", "CNY", "JPY", "AED", "CAD",
    "AUD", "CHF", "BRL", "USDT",
];
const PER_DOLLAR: [f64; 20] = [
    1.0, 0.94, 0.78, 2800.0, 130.0, 4330.0, 1480.0, 1390.0, 12.1, 17.9, 53.8, 93.6, 6.68, 163.0, 3.67, 1.44, 1.54,
    0.87, 5.68, 1.0,
];

pub(crate) fn per_dollar(currency: &str) -> Option<f64> {
    CURRENCIES.iter().position(|c| *c == currency).map(|i| PER_DOLLAR[i])
}
