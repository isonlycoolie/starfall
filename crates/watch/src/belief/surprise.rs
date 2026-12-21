//! When to ask the AI, by arithmetic. Surprise is -ln p of what was seen given what was predicted; doubt is the
//! entropy of a belief. Within a budget of tokens a minute, the moments with the most to gain per token go first.

pub fn surprise(p: f64) -> f64 {
    -p.max(1e-12).ln()
}

pub fn entropy(belief: &[f64]) -> f64 {
    belief.iter().filter(|&&p| p > 0.0).map(|&p| -p * p.ln()).sum()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub time: f64,
    /// What answering it is worth: the surprise or the doubt it would settle.
    pub gain: f64,
    pub tokens: u32,
}

pub struct Budget {
    pub per_minute: u32,
    spent: Vec<(f64, u32)>,
}

impl Budget {
    pub fn new(per_minute: u32) -> Budget {
        Budget { per_minute, spent: vec![] }
    }
    /// Tokens still free in the minute up to `now`.
    pub fn left(&self, now: f64) -> u32 {
        let used: u32 = self.spent.iter().filter(|(t, _)| now - t < 60.0).map(|(_, n)| n).sum();
        self.per_minute.saturating_sub(used)
    }
    /// The moments worth the most per token that fit what is left; they count as spent.
    pub fn choose(&mut self, now: f64, mut moments: Vec<Moment>) -> Vec<Moment> {
        moments.sort_by(|a, b| (b.gain / b.tokens.max(1) as f64).total_cmp(&(a.gain / a.tokens.max(1) as f64)));
        let (mut left, mut chosen) = (self.left(now), vec![]);
        for m in moments {
            if m.tokens <= left {
                left -= m.tokens;
                self.spent.push((now, m.tokens));
                chosen.push(m);
            }
        }
        self.spent.retain(|(t, _)| now - t < 60.0);
        chosen
    }
}
