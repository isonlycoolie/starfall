//! The rules of a watch plan, checked every frame against what was seen and heard. A rule fires once when its
//! condition has held long enough, and again only after the condition has stopped holding.
use super::parse::{Act, Cond, Rule};
use std::collections::HashMap;

/// What is known at one moment, as the rules see it.
#[derive(Clone, Debug, Default)]
pub struct World {
    pub time: f64,
    /// Someone's states by name: "Juma" -> "eyes open" -> true.
    pub states: HashMap<String, HashMap<String, bool>>,
    pub values: HashMap<String, String>,
    /// Areas whose believed value changed in this frame.
    pub changed: Vec<String>,
    /// Sounds known again in this step, with the time each began.
    pub sounds: Vec<(String, f64)>,
    pub places: HashMap<String, (f64, f64)>,
    pub appeared: Vec<String>,
    pub gone: Vec<String>,
    pub cut: bool,
    pub loud: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fired {
    pub time: f64,
    pub kind: Option<String>,
    pub who: Option<String>,
    pub words: String,
    pub say: Option<String>,
    pub keys: Vec<String>,
    pub stop: bool,
}

fn holds(c: &Cond, w: &World) -> bool {
    match c {
        Cond::State { who, what } => w.states.get(who).and_then(|s| s.get(what)).copied().unwrap_or(false),
        Cond::Changes(a) => w.changed.contains(a),
        Cond::Sound(s) => w.sounds.iter().any(|(n, _)| n == s),
        Cond::Near { a, b, distance } => match (w.places.get(a), w.places.get(b)) {
            (Some(p), Some(q)) => (p.0 - q.0).hypot(p.1 - q.1) <= *distance,
            _ => false,
        },
        Cond::Appears(n) => w.appeared.contains(n),
        Cond::Gone(n) => w.gone.contains(n),
        Cond::Cut => w.cut,
        Cond::Loud => w.loud,
        Cond::And(a, b) => holds(a, w) && holds(b, w),
    }
}

/// When it really happened: a sound began before the frame in which it was recognised.
fn moment(c: &Cond, w: &World) -> Option<f64> {
    match c {
        Cond::Sound(s) => w.sounds.iter().find(|(n, _)| n == s).map(|&(_, t)| t),
        Cond::And(a, b) => moment(a, w).or_else(|| moment(b, w)),
        _ => None,
    }
}

fn who(c: &Cond) -> Option<String> {
    match c {
        Cond::State { who, .. } | Cond::Appears(who) | Cond::Gone(who) | Cond::Near { a: who, .. } => Some(who.clone()),
        Cond::And(a, b) => who(a).or_else(|| who(b)),
        _ => None,
    }
}

/// `{score}` becomes the score's value now.
pub fn fill(text: &str, w: &World) -> String {
    let mut out = text.to_string();
    for (k, v) in &w.values {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

pub struct Rules {
    rules: Vec<(Rule, Option<f64>, bool)>,
}

impl Rules {
    pub fn new(rules: Vec<Rule>) -> Rules {
        Rules { rules: rules.into_iter().map(|r| (r, None, false)).collect() }
    }
    pub fn step(&mut self, w: &World) -> Vec<Fired> {
        let mut out = vec![];
        for (rule, since, fired) in &mut self.rules {
            if !holds(&rule.when, w) {
                (*since, *fired) = (None, false);
                continue;
            }
            let start = *since.get_or_insert(w.time);
            if *fired || w.time - start + 1e-9 < rule.hold {
                continue;
            }
            *fired = true;
            let mut f = Fired {
                time: moment(&rule.when, w).unwrap_or(start),
                kind: None,
                who: who(&rule.when),
                words: String::new(),
                say: None,
                keys: vec![],
                stop: false,
            };
            for act in &rule.acts {
                match act {
                    Act::Note { kind, words } => (f.kind, f.words) = (Some(fill(kind, w)), fill(words, w)),
                    Act::Say(s) => f.say = Some(fill(s, w)),
                    Act::Key(k) => f.keys.push(k.clone()),
                    Act::Stop => f.stop = true,
                }
            }
            out.push(f);
        }
        out
    }
}
