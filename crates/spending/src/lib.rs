//! What agents may pay without asking, and what they paid. It knows no system and no window: it is told what stands
//! there and what the button says, and answers if the press may be made.
mod kept;
mod money;
mod price;
mod rates;
mod rules;

pub use money::{amounts, limit, Money};
pub use price::price;
pub use rates::CURRENCIES;
pub use rules::{App, Paid, Spending, Verdict, Where, Why};
