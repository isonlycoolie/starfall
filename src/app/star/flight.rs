//! The send button on its way out: it leaves the window along one curve, turns from ink to blue, and is the bubble.
use super::paint::Canvas;
use crate::machine::Point;
use std::time::Instant;

/// In ms: how long it is pressed, when the window behind it has cleared away, how long it goes, and when it has made
/// room for the bubble.
pub const PRESS: f32 = 70.0;
pub const CLEARED: f32 = 230.0;
const GO: f32 = 340.0;
const OVER: f32 = 540.0;
/// The whole disc, and the button it begins as.
const DISC: f32 = 48.0;
const BUTTON: f32 = 32.0;
const BLUE: [(f32, [f32; 3]); 4] = [
    (0.0, [127.0, 169.0, 255.0]),
    (0.34, [74.0, 128.0, 255.0]),
    (0.64, [43.0, 99.0, 242.0]),
    (1.0, [20.0, 61.0, 180.0]),
];
const WHITE: [f32; 3] = [255.0; 3];

pub struct Flight {
    pub from: Point,
    pub to: Point,
    /// So many pixels of the sheet are one of the interface.
    pub unit: f32,
    /// The button, and the arrow on it.
    pub ink: [f32; 3],
    pub on_ink: [f32; 3],
    pub born: Instant,
}

/// How far something is that moves along such a curve, after this share of its time.
fn ease([x1, y1, x2, y2]: [f32; 4], time: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..18 {
        let middle = (low + high) / 2.0;
        if at(x1, x2, middle) < time {
            low = middle
        } else {
            high = middle
        }
    }
    at(y1, y2, (low + high) / 2.0)
}
const ACROSS: [f32; 4] = [0.3, 0.0, 0.1, 1.0];
const DOWN: [f32; 4] = [0.6, 0.0, 0.25, 1.0];
const SOFT: [f32; 4] = [0.22, 1.0, 0.36, 1.0];

fn share(now: f32, from: f32, long: f32) -> f32 {
    ((now - from) / long).clamp(0.0, 1.0)
}
fn mix(a: [f32; 3], b: [f32; 3], much: f32) -> [f32; 3] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * much)
}
fn blue(at: f32) -> [f32; 3] {
    let next = BLUE.iter().position(|(p, _)| *p >= at).unwrap_or(BLUE.len() - 1).max(1);
    let ((a, from), (b, to)) = (BLUE[next - 1], BLUE[next]);
    mix(from, to, ((at - a) / (b - a)).clamp(0.0, 1.0))
}

/// How far a point is from a line between two others.
fn beside(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let along = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - a.0 - dx * along).hypot(p.1 - a.1 - dy * along)
}
/// How far a point is from the arrow of the send button, in its box of 24.
fn from_arrow(p: (f32, f32)) -> f32 {
    // Its head: down from the tip to one side, and the same on the other.
    const HEAD: [(f32, f32); 5] = [(12.0, 5.0), (13.1, 5.5), (14.6, 7.0), (16.4, 9.0), (18.0, 11.0)];
    let side = (12.0 + (p.0 - 12.0).abs(), p.1);
    let head = HEAD.windows(2).map(|w| beside(side, w[0], w[1])).fold(f32::MAX, f32::min);
    head.min(beside(p, (12.0, 5.5), (12.0, 19.0)))
}
/// How much of the mark is at a point of its box of 1, when one pixel is so much of it.
fn mark(p: (f32, f32), pixel: f32) -> f32 {
    let (x, y) = (p.0 - 0.4666, p.1 - 0.5334);
    let (radius, half) = (0.4041f32, 0.0625);
    // Seen from the gap, which looks up and to the right.
    let off = (y.atan2(x).to_degrees() + 45.0 + 540.0).rem_euclid(360.0) - 180.0;
    let ring = if off.abs() > 47.25 {
        (x.hypot(y) - radius).abs()
    } else {
        let end = |by: f32| ((-45.0f32 + by).to_radians().cos() * radius, (-45.0f32 + by).to_radians().sin() * radius);
        let (a, b) = (end(47.25), end(-47.25));
        (x - a.0).hypot(y - a.1).min((x - b.0).hypot(y - b.1))
    };
    let (sx, sy) = (radius * std::f32::consts::FRAC_1_SQRT_2, -radius * std::f32::consts::FRAC_1_SQRT_2);
    let (u, v) = ((x - sx).abs() / 0.245, (y - sy).abs() / 0.245);
    let star = (1.0 - (u.powf(0.56) + v.powf(0.56))) * 0.13 / pixel;
    ((half - ring) / pixel + 0.5).max(star + 0.5 * f32::from(star > 0.0)).clamp(0.0, 1.0)
}

