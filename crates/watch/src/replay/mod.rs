//! Reading what ffmpeg makes from any file, so every test plays the same way, with no camera and no person:
//! `ffmpeg -i film.mp4 -vf scale=640:-2 film.y4m` and `ffmpeg -i film.mp4 -ac 1 -ar 16000 film.wav`.
use crate::frame::Frame;
use std::io::BufRead;

pub struct Y4m<R: BufRead> {
    r: R,
    pub width: usize,
    pub height: usize,
    pub rate: f64,
    index: usize,
}

impl<R: BufRead> Y4m<R> {
    pub fn open(mut r: R) -> Result<Self, String> {
        let mut head = String::new();
        r.read_line(&mut head).map_err(|e| e.to_string())?;
        let mut parts = head.split_whitespace();
        if parts.next() != Some("YUV4MPEG2") {
            return Err("not a y4m file".into());
        }
        let (mut width, mut height, mut rate) = (0, 0, 25.0);
        for p in parts {
            let (k, v) = p.split_at(1);
            match k {
                "W" => width = v.parse().map_err(|_| "bad width")?,
                "H" => height = v.parse().map_err(|_| "bad height")?,
                "F" => {
                    let (a, b) = v.split_once(':').ok_or("bad rate")?;
                    rate = a.parse::<f64>().map_err(|_| "bad rate")? / b.parse::<f64>().map_err(|_| "bad rate")?;
                }
                "C" if !v.starts_with("420") => return Err(format!("only 4:2:0 colour is read, not {v}")),
                _ => {}
            }
        }
        Ok(Y4m { r, width, height, rate, index: 0 })
    }
    /// The next frame, turned from YUV (as video stores it) into RGB.
    pub fn next_frame(&mut self) -> Option<Result<Frame, String>> {
        let mut line = String::new();
        if self.r.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let (w, h) = (self.width, self.height);
        let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
        let mut yuv = vec![0u8; w * h + 2 * cw * ch];
        if let Err(e) = self.r.read_exact(&mut yuv) {
            return Some(Err(e.to_string()));
        }
        let (y, rest) = yuv.split_at(w * h);
        let (u, v) = rest.split_at(cw * ch);
        let mut rgb = Vec::with_capacity(w * h * 3);
        for row in 0..h {
            for col in 0..w {
                let c = (row / 2) * cw + col / 2;
                let (l, cb, cr) = (1.164 * (y[row * w + col] as f32 - 16.0), u[c] as f32 - 128.0, v[c] as f32 - 128.0);
                let clamp = |x: f32| x.round().clamp(0.0, 255.0) as u8;
                rgb.extend([clamp(l + 1.596 * cr), clamp(l - 0.392 * cb - 0.813 * cr), clamp(l + 2.017 * cb)]);
            }
        }
        let time = self.index as f64 / self.rate;
        self.index += 1;
        Some(Ok(Frame { width: w, height: h, rgb, time }))
    }
}

/// A WAV file of 16-bit samples, mixed down to one channel, and its rate.
pub fn wav(bytes: &[u8]) -> Result<(Vec<f32>, u32), String> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a wav file".into());
    }
    let (mut at, mut channels, mut rate, mut bits) = (12, 1usize, 16000u32, 16u16);
    let le16 = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
    let le32 = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    while at + 8 <= bytes.len() {
        let (id, size) = (&bytes[at..at + 4], le32(&bytes[at + 4..]) as usize);
        let body = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
        if id == b"fmt " && body.len() >= 16 {
            (channels, rate, bits) = (le16(&body[2..]) as usize, le32(&body[4..]), le16(&body[14..]));
        } else if id == b"data" {
            if bits != 16 {
                return Err(format!("only 16-bit sound is read, not {bits}-bit"));
            }
            let samples: Vec<f32> = body
                .chunks_exact(2 * channels.max(1))
                .map(|f| {
                    f.chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0).sum::<f32>()
                        / channels.max(1) as f32
                })
                .collect();
            return Ok((samples, rate));
        }
        at += 8 + size + size % 2;
    }
    Err("the wav file has no sound in it".into())
}
