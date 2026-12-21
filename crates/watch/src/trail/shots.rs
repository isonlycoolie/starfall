//! A cut starts a new shot: most of the picture changed, its brightness spread jumped, and no shift explains it.
use super::hash::{hamming, phash};
use crate::frame::Grey;

fn histogram(g: &Grey) -> [f32; 16] {
    let mut h = [0f32; 16];
    g.pixels.iter().for_each(|&p| h[(p >> 4) as usize] += 1.0);
    let n = g.pixels.len().max(1) as f32;
    h.map(|c| c / n)
}

pub struct Shots {
    last: Option<(u64, [f32; 16])>,
    /// Half the summed difference of the brightness spreads, from 0 to 1.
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
    pub fn step(&mut self, g: &Grey, clarity: f64) -> bool {
        let (h, p) = (histogram(g), phash(g));
        let cut = self.last.is_some_and(|(lp, lh)| {
            let spread = lh.iter().zip(&h).map(|(a, b)| (a - b).abs()).sum::<f32>() / 2.0;
            (spread > self.spread || hamming(lp, p) > self.bits) && clarity < 0.3
        });
        self.last = Some((p, h));
        cut
    }
}
