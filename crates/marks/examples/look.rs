//! All marks on one picture, to look at: cargo run -p starfall-marks --example look > marks.ppm
use starfall_marks::*;
use std::io::Write;

const SIZE: (usize, usize) = (900, 420);

fn main() {
    let mut picture = vec![[246.0f32; 3]; SIZE.0 * SIZE.1];
    for y in SIZE.1 / 2..SIZE.1 {
        picture[y * SIZE.0..(y + 1) * SIZE.0].fill([33.0; 3])
    }
    let all = [How::Box, How::Circle, How::Underline, How::Arrow, How::Highlight];
    let colours = [Colour::Blue, Colour::Red, Colour::Green, Colour::Blue, Colour::Yellow];
    for row in 0..2 {
        for (i, (how, colour)) in all.into_iter().zip(colours).enumerate() {
            let (x, y) = (50.0 + 175.0 * i as f32, 90.0 + 210.0 * row as f32);
            let thing = Area { left: x, top: y, right: x + 88.0, bottom: y + 28.0 };
            for y in thing.top as usize..thing.bottom as usize {
                picture[y * SIZE.0 + x as usize..y * SIZE.0 + x as usize + 88]
                    .fill([if row == 0 { 215.0 } else { 70.0 }; 3])
            }
            for d in draw(&[thing], how, colour, 1.0) {
                if (0..SIZE.0 as i32).contains(&d.x) && (0..SIZE.1 as i32).contains(&d.y) {
                    let under = &mut picture[d.y as usize * SIZE.0 + d.x as usize];
                    *under = std::array::from_fn(|k| d.rgb[k] * d.light + under[k] * (1.0 - d.light))
                }
            }
        }
    }
    let mut out = format!("P6 {} {} 255\n", SIZE.0, SIZE.1).into_bytes();
    out.extend(picture.iter().flatten().map(|c| *c as u8));
    std::io::stdout().write_all(&out).unwrap()
}
