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

pub fn pdf(sheet: &Sheet) -> Vec<u8> {
    let scale = (PAGE.0 - 2.0 * EDGE) / WIDE;
    let starts = pages(sheet, (PAGE.1 - 2.0 * EDGE) / scale);
    let colours = Colours { dark: false };
    let mut objects: Vec<Vec<u8>> = vec![];
    let kids: Vec<String> = (0..starts.len()).map(|i| format!("{} 0 R", 3 + 2 * i)).collect();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objects.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), kids.len()).into_bytes());
    for (i, from) in starts.iter().enumerate() {
        let to = starts.get(i + 1).copied().unwrap_or(f32::MAX);
        let mut ink = String::from("1 J 1 j\n");
        // The marker first, so that the words lie over it.
        for marker in [true, false] {
            for item in &sheet.items {
                let Does::Ink(strokes, _) = &item.does else { continue };
                if item.area.y < from - 0.5 || item.area.y >= to - 0.5 {
                    continue;
                }
                for s in strokes.iter().filter(|s| (s.ink == Ink::Marker) == marker) {
                    let (rgb, _) = colours.of(s.ink);
                    let [r, g, b] = rgb.map(|c| c as f32 / 255.0);
                    ink += &format!("{r:.2} {g:.2} {b:.2} RG {:.2} w\n", s.wide * scale);
                    for (n, p) in s.points().iter().enumerate() {
                        let at: P = (EDGE + p.0 * scale, PAGE.1 - EDGE - (p.1 - from) * scale);
                        ink += &format!("{:.1} {:.1} {}\n", at.0, at.1, if n == 0 { "m" } else { "l" })
                    }
                    ink += "S\n"
                }
            }
        }
        let page = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << >> /Contents {} 0 R >>",
            PAGE.0,
            PAGE.1,
            4 + 2 * i
        );
        objects.push(page.into_bytes());
        let small = miniz_oxide::deflate::compress_to_vec_zlib(ink.as_bytes(), 6);
        let mut stream = format!("<< /Length {} /Filter /FlateDecode >>\nstream\n", small.len()).into_bytes();
        stream.extend(small);
        stream.extend(b"\nendstream");
        objects.push(stream)
    }
    let mut out = b"%PDF-1.5\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut places = vec![];
    for (i, o) in objects.iter().enumerate() {
        places.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).bytes());
        out.extend(o);
        out.extend(b"\nendobj\n")
    }
    let table = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    places.iter().for_each(|p| out.extend(format!("{p:010} 00000 n \n").bytes()));
    out.extend(format!("trailer << /Size {} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n", objects.len() + 1).bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_board_becomes_pages() {
        let mut s = Sheet::new();
        (0..60).for_each(|i| s.add(&format!("text \"Line {i}\"")).unwrap());
        let pdf = pdf(&s);
        assert!(pdf.starts_with(b"%PDF") && pdf.ends_with(b"%%EOF\n"));
        let starts = pages(&s, 800.0);
        assert!(starts.len() > 2 && starts.windows(2).all(|w| w[1] > w[0]));
    }
}
