use ariadne::item::Item;
use ariadne::timeline::{Days, Retag};
use chrono::{Duration, NaiveDate};

const EDGE: f32 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Grip {
    Start,
    Due,
    Body,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Wish {
    Days(Days),
    Area(Retag),
}

// the right end is tried first: on a bar a day wide the due day is the one worth reaching
pub fn grip_at(x: f32, left: f32, right: f32) -> Option<Grip> {
    match x {
        x if x < left - EDGE || x > right + EDGE => None,
        x if (x - right).abs() <= EDGE => Some(Grip::Due),
        x if (x - left).abs() <= EDGE => Some(Grip::Start),
        _ => Some(Grip::Body),
    }
}

fn moved(day: NaiveDate, by: i64) -> NaiveDate {
    day + Duration::days(by)
}

// an item without a due day gets one where its right end is dropped
pub fn days(item: &Item, grip: Grip, by: i64, under: NaiveDate) -> Days {
    let start = Some(moved(item.begins(), by)).filter(|_| grip != Grip::Due);
    let due = match grip {
        Grip::Start => None,
        Grip::Due => Some(item.due.map_or(under, |due| moved(due, by))),
        Grip::Body => item.due.map(|due| moved(due, by)),
    };
    Days { item: item.id.clone(), start, due }
}

pub fn changes(item: &Item, days: &Days) -> bool {
    days.start.is_some_and(|start| start != item.begins()) || days.due.is_some_and(|due| Some(due) != item.due)
}

pub fn retag(item: &Item, from: &str, to: &str) -> Retag {
    let area = |lane: &str| if item.areas.contains(lane) || lane != crate::model::INBOX { lane.to_string() } else { String::new() };
    Retag { item: item.id.clone(), from: if item.areas.is_empty() { String::new() } else { from.to_string() }, to: area(to) }
}

pub fn told(item: &Item, wish: &Wish) -> String {
    let short = |day: NaiveDate| day.format("%a %-d %b").to_string();
    match wish {
        Wish::Area(retag) if retag.to.is_empty() => format!("#{} to no area", retag.from),
        Wish::Area(retag) if retag.from.is_empty() => format!("to #{}", retag.to),
        Wish::Area(retag) => format!("#{} to #{}", retag.from, retag.to),
        Wish::Days(days) if days.due.or(item.due).is_some_and(|due| days.start.unwrap_or(item.begins()) > due) => "cannot start after it is due".to_string(),
        Wish::Days(days) => [days.start.map(|day| format!("starts {}", short(day))), days.due.map(|day| format!("due {}", short(day)))].into_iter().flatten().collect::<Vec<_>>().join(" · "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::tests::{day, item};

    fn tap() -> Item {
        Item { due: Some(day("2026-12-10")), ..item("tap", &["home"], "2026-12-01") }
    }

    #[test]
    fn a_bar_is_gripped_by_an_end_or_by_its_body() {
        let cases = [(94.0, Some(Grip::Start)), (106.0, Some(Grip::Start)), (150.0, Some(Grip::Body)), (195.0, Some(Grip::Due)), (206.0, Some(Grip::Due)), (207.0, None), (93.0, None)];
        for (x, grip) in cases {
            assert_eq!(grip_at(x, 100.0, 200.0), grip, "a press at {x} on a bar from 100 to 200 should grip {grip:?}");
        }
        assert_eq!(grip_at(102.0, 100.0, 104.0), Some(Grip::Due), "a bar too short for both ends should be gripped by its due end");
    }

    #[test]
    fn a_drag_names_only_the_days_its_grip_moves() {
        let under = day("2026-12-20");
        let cases = [
            ("the start end", tap(), Grip::Start, -2, (Some("2026-11-29"), None)),
            ("the due end", tap(), Grip::Due, 3, (None, Some("2026-12-13"))),
            ("the body", tap(), Grip::Body, 3, (Some("2026-12-04"), Some("2026-12-13"))),
            ("the body of an item with no due day", item("tap", &["home"], "2026-12-01"), Grip::Body, 3, (Some("2026-12-04"), None)),
            ("the due end of an item with no due day", item("tap", &["home"], "2026-12-01"), Grip::Due, 3, (None, Some("2026-12-20"))),
        ];
        for (name, dragged, grip, by, (start, due)) in cases {
            assert_eq!(days(&dragged, grip, by, under), Days { item: "tap".into(), start: start.map(day), due: due.map(day) }, "dragging {name} should ask for those days");
        }
    }

    #[test]
    fn a_drag_that_ends_where_it_began_changes_nothing() {
        assert!(!changes(&tap(), &days(&tap(), Grip::Body, 0, day("2026-12-20"))), "a bar put back should not be saved");
        assert!(changes(&tap(), &days(&tap(), Grip::Due, 1, day("2026-12-20"))), "a due day moved by a day should be saved");
    }

    #[test]
    fn a_drop_in_another_row_swaps_the_row_it_left() {
        let lone = item("tap", &[], "2026-12-01");
        let cases = [
            ("between areas", tap(), "home", "work", ("home", "work"), "#home to #work"),
            ("into the row without an area", tap(), "home", "inbox", ("home", ""), "#home to no area"),
            ("out of the row without an area", lone, "inbox", "work", ("", "work"), "to #work"),
        ];
        for (name, dragged, from, to, (left, taken), said) in cases {
            let asked = retag(&dragged, from, to);
            assert_eq!((asked.from.as_str(), asked.to.as_str()), (left, taken), "a drop {name} should swap those areas");
            assert_eq!(told(&dragged, &Wish::Area(asked)), said, "a drop {name} should be labelled so");
        }
    }

    #[test]
    fn the_label_names_the_new_days_or_says_why_not() {
        let cases = [(Grip::Due, 3, "due Sun 13 Dec"), (Grip::Body, 1, "starts Wed 2 Dec · due Fri 11 Dec"), (Grip::Start, 12, "cannot start after it is due")];
        for (grip, by, said) in cases {
            assert_eq!(told(&tap(), &Wish::Days(days(&tap(), grip, by, day("2026-12-20")))), said, "a drag of {grip:?} by {by} days should be labelled so");
        }
    }
}
