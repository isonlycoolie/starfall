//! Many moments of a watch as one picture, the way a person flips through stills: small, in order, left to right and
//! then down. One picture costs the AI far less than many, and shows how things went.
use super::{shrink, Picture, Sight};
use base64::{engine::general_purpose::STANDARD, Engine};

/// Each moment fits in this, and so many go in a row.
const CELL: (i32, i32) = (320, 180);
const ROW: usize = 4;
/// The most a sheet holds.
pub const MOST: usize = 8;

/// Small enough to keep many of, and to go in a sheet as it is.
pub fn small(p: Picture) -> Picture {
    let by = (p.width as f64 / CELL.0 as f64).max(p.height as f64 / CELL.1 as f64).max(1.0);
    shrink::shrink(p, by)
}

/// Up to `MOST` of them, spread over all, the first and the last always among them. Returns which were taken.
pub fn choose(count: usize) -> Vec<usize> {
    if count <= MOST {
        return (0..count).collect();
    }
    let mut at: Vec<usize> = (0..MOST).map(|i| i * (count - 1) / (MOST - 1)).collect();
    at.dedup();
    at
}

pub fn sheet(moments: &[&Picture]) -> Result<Sight, String> {
    grid(moments, CELL, ROW, 1.0)
}

/// Moments in cells of `cell`, `row` to a row; `shrunk` is how many pixels of the window one of a cell stands for.
pub fn grid(moments: &[&Picture], cell: (i32, i32), row: usize, shrunk: f64) -> Result<Sight, String> {
    let (cols, rows) = (moments.len().clamp(1, row), moments.len().div_ceil(row).max(1));
    let (width, height) = (cell.0 * cols as i32, cell.1 * rows as i32);
    let mut pixels = vec![24u8; (width * height * 3) as usize];
    for (i, p) in moments.iter().enumerate() {
        let (left, top) = ((i % row) as i32 * cell.0, (i / row) as i32 * cell.1);
        for y in 0..p.height.min(cell.1) {
            let from = (y * p.width * 3) as usize;
            let to = (((top + y) * width + left) * 3) as usize;
            let n = (p.width.min(cell.0) * 3) as usize;
            pixels[to..to + n].copy_from_slice(&p.pixels[from..from + n]);
        }
    }
    let png = shrink::png(&Picture { width, height, pixels })?;
    Ok(Sight {
        png: STANDARD.encode(png),
        width,
        height,
        window: 0,
        shift: Default::default(),
        of: None,
        shrunk,
        pixels: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spreads_the_moments_over_the_whole_watch() {
        assert_eq!(choose(3), vec![0, 1, 2]);
        let at = choose(100);
        assert_eq!((at.len(), at[0], at[MOST - 1]), (MOST, 0, 99));
    }

    #[test]
    fn lays_moments_out_in_rows() {
        let still = Picture { width: 320, height: 180, pixels: vec![200; 320 * 180 * 3] };
        let s = sheet(&[&still; 6]).unwrap();
        assert_eq!((s.width, s.height), (1280, 360));
    }
}
