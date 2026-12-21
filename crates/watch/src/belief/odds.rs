//! Independent clues add up in log-odds: the score changes, the crowd gets louder, a whistle, a cut to a replay.
//! Each alone is weak; together they are a goal with a known certainty.

pub fn logit(p: f64) -> f64 {
    let p = p.clamp(1e-12, 1.0 - 1e-12);
    (p / (1.0 - p)).ln()
}

pub fn chance(l: f64) -> f64 {
    1.0 / (1.0 + (-l).exp())
}

/// The chance after a prior and clues, each given as a likelihood ratio: how much likelier it is if true than if not.
pub fn combine(prior: f64, ratios: &[f64]) -> f64 {
    chance(logit(prior) + ratios.iter().map(|r| r.max(1e-12).ln()).sum::<f64>())
}
