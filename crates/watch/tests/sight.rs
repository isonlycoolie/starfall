use starfall_watch::frame::{Area, Frame};
use starfall_watch::trail::{
    change::*, glyphs::Glyphs, hash::*, homography, motion::Motion, periodic, shots::Shots, things, track,
};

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

#[test]
fn hashes_survive_noise_and_tell_pictures_apart() {
    let a = texture(120, 90, (0, 0));
    let mut noisy = a.clone();
    noisy.rgb.iter_mut().step_by(7).for_each(|p| *p = p.saturating_add(9));
    let other = texture(120, 90, (37, 51));
    assert!(hamming(phash(&a.grey()), phash(&noisy.grey())) <= 6);
    assert!(hamming(dhash(&a.grey()), dhash(&noisy.grey())) <= 8);
    assert!(hamming(phash(&a.grey()), phash(&other.grey())) > 12);
}

#[test]
fn a_new_scene_is_a_cut_and_a_pan_is_not() {
    let mut shots = Shots::default();
    let mut green = Frame::blank(160, 90, 0.0);
    green.fill(Area { left: 0, top: 0, right: 160, bottom: 90 }, [40, 140, 50]);
    let mut dark = green.clone();
    dark.fill(Area { left: 0, top: 0, right: 160, bottom: 90 }, [20, 20, 30]);
    let mut blue = green.clone();
    blue.fill(Area { left: 0, top: 0, right: 160, bottom: 90 }, [90, 90, 120]);
    assert!(!shots.step(&green, &green.grey(), 0.0));
    assert!(shots.step(&dark, &dark.grey(), 0.0));
    assert!(shots.step(&blue, &blue.grey(), 0.0), "same brightness, other colours");
    let (a, b) = (texture(160, 90, (0, 0)), texture(160, 90, (6, 3)));
    shots.step(&a, &a.grey(), 0.0);
    assert!(!shots.step(&b, &b.grey(), 0.9), "the same picture moved is a pan");
}

#[test]
fn a_wave_of_two_hertz_is_found_as_two_hertz() {
    let path: Vec<f64> =
        (0..150).map(|i| 100.0 + 20.0 * (2.0 * std::f64::consts::PI * 2.0 * i as f64 / 30.0).sin()).collect();
    let hz = periodic::frequency(&path, 30.0).unwrap();
    assert!((hz - 2.0).abs() < 0.25, "{hz}");
    assert_eq!(periodic::frequency(&(0..150).map(|i| i as f64).collect::<Vec<_>>(), 30.0), None);
}

#[test]
fn a_homography_is_found_despite_wrong_pairs() {
    let truth = [1.2, 0.1, 30.0, -0.05, 0.9, 12.0, 0.0004, 0.0002, 1.0];
    let mut pairs: Vec<_> = (0..40)
        .map(|i| {
            let p = ((i * 37 % 300) as f64, (i * 53 % 200) as f64);
            (p, homography::apply(&truth, p))
        })
        .collect();
    (0..8).for_each(|i| pairs[i * 5].1 = (500.0 + i as f64, 3.0));
    let (h, agree) = homography::robust(&pairs, 1.0, 300).unwrap();
    assert_eq!(agree.len(), 32);
    let (x, y) = homography::apply(&h, (150.0, 100.0));
    let (u, v) = homography::apply(&truth, (150.0, 100.0));
    assert!((x - u).abs() < 0.01 && (y - v).abs() < 0.01);
}

#[test]
fn a_font_is_learned_once_and_read_after() {
    let draw = |text: &str| {
        let font: [[u8; 5]; 3] = [[7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [0, 0, 7, 0, 0]];
        let mut f = Frame::blank(60, 30, 0.0);
        for (n, ch) in text.chars().enumerate() {
            let g = font[match ch {
                '0' => 0,
                '1' => 1,
                _ => 2,
            }];
            for (row, bits) in g.iter().enumerate() {
                (0..3).filter(|c| bits >> (2 - c) & 1 == 1).for_each(|c| {
                    let (x, y) = (4 + n * 16 + c * 4, 4 + row * 4);
                    f.fill(Area { left: x, top: y, right: x + 4, bottom: y + 4 }, [255; 3]);
                });
            }
        }
        f.grey()
    };
    let mut glyphs = Glyphs::default();
    assert!(glyphs.teach(&draw("0-1"), "0-1"));
    assert_eq!(glyphs.read(&draw("1-0")), Some(("1-0".into(), 1.0)));
    assert_eq!(glyphs.read(&draw("10")).map(|r| r.0), Some("10".into()));
}