impl Flight {
    fn now(&self) -> f32 {
        self.born.elapsed().as_secs_f32() * 1000.0
    }
    pub fn alive(&self) -> bool {
        self.now() < OVER
    }
    /// Where its middle is, and how large it is.
    fn stands(&self, now: f32) -> ((f32, f32), f32) {
        let time = share(now, PRESS, GO);
        let (a, b) = (self.from, self.to);
        let x = a.x as f32 + (b.x - a.x) as f32 * ease(ACROSS, time);
        let y = a.y as f32 + (b.y - a.y) as f32 * ease(DOWN, time);
        let (small, pressed) = (BUTTON / DISC, BUTTON / DISC * 0.86);
        let size = if now < PRESS {
            small + (pressed - small) * now / PRESS
        } else {
            pressed + (1.0 - pressed) * ease(ACROSS, time)
        };
        ((x, y), size)
    }
    pub fn paint(&self, c: &mut Canvas) {
        self.paint_at(c, self.now())
    }
    fn paint_at(&self, c: &mut Canvas, now: f32) {
        let ((x, y), size) = self.stands(now);
        let (x, y) = (x - c.corner.x as f32, y - c.corner.y as f32);
        let real = DISC * size * self.unit;
        let there = 1.0 - share(now, PRESS + GO + 40.0, 90.0);
        let ink = 1.0 - share(now, PRESS + 30.0, 170.0);
        let arrow = 1.0 - share(now, PRESS, 90.0);
        let marked = ease(SOFT, share(now, PRESS + 150.0, 170.0));
        let reach = (real / 2.0) as i32 + 2;
        for py in y as i32 - reach..=y as i32 + reach {
            for px in x as i32 - reach..=x as i32 + reach {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let inside = (real / 2.0 - dx.hypot(dy) + 0.5).clamp(0.0, 1.0);
                if inside == 0.0 {
                    continue;
                }
                // Counted from the middle, in parts of the disc.
                let (u, v) = (dx / real, dy / real);
                let mut colour = blue((u + 0.14).hypot(v + 0.24) / 0.978);
                colour = mix(colour, self.ink, ink);
                if arrow > 0.0 {
                    let one = 24.0 * DISC / 26.0;
                    let far = from_arrow((12.0 + u * one, 12.0 + v * one));
                    colour = mix(colour, self.on_ink, arrow * ((0.75 - far) * real / one + 0.5).clamp(0.0, 1.0))
                }
                if marked > 0.0 {
                    let one = DISC / 28.0 / (0.5 + 0.5 * marked);
                    let at = (0.5 + u * one, 0.5 + v * one);
                    if (0.0..=1.0).contains(&at.0) && (0.0..=1.0).contains(&at.1) {
                        colour = mix(colour, WHITE, marked * mark(at, one / real))
                    }
                }
                c.add(px, py, colour, inside * there)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::paint::NOTHING;
    use super::*;

    fn flight() -> Flight {
        let (from, to) = (Point { x: 400, y: 300 }, Point { x: 200, y: 500 });
        Flight { from, to, unit: 1.0, ink: [13.0; 3], on_ink: WHITE, born: Instant::now() }
    }

    #[test]
    fn it_leaves_as_the_button_and_arrives_as_the_bubble() {
        let f = flight();
        assert_eq!(f.stands(0.0), ((400.0, 300.0), BUTTON / DISC));
        let ((x, y), size) = f.stands(PRESS + GO);
        assert!((x - 200.0).abs() < 0.5 && (y - 500.0).abs() < 0.5 && (size - 1.0).abs() < 0.01);
        // Across first, then down.
        let ((x, y), _) = f.stands(PRESS + GO * 0.35);
        assert!((400.0 - x) / 200.0 > (y - 300.0) / 200.0);
    }
    #[test]
    fn it_is_ink_first_and_blue_at_the_end() {
        let f = flight();
        let look = |now: f32, at: Point| {
            let mut pixels = vec![0u8; 700 * 600 * 4];
            let corner = Point { x: 0, y: 0 };
            let mut c = Canvas { pixels: &mut pixels, width: 700, height: 600, corner, touched: NOTHING };
            f.paint_at(&mut c, now);
            let i = ((at.y * 700 + at.x) * 4) as usize;
            [pixels[i], pixels[i + 2], pixels[i + 3]]
        };
        let [b, r, a] = look(0.0, Point { x: 390, y: 300 });
        assert!(b < 30 && r < 30 && a > 250);
        let [b, r, a] = look(PRESS + GO, Point { x: 180, y: 500 });
        assert!(b > 180 && r < 120 && a > 250);
        assert_eq!(look(OVER, Point { x: 200, y: 500 })[2], 0);
    }
}
