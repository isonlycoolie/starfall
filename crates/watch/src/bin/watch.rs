//! starfall-watch synth [seconds]                      a made-up match with known truth: found, missed, speed, size
//! starfall-watch replay video.y4m [sound.wav] [plan]  any video through the same ladder, with its speed
use starfall_watch::ask::{holes, shapes};
use starfall_watch::frame::Frame;
use starfall_watch::memory::timeline::clock;
use starfall_watch::plan;
use starfall_watch::replay::{wav, Y4m};
use starfall_watch::synth::{Match, FPS, RATE};
use starfall_watch::watcher::{Nobody, Oracle, Watcher};
use std::time::Instant;

const MATCH_PLAN: &str = r#"
watch window
area "score" 6,6 60,32 counts
track things text sounds
keep data
keep crops around events 2s 2s
when "score" changes note "goal" "Goal: {score}"
when sound "whistle" note "whistle"
when sound "horn" note "horn"
"#;

/// Stands in for the AI in the made-up match: it reads a crop from the truth.
struct Truth<'a>(&'a Match, f64);

impl Oracle for Truth<'_> {
    fn read(&mut self, _: &Frame) -> Option<String> {
        Some(self.0.score_at(self.1))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("synth") => synth(args.get(1).and_then(|s| s.parse().ok()).unwrap_or(600.0)),
        Some("replay") if args.len() > 1 => replay(&args[1..]),
        _ => {
            eprintln!("starfall-watch synth [seconds] | replay video.y4m [sound.wav] [plan.txt]");
            2
        }
    };
    std::process::exit(code)
}

/// Every truth time must have one found time within `within` seconds, and nothing else may be found.
fn compare(name: &str, truth: &[f64], found: &[f64], within: f64) -> bool {
    let hit = truth.iter().filter(|t| found.iter().any(|f| (f - *t).abs() <= within)).count();
    let extra = found.iter().filter(|f| !truth.iter().any(|t| (*f - t).abs() <= within)).count();
    let worst =
        truth.iter().filter_map(|t| found.iter().map(|f| (f - t).abs()).min_by(f64::total_cmp)).fold(0.0, f64::max);
    let ok = hit == truth.len() && extra == 0;
    println!(
        "{name:<9} {hit}/{} found, {extra} extra, worst {:.3} s  {}",
        truth.len(),
        worst,
        if ok { "RIGHT" } else { "WRONG" }
    );
    if !ok {
        let show = |v: &[f64]| v.iter().map(|t| format!("{t:.2}")).collect::<Vec<_>>().join(" ");
        println!("          truth {}\n          found {}", show(truth), show(found));
    }
    ok
}

fn synth(seconds: f64) -> i32 {
    let m = Match::new(seconds);
    let plan = plan::parse(MATCH_PLAN).expect("the match plan reads");
    let mut w = Watcher::new(&plan, RATE);
    w.learn_sound("whistle", &Match::whistle(), RATE);
    w.learn_sound("horn", &Match::horn(), RATE);
    let (sound, step) = (m.sound(), (RATE as f64 / FPS) as usize);
    let start = Instant::now();
    for i in 0..m.frames() {
        w.hear(&sound[i * step..((i + 1) * step).min(sound.len())]);
        let f = m.frame(i);
        w.see(&f, &mut Truth(&m, f.time));
    }
    let took = start.elapsed().as_secs_f64();
    let times = |kind: &str| w.timeline.of(kind).map(|e| e.time).collect::<Vec<f64>>();
    println!(
        "A made-up match of {}, {} frames, watched in {took:.1} s ({:.0} frames a second)\n",
        clock(seconds),
        w.stats.frames,
        w.stats.frames as f64 / took
    );
    let mut ok = compare("goals", &m.truth.goals, &times("goal"), 0.05);
    ok &= compare("whistles", &m.truth.whistles, &times("whistle"), 0.2);
    ok &= compare("horns", &m.truth.goals, &times("horn"), 0.2);
    ok &= compare("cuts", &m.truth.cuts, &times("cut"), 0.05);
    let scores_right = (0..m.frames()).step_by(25).all(|i| {
        let t = i as f64 / FPS;
        w.timeline.value_at("score", t) == Some(m.score_at(t).as_str())
    });
    println!("score     read right every second: {}", if scores_right { "RIGHT" } else { "WRONG" });
    ok &= scores_right;
    report(&w, seconds);
    let areas = w.areas();
    let questions = [
        ("how many goals", "goal: 3".to_string()),
        ("When was the second goal?", format!("The second goal was at {}.", clock(m.truth.goals[1]))),
        ("what was the score at 1:00", format!("The score at 1:00 was {}.", m.score_at(60.0))),
        ("who scored the second goal", String::new()),
    ];
    println!("\nLevel 0, starfall alone:");
    for (q, want) in questions {
        let t = Instant::now();
        let got = shapes::ask(q, &w.timeline, &areas);
        let right = if want.is_empty() { got.is_none() } else { got.as_deref() == Some(want.as_str()) };
        println!(
            "  {q:<30} -> {:<36} {:>6.3} ms  {}",
            got.as_deref().unwrap_or("(goes up to the AI)"),
            t.elapsed().as_secs_f64() * 1000.0,
            if right { "RIGHT" } else { "WRONG" }
        );
        ok &= right;
    }
    let hole = "There were {how many goal}; the last came at {time of the last goal}, making it {score at 9:59}.";
    println!("\nLevel 0.5, holes filled: {:?}", holes::fill(hole, &w.timeline, &areas));
    println!("\nWhat the AI is told the data holds:\n{}", holes::schema(&w.timeline, &areas, &[]));
    println!("{}", if ok { "ALL RIGHT" } else { "SOMETHING WAS WRONG" });
    if ok {
        0
    } else {
        1
    }
}

