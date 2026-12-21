//! Step 2: one shift for the whole picture, by phase correlation: a scroll, a pan, a camera that moved.
//! Two FFTs of a small grey copy; where the two pictures line up, the inverse has one sharp peak.
use crate::frame::{Area, Grey};

/// The part of the picture the FFT sees, and how many full pixels each of its pixels stands for. It is
/// shrunk by a whole number, averaging so fine texture does not alias, then its middle is cut out, so
/// pixels stay square and a shift of two pixels reads as two.
fn view(g: &Grey) -> (Grey, f64, f64) {
    let by = (g.width.min(g.height) / N).max(1);
    let small = if by > 1 { g.shrink(by) } else { g.clone() };
    if small.width < N || small.height < N {
        return (g.resample(N, N), g.width as f64 / N as f64, g.height as f64 / N as f64);
    }
    let (left, top) = ((small.width - N) / 2, (small.height - N) / 2);
    (small.crop(Area { left, top, right: left + N, bottom: top + N }), by as f64, by as f64)
}
use rustfft::{num_complex::Complex32, FftPlanner};

const N: usize = 128;

#[derive(Clone, Copy, Debug)]
pub struct Shift {
    pub dx: f64,
    pub dy: f64,
    /// From 0 to 1: how fully one shift explains the change.
    pub clarity: f64,
}

pub struct Motion {
    planner: FftPlanner<f32>,
    window: Vec<f32>,
}

impl Default for Motion {
    fn default() -> Self {
        let hann = |i: usize| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / N as f32).cos();
        Motion { planner: FftPlanner::new(), window: (0..N).map(hann).collect() }
    }
}

fn transpose(d: &mut [Complex32]) {
    for y in 0..N {
        for x in y + 1..N {
            d.swap(y * N + x, x * N + y)
        }
    }
}

impl Motion {
    fn fft2(&mut self, data: &mut [Complex32], inverse: bool) {
        let fft = if inverse { self.planner.plan_fft_inverse(N) } else { self.planner.plan_fft_forward(N) };
        for _ in 0..2 {
            data.chunks_exact_mut(N).for_each(|row| fft.process(row));
            transpose(data);
        }
    }
    fn spectrum(&mut self, g: &Grey) -> Vec<Complex32> {
        let small = view(g).0;
        let w = &self.window;
        let at = |(i, &p): (usize, &u8)| Complex32::new(p as f32 * w[i % N] * w[i / N], 0.0);
        let mut data: Vec<Complex32> = small.pixels.iter().enumerate().map(at).collect();
        self.fft2(&mut data, false);
        data
    }
    /// How far `now` moved from `before`, in pixels of the full picture.
    pub fn shift(&mut self, before: &Grey, now: &Grey) -> Shift {
        let (a, b) = (self.spectrum(before), self.spectrum(now));
        let unit = |(x, y): (&Complex32, &Complex32)| {
            let c = y * x.conj();
            let m = c.norm();
            if m > 1e-9 {
                c / m
            } else {
                Complex32::new(0.0, 0.0)
            }
        };
        let mut cross: Vec<Complex32> = a.iter().zip(&b).map(unit).collect();
        self.fft2(&mut cross, true);
        let (mut best, mut at) = (f32::MIN, 0);
        for (i, c) in cross.iter().enumerate() {
            if c.re > best {
                (best, at) = (c.re, i)
            }
        }
        let wrap = |v: usize| if v > N / 2 { v as f64 - N as f64 } else { v as f64 };
        let (_, sx, sy) = view(before);
        Shift { dx: wrap(at % N) * sx, dy: wrap(at / N) * sy, clarity: (best / (N * N) as f32).clamp(0.0, 1.0) as f64 }
    }
}
