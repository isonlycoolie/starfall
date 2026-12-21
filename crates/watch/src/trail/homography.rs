//! Taking the camera's own movement out: a homography maps the picture of a flat thing (a pitch, a table, a board)
//! to that thing itself, so positions become positions on the pitch, not pixels.
pub type H = [f64; 9];

pub fn apply(h: &H, (x, y): (f64, f64)) -> (f64, f64) {
    let w = h[6] * x + h[7] * y + h[8];
    ((h[0] * x + h[1] * y + h[2]) / w, (h[3] * x + h[4] * y + h[5]) / w)
}

fn times(a: &H, b: &H) -> H {
    let mut c = [0.0; 9];
    for r in 0..3 {
        for k in 0..3 {
            c[r * 3 + k] = (0..3).map(|i| a[r * 3 + i] * b[i * 3 + k]).sum();
        }
    }
    c
}

/// Moves points to their centre and scales them to an average distance of √2, so the sums stay well balanced.
fn normal(points: &[(f64, f64)]) -> (H, H) {
    let n = points.len() as f64;
    let (cx, cy) = points.iter().fold((0.0, 0.0), |(a, b), p| (a + p.0 / n, b + p.1 / n));
    let d = points.iter().map(|p| ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt()).sum::<f64>() / n;
    let s = std::f64::consts::SQRT_2 / d.max(1e-12);
    ([s, 0.0, -s * cx, 0.0, s, -s * cy, 0.0, 0.0, 1.0], [1.0 / s, 0.0, cx, 0.0, 1.0 / s, cy, 0.0, 0.0, 1.0])
}

/// Solves `a x = b` in place, choosing the largest pivot each time.
fn solve(mut a: Vec<[f64; 9]>) -> Option<[f64; 8]> {
    for c in 0..8 {
        let p = (c..8).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-12 {
            return None;
        }
        a.swap(c, p);
        for r in 0..8 {
            if r != c {
                let f = a[r][c] / a[c][c];
                let pivot = a[c];
                a[r].iter_mut().zip(pivot).for_each(|(v, q)| *v -= f * q);
            }
        }
    }
    Some(std::array::from_fn(|i| a[i][8] / a[i][i]))
}

/// The best homography for four or more pairs `from -> to`, by least squares.
pub fn fit(pairs: &[((f64, f64), (f64, f64))]) -> Option<H> {
    if pairs.len() < 4 {
        return None;
    }
    let (from, to): (Vec<_>, Vec<_>) = pairs.iter().copied().unzip();
    let ((t1, _), (t2, back)) = (normal(&from), normal(&to));
    let mut ata = vec![[0.0; 9]; 8];
    for (&f, &t) in from.iter().zip(&to) {
        let ((x, y), (u, v)) = (apply(&t1, f), apply(&t2, t));
        for row in [[x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u], [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v]] {
            for i in 0..8 {
                for j in 0..9 {
                    ata[i][j] += row[i] * row[j];
                }
            }
        }
    }
    let h = solve(ata)?;
    let hn = [h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7], 1.0];
    let full = times(&back, &times(&hn, &t1));
    Some(full.map(|v| v / full[8]))
}

/// Fits on random fours and keeps the one most pairs agree with (RANSAC), then fits again on those.
pub fn robust(pairs: &[((f64, f64), (f64, f64))], tolerance: f64, rounds: usize) -> Option<(H, Vec<usize>)> {
    let (n, mut seed, mut best): (usize, u64, Option<(H, Vec<usize>)>) = (pairs.len(), 0x9e37_79b9_7f4a_7c15, None);
    let mut pick = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize % n
    };
    for _ in 0..rounds {
        let four: Vec<usize> = (0..4).map(|_| pick()).collect();
        if (1..4).any(|i| four[..i].contains(&four[i])) {
            continue;
        }
        let Some(h) = fit(&four.iter().map(|&i| pairs[i]).collect::<Vec<_>>()) else { continue };
        let fits = |&i: &usize| {
            let (p, (u, v)) = (apply(&h, pairs[i].0), pairs[i].1);
            (p.0 - u).hypot(p.1 - v) < tolerance
        };
        let agree: Vec<usize> = (0..n).filter(fits).collect();
        if best.as_ref().is_none_or(|b| agree.len() > b.1.len()) {
            best = Some((h, agree));
        }
    }
    let (_, agree) = best?;
    Some((fit(&agree.iter().map(|&i| pairs[i]).collect::<Vec<_>>())?, agree))
}
