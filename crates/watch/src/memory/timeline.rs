//! The first layer of memory: every event, line spoken, sound and cut, with its time.

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub time: f64,
    /// What sort of event, as the watch plan named it: "goal", "cut", "whistle".
    pub kind: String,
    pub who: Option<String>,
    pub words: String,
    /// How sure, from 0 to 1.
    pub sure: f32,
}

impl Event {
    pub fn new(time: f64, kind: &str, words: &str) -> Event {
        Event { time, kind: kind.into(), who: None, words: words.into(), sure: 1.0 }
    }
    pub fn line(&self) -> String {
        let who = self.who.as_ref().map(|w| format!(" ({w})")).unwrap_or_default();
        let words =
            if self.words.is_empty() || self.words == self.kind { String::new() } else { format!(": {}", self.words) };
        format!("{} {}{who}{words}", clock(self.time), self.kind)
    }
}

/// Seconds as m:ss, or h:mm:ss past an hour.
pub fn clock(t: f64) -> String {
    let s = t.max(0.0).round() as u64;
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", s / 60 % 60, s % 60),
    }
}

/// "63:10", "1:05:12" or "45" (minutes) as seconds.
pub fn parse_clock(s: &str) -> Option<f64> {
    let parts: Vec<f64> = s.split(':').map(|p| p.parse::<f64>().ok()).collect::<Option<_>>()?;
    match parts[..] {
        [m] => Some(m * 60.0),
        [m, s] if s < 60.0 => Some(m * 60.0 + s),
        [h, m, s] if m < 60.0 && s < 60.0 => Some(h * 3600.0 + m * 60.0 + s),
        _ => None,
    }
}

#[derive(Default, Debug)]
pub struct Timeline {
    pub events: Vec<Event>,
}

impl Timeline {
    /// Keeps them in order of time, since a sound may be placed a little after the frame that follows it.
    pub fn add(&mut self, e: Event) {
        let at = self.events.partition_point(|x| x.time <= e.time);
        self.events.insert(at, e);
    }
    pub fn of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Event> + 'a {
        self.events.iter().filter(move |e| e.kind == kind)
    }
    pub fn between(&self, from: f64, to: f64) -> Vec<&Event> {
        self.events.iter().filter(|e| e.time >= from && e.time <= to).collect()
    }
    /// What an area showed at `t`: its last value event at or before then.
    pub fn value_at(&self, area: &str, t: f64) -> Option<&str> {
        let values = self.events.iter().filter(|e| e.kind == "value" && e.who.as_deref() == Some(area));
        values.take_while(|e| e.time <= t + 1e-9).last().map(|e| e.words.as_str())
    }
    /// Every kind of event, with how often it happened, most often first.
    pub fn kinds(&self) -> Vec<(String, usize)> {
        let mut k: Vec<(String, usize)> = vec![];
        for e in &self.events {
            match k.iter_mut().find(|(n, _)| *n == e.kind) {
                Some((_, c)) => *c += 1,
                None => k.push((e.kind.clone(), 1)),
            }
        }
        k.sort_by_key(|&(_, c)| std::cmp::Reverse(c));
        k
    }
    pub fn search(&self, words: &str) -> Vec<&Event> {
        let w = words.to_lowercase();
        self.events.iter().filter(|e| e.words.to_lowercase().contains(&w) || e.kind.contains(&w)).collect()
    }
    pub fn text(&self, from: f64, to: f64) -> String {
        self.between(from, to).iter().map(|e| e.line() + "\n").collect()
    }
}
