//! A picture of a video, and the parts of one.

/// A box in pixels; `right` and `bottom` are just outside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

impl Area {
    pub fn width(&self) -> usize {
        self.right.saturating_sub(self.left)
    }
    pub fn height(&self) -> usize {
        self.bottom.saturating_sub(self.top)
    }
    pub fn size(&self) -> usize {
        self.width() * self.height()
    }
    pub fn centre(&self) -> (f64, f64) {
        ((self.left + self.right) as f64 / 2.0, (self.top + self.bottom) as f64 / 2.0)
    }
    /// How much two boxes overlap, from 0 (not at all) to 1 (the same).
    pub fn overlap(&self, o: &Area) -> f64 {
        let w = self.right.min(o.right).saturating_sub(self.left.max(o.left));
        let h = self.bottom.min(o.bottom).saturating_sub(self.top.max(o.top));
        let both = (w * h) as f64;
        let either = (self.size() + o.size()) as f64 - both;
        if either > 0.0 {
            both / either
        } else {
            0.0
        }
    }
}

/// Colours row by row, three bytes a pixel, and when it was shown, in seconds.
#[derive(Clone, Debug)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
    pub time: f64,
}

/// Brightness only, one byte a pixel.
#[derive(Clone, Debug)]
pub struct Grey {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn blank(width: usize, height: usize, time: f64) -> Frame {
        Frame { width, height, rgb: vec![0; width * height * 3], time }
    }
    pub fn at(&self, x: usize, y: usize) -> [u8; 3] {
        let i = (y * self.width + x) * 3;
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }
    pub fn put(&mut self, x: usize, y: usize, c: [u8; 3]) {
        if x < self.width && y < self.height {
            let i = (y * self.width + x) * 3;
            self.rgb[i..i + 3].copy_from_slice(&c);
        }
    }
    pub fn fill(&mut self, a: Area, c: [u8; 3]) {
        for y in a.top..a.bottom.min(self.height) {
            for x in a.left..a.right.min(self.width) {
                self.put(x, y, c)
            }
        }
    }
    /// Brightness as the eye weighs it (BT.601), in whole numbers.
    pub fn grey(&self) -> Grey {
        let weigh = |p: &[u8]| ((77 * p[0] as u32 + 150 * p[1] as u32 + 29 * p[2] as u32) >> 8) as u8;
        Grey { width: self.width, height: self.height, pixels: self.rgb.chunks_exact(3).map(weigh).collect() }
    }
    pub fn clip(&self, a: Area) -> Area {
        let (w, h) = (self.width, self.height);
        Area { left: a.left.min(w), top: a.top.min(h), right: a.right.min(w), bottom: a.bottom.min(h) }
    }
    pub fn crop(&self, a: Area) -> Frame {
        let a = self.clip(a);
        let mut rgb = Vec::with_capacity(a.size() * 3);
        for y in a.top..a.bottom {
            let from = (y * self.width + a.left) * 3;
            rgb.extend_from_slice(&self.rgb[from..from + a.width() * 3]);
        }
        Frame { width: a.width(), height: a.height(), rgb, time: self.time }
    }
    /// A copy `by` times smaller each way, each pixel the average of those it stands for: a picture to keep.
    pub fn shrink(&self, by: usize) -> Frame {
        let by = by.max(1);
        let (w, h) = (self.width / by, self.height / by);
        let mut rgb = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let a = Area { left: x * by, top: y * by, right: (x + 1) * by, bottom: (y + 1) * by };
                rgb.extend(self.colour(a));
            }
        }
        Frame { width: w, height: h, rgb, time: self.time }
    }
    /// The average colour of a part, which is enough to tell a shirt or a scarf.
    pub fn colour(&self, a: Area) -> [u8; 3] {
        let part = self.crop(a);
        let n = (part.rgb.len() / 3).max(1) as u64;
        let mut sum = [0u64; 3];
        part.rgb.chunks_exact(3).for_each(|p| (0..3).for_each(|k| sum[k] += p[k] as u64));
        sum.map(|s| (s / n) as u8)
    }
}

impl Grey {
    pub fn at(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.width + x]
    }
    /// Sampled to exactly `w` x `h`, each new pixel from the nearest old one.
    pub fn resample(&self, w: usize, h: usize) -> Grey {
        let mut pixels = Vec::with_capacity(w * h);
        for y in 0..h {
            let v = (y * self.height / h.max(1)).min(self.height.saturating_sub(1));
            for x in 0..w {
                pixels.push(self.at((x * self.width / w.max(1)).min(self.width.saturating_sub(1)), v));
            }
        }
        Grey { width: w, height: h, pixels }
    }
    /// Every new pixel is the average of the `by` x `by` it stands for.
    pub fn shrink(&self, by: usize) -> Grey {
        let by = by.max(1);
        let (w, h) = (self.width / by, self.height / by);
        let mut pixels = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let mut sum = 0u32;
                for v in 0..by {
                    let row = (y * by + v) * self.width + x * by;
                    sum += self.pixels[row..row + by].iter().map(|&p| p as u32).sum::<u32>();
                }
                pixels.push((sum / (by * by) as u32) as u8);
            }
        }
        Grey { width: w, height: h, pixels }
    }
    pub fn crop(&self, a: Area) -> Grey {
        let a = Area { right: a.right.min(self.width), bottom: a.bottom.min(self.height), ..a };
        let mut pixels = Vec::with_capacity(a.size());
        for y in a.top..a.bottom {
            pixels.extend_from_slice(&self.pixels[y * self.width + a.left..y * self.width + a.right]);
        }
        Grey { width: a.width(), height: a.height(), pixels }
    }
}
