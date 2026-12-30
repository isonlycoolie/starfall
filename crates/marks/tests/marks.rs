use starfall_marks::*;

const THING: Area = Area { left: 300.0, top: 200.0, right: 420.0, bottom: 232.0 };
const ALL: [How; 5] = [How::Box, How::Circle, How::Underline, How::Arrow, How::Highlight];

fn within(d: &Dot, a: &Area, by: f32) -> bool {
    let (x, y) = (d.x as f32, d.y as f32);
    x >= a.left - by && x <= a.right + by && y >= a.top - by && y <= a.bottom + by
}

#[test]
fn every_mark_is_drawn_from_its_beginning_to_its_end_near_the_thing() {
    for how in ALL {
        for unit in [1.0, 1.5, 2.0] {
            let dots = draw(&[THING], how, Colour::Blue, unit);
            assert!(!dots.is_empty() && dots.iter().all(|d| (0.0..=1.0).contains(&d.at)), "{how:?}");
            assert!(dots.iter().all(|d| d.light > 0.0 && d.light <= 1.0));
            let last = dots.iter().map(|d| d.at).fold(0.0, f32::max);
            assert!(last > 0.9, "{how:?} ends at {last}");
            let far = if how == How::Arrow { 120.0 } else { 40.0 };
            assert!(dots.iter().all(|d| within(d, &THING, far * unit)), "{how:?} at {unit}");
        }
    }
}
#[test]
fn what_is_shown_can_still_be_read() {
    let middle = |d: &&Dot| within(d, &THING, -4.0);
    for how in ALL {
        let dots = draw(&[THING], how, Colour::Red, 1.0);
        let over = dots.iter().filter(middle).map(|d| d.light).fold(0.0, f32::max);
        assert!(over <= 0.45, "{how:?} covers it with {over}");
    }
}
#[test]
fn lines_of_a_text_are_marked_one_after_the_other() {
    let next = Area { top: 240.0, bottom: 262.0, ..THING };
    let dots = draw(&[THING, next], How::Highlight, Colour::Yellow, 1.0);
    assert!(
        dots.iter().filter(|d| d.y < 234).all(|d| d.at <= 0.5)
            && dots.iter().filter(|d| d.y > 238).all(|d| d.at >= 0.5)
    );
}
#[test]
fn an_arrow_comes_from_where_there_is_room() {
    let left = |a: Area| draw(&[a], How::Arrow, Colour::Blue, 1.0).iter().map(|d| d.x).min().unwrap();
    assert!(left(THING) < 260 && left(Area { left: 20.0, right: 90.0, ..THING }) > 80);
}
#[test]
fn the_smallest_thing_and_nothing_at_all_break_nothing() {
    for how in ALL {
        draw(&[Area { left: 5.0, top: 5.0, right: 5.0, bottom: 5.0 }], how, Colour::Green, 1.0);
        assert!(draw(&[], how, Colour::Green, 1.0).is_empty());
    }
    assert_eq!("circle".parse(), Ok(How::Circle));
    assert!("round".parse::<How>().is_err() && "pink".parse::<Colour>().is_err());
}
