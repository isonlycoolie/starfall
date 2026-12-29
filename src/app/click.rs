//! The soft click of the send button: a touch of noise for the key, and a low tone that falls away under it.
use std::f32::consts::TAU;
use std::sync::LazyLock;

const RATE: u32 = 44_100;
const LONG: f32 = 0.08;
const LOUD: f32 = 0.22;

/// A sound file, as every system plays it.
pub static CLICK: LazyLock<Vec<u8>> = LazyLock::new(|| file(&samples()));

fn samples() -> Vec<f32> {
    let (rate, all) = (RATE as f32, (RATE as f32 * LONG) as usize);
    // Lets through what is around 2600 Hz.
    let (w, wide) = (TAU * 2600.0 / rate, 0.8);
    let (alpha, cos) = (w.sin() / (2.0 * wide), w.cos());
    let (b, a1, a2) = (alpha / (1.0 + alpha), -2.0 * cos / (1.0 + alpha), (1.0 - alpha) / (1.0 + alpha));
    let (mut x, mut y, mut seed, mut turn) = ([0.0f32; 2], [0.0f32; 2], 0x5354_4152u32, 0.0f32);
    let key = 0.012 * rate;
    (0..all)
        .map(|i| {
            let (i, t) = (i as f32, i as f32 / rate);
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let noise = (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * (1.0 - i / key).max(0.0).powi(3);
            let through = b * (noise - x[1]) - a1 * y[0] - a2 * y[1];
            (x, y) = ([noise, x[0]], [through, y[0]]);
            turn += TAU * 420.0 * (170.0f32 / 420.0).powf((t / 0.05).min(1.0)) / rate;
            let low =
                if t < 0.002 { 0.8 * t / 0.002 } else { 0.8 * (0.001f32 / 0.8).powf(((t - 0.002) / 0.068).min(1.0)) };
            LOUD * (through + low * turn.sin())
        })
        .collect()
}

fn file(samples: &[f32]) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut f = Vec::with_capacity(44 + size as usize);
    f.extend(b"RIFF");
    f.extend((36 + size).to_le_bytes());
    f.extend(b"WAVEfmt ");
    f.extend(16u32.to_le_bytes());
    // Plain numbers, one channel.
    f.extend([1u16, 1].iter().flat_map(|v| v.to_le_bytes()));
    f.extend([RATE, RATE * 2].iter().flat_map(|v| v.to_le_bytes()));
    f.extend([2u16, 16].iter().flat_map(|v| v.to_le_bytes()));
    f.extend(b"data");
    f.extend(size.to_le_bytes());
    f.extend(samples.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes()));
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_short_soft_and_ends_in_silence() {
        let s = samples();
        let loudest = s.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        assert!((0.08..0.35).contains(&loudest), "{loudest}");
        assert!(s[s.len() - 200..].iter().all(|v| v.abs() < 0.002));
        assert_eq!(CLICK.len(), 44 + s.len() * 2);
    }
}
