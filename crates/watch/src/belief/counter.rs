//! The model corrects the readings. A score only goes up, and by one: a reading that breaks that is not believed
//! until it has been read again and again, so one misread letter never becomes a goal.

fn numbers(s: &str) -> Vec<i64> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).filter_map(|p| p.parse().ok()).collect()
}

/// True if `new` is `old` with exactly one of its numbers one higher.
pub fn one_up(old: &str, new: &str) -> bool {
    let (a, b) = (numbers(old), numbers(new));
    a.len() == b.len() && !a.is_empty() && a.iter().zip(&b).map(|(x, y)| y - x).filter(|&d| d != 0).eq([1])
}

pub struct Counter {
    pub value: Option<String>,
    doubt: Option<(String, u32)>,
    /// Readings in a row that it takes to believe a change the model does not allow.
    pub need: u32,
    /// Whether the model applies; without it, any change is believed at once.
    pub counts: bool,
}

impl Counter {
    pub fn new(counts: bool) -> Counter {
        Counter { value: None, doubt: None, need: 3, counts }
    }
    /// Offers a reading; gives the old and new value when the believed value changes.
    pub fn offer(&mut self, read: &str) -> Option<(Option<String>, String)> {
        if self.value.as_deref() == Some(read) {
            self.doubt = None;
            return None;
        }
        let allowed = match &self.value {
            None => true,
            Some(old) => !self.counts || one_up(old, read),
        };
        let again = match &mut self.doubt {
            Some((v, n)) if v == read => {
                *n += 1;
                *n
            }
            _ => {
                self.doubt = Some((read.into(), 1));
                1
            }
        };
        if !allowed && again < self.need {
            return None;
        }
        self.doubt = None;
        Some((self.value.replace(read.into()), read.into()))
    }
}
