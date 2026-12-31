use starfall_schedule::{Book, Due, How, May, Plan, Wall, When};

fn at(s: &str) -> Wall {
    match s.parse() {
        Ok(When::Once(at)) => at,
        other => panic!("{s}: {other:?}"),
    }
}
/// Made on Friday the 1st of January 2027, at 8:00.
fn plan(when: &str) -> Plan {
    Plan::new(1, "look at the market", when.parse().unwrap(), at("2027-01-01 08:00"))
}
fn book(when: &[&str]) -> Book {
    let mut b = Book::default();
    for w in when {
        b.add(plan(w));
    }
    b
}

#[test]
fn it_is_due_once_and_never_twice() {
    let mut b = book(&["daily 09:00"]);
    assert_eq!(b.look(at("2027-01-01 08:59"), false).due, []);
    let due = b.look(at("2027-01-01 09:01"), false).due;
    assert_eq!(due, [Due { id: 1, slot: at("2027-01-01 09:00") }]);
    assert!(b.take(due[0]) && !b.take(due[0]));
    // The computer went off in the middle, and starfall begins again with what was written down.
    let mut b = Book::from(&b.to_json());
    assert_eq!(b.look(at("2027-01-01 09:02"), false).due, []);
    assert_eq!(b.all[0].runs[0].how, How::Begun);
    b.all[0].ended(How::Done, "");
    assert_eq!(b.alarm(at("2027-01-01 09:02")), Some(at("2027-01-02 09:00")));
}
#[test]
fn those_of_one_time_work_one_after_the_other() {
    let mut b = book(&["daily 09:10", "daily 09:00", "daily 09:00"]);
    let ids: Vec<u64> = b.look(at("2027-01-01 09:10"), false).due.iter().map(|d| d.id).collect();
    assert_eq!(ids, [2, 3, 1]);
}
#[test]
fn what_was_missed_is_said_and_not_made_up_for() {
    let mut b = book(&["daily 09:00", "daily every 15m 09:00-16:00"]);
    let found = b.look(at("2027-01-01 12:05"), false);
    // Of the thirteen times it was asleep for, only the last one still counts.
    assert_eq!(found.due, [Due { id: 2, slot: at("2027-01-01 12:00") }]);
    assert_eq!(found.missed, [Due { id: 1, slot: at("2027-01-01 09:00") }]);
    assert_eq!(b.all[0].runs[0].how, How::Missed);
    assert!(b.look(at("2027-01-01 12:05"), false).missed.is_empty());
}
#[test]
fn one_time_is_over_after_it_and_later_is_once_more() {
    let mut b = book(&["2027-01-01 09:00"]);
    let due = b.look(at("2027-01-01 09:00"), false).due[0];
    b.all[0].again = Some(at("2027-01-01 09:10"));
    assert!(b.skip(due) && b.all[0].on);
    let due = b.look(at("2027-01-01 09:10"), false).due[0];
    assert!(b.take(due) && !b.all[0].on);
    b.all[0].ended(How::Done, "");
    assert_eq!(b.alarm(at("2027-01-01 09:10")), None);
}
#[test]
fn a_clock_that_was_wrong_does_not_silence_it() {
    let mut b = book(&["daily 09:00"]);
    b.all[0].until = at("2030-01-01 09:00");
    b.look(at("2027-01-02 08:00"), false);
    assert_eq!(b.look(at("2027-01-02 09:00"), false).due.len(), 1);
}
#[test]
fn it_rests_after_three_that_failed() {
    let mut b = book(&["daily 09:00"]);
    for (day, goes_on) in [(1, true), (2, true), (3, false)] {
        let due = b.look(at(&format!("2027-01-0{day} 09:00")), false).due[0];
        b.take(due);
        assert_eq!(b.all[0].ended(How::Failed, "no internet"), goes_on, "{day}");
    }
    assert!(!b.all[0].on && b.look(at("2027-01-04 09:00"), false).due.is_empty());
}
#[test]
fn nobody_allowed_anything_until_the_person_did() {
    let p = plan("daily 09:00");
    assert_eq!(p.may, May { send: false, delete: false });
}
#[test]
fn a_book_is_read_as_it_was_written_and_a_broken_plan_allows_nothing() {
    let mut b = book(&["mon,wed 08:15", "daily every 15m 22:00-02:00"]);
    b.all[0].may = May { send: true, delete: true };
    b.all[1].again = Some(at("2027-01-01 09:00"));
    let due = b.look(at("2027-01-01 09:00"), false).due[0];
    b.take(due);
    b.all[1].ended(How::Done, "Nothing to do");
    let mut written = b.to_json();
    assert_eq!(Book::from(&written), b);
    for key in ["send", "delete", "asks"] {
        written[0].as_object_mut().unwrap().remove(key);
    }
    let read = Book::from(&written);
    assert!(read.all[0].may == May::default() && read.all[0].asks);
    written[0]["when"] = "whenever".into();
    assert_eq!(Book::from(&written).all.len(), 1);
}
#[test]
fn the_plans_of_an_agent_go_with_it() {
    let mut b = book(&["daily 09:00", "daily 10:00"]);
    b.all[1].agent = 2;
    b.forget_agent(1);
    assert_eq!(b.all.iter().map(|p| p.id).collect::<Vec<_>>(), [2]);
}
#[test]
fn later_is_later_and_no_run() {
    let mut b = book(&["2027-01-01 09:00", "daily 09:00"]);
    for id in [1, 2] {
        b.later(Due { id, slot: at("2027-01-01 09:00") }, at("2027-01-01 09:30"));
    }
    assert!(b.look(at("2027-01-01 09:29"), false).due.is_empty() && b.all.iter().all(|p| p.runs.is_empty() && p.on));
    let due = b.look(at("2027-01-01 09:30"), false).due;
    assert_eq!(due.len(), 2);
    assert!(due.into_iter().all(|d| b.take(d)));
    assert_eq!([b.all[0].on, b.all[1].on], [false, true]);
}
/// One that has begun at nine, and was at its second step when everything went off.
fn cut(when: &str) -> Book {
    let mut b = book(&[when]);
    let due = b.look(at("2027-01-01 09:00"), false).due[0];
    assert!(b.take(due) && b.reached(1, "Writing the report") && !b.reached(1, "Writing the report"));
    // The system starts us again soon after, whenever that is.
    assert_eq!(b.alarm(at("2027-01-01 09:01")), Some(at("2027-01-01 09:11")));
    Book::from(&b.to_json())
}

