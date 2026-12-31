//! What a press will cost, as far as it can be seen.
use crate::money::{amounts, Money};

/// Words that stand beside all there is to pay.
const TOTAL: [&str; 7] = ["total", "amount due", "to pay", "you pay", "you will pay", "amount to be paid", "you spend"];

/// All there is to pay, by the words beside it. The number may stand in the text after them.
fn total(shown: &[String]) -> Option<Money> {
    let is_total = |t: &str| {
        let t = t.to_lowercase();
        !t.contains("subtotal") && TOTAL.iter().any(|w| t.contains(w))
    };
    let beside = |i: usize| {
        let here = amounts(&shown[i]);
        if here.is_empty() {
            shown.get(i + 1).map(|t| amounts(t)).unwrap_or_default()
        } else {
            here
        }
    };
    let all = (0..shown.len()).filter(|i| is_total(&shown[*i])).flat_map(beside);
    all.max_by_key(|m| m.counted_in("USD"))
}

/// The price of pressing this button. `said` is what the AI holds it for: that counts only if it stands in the
/// window, and never makes it less than what the button or the total says. None if nobody can tell.
pub fn price(button: &str, said: Option<&str>, shown: &[String]) -> Option<Money> {
    let named = amounts(button).into_iter().max_by_key(|m| m.counted_in("USD"));
    let said = said.and_then(|s| amounts(s).into_iter().next());
    let said = said.filter(|m| shown.iter().any(|t| amounts(t).contains(m)));
    let known: Vec<Money> = [named, total(shown), said].into_iter().flatten().collect();
    known.into_iter().max_by_key(|m| m.counted_in("USD"))
}
