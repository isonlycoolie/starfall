//! Motion that repeats (waving, walking, a wheel, blinking) is one peak in the spectrum of its path:
//! one line, "waving 2 Hz", in place of hundreds of events.
use rustfft::{num_complex::Complex64, FftPlanner};

/// The frequency, in Hz, of a path sampled `rate` times a second, if one frequency holds most of its movement.
pub fn frequency(path: &[f64], rate: f64) -> Option<f64> {
    let n = path.len();
    if n < 16 {
        return None;
    }
    // A steady drift is not a repeat: take away the straight line that fits best first.
    let (mx, my) = ((n - 1) as f64 / 2.0, path.iter().sum::<f64>() / n as f64);
    let slope = path.iter().enumerate().map(|(i, p)| (i as f64 - mx) * (p - my)).sum::<f64>()
        / (0..n).map(|i| (i as f64 - mx).powi(2)).sum::<f64>();
    let line = |i: usize| my + slope * (i as f64 - mx);
    let mut data: Vec<Complex64> = path.iter().enumerate().map(|(i, &p)| Complex64::new(p - line(i), 0.0)).collect();
    FftPlanner::new().plan_fft_forward(n).process(&mut data);
    let power: Vec<f64> = data[..n / 2].iter().map(|c| c.norm_sqr()).collect();
    let total: f64 = power[1..].iter().sum();
    let (bin, &peak) = power.iter().enumerate().skip(1).max_by(|a, b| a.1.total_cmp(b.1))?;
    // The peak and its two neighbours, since a frequency between two bins spreads over both.
    let near = peak + power.get(bin - 1).filter(|_| bin > 1).unwrap_or(&0.0) + power.get(bin + 1).unwrap_or(&0.0);
    (total > 1e-9 && near / total > 0.6).then(|| bin as f64 * rate / n as f64)
}
