//! Drawing a streak, pixel by pixel.
use crate::machine::{Point, Rect};
use std::time::{Duration, Instant};

const LIFE: Duration = Duration::from_millis(430);
/// How far the glow reaches from the line.
const REACH: f32 = 9.0;
const HEAD: [f32; 3] = [190.0, 214.0, 255.0];
const TAIL: [f32; 3] = [47.0, 107.0, 255.0];

/// A picture with see-through pixels, in the order the system wants them: blue, green, red, alpha, already multiplied.
pub struct Canvas<'a> {
    pub pixels: &'a mut [u8],
    pub width: i32,
    pub height: i32,
    /// Where its corner is on the desktop.
    pub corner: Point,
    /// What has been drawn on.
    pub touched: Rect,
}

impl Canvas<'_> {
    pub(super) fn add(&mut self, x: i32, y: i32, colour: [f32; 3], light: f32) {
        if light < 0.004 || x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        let light = light.min(1.0);
        for (k, c) in [colour[2], colour[1], colour[0], 255.0].into_iter().enumerate() {
            let under = self.pixels[i + k] as f32;
            self.pixels[i + k] = (c * light + under * (1.0 - light)) as u8
        }
        let t = &mut self.touched;
        *t = Rect { left: t.left.min(x), top: t.top.min(y), right: t.right.max(x + 1), bottom: t.bottom.max(y + 1) }
    }
}

/// An area that grows with whatever is added to it.
pub const NOTHING: Rect = Rect { left: i32::MAX, top: i32::MAX, right: 0, bottom: 0 };

pub struct Streak {
    from: (f32, f32),
    to: (f32, f32),
    born: Instant,
}

impl Streak {
    pub fn new(from: Point, to: Point) -> Streak {
        Streak { from: (from.x as f32, from.y as f32), to: (to.x as f32, to.y as f32), born: Instant::now() }
    }
    pub fn alive(&self) -> bool {
        self.born.elapsed() < LIFE
    }
    pub fn paint(&self, c: &mut Canvas) {
        let age = (self.born.elapsed().as_secs_f32() / LIFE.as_secs_f32()).min(1.0);
        let shift = (c.corner.x as f32, c.corner.y as f32);
        let (a, b) = ((self.from.0 - shift.0, self.from.1 - shift.1), (self.to.0 - shift.0, self.to.1 - shift.1));
        self.tail(c, a, b, age);
        self.burst(c, b, age)
    }
    /// The line from where it was to where it went, its end catching up with its head.
    fn tail(&self, c: &mut Canvas, a: (f32, f32), b: (f32, f32), age: f32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy).max(1.0);
        let begins = 1.0 - (1.0 - age).powi(2);
        let fade = (1.0 - age).powf(1.3);
        // Walk along the longer side and colour the pixels across it.
        let flat = dx.abs() >= dy.abs();
        let (steps, across) = if flat { (dx.abs(), length / dx.abs()) } else { (dy.abs(), length / dy.abs()) };
        let reach = (REACH * across).ceil() as i32;
        for step in (begins * steps) as i32..=steps as i32 {
            let u = step as f32 / steps.max(1.0);
            let (x, y) = (a.0 + dx * u, a.1 + dy * u);
            let along = (u - begins) / (1.0 - begins).max(0.001);
            let colour = std::array::from_fn(|k| TAIL[k] + (HEAD[k] - TAIL[k]) * along);
            let wide = 0.4 + 1.5 * along;
            for side in -reach..=reach {
                let (px, py) = if flat { (x, y + side as f32) } else { (x + side as f32, y) };
                let off = (if flat { py.round() - y } else { px.round() - x }).abs() / across;
                let core = (wide + 0.5 - off).clamp(0.0, 1.0);
                let glow = (1.0 - off / REACH).max(0.0).powi(2) * 0.22;
                c.add(px.round() as i32, py.round() as i32, colour, (core + glow) * along.powf(1.4) * fade)
            }
        }
    }
    /// Where it lands it flashes as a four-pointed star.
    fn burst(&self, c: &mut Canvas, at: (f32, f32), age: f32) {
        let size = 22.0 * (1.0 - (age * 1.5 - 0.25).abs()).clamp(0.0, 1.0);
        let reach = size as i32 + 1;
        for y in -reach..=reach {
            for x in -reach..=reach {
                let (u, v) = (x.abs() as f32 / size.max(0.1), y.abs() as f32 / size.max(0.1));
                let inside = 1.0 - (u.powf(0.52) + v.powf(0.52));
                c.add(at.0 as i32 + x, at.1 as i32 + y, HEAD, (inside * 5.0).clamp(0.0, 1.0) * (1.0 - age).powf(0.7))
            }
        }
    }
}
