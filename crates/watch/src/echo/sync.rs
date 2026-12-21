//! Sight and sound in step: two series compared at every lag (normalised cross-correlation). The loudness of speech
//! against the movement of each mouth says who is speaking; flashes against bangs join them into one event.

/// The lag of `b` behind `a`, from `-most` to `most` steps, where they agree best, and how well, from -1 to 1.
pub fn lag(a: &[f32], b: &[f32], most: usize) -> (i64, f32) {
    let centre = |x: &[f32]| {
        let m = x.iter().sum::<f32>() / x.len().max(1) as f32;
        x.iter().map(|v| v - m).collect::<Vec<f32>>()
    };
    let (a, b) = (centre(a), centre(b));
    let mut best = (0i64, f32::MIN);
    for k in -(most as i64)..=most as i64 {
        let (mut dot, mut na, mut nb) = (0f32, 0f32, 0f32);
        for (i, &x) in a.iter().enumerate() {
            let j = i as i64 + k;
            if j >= 0 && (j as usize) < b.len() {
                let y = b[j as usize];
                (dot, na, nb) = (dot + x * y, na + x * x, nb + y * y);
            }
        }
        let r = dot / (na * nb).sqrt().max(1e-9);
        if r > best.1 {
            best = (k, r)
        }
    }
    best
}