fn report(w: &Watcher, seconds: f64) {
    let s = &w.stats;
    println!(
        "\nframes    {} in all, {} still ({:.0}%), {} shifted, {} cuts",
        s.frames,
        s.still,
        100.0 * s.still as f64 / s.frames.max(1) as f64,
        s.shifted,
        s.cuts
    );
    println!(
        "time      sight {:.2} ms a frame, sound {:.2} ms a second of sound",
        s.sight_ms / s.frames.max(1) as f64,
        s.sound_ms / seconds.max(1e-9)
    );
    println!("AI        asked {} times, about {} tokens", s.asked, s.tokens);
    let pictures: usize = w.kept.iter().map(|(_, _, f)| f.rgb.len()).sum();
    println!(
        "kept      {} events, positions {} KB, {} pictures {} KB",
        w.timeline.events.len(),
        w.positions.bytes() / 1024,
        w.kept.len(),
        pictures / 1024
    );
}

fn replay(args: &[String]) -> i32 {
    let open = std::fs::File::open(&args[0]).map(std::io::BufReader::new);
    let Ok(mut video) = open.map_err(|e| e.to_string()).and_then(Y4m::open) else {
        eprintln!("{} is not a y4m file that can be read", args[0]);
        return 1;
    };
    let sound =
        args.iter().find(|a| a.ends_with(".wav")).and_then(|p| std::fs::read(p).ok()).and_then(|b| wav(&b).ok());
    let text = args.iter().find(|a| a.ends_with(".txt")).and_then(|p| std::fs::read_to_string(p).ok());
    let plan = match plan::parse(text.as_deref().unwrap_or("watch window\ntrack things")) {
        Ok(p) => p,
        Err(e) => return (eprintln!("{e}"), 1).1,
    };
    let rate = sound.as_ref().map_or(16000, |s| s.1);
    let mut w = Watcher::new(&plan, rate);
    let step = (rate as f64 / video.rate) as usize;
    let start = Instant::now();
    while let Some(Ok(f)) = video.next_frame() {
        if let Some((s, _)) = &sound {
            let at = w.stats.frames * step;
            w.hear(&s[at.min(s.len())..(at + step).min(s.len())]);
        }
        w.see(&f, &mut Nobody);
    }
    let took = start.elapsed().as_secs_f64();
    let seconds = w.stats.frames as f64 / video.rate;
    println!(
        "{} ({}x{}), {} of video watched in {took:.1} s: {:.0} frames a second, {:.1}x its own speed",
        args[0],
        video.width,
        video.height,
        clock(seconds),
        w.stats.frames as f64 / took,
        seconds / took
    );
    report(&w, seconds);
    println!("\n{}", w.timeline.text(0.0, f64::MAX).lines().take(30).collect::<Vec<_>>().join("\n"));
    0
}
