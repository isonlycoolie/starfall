use starfall_schedule::{time_of_day, Wall, When};

fn at(s: &str) -> Wall {
    match s.parse() {
        Ok(When::Once(at)) => at,
        other => panic!("{s}: {other:?}"),
    }
}
fn when(s: &str) -> When {
    s.parse().unwrap()
}
fn next(w: &str, after: &str) -> String {
    when(w).next(at(after)).unwrap().to_string()
}

#[test]
fn a_date_is_read_and_written_and_has_its_weekday() {
    assert_eq!(at("1970-01-01 00:00"), Wall(0));
    assert_eq!(at("2026-12-30 09:05").weekday(), 3);
    for day in (-200_000..200_000).step_by(37) {
        let (y, m, d) = Wall(day * 1440).date();
        assert_eq!(Wall::new(y, m, d, 0), Some(Wall(day * 1440)), "{y}-{m}-{d}");
    }
    assert!(Wall::new(2028, 2, 29, 0).is_some() && Wall::new(2026, 2, 29, 0).is_none());
}
#[test]
fn what_is_no_time_is_refused_with_the_form() {
    for no in ["", "soon", "2026-02-30 09:00", "2026-13-01 09:00", "daily 24:00", "daily 9", "someday 09:00"] {
        assert!(no.parse::<When>().unwrap_err().contains("weekdays 09:00,17:00"), "{no}");
    }
    for no in
        ["daily every 1m", "daily every 0h", "daily every 15m 09:00", "mon,, 09:00", "daily 09:00 now", "+1-1-1 09:00"]
    {
        assert!(no.parse::<When>().is_err(), "{no}");
    }
}
#[test]
fn it_is_written_as_it_was_read_and_said_in_words() {
    for (short, words) in [
        ("2026-12-31 14:30", "2026-12-31 14:30"),
        ("weekdays 09:00,17:00", "Weekdays at 09:00, 17:00"),
        ("mon,wed 08:15", "Monday, Wednesday at 08:15"),
        ("weekdays every 15m 09:30-16:00", "Weekdays, every 15 minutes, 09:30 to 16:00"),
        ("mon,tue,wed,thu,fri,sat 09:30", "Monday to Saturday at 09:30"),
        ("sun,fri,sat 09:30", "Friday to Sunday at 09:30"),
        ("sun,mon,wed 09:30", "Mon, Wed, Sun at 09:30"),
        ("daily every 120m 00:00-23:59", "Every day, every 2 hours"),
    ] {
        assert_eq!((when(short).to_string().as_str(), when(short).words().as_str()), (short, words));
    }
    assert_eq!(when("Daily every 2H"), when("daily every 120m 00:00-23:59"));
}
#[test]
fn a_time_is_told_by_how_near_it_is() {
    let near = |s: &str| at(s).near(at("2027-01-01 12:00"));
    assert_eq!(near("2027-01-01 09:30"), "today 09:30");
    assert_eq!([near("2027-01-02 09:30"), near("2026-12-31 09:30")], ["tomorrow 09:30", "yesterday 09:30"]);
    assert_eq!([near("2027-01-04 09:30"), near("2027-01-08 09:30")], ["Monday 09:30", "8 Jan 09:30"]);
}
#[test]
fn the_next_time_skips_the_days_it_is_not_for() {
    // The 1st of January 2027 is a Friday.
    assert_eq!(next("weekdays 09:00", "2027-01-01 08:59"), "2027-01-01 09:00");
    assert_eq!(next("weekdays 09:00", "2027-01-01 09:00"), "2027-01-04 09:00");
    assert_eq!(next("fri 09:00", "2027-01-01 09:00"), "2027-01-08 09:00");
    assert_eq!(next("weekdays every 15m 09:30-16:00", "2027-01-01 16:00"), "2027-01-04 09:30");
    assert_eq!(when("2026-12-31 14:30").next(at("2026-12-31 14:30")), None);
}
#[test]
fn a_watch_may_go_past_midnight() {
    let night = "fri every 1h 22:00-02:00";
    assert_eq!(next(night, "2027-01-01 23:00"), "2027-01-02 00:00");
    assert_eq!(next(night, "2027-01-02 02:00"), "2027-01-08 22:00");
    assert_eq!(when(night).last(at("2027-01-05 12:00")), Some(at("2027-01-02 02:00")));
}

#[test]
fn a_person_writes_a_time_in_many_ways() {
    let same = ["9:30", "09.30", " 9:30 am "].map(time_of_day);
    assert_eq!(same, [Some(570); 3]);
    assert_eq!(["9", "2 pm", "12am", "12:15 pm"].map(time_of_day), [Some(540), Some(840), Some(0), Some(735)]);
    assert_eq!(["", "25", "9:7", "soon", "14 pm", "0 am"].map(time_of_day), [None; 6]);
}
