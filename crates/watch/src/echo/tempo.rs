//! Music by arithmetic: where sounds begin, and how regularly (the tempo); which of the 12 notes sound (chroma).
use super::spectrum::Spectrogram;

/// How much new sound begins in each slice: the rise in strength, summed over frequencies (spectral flux).
pub fn onsets(s: &Spectrogram) -> Vec<f32> {
    let mut out = vec![0.0];
    for w in s.frames.windows(2) {
        out.push(w[1].iter().zip(&w[0]).map(|(b, a)| (b - a).max(0.0)).sum());
    }
    out
}

/// Beats a minute, between 60 and 200, from how the onsets repeat (autocorrelation).
pub fn tempo(s: &Spectrogram) -> Option<f32> {
    let e = onsets(s);
    let mean = e.iter().sum::<f32>() / e.len().max(1) as f32;
    let e: Vec<f32> = e.iter().map(|v| v - mean).collect();
    let step = s.hop as f32 / s.rate as f32;
    let (low, high) = ((60.0 / 200.0 / step) as usize, (60.0 / 60.0 / step) as usize);
    if e.len() < high * 2 {
        return None;
    }
    let corr = |lag: usize| e.iter().zip(&e[lag..]).map(|(a, b)| a * b).sum::<f32>();
    let values: Vec<f32> = (low.max(1) - 1..=high + 1).map(corr).collect();
    let best = (1..values.len() - 1).max_by(|&a, &b| values[a].total_cmp(&values[b]))?;
    // A parabola through the peak and its neighbours finds the lag between two slices.
    let (a, b, c) = (values[best - 1], values[best], values[best + 1]);
    let shift = if a - 2.0 * b + c != 0.0 { 0.5 * (a - c) / (a - 2.0 * b + c) } else { 0.0 };
    let lag = (low.max(1) - 1 + best) as f32 + shift;
    (values[best] > 0.0).then(|| 60.0 / (lag * step))
}

/// For each slice, the share of each note (C = 0 ... B = 11), whatever the octave.
pub fn chroma(s: &Spectrogram) -> Vec<[f32; 12]> {
    let pitch: Vec<Option<usize>> = (0..s.size / 2 + 1)
        .map(|bin| {
            let f = s.hz(bin);
            (50.0..5000.0)
                .contains(&f)
                .then(|| ((69.0 + 12.0 * (f / 440.0).log2()).round() as i64).rem_euclid(12) as usize)
        })
        .collect();
    s.frames
        .iter()
        .map(|frame| {
            let mut c = [0f32; 12];
            frame.iter().zip(&pitch).for_each(|(m, p)| p.iter().for_each(|&p| c[p] += m * m));
            let total = c.iter().sum::<f32>().max(1e-9);
            c.map(|v| v / total)
        })
        .collect()
}

/// How alike two pieces of music are by their notes: cosine of their average chroma, from 0 to 1.
pub fn alike(a: &[[f32; 12]], b: &[[f32; 12]]) -> f32 {
    let mean = |x: &[[f32; 12]]| {
        let mut m = [0f32; 12];
        x.iter().for_each(|c| (0..12).for_each(|k| m[k] += c[k]));
        m
    };
    let (a, b) = (mean(a), mean(b));
    let dot: f32 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    let norm = |v: &[f32; 12]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    dot / (norm(&a) * norm(&b)).max(1e-9)
}
