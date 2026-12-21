//! Pictures as 64-bit numbers that stay the same through noise and scaling, compared by counting differing bits.
use crate::frame::Grey;

/// Brighter or darker than the right-hand neighbour, on a 9 x 8 copy.
pub fn dhash(g: &Grey) -> u64 {
    let s = g.resample(9, 8);
    let mut h = 0u64;
    for y in 0..8 {
        for x in 0..8 {
            h = h << 1 | (s.at(x, y) < s.at(x + 1, y)) as u64
        }
    }
    h
}

/// The lowest 8 x 8 frequencies of a 32 x 32 copy (DCT, as in JPEG), each above or below their median.
pub fn phash(g: &Grey) -> u64 {
    const S: usize = 32;
    let s = g.resample(S, S);
    let cos: Vec<f64> = (0..8 * S)
        .map(|i| ((2 * (i % S) + 1) as f64 * (i / S) as f64 * std::f64::consts::PI / (2 * S) as f64).cos())
        .collect();
    // Rows first, then columns, keeping only the 8 lowest of each.
    let mut rows = [[0f64; 8]; S];
    for (y, row) in rows.iter_mut().enumerate() {
        for (u, r) in row.iter_mut().enumerate() {
            *r = (0..S).map(|x| s.at(x, y) as f64 * cos[u * S + x]).sum();
        }
    }
    let mut low = [0f64; 64];
    for v in 0..8 {
        for u in 0..8 {
            low[v * 8 + u] = (0..S).map(|y| rows[y][u] * cos[v * S + y]).sum();
        }
    }
    let mut sorted = low[1..].to_vec();
    sorted.sort_by(f64::total_cmp);
    let median = sorted[sorted.len() / 2];
    low.iter().fold(0u64, |h, &c| h << 1 | (c > median) as u64)
}

pub fn hamming(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}
