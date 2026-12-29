use super::*;

fn some() -> Agents {
    let mut all = Agents::first();
    let bank = Agent { name: "Bank".into(), does: "Answer mail.".into(), asks: true, ..Agent::default() };
    all.add(bank.clone());
    all.add(bank);
    all
}

#[test]
fn they_survive_a_restart_and_nobody_reads_them_meanwhile() {
    let mut all = some();
    all.all[3].notes.push("Reply in Swahili".into());
    all.all[3].ended("the mail", "two wait", false);
    let file = std::env::temp_dir().join(format!("starfall-agents-{}.json", std::process::id()));
    all.write(&file).unwrap();
    assert!(!std::fs::read_to_string(&file).unwrap().contains("Swahili"));
    assert_eq!(Agents::read(&file).all, all.all);
    let _ = std::fs::remove_file(file);
}
#[test]
fn what_cannot_be_opened_is_never_written_over() {
    let file = std::env::temp_dir().join(format!("starfall-agents-bad-{}.json", std::process::id()));
    std::fs::write(&file, "{\"agents\": \"???\"}").unwrap();
    let read = Agents::read(&file);
    let aside = file.with_extension("unread");
    assert!(read.all.len() == READY.len() && read.closed == !aside.exists());
    assert!(aside.exists() || read.write(&file).is_err());
    let _ = (std::fs::remove_file(aside), std::fs::remove_file(file));
}
#[test]
fn one_is_called_by_its_whole_name() {
    let all = some();
    assert_eq!(all.called("@bank check the mail"), Some((4, "check the mail".into())));
    assert_eq!(all.called("@Bank 2, check the mail"), Some((5, "check the mail".into())));
    assert_eq!(all.called("@Writer"), Some((2, String::new())));
    for nobody in ["@Banking today", "mail to asha@bank.co.tz", "@", "Bank do it", "@éé"] {
        assert_eq!(all.called(nobody), None, "{nobody}");
    }
    let like: Vec<&str> = all.like("ba").iter().map(|a| a.name.as_str()).collect();
    assert_eq!(like, ["Bank", "Bank 2"]);
    assert!(all.like("").len() == 5 && all.like("ank").is_empty());
    assert_eq!(all.like("2").len(), 1);
}
#[test]
fn everyone_has_a_look_also_those_from_before() {
    let mut old = some().to_json();
    old.as_array_mut().unwrap().iter_mut().for_each(|a| drop(a.as_object_mut().unwrap().remove("look")));
    let looks: Vec<usize> = Agents::from(&old).all.iter().map(|a| a.look).collect();
    assert_eq!(looks, [0, 1, 2, 3, 4]);
    assert!(some().is_taken("wRITER", 0) && !some().is_taken("Writer", 2));
}
#[test]
fn it_goes_on_or_begins_anew_and_knows_them_either_way() {
    let mut a = some().all.remove(3);
    a.notes.push("Reply in Swahili".into());
    (0..9).for_each(|i| a.ended(&format!("job {i}"), "done", false));
    assert_eq!(a.last.len(), RECENT);
    assert!(a.role(true).last.starts_with("(today) they: job 3\n"));
    assert!(a.role(false).last.is_empty() && a.role(false).notes.len() == 1);
    a.ended("new", "done", true);
    assert_eq!(a.last.len(), 1);
}
#[test]
fn ours_know_their_craft_in_few_words() {
    for r in &READY {
        assert!(r.craft.split_whitespace().count() < 190, "{}", r.name);
        assert!(Agent::from_ready(r).role(false).how.starts_with(r.craft));
        assert_eq!(r.ideas.len(), 3)
    }
}
