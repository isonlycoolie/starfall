//! One frame up the ladder: change, motion, cuts, things, areas read, then the rules.
use super::*;

impl Watcher {
    pub fn see(&mut self, f: &Frame, oracle: &mut dyn Oracle) {
        let start = Instant::now();
        self.stats.frames += 1;
        let dt = self.last_time.map_or(0.04, |l| (f.time - l).max(1e-3));
        self.last_time = Some(f.time);
        let tiles = Tiles::of(f);
        let changed = self.tiles.as_ref().map_or_else(|| (0..tiles.hashes.len()).collect(), |b| tiles.changed(b));
        let mut w = World {
            time: f.time,
            sounds: std::mem::take(&mut self.heard),
            loud: f.time < self.loud_until,
            ..World::default()
        };
        if changed.is_empty() {
            self.stats.still += 1;
            self.settle(&[], &tiles, &mut w);
        } else {
            let share = changed.len() as f64 / tiles.hashes.len() as f64;
            let grey = f.grey();
            let (mut clarity, mut moved) = (0.0, false);
            if let (Some(before), true) = (&self.grey, share > 0.3) {
                let s = self.motion.shift(before, &grey);
                (clarity, moved) = (s.clarity, s.clarity > 0.3 && (s.dx.abs() >= 1.0 || s.dy.abs() >= 1.0));
                self.stats.shifted += moved as usize;
            }
            // A shift explains the change only if something moved; a new colour in place is a new scene.
            w.cut = self.shots.step(f, &grey, if moved { clarity } else { 0.0 }) && share > 0.5;
            if w.cut {
                self.stats.cuts += 1;
                self.timeline.add(Event::new(f.time, "cut", ""));
            }
            self.follow(&grey, w.cut || moved, dt);
            self.read_areas(f, &tiles, &changed, &mut w, oracle);
            self.grey = Some(grey);
        }
        self.tiles = Some(tiles);
        if f.time + 1e-9 >= self.positions.start.unwrap_or(f.time) + self.positions_written() / self.positions.rate {
            let now: Vec<(u32, f64, f64)> =
                self.tracker.tracks.iter().filter(|t| t.seen >= 3).map(|t| (t.id, t.at().0, t.at().1)).collect();
            self.positions.push(f.time, &now);
        }
        // Kept pictures are at most 320 pixels wide: enough for the AI to see a moment, small enough to keep many.
        if let Some(r) = self.ring.as_mut().filter(|r| r.wants(f.time)) {
            let by = f.width.div_ceil(320);
            r.push(&if by > 1 { f.shrink(by) } else { f.clone() })
        }
        w.values = self.values.clone();
        self.act(&w);
        self.stats.sight_ms += start.elapsed().as_secs_f64() * 1000.0;
    }

    fn positions_written(&self) -> f64 {
        self.positions.samples() as f64
    }

    fn act(&mut self, w: &World) {
        for fired in self.rules.step(w) {
            if let Some(kind) = &fired.kind {
                self.timeline.add(Event {
                    time: fired.time,
                    kind: kind.clone(),
                    who: fired.who.clone(),
                    words: fired.words.clone(),
                    sure: 1.0,
                });
                if let Some(r) = &self.ring {
                    self.kept
                        .extend(r.since(fired.time - r.seconds).into_iter().map(|f| (f.time, kind.clone(), f.clone())));
                }
            }
            if let Some(s) = fired.say {
                self.said.push((fired.time, s))
            }
            self.keys.extend(fired.keys.into_iter().map(|k| (fired.time, k)));
            self.stopped |= fired.stop;
        }
    }
}
