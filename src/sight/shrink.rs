//! Making a picture as small as it can be and still be read.
use super::Picture;

/// Every new pixel is the average of those it stands for, so thin lines and small print survive.
pub fn shrink(p: Picture, by: f64) -> Picture {
    if by <= 1.0 {
        return p;
    }
    let (width, height) = ((p.width as f64 / by) as i32, (p.height as f64 / by) as i32);
    let span = |i: i32, most: i32| {
        let from = (i as f64 * by) as i32;
        from..(((i + 1) as f64 * by).ceil() as i32).min(most)
    };
    let mut pixels = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            let (mut sum, mut count) = ([0u32; 3], 0);
            for v in span(y, p.height) {
                for u in span(x, p.width) {
                    let at = ((v * p.width + u) * 3) as usize;
                    (0..3).for_each(|k| sum[k] += p.pixels[at + k] as u32);
                    count += 1
                }
            }
            pixels.extend(sum.map(|s| (s / count.max(1)) as u8))
        }
    }
    Picture { width, height, pixels }
}

pub fn png(p: &Picture) -> Result<Vec<u8>, String> {
    let mut file = vec![];
    let mut about = png::Encoder::new(&mut file, p.width as u32, p.height as u32);
    about.set_color(png::ColorType::Rgb);
    about.set_compression(png::Compression::Fast);
    let written = about.write_header().and_then(|mut w| w.write_image_data(&p.pixels));
    written.map_err(|e| format!("the picture could not be written: {e}"))?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrinking_averages_and_keeps_the_shape() {
        let pixels = [[0u8; 3], [200; 3], [100; 3], [100; 3]].concat();
        let small = shrink(Picture { width: 2, height: 2, pixels }, 2.0);
        assert_eq!((small.width, small.height, small.pixels), (1, 1, vec![100; 3]));
    }
    #[test]
    fn a_picture_is_a_real_png() {
        let file = png(&Picture { width: 2, height: 1, pixels: vec![9; 6] }).unwrap();
        assert_eq!(&file[1..4], b"PNG");
    }
}
