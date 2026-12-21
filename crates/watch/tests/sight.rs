use starfall_watch::frame::{Area, Frame};
use starfall_watch::trail::{change::*, glyphs::Glyphs, hash::*, homography, motion::Motion, periodic, shots::Shots, things, track};

fn texture(w: usize, h: usize, shift: (usize, usize)) -> Frame {
    let mut f = Frame::blank(w, h, 0.0);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = ((x + 200 - shift.0) as u64, (y + 200 - shift.1) as u64);
            let n = (u * 2_654_435_761 ^ v * 40_503).wrapping_mul(0x9e37_79b9) >> 24 & 0xff;
            f.put(x, y, [n as u8, (n / 2) as u8, 255 - n as u8]);
        }
    }
    f
}

#[test]
fn a_still_frame_changes_no_tile_and_one_pixel_changes_one() {
    let a = texture(100, 70, (0, 0));
    let mut b = a.clone();
    assert!(Tiles::of(&b).changed(&Tiles::of(&a)).is_empty());
    b.put(40, 40, [1, 2, 3]);
    assert_eq!(Tiles::of(&b).changed(&Tiles::of(&a)), vec![Tiles::of(&a).cols + 1]);
}

#[test]
fn white_is_full_brightness_and_boxes_overlap_by_their_shared_part() {
    let mut f = Frame::blank(4, 4, 0.0);
    f.fill(Area { left: 0, top: 0, right: 4, bottom: 4 }, [255; 3]);
    assert!(f.grey().pixels.iter().all(|&p| p == 255));
    let (a, b) = (Area { left: 0, top: 0, right: 10, bottom: 10 }, Area { left: 5, top: 0, right: 15, bottom: 10 });
    assert!((a.overlap(&b) - 50.0 / 150.0).abs() < 1e-9);
}

#[test]
fn phase_correlation_finds_a_pan() {
    let (a, b) = (texture(256, 256, (0, 0)).grey(), texture(256, 256, (6, 4)).grey());
    let s = Motion::default().shift(&a, &b);
    assert!((s.dx - 6.0).abs() <= 2.0 && (s.dy - 4.0).abs() <= 2.0, "{s:?}");
    assert!(s.clarity > 0.3, "{s:?}");
}

#[test]
fn a_moving_square_is_one_thing_followed_with_its_speed() {
    let mut tracker = track::Tracker::default();
    let mut background = None;
    for i in 0..30 {
        let mut f = Frame::blank(200, 100, i as f64 / 25.0);
        f.fill(Area { left: 20 + i * 2, top: 40, right: 32 + i * 2, bottom: 52 }, [250, 250, 250]);
        let g = f.grey();
        let b = background.get_or_insert_with(|| Background::new(&Frame::blank(200, 100, 0.0).grey()));
        let found = things::things(&b.foreground(&g, 30.0, 0.0), 200, 100, 6);
        assert_eq!(found.len(), 1);
        tracker.step(&found, 0.04);
    }
    assert_eq!(tracker.tracks.len(), 1);
    let (vx, vy) = tracker.tracks[0].speed();
    assert!((vx - 50.0).abs() < 5.0 && vy.abs() < 5.0, "{vx} {vy}");
}

