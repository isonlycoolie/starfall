//! Things against the background, and the areas the plan reads, each with its font codebook and its model.
use super::*;

/// Pictures wider than this are shrunk before things are found in them.
const THINGS_WIDTH: usize = 320;

impl Watcher {
    /// Things against the background; a cut or a pan means the background has to be learned again.
    pub(super) fn follow(&mut self, grey: &Grey, again: bool, dt: f64) {
        let by = (grey.width / THINGS_WIDTH).max(1);
        let small = if by > 1 { grey.shrink(by) } else { grey.clone() };
        match &mut self.background {
            Some(b) if !again => {
                let mask = b.foreground(&small, 30.0, 0.05);
                let scale = |t: Thing| Thing {
                    area: Area {
                        left: t.area.left * by,
                        top: t.area.top * by,
                        right: t.area.right * by,
                        bottom: t.area.bottom * by,
                    },
                    pixels: t.pixels * by * by,
                };
                let found: Vec<Thing> = things(&mask, small.width, small.height, 6).into_iter().map(scale).collect();
                self.tracker.step(&found, dt);
            }
            _ => self.background = Some(Background::new(&small)),
        }
    }

    /// Each area in the plan that changed is read with its font codebook. What the codebook does not know goes to
    /// the AI once, within the budget, and is learned from its answer. The model then decides what to believe.
    pub(super) fn read_areas(
        &mut self,
        f: &Frame,
        tiles: &Tiles,
        changed: &[usize],
        w: &mut World,
        oracle: &mut dyn Oracle,
    ) {
        for r in &mut self.readings {
            if !changed.iter().any(|&i| tiles.area(i).overlap(&r.area) > 0.0) {
                continue;
            }
            let crop = f.crop(r.area);
            let g = crop.grey();
            let text = match r.glyphs.read(&g) {
                Some((text, sure)) if sure >= 0.95 => Some(text),
                _ => {
                    let tokens = (crop.width * crop.height / 750) as u32 + 60;
                    let worth = self.budget.choose(f.time, vec![Moment { time: f.time, gain: 1.0, tokens }]);
                    if worth.is_empty() {
                        continue;
                    }
                    (self.stats.asked, self.stats.tokens) = (self.stats.asked + 1, self.stats.tokens + tokens);
                    let text = oracle.read(&crop);
                    text.iter().for_each(|t| _ = r.glyphs.teach(&g, t));
                    text
                }
            };
            if let Some((old, new)) = text.and_then(|t| r.counter.offer(&t)) {
                self.values.insert(r.name.clone(), new.clone());
                // The first reading is where it starts, not a change.
                if old.is_some() {
                    w.changed.push(r.name.clone());
                }
                self.timeline.add(Event { who: Some(r.name.clone()), ..Event::new(f.time, "value", &new) });
            }
        }
    }
}
