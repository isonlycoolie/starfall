use super::*;

fn said(mine: bool, text: &str) -> Said {
    Said { mine, text: text.into(), ..Said::default() }
}

#[test]
fn a_title_is_the_first_words_without_the_agent() {
    assert_eq!(title("@Writer tell Juma\nhis order is ready"), "tell Juma his order is ready");
    assert_eq!(title("Hello"), "Hello");
    let long = title(&"word ".repeat(40));
    assert!(long.ends_with('…') && long.chars().count() <= TITLE + 1);
}
#[test]
fn conversations_come_back_locked_and_the_newest_first() {
    let mut h = History::default();
    let first = h.begin("Make a budget", "");
    let second = h.begin("Write to Juma", "Writer");
    h.keep(second, vec![said(true, "Write to Juma")]);
    h.keep(first, vec![said(true, "Make a budget"), said(false, "It is ready in Arusha")]);
    assert_eq!(h.all[0].id, first);
    // A like alone moves nothing.
    h.keep(second, vec![Said { liked: 1, ..said(true, "Write to Juma") }]);
    assert_eq!(h.all[0].id, first);

    let folder = std::env::temp_dir().join(format!("starfall-history-{}", std::process::id()));
    let file = folder.join("history.json");
    h.write(&file).unwrap();
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("Juma") && !text.contains("Arusha"));
    let back = History::read(&file);
    assert_eq!(back.all, h.all);
    let _ = std::fs::remove_dir_all(folder);
}
#[test]
fn they_are_found_by_any_word_in_them() {
    let mut h = History::default();
    let id = h.begin("Make a budget", "Orders");
    h.keep(id, vec![said(true, "Make a budget"), said(false, "It is ready in Arusha")]);
    for words in ["BUDGET", "arusha", "orders", " "] {
        assert_eq!(h.with(words).len(), 1, "{words}");
    }
    assert!(h.with("flour").is_empty());
}
#[test]
fn there_is_an_end_to_what_is_kept() {
    let mut h = History::default();
    for n in 0..MOST + 5 {
        let id = h.begin(&format!("Job {n}"), "");
        h.keep(id, vec![said(true, "x")]);
    }
    assert_eq!((h.all.len(), h.all[0].title.as_str()), (MOST, format!("Job {}", MOST + 4).as_str()));
    let id = h.all[0].id;
    h.keep(id, (0..LINES + 9).map(|n| said(false, &n.to_string())).collect());
    assert_eq!((h.all[0].said.len(), h.all[0].said[0].text.as_str()), (LINES, "9"));
}
#[test]
fn an_ai_is_told_who_said_what() {
    let p = Past {
        said: vec![said(true, "one"), said(false, "1"), said(false, "more"), said(true, "two")],
        ..Past::default()
    };
    assert_eq!(p.told(), [("one".into(), "1\nmore".into()), ("two".into(), String::new())]);
}
