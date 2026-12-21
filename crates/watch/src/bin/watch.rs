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
    let worst = truth.iter().filter_map(|t| found.iter().map(|f| (f - t).abs()).min_by(f64::total_cmp)).fold(0.0, f64::max);
    let ok = hit == truth.len() && extra == 0;
    println!("{name:<9} {hit}/{} found, {extra} extra, worst {:.3} s  {}", truth.len(), worst, if ok { "RIGHT" } else { "WRONG" });
    ok
}

