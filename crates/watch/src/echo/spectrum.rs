//! Sound by its frequencies: short overlapping slices, each through an FFT (the short-time Fourier transform).
use rustfft::{num_complex::Complex32, FftPlanner};

pub struct Spectrogram {
    pub rate: u32,
    pub size: usize,
    pub hop: usize,
    /// For each slice, the strength of each frequency from 0 to half the rate.
    pub frames: Vec<Vec<f32>>,
}

impl Spectrogram {
    pub fn hz(&self, bin: usize) -> f32 {
        bin as f32 * self.rate as f32 / self.size as f32
    }
    pub fn time(&self, frame: usize) -> f64 {
        (frame * self.hop) as f64 / self.rate as f64
    }
}

pub fn stft(samples: &[f32], rate: u32, size: usize, hop: usize) -> Spectrogram {
    let fft = FftPlanner::new().plan_fft_forward(size);
    let hann: Vec<f32> =
        (0..size).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / size as f32).cos()).collect();
    let mut frames = vec![];
    let mut at = 0;
    while at + size <= samples.len() {
        let mut slice: Vec<Complex32> =
            samples[at..at + size].iter().zip(&hann).map(|(s, w)| Complex32::new(s * w, 0.0)).collect();
        fft.process(&mut slice);
        frames.push(slice[..size / 2 + 1].iter().map(|c| c.norm()).collect());
        at += hop;
    }
    Spectrogram { rate, size, hop, frames }
}

/// From any rate to `to`, by straight lines between samples; enough for fingerprints and loudness.
pub fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || samples.is_empty() {
        return samples.to_vec();
    }
    let n = (samples.len() as u64 * to as u64 / from as u64) as usize;
    (0..n)
        .map(|i| {
            let x = i as f64 * from as f64 / to as f64;
            let (k, f) = (x as usize, (x - x.floor()) as f32);
            let (a, b) = (samples[k.min(samples.len() - 1)], samples[(k + 1).min(samples.len() - 1)]);
            a + (b - a) * f
        })
        .collect()
}
