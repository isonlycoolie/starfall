//! Making a picture as small as it can be and still be read.
use super::Picture;

/// Every new pixel is the average of those it stands for, so thin lines and small print survive.
pub fn shrink(p: Picture, by: f64) -> Picture {
    if by <= 1.0 {
        return p;
    }
    average::<3>(&p.pixels, (p.width, p.height), by, [0, 1, 2])
}

/// Of a picture with `N` bytes a pixel, whose red, green and blue are found at `order`.
pub fn average<const N: usize>(bits: &[u8], (wide, high): (i32, i32), by: f64, order: [usize; 3]) -> Picture {
    let by = by.max(1.0);
    let (width, height) = ((wide as f64 / by) as i32, (high as f64 / by) as i32);
    let span = |i: i32, most: i32| {
        let from = (i as f64 * by) as i32;
        from as usize..(((i + 1) as f64 * by).ceil() as i32).min(most) as usize
    };
    // Which columns each new one stands for is the same in every row.
    let columns: Vec<_> = (0..width).map(|x| span(x, wide)).collect();
    let row = wide as usize * N;
    let mut pixels = Vec::with_capacity((width * height * 3) as usize);
    let mut sums = vec![0u32; row];
    for y in 0..height {
        let rows = span(y, high);
        let many = rows.len() as u32;
        sums.fill(0);
        for v in rows {
            sums.iter_mut().zip(&bits[v * row..(v + 1) * row]).for_each(|(s, p)| *s += *p as u32)
        }
        for c in &columns {
            let mut sum = [0u32; 3];
            for p in sums[c.start * N..c.end * N].chunks_exact(N) {
                (0..3).for_each(|k| sum[k] += p[order[k]])
            }
            pixels.extend(sum.map(|s| (s / (many * c.len() as u32).max(1)) as u8))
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
    fn four_bytes_a_pixel_shrink_the_same() {
        let bits = [[30u8, 20, 10, 255], [50, 40, 30, 255]].concat();
        let small = average::<4>(&bits, (2, 1), 1.0, [2, 1, 0]);
        assert_eq!(small.pixels, vec![10, 20, 30, 30, 40, 50]);
        assert_eq!(average::<4>(&[bits.clone(), bits].concat(), (2, 2), 2.0, [2, 1, 0]).pixels, vec![20, 30, 40]);
    }
    #[test]
    fn a_picture_is_a_real_png() {
        let file = png(&Picture { width: 2, height: 1, pixels: vec![9; 6] }).unwrap();
        assert_eq!(&file[1..4], b"PNG");
    }
}
