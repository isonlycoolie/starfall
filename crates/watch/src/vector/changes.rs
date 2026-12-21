//! A video is a path through the space of meanings. Where the path moves for good, not for a moment, a scene
//! changes: cumulative sums of the difference from the mean so far (CUSUM), both up and down.

/// The places in `series` where its level changes for good. `drift` is what still counts as the same level,
/// `threshold` how much must add up before it counts as a change.
pub fn changes(series: &[f64], drift: f64, threshold: f64) -> Vec<usize> {
    let (mut found, mut up, mut down) = (vec![], 0.0f64, 0.0f64);
    let (mut sum, mut count) = (0.0, 0usize);
    for (i, &x) in series.iter().enumerate() {
        if count > 0 {
            let mean = sum / count as f64;
            up = (up + x - mean - drift).max(0.0);
            down = (down + mean - x - drift).max(0.0);
        }
        if up > threshold || down > threshold {
            found.push(i);
            (up, down, sum, count) = (0.0, 0.0, 0.0, 0);
        }
        sum += x;
        count += 1;
    }
    found
}
