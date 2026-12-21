//! Sound up its ladder: loudness every 10 ms, then the fingerprints of the sounds the AI named, twice a second over
//! the last three seconds. A sound is placed at the moment it began, not when it was recognised.
use super::*;

/// Seconds of sound searched each time, and how often.
const WINDOW: f64 = 3.0;
const EVERY: f64 = 0.5;

impl Watcher {
    pub fn hear(&mut self, samples: &[f32]) {
        let start = Instant::now();
        for l in self.level.push(samples) {
            if l.jump {
                self.loud_until = l.time + 1.0
            }
        }
        if self.library.is_empty() {
            return;
        }
        let s = resample(samples, self.rate, PRINT);
        self.since_search += s.len();
        self.audio.extend(s);
        if self.since_search as f64 >= EVERY * PRINT as f64 {
            self.since_search = 0;
            for found in self.library.find(&self.audio, PRINT) {
                let at = self.audio_start + found.at;
                if self.last_heard.get(&found.name).is_some_and(|&t| (at - t).abs() < 1.5) {
                    continue;
                }
                self.last_heard.insert(found.name.clone(), at);
                self.heard.push((found.name, at));
            }
            let most = (WINDOW * PRINT as f64) as usize;
            if self.audio.len() > most {
                let drop = self.audio.len() - most;
                self.audio.drain(..drop);
                self.audio_start += drop as f64 / PRINT as f64;
            }
        }
        self.stats.sound_ms += start.elapsed().as_secs_f64() * 1000.0;
    }
}