#[test]
fn who_stands_in_line_is_not_late() {
    let mut b = book(&["daily 09:00", "daily 09:00"]);
    let due = b.look(at("2027-01-01 09:00"), false).due;
    assert!(b.take(due[0]));
    // The first one takes four hours.
    for hour in 9..13 {
        for minute in 0..60 {
            let look = b.look(at(&format!("2027-01-01 {hour:02}:{minute:02}")), true);
            assert_eq!((look.due, look.missed), (vec![due[1]], vec![]));
        }
    }
    b.get_mut(1).unwrap().ended(How::Done, "");
    assert_eq!(b.look(at("2027-01-01 13:00"), false).due, [due[1]]);
    // Nobody was at work any more, but the computer was locked for too long.
    assert_eq!(b.look(at("2027-01-01 15:30"), false).missed, [due[1]]);
}
#[test]
fn cut_off_in_the_middle_it_goes_on_once() {
    for when in ["daily 09:00", "2027-01-01 09:00"] {
        let mut b = cut(when);
        assert!(b.recover(at("2027-01-01 09:20")) && !b.recover(at("2027-01-01 09:20")));
        let due = b.look(at("2027-01-01 09:20"), false).due;
        assert!(due.len() == 1 && b.take(due[0]), "{when}");
        assert_eq!(b.all[0].after_cut(), Some("Writing the report"));
        // Off again: now the person has to look.
        assert!(b.recover(at("2027-01-01 09:30")));
        assert!(b.look(at("2027-01-01 09:31"), false).due.is_empty(), "{when}");
        assert_eq!(b.all[0].runs.last().unwrap().how, How::Cut);
    }
}
#[test]
fn cut_off_too_long_ago_it_does_not_go_on() {
    let mut b = cut("daily 09:00");
    assert!(b.recover(at("2027-01-01 12:00")) && b.look(at("2027-01-01 12:00"), false).due.is_empty());
    assert_eq!(b.look(at("2027-01-02 09:00"), false).due.len(), 1);
    // What comes often comes again anyway, and hears where the last one stopped.
    let mut b = cut("daily every 15m 09:00-16:00");
    assert!(b.recover(at("2027-01-01 09:05")) && b.look(at("2027-01-01 09:05"), false).due.is_empty());
    let due = b.look(at("2027-01-01 09:15"), false).due[0];
    assert!(b.take(due) && b.all[0].after_cut().is_some());
}
#[test]
fn an_agent_may_look_again_but_not_for_ever() {
    let mut b = book(&["2027-01-01 09:00"]);
    let mut time = at("2027-01-01 09:00");
    let mut looks = 0;
    loop {
        let due = b.look(time, false).due[0];
        b.take(due);
        time = Wall(time.0 + 30);
        if !b.look_again(1, time) {
            break;
        }
        looks += 1
    }
    assert_eq!(looks, 10);
    let mut b = book(&["daily 09:00"]);
    b.all[0].on = false;
    assert!(!b.look_again(1, time), "the person switched it off");
}
#[test]
fn what_is_over_leaves_the_list_unless_it_needs_the_person() {
    for (how, stays) in [(How::Done, 0), (How::Skipped, 0), (How::Asks, 1), (How::Failed, 1), (How::Cut, 1)] {
        let mut b = book(&["2027-01-01 09:00"]);
        let due = b.look(at("2027-01-01 09:00"), false).due[0];
        b.take(due);
        b.forget_what_is_over();
        assert_eq!(b.all.len(), 1);
        b.all[0].ended(how, "");
        b.forget_what_is_over();
        assert_eq!(b.all.len(), stays, "{how:?}");
    }
}
