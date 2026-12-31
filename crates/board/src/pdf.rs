//! The board as pages one can print or send: every stroke a line, so it stays sharp at any size.
use crate::ink::Colours;
use crate::pen::{Ink, P};
use crate::sheet::{Does, Item, Sheet, WIDE};

/// A4, in the points of a PDF.
const PAGE: (f32, f32) = (595.0, 842.0);
const EDGE: f32 = 34.0;

/// Where each page begins, so that no line is cut in two.
fn pages(sheet: &Sheet, high: f32) -> Vec<f32> {
    let mut parts: Vec<(f32, f32)> = sheet
        .items
        .iter()
        .filter(|i| matches!(i.does, Does::Ink(..)))
        .map(|i: &Item| (i.area.y, i.area.bottom()))
        .collect();
    parts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut starts = vec![0.0];
    let end = parts.iter().map(|p| p.1).fold(0.0, f32::max);
    while starts[starts.len() - 1] + high < end {
        let from = starts[starts.len() - 1];
        let mut cut = from + high;
        // Up to above whatever lies across it, unless that is larger than a page.
        while let Some(p) = parts.iter().find(|p| p.0 < cut - 0.5 && p.1 > cut && p.0 > from + high * 0.3) {
            cut = p.0
        }
        starts.push(cut)
    }
    starts
}

