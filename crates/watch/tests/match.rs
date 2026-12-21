//! A whole made-up match through the whole ladder: every goal, whistle and cut found, the score read right throughout.
use starfall_watch::frame::Frame;
use starfall_watch::plan;
use starfall_watch::synth::{Match, FPS, RATE};
use starfall_watch::watcher::{Oracle, Watcher};

struct Truth<'a>(&'a Match, f64, usize);

impl Oracle for Truth<'_> {
    fn read(&mut self, _: &Frame) -> Option<String> {
        self.2 += 1;
        Some(self.0.score_at(self.1))
    }
}

#[test]
fn a_two_minute_match_is_followed_completely() {
    let m = Match::new(120.0);
    let p = plan::parse(
        "area \"score\" 6,6 60,32 counts\nkeep crops around events 2s 2s\nwhen \"score\" changes note \"goal\" \"Goal: {score}\"\n\
         when sound \"whistle\" note \"whistle\"\nwhen \"score\" changes say \"Goal! {score}\"",
    )
    .unwrap();
    let mut w = Watcher::new(&p, RATE);
    w.learn_sound("whistle", &Match::whistle(), RATE);
    let (sound, step) = (m.sound(), (RATE as f64 / FPS) as usize);
    let mut asked = 0;
    for i in 0..m.frames() {
        w.hear(&sound[i * step..(i + 1) * step]);
        let f = m.frame(i);
        let mut ai = Truth(&m, f.time, 0);
        w.see(&f, &mut ai);
        asked += ai.2;
    }
    let near =
        |a: &[f64], b: &[f64], within: f64| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= within);
    let times = |kind: &str| w.timeline.of(kind).map(|e| e.time).collect::<Vec<_>>();
    assert!(near(&times("goal"), &m.truth.goals, 0.05), "{:?} {:?}", times("goal"), m.truth.goals);
    assert!(near(&times("whistle"), &m.truth.whistles, 0.2), "{:?}", times("whistle"));
    assert!(near(&times("cut"), &m.truth.cuts, 0.05), "{:?}", times("cut"));
    for s in 0..120 {
        assert_eq!(w.timeline.value_at("score", s as f64), Some(m.score_at(s as f64).as_str()), "at {s} s");
    }
    assert_eq!(w.said.len(), 3);
    // The AI read the score's font only for letters it had not seen: 0 and -, 1, 2.
    assert_eq!(asked, 3);
    assert!(w.stats.still > 0 || w.stats.frames == m.frames());
    assert!(!w.kept.is_empty() && w.positions.bytes() > 0);
}

#[test]
fn without_any_reader_the_score_area_still_marks_every_goal() {
    let m = Match::new(120.0);
    let p = plan::parse("area \"score\" 6,6 60,32\nwhen \"score\" changes note \"goal\"").unwrap();
    let mut w = Watcher::new(&p, RATE);
    for i in 0..m.frames() {
        w.see(&m.frame(i), &mut starfall_watch::watcher::Nobody);
    }
    let goals: Vec<f64> = w.timeline.of("goal").map(|e| e.time).collect();
    assert_eq!(goals.len(), 3, "{goals:?}");
    assert!(goals.iter().zip(&m.truth.goals).all(|(g, t)| (g - t).abs() < 0.1), "{goals:?} {:?}", m.truth.goals);
    assert_eq!(w.stats.asked, 0);
}
