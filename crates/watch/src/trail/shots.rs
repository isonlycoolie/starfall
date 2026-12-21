//! A cut starts a new shot: most of the picture changed, its colours jumped, and no shift explains it.
use super::hash::{hamming, phash};
use crate::frame::{Frame, Grey};

/// The share of pixels in each of 64 colours (4 levels of red, green and blue): two scenes of the same
/// brightness still differ here, a green pitch and a blue studio.
fn histogram(f: &Frame) -> [f32; 64] {
    let mut h = [0f32; 64];
    f.rgb
        .chunks_exact(3)
        .for_each(|p| h[(p[0] >> 6) as usize * 16 + (p[1] >> 6) as usize * 4 + (p[2] >> 6) as usize] += 1.0);
    let n = (f.rgb.len() / 3).max(1) as f32;
    h.map(|c| c / n)
}

pub struct Shots {
    last: Option<(u64, [f32; 64])>,
    /// Half the summed difference of the colour spreads, from 0 to 1.
    pub spread: f32,
    /// Differing bits of the perceptual hash, out of 64.
    pub bits: u32,
}

impl Default for Shots {
    fn default() -> Self {
        Shots { last: None, spread: 0.3, bits: 26 }
    }
}

impl Shots {
    /// Called for every frame that changed. `clarity` is how well one shift explains the change.
    pub fn step(&mut self, f: &Frame, g: &Grey, clarity: f64) -> bool {
        let (h, p) = (histogram(f), phash(g));
        let cut = self.last.is_some_and(|(lp, lh)| {
            let spread = lh.iter().zip(&h).map(|(a, b)| (a - b).abs()).sum::<f32>() / 2.0;
            // A pan keeps the colour mix from one frame to the next, so a jump in colours is a cut whatever
            // shift is found; a new layout alone is a cut only when no shift explains it.
            spread > self.spread || (hamming(lp, p) > self.bits && clarity < 0.3)
        });
        self.last = Some((p, h));
        cut
    }
}
