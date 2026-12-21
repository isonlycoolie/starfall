//! Speech pieces cut where a person would hear them, and what a speech model hears placed on the timeline.
use starfall_watch::echo::speech::{sound, tone, Heard, Listener, Pieces};
use starfall_watch::frame::Frame;
use starfall_watch::plan;
use starfall_watch::watcher::{Nobody, Watcher};

const RATE: u32 = 16_000;

/// Quiet hiss with loud bursts: (start, length) in seconds.
fn bursts(seconds: f64, at: &[(f64, f64)]) -> Vec<f32> {
    let mut x = 1u32;
    (0..(seconds * RATE as f64) as usize)
        .map(|i| {
            let t = i as f64 / RATE as f64;
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let hiss = (x >> 9) as f32 / (1u32 << 23) as f32 - 0.5;
            let on = at.iter().any(|&(s, l)| t >= s && t < s + l);
            0.004 * hiss + if on { 0.3 * (t as f32 * 2.0 * std::f32::consts::PI * 300.0).sin() } else { 0.0 }
        })
        .collect()
}

#[test]
fn pieces_begin_where_the_sound_does_and_a_click_is_not_one() {
    let sound = bursts(8.0, &[(1.0, 1.2), (3.0, 0.05), (4.5, 2.0)]);
    let mut pieces = Pieces::new(RATE);
    let found: Vec<(f64, f64)> =
        sound.chunks(640).flat_map(|c| pieces.push(c)).map(|(t, s)| (t, s.len() as f64 / RATE as f64)).collect();
    assert_eq!(found.len(), 2, "{found:?}");
    assert!((found[0].0 - 1.0).abs() < 0.03 && (found[1].0 - 4.5).abs() < 0.03, "{found:?}");
    assert!((found[0].1 - 1.6).abs() < 0.05, "a piece holds its sound and the quiet that ended it: {found:?}");
}

#[test]
fn the_models_labels_read_as_a_person_says_them() {
    assert_eq!((tone("<|HAPPY|>"), tone("NEUTRAL"), tone("EMO_UNKNOWN")), (Some("happy"), None, None));
    assert_eq!((sound("Laughter"), sound("<|BGM|>"), sound("Speech")), (Some("laughter"), Some("music"), None));
}

/// Says the same for every piece: a line, cheerfully, then laughs.
struct Model(usize);

impl Listener for Model {
    fn listen(&mut self, samples: &[f32], _: u32) -> Option<Heard> {
        self.0 += 1;
        let (words, sound) = if self.0 == 2 { ("", "Laughter") } else { ("Get me the paper", "Speech") };
        Some(Heard { words: words.into(), language: "en".into(), tone: "HAPPY".into(), sound: sound.into() })
            .filter(|_| !samples.is_empty())
    }
}

#[test]
fn what_is_heard_is_on_the_timeline_and_a_laugh_fires_the_plan() {
    let p = plan::parse("when sound \"laughter\" note \"laughed\"").unwrap();
    let mut w = Watcher::new(&p, RATE);
    w.listen_with(Box::new(Model(0)));
    let sound = bursts(8.0, &[(1.0, 1.0), (3.0, 1.0), (5.0, 1.0)]);
    for (i, piece) in sound.chunks(640).enumerate() {
        w.hear(piece);
        w.see(&Frame::blank(8, 8, i as f64 * 0.04), &mut Nobody);
    }
    let at = |kind: &str| w.timeline.of(kind).map(|e| (e.time * 10.0).round() / 10.0).collect::<Vec<f64>>();
    assert_eq!(at("said"), vec![1.0, 5.0]);
    assert_eq!(at("tone"), vec![1.0, 3.0, 5.0]);
    assert_eq!(at("laughter"), vec![3.0]);
    assert_eq!(at("laughed"), vec![3.0]);
    assert_eq!(w.timeline.of("said").next().unwrap().words, "Get me the paper");
}
