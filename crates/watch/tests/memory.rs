use starfall_watch::frame::{Area, Frame};
use starfall_watch::memory::{keep::*, positions::Positions, timeline::*};
use starfall_watch::replay::{wav, Y4m};

#[test]
fn clocks_read_and_write() {
    assert_eq!((clock(42.0), clock(3790.0)), ("0:42".into(), "1:03:10".into()));
    assert_eq!(
        (parse_clock("63:10"), parse_clock("1:05:12"), parse_clock("45")),
        (Some(3790.0), Some(3912.0), Some(2700.0))
    );
    assert_eq!(parse_clock("1:75"), None);
}

#[test]
fn the_timeline_keeps_order_and_knows_values_at_any_time() {
    let mut t = Timeline::default();
    t.add(Event { who: Some("score".into()), ..Event::new(10.0, "value", "1-0") });
    t.add(Event::new(10.0, "goal", "Goal: 1-0"));
    t.add(Event::new(4.0, "whistle", "whistle"));
    assert_eq!(t.events[0].kind, "whistle");
    assert_eq!((t.value_at("score", 9.9), t.value_at("score", 10.0)), (None, Some("1-0")));
    assert_eq!(t.kinds().len(), 3);
    assert_eq!(t.text(0.0, 60.0).lines().last(), Some("0:10 goal: Goal: 1-0"));
}

#[test]
fn positions_come_back_exactly_and_take_little_room() {
    let mut p = Positions::new(10.0);
    let at = |s: usize| {
        (0..23)
            .map(|k| (k as u32, 50.0 + k as f64 * 3.0 + s as f64 * 0.3, 20.0 + (s as f64 * 0.1).sin() * 9.0))
            .collect::<Vec<_>>()
    };
    (0..54_000).for_each(|s| p.push(s as f64 / 10.0, &at(s)));
    for s in [0, 1, 99, 100, 4321, 53_999] {
        let (got, want) = (p.at(s as f64 / 10.0), at(s));
        assert!(got
            .iter()
            .zip(&want)
            .all(|(g, w)| g.0 == w.0 && (g.1 - w.1).abs() < 0.051 && (g.2 - w.2).abs() < 0.051));
    }
    // 23 things, 10 times a second, 90 minutes.
    assert!(p.bytes() < 5_000_000, "{}", p.bytes());
}

#[test]
fn the_ring_holds_the_last_seconds_and_stills_keep_each_picture_once() {
    let mut ring = Ring::new(2.0, 5.0);
    (0..100).for_each(|i| ring.push(&Frame::blank(4, 4, i as f64 / 25.0)));
    let held = ring.since(0.0);
    assert!(held.len() <= 11 && held[0].time >= 1.79);
    let mut stills = Stills::default();
    let mut slide = Frame::blank(64, 48, 0.0);
    assert!(stills.offer(&slide) && !stills.offer(&slide));
    slide.fill(Area { left: 0, top: 0, right: 32, bottom: 48 }, [255; 3]);
    assert!(stills.offer(&slide));
}

#[test]
fn y4m_and_wav_files_are_read() {
    let mut file = b"YUV4MPEG2 W4 H2 F25:1 C420jpeg\nFRAME\n".to_vec();
    file.extend([235u8; 8]);
    file.extend([128u8; 4]);
    let mut v = Y4m::open(&file[..]).unwrap();
    let f = v.next_frame().unwrap().unwrap();
    assert_eq!((f.width, f.height, v.rate), (4, 2, 25.0));
    assert!(f.rgb.iter().all(|&c| c >= 254));
    assert!(v.next_frame().is_none());
    let mut w = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\x80\x3e\0\0\0\0\0\0\x04\0\x10\0data\x08\0\0\0".to_vec();
    w.extend([0x00, 0x40, 0x00, 0x40, 0x00, 0xc0, 0x00, 0x00]);
    let (samples, rate) = wav(&w).unwrap();
    assert_eq!((samples, rate), (vec![0.5, -0.25], 16000));
}
