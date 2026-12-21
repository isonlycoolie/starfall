use starfall_watch::belief::{counter::*, hmm::Hmm, odds, surprise::*};
use starfall_watch::vector::{changes::changes, cluster::groups, code::*};

#[test]
fn one_noisy_frame_does_not_open_an_eye() {
    // Closed for 50 frames with two single wrong readings, then open for good.
    let seen: Vec<Vec<f64>> = (0..100)
        .map(|i| {
            let open = i >= 50 || i == 10 || i == 30;
            if open {
                vec![0.2, 0.8]
            } else {
                vec![0.8, 0.2]
            }
        })
        .collect();
    let path = Hmm::sticky(2, 0.98).path(&seen);
    assert_eq!(path.iter().position(|&s| s == 1), Some(50));
    assert!(path[50..].iter().all(|&s| s == 1));
    let hmm = Hmm::sticky(2, 0.98);
    let belief = seen[..11].iter().fold(vec![0.5, 0.5], |b, s| hmm.step(&b, s));
    assert!(belief[0] > 0.85, "{belief:?}");
}

#[test]
fn weak_clues_add_up_to_a_sure_goal() {
    let p = odds::combine(0.01, &[20.0, 8.0, 5.0, 4.0]);
    assert!(p > 0.9 && p < 1.0, "{p}");
    assert!(odds::combine(0.01, &[3.0]) < 0.05);
}

#[test]
fn the_budget_buys_the_most_certainty_per_token() {
    let mut b = Budget::new(1000);
    let moments = vec![
        Moment { time: 0.0, gain: 1.0, tokens: 800 },
        Moment { time: 0.0, gain: 2.0, tokens: 300 },
        Moment { time: 0.0, gain: 1.5, tokens: 400 },
    ];
    let chosen: Vec<u32> = b.choose(10.0, moments).iter().map(|m| m.tokens).collect();
    assert_eq!(chosen, vec![300, 400]);
    assert_eq!(b.left(20.0), 300);
    assert_eq!(b.left(80.0), 1000);
    assert!(surprise(0.01) > surprise(0.5) && entropy(&[0.5, 0.5]) > entropy(&[0.99, 0.01]));
}

#[test]
fn a_score_only_goes_up_by_one() {
    assert!(one_up("1-0", "1-1") && one_up("9-2", "10-2"));
    assert!(!one_up("1-0", "2-1") && !one_up("1-0", "0-0") && !one_up("1-0", "1-0"));
    let mut c = Counter::new(true);
    assert_eq!(c.offer("0-0"), Some((None, "0-0".into())));
    assert_eq!(c.offer("8-0"), None);
    assert_eq!(c.offer("1-0"), Some((Some("0-0".into()), "1-0".into())));
    assert_eq!((c.offer("7-7"), c.offer("7-7")), (None, None));
    assert_eq!(c.offer("7-7"), Some((Some("1-0".into()), "7-7".into())));
}

fn vector(seed: u64, near: Option<&[f32]>) -> Vec<f32> {
    let mut x = seed * 2 + 1;
    (0..256)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let r = (x >> 40) as f32 / (1u64 << 23) as f32 - 1.0;
            near.map_or(r, |n| n[i] + 0.15 * r)
        })
        .collect()
}

#[test]
fn close_vectors_have_close_codes_and_fall_in_one_group() {
    let centres: Vec<Vec<f32>> = (0..3).map(|k| vector(100 + k, None)).collect();
    let all: Vec<Vec<f32>> = (0..30).map(|i| vector(i as u64 + 7, Some(&centres[i % 3]))).collect();
    let codes: Vec<Code> = all.iter().map(|v| Code::simhash(v)).collect();
    assert!(codes[0].distance(&codes[3]) < 80 && codes[0].distance(&codes[1]) > 180);
    assert!(cosine(&all[0], &all[3]) > 0.9);
    let g = groups(&codes, 120);
    assert!((0..30).all(|i| g[i] == g[i % 3]) && g[0] != g[1] && g[1] != g[2]);
    assert_eq!(Code::signs(&[1.0, -1.0, 2.0]).0[0], 0b101);
}

#[test]
fn a_level_that_moves_for_good_is_a_change() {
    let mut s: Vec<f64> = (0..100).map(|i| (i as f64 * 0.7).sin() * 0.1).collect();
    s.extend((0..100).map(|i| 3.0 + (i as f64 * 0.7).sin() * 0.1));
    s[40] = 2.0;
    let found = changes(&s, 0.5, 4.0);
    assert_eq!(found.len(), 1);
    assert!((100..103).contains(&found[0]), "{found:?}");
}
