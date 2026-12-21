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
    assert_eq!(
        (f.who.as_deref(), f.say.as_deref(), f.stop),
        (Some("Juma"), Some("Juma opened his eyes. Asha wins."), true)
    );
    assert!((f.time - 10.0).abs() < 0.2, "{}", f.time);
}

#[test]
fn a_rule_fires_once_while_it_holds_and_values_fill_in() {
    let p =
        plan::parse("area \"score\" 0,0 40,20 counts\nwhen \"score\" changes note \"goal\" \"Goal: {score}\"").unwrap();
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

fn match_timeline() -> Timeline {
    let mut t = Timeline::default();
    for (time, score) in [(0.0, "0-0"), (120.0, "1-0"), (245.0, "1-1"), (420.0, "2-1")] {
        t.add(Event { who: Some("score".into()), ..Event::new(time, "value", score) });
        if time > 0.0 {
            t.add(Event { who: Some("red 9".into()), ..Event::new(time, "goal", &format!("Goal: {score}")) });
        }
    }
    t.add(Event::new(300.0, "booking", "yellow card"));
    t
}

#[test]
fn level_0_answers_only_questions_that_fit_exactly() {
    let (t, areas) = (match_timeline(), vec!["score".to_string()]);
    let ask = |q: &str| shapes::ask(q, &t, &areas);
    assert_eq!(ask("How many goals were there?").as_deref(), Some("goal: 3"));
    assert_eq!(ask("when was the second goal").as_deref(), Some("The second goal was at 4:05."));
    assert_eq!(ask("When was the last goal?").as_deref(), Some("The last goal was at 7:00."));
    assert_eq!(ask("what was the score at 5:00").as_deref(), Some("The score at 5:00 was 1-1."));
    assert_eq!(ask("score at minute 7").as_deref(), Some("The score at 7:00 was 2-1."));
    assert_eq!(ask("who scored the first goal").as_deref(), Some("red 9 (goal)."));
    assert!(ask("what happened at 5:00").unwrap().contains("yellow card"));
    for unfit in [
        "why did they lose",
        "how many corners",
        "when was the fifth goal",
        "who missed the first goal",
        "score at noon",
    ] {
        assert_eq!(ask(unfit), None, "{unfit}");
    }
}

#[test]
fn level_0_5_fills_the_ais_holes_or_sends_them_back() {
    let (t, areas) = (match_timeline(), vec!["score".to_string()]);
    let filled = holes::fill(
        "No: the booking at {time of the first booking} came after {how many goal} goals... at {score at 5:00}.",
        &t,
        &areas,
    );
    assert_eq!(filled, Ok("No: the booking at 5:00 came after 3 goals... at 1-1.".into()));
    assert_eq!(holes::fill("{time of the first corner}", &t, &areas), Err(vec!["time of the first corner".into()]));
    let schema = holes::schema(&t, &areas, &["red 9".into()]);
    assert!(schema.contains("goal (3)") && schema.contains("values: score") && schema.len() < 1500);
}
