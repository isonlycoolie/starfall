use starfall_watch::ask::{holes, shapes};
use starfall_watch::belief::hmm::Hmm;
use starfall_watch::memory::{keep::Keep, timeline::*};
use starfall_watch::plan::{self, parse::*, rules::*};

const EYES: &str = r#"
watch camera
mark "Asha" left    mark "Juma" right
track faces
when "Juma" eyes open 0.5s   note "Juma opened his eyes"   say "Juma opened his eyes. Asha wins."   stop
when "Asha" eyes open for 0.5s   note "Asha opened her eyes"   say "Asha opened her eyes. Juma wins."   stop
until 5m
keep crops around events 2s 1s
"#;

#[test]
fn the_eyes_closed_plan_reads() {
    let p = plan::parse(EYES).unwrap();
    assert_eq!(p.source, Some(Source::Camera));
    assert_eq!(p.marks, vec![("Asha".into(), Place::Left), ("Juma".into(), Place::Right)]);
    assert_eq!((p.rules.len(), p.rules[0].hold, p.rules[1].hold), (2, 0.5, 0.5));
    assert_eq!(p.rules[0].when, Cond::State { who: "Juma".into(), what: "eyes open".into() });
    assert_eq!(p.rules[0].acts.last(), Some(&Act::Stop));
    assert_eq!((p.until, p.keep), (Some(Until::Time(300.0)), vec![Keep::Crops { before: 2.0, after: 1.0 }]));
    assert!(plan::parse("when \"x\" changes").unwrap_err().contains("line 1"));
    assert!(plan::parse("look at it").is_err());
}

/// The camera game, judged from eye openness per frame: believed through a hidden Markov model, then the rules.
#[test]
fn the_eyes_closed_game_is_judged_right() {
    let mut rules = Rules::new(plan::parse(EYES).unwrap().rules);
    let hmm = Hmm::sticky(2, 0.95);
    let (mut asha, mut juma) = (vec![0.5, 0.5], vec![0.5, 0.5]);
    let mut fired = vec![];
    for i in 0..400 {
        let t = i as f64 / 25.0;
        // Asha blinks open for two frames at 3 s; Juma opens his eyes at 10 s.
        let reading = |open: bool| if open { vec![0.1, 0.9] } else { vec![0.9, 0.1] };
        asha = hmm.step(&asha, &reading((75..77).contains(&i)));
        juma = hmm.step(&juma, &reading(i >= 250));
        let mut w = World { time: t, ..World::default() };
        for (who, b) in [("Asha", &asha), ("Juma", &juma)] {
            w.states.entry(who.into()).or_default().insert("eyes open".into(), b[1] > 0.95);
        }
        fired.extend(rules.step(&w));
    }
    assert_eq!(fired.len(), 1, "{fired:?}");
    let f = &fired[0];
    assert_eq!((f.who.as_deref(), f.say.as_deref(), f.stop), (Some("Juma"), Some("Juma opened his eyes. Asha wins."), true));
    assert!((f.time - 10.0).abs() < 0.2, "{}", f.time);
}

#[test]
fn a_rule_fires_once_while_it_holds_and_values_fill_in() {
    let p = plan::parse("area \"score\" 0,0 40,20 counts\nwhen \"score\" changes note \"goal\" \"Goal: {score}\"").unwrap();
    assert!(p.areas[0].2);
    let mut rules = Rules::new(p.rules);
    let mut w = World { time: 1.0, ..World::default() };
    w.values.insert("score".into(), "1-0".into());
    w.changed.push("score".into());
    let fired = rules.step(&w);
    assert_eq!((fired[0].kind.as_deref(), fired[0].words.as_str()), (Some("goal"), "Goal: 1-0"));
    w.changed.clear();
    assert!(rules.step(&w).is_empty());
}

