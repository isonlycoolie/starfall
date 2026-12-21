use starfall_watch::echo::{fingerprint::Library, level::Level, spectrum::stft, sync, tempo};

const RATE: u32 = 16000;

fn tone(hz: f32, seconds: f32, amp: f32) -> Vec<f32> {
    (0..(seconds * RATE as f32) as usize)
        .map(|i| amp * (2.0 * std::f32::consts::PI * hz * i as f32 / RATE as f32).sin())
        .collect()
}

fn noise(n: usize, amp: f32, seed: u64) -> Vec<f32> {
    let mut x = seed | 1;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            amp * ((x >> 40) as f32 / (1u64 << 23) as f32 - 1.0)
        })
        .collect()
}

#[test]
fn a_bang_after_quiet_is_a_jump() {
    let mut sound = noise(RATE as usize, 0.01, 3);
    sound.extend(noise(RATE as usize / 10, 0.5, 4));
    let louds = Level::new(RATE).push(&sound);
    let jumps: Vec<f64> = louds.iter().filter(|l| l.jump).map(|l| l.time).collect();
    assert!(!jumps.is_empty() && jumps.iter().all(|&t| (1.0..1.1).contains(&t)), "{jumps:?}");
}

#[test]
fn a_tone_is_strongest_at_its_frequency() {
    let s = stft(&tone(1000.0, 0.5, 0.5), RATE, 1024, 256);
    let frame = &s.frames[3];
    let bin = (0..frame.len()).max_by(|&a, &b| frame[a].total_cmp(&frame[b])).unwrap();
    assert!((s.hz(bin) - 1000.0).abs() < 20.0);
}

#[test]
fn clicks_twice_a_second_are_120_beats_a_minute() {
    let mut s = noise(RATE as usize * 8, 0.002, 9);
    for k in 0..16 {
        let at = k * RATE as usize / 2;
        s[at..at + 300].iter_mut().zip(noise(300, 0.8, k as u64 + 11)).for_each(|(a, b)| *a += b);
    }
    let bpm = tempo::tempo(&stft(&s, RATE, 1024, 256)).unwrap();
    assert!((bpm - 120.0).abs() < 4.0, "{bpm}");
}

#[test]
fn the_note_a_is_heard_as_a() {
    let c = tempo::chroma(&stft(&tone(440.0, 0.5, 0.5), RATE, 2048, 512));
    let note = (0..12).max_by(|&a, &b| c[2][a].total_cmp(&c[2][b])).unwrap();
    assert_eq!(note, 9);
    let same = tempo::chroma(&stft(&tone(880.0, 0.5, 0.5), RATE, 2048, 512));
    let other = tempo::chroma(&stft(&tone(523.25, 0.5, 0.5), RATE, 2048, 512));
    assert!(tempo::alike(&c, &same) > 0.9 && tempo::alike(&c, &other) < 0.5);
}

#[test]
fn a_named_sound_is_found_where_it_begins_in_a_noisy_crowd() {
    let mut whistle = tone(2800.0, 0.25, 0.3);
    whistle.extend(tone(3300.0, 0.25, 0.3));
    let mut library = Library::default();
    library.learn("whistle", &whistle, RATE);
    library.learn("horn", &tone(220.0, 1.0, 0.3), RATE);
    let mut crowd = noise(RATE as usize * 4, 0.05, 21);
    let at = (RATE as f64 * 1.7) as usize;
    crowd[at..at + whistle.len()].iter_mut().zip(&whistle).for_each(|(a, b)| *a += b);
    let found = library.find(&crowd, RATE);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].name, "whistle");
    assert!((found[0].at - 1.7).abs() < 0.05, "{found:?}");
    assert!(library.find(&noise(RATE as usize * 4, 0.05, 22), RATE).is_empty());
}

#[test]
fn speech_loudness_lines_up_with_the_mouth_that_moves() {
    let voice: Vec<f32> = (0..200).map(|i| ((i as f32 * 0.37).sin() * (i as f32 * 0.11).cos()).abs()).collect();
    let mouth: Vec<f32> = (0..200).map(|i| if i >= 3 { voice[i - 3] } else { 0.0 }).collect();
    let (lag, r) = sync::lag(&voice, &mouth, 10);
    assert_eq!(lag, 3);
    assert!(r > 0.95);
}
