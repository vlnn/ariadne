use crate::item::{format_day, Item};
use crate::system;
use chrono::NaiveDate;
use std::path::{Path, PathBuf};

pub const VIEW: &str = "timeline";
const WINDOW: &str = "ariadne-timeline";
const ITEM_GONE: &str = "That item is not in the file any more";
const BACKWARDS: &str = "An item cannot start after it is due";
const NOT_BUILT: &str = "The timeline's window is not in this copy of Ariadne: a release ships it built, and `make bin` builds it from the source";

#[derive(Debug, Clone, PartialEq)]
pub struct Days {
    pub item: String,
    pub start: Option<NaiveDate>,
    pub due: Option<NaiveDate>,
}

// a row with no area of its own is named by the empty word
#[derive(Debug, Clone, PartialEq)]
pub struct Retag {
    pub item: String,
    pub from: String,
    pub to: String,
}

fn told(item: &Item) -> String {
    let due = item.due.map(|due| format!("  ·  due {}", format_day(due))).unwrap_or_default();
    format!("Moved: {}  ·  starts {}{due}", item.text, format_day(item.begins()))
}

pub fn apply(items: &mut [Item], days: &Days) -> Result<String, String> {
    let item = items.iter_mut().find(|item| item.id == days.item).ok_or(ITEM_GONE)?;
    let (start, due) = (days.start.or(item.start), days.due.or(item.due));
    if due.is_some_and(|due| start.unwrap_or(item.created) > due) {
        return Err(BACKWARDS.into());
    }
    (item.start, item.due) = (start, due);
    Ok(told(item))
}

fn rides(item: &Item, retag: &Retag) -> bool {
    item.id == retag.item || (item.project.as_deref() == Some(retag.item.as_str()) && item.areas.contains(&retag.from))
}

fn retagged(text: &str, retag: &Retag) -> String {
    match retag.to.is_empty() {
        true => format!("Moved out of #{}: {text}", retag.from),
        false => format!("Moved to #{}: {text}", retag.to),
    }
}

// as on the board, the row it was dragged from is swapped for the new one, and a project takes its tasks in that row along
pub fn retag(items: &mut [Item], retag: &Retag) -> Result<String, String> {
    let text = items.iter().find(|item| item.id == retag.item).ok_or(ITEM_GONE)?.text.clone();
    for item in items.iter_mut().filter(|item| rides(item, retag)) {
        item.areas.remove(&retag.from);
        Some(&retag.to).filter(|to| !to.is_empty()).map(|to| item.areas.insert(to.clone()));
    }
    Ok(retagged(&text, retag))
}

// the helper is kept as ariadne-<version>, and the window beside it under the same version
fn beside(helper: &Path) -> Vec<PathBuf> {
    let version = helper.file_name().and_then(|name| name.to_str()).and_then(|name| name.strip_prefix("ariadne")).unwrap_or_default();
    vec![helper.with_file_name(format!("{WINDOW}{version}")), helper.with_file_name(WINDOW)]
}

fn window_of(helper: &Path) -> Option<PathBuf> {
    beside(helper).into_iter().find(|path| path.is_file())
}

// the window is a program of its own: it reads the same folder and outlives the panel that opened it
pub fn launch(filter: &str) -> Result<(), String> {
    if system::is_off() {
        return Ok(());
    }
    let helper = std::env::current_exe().map_err(|error| error.to_string())?;
    let window = window_of(&helper).ok_or(NOT_BUILT)?;
    system::detached(&window.to_string_lossy(), &[filter]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};

    fn days(start: Option<&str>, due: Option<&str>) -> Days {
        Days { item: "tap".into(), start: start.map(day), due: due.map(day) }
    }

    #[test]
    fn the_window_is_looked_for_beside_the_helper_under_its_version_first() {
        let cases = [("/cache/ariadne-0.15.3", ["/cache/ariadne-timeline-0.15.3", "/cache/ariadne-timeline"]), ("/target/release/ariadne", ["/target/release/ariadne-timeline", "/target/release/ariadne-timeline"])];
        for (helper, expected) in cases {
            assert_eq!(beside(Path::new(helper)), expected.map(PathBuf::from), "beside {helper} the window should be looked for under those names");
        }
        assert_eq!(launch("#home"), Ok(()), "under test the window should not be started, and nothing should be reported");
    }

    #[test]
    fn a_move_sets_only_the_days_it_names() {
        let mut items = vec![Item { due: Some(day("2026-12-05")), ..task("tap", &["home"], "2026-11-20") }];
        let cases = [
            ("the due day alone", days(None, Some("2026-12-07")), Ok("Moved: task tap  ·  starts 2026-11-20  ·  due 2026-12-07"), (None, Some("2026-12-07"))),
            ("the start day alone", days(Some("2026-12-01"), None), Ok("Moved: task tap  ·  starts 2026-12-01  ·  due 2026-12-07"), (Some("2026-12-01"), Some("2026-12-07"))),
            ("both days", days(Some("2026-12-03"), Some("2026-12-09")), Ok("Moved: task tap  ·  starts 2026-12-03  ·  due 2026-12-09"), (Some("2026-12-03"), Some("2026-12-09"))),
            ("a start after the due day", days(Some("2026-12-10"), None), Err(BACKWARDS), (Some("2026-12-03"), Some("2026-12-09"))),
            ("a due day before it was written down", Days { item: "tap".into(), start: None, due: Some(day("2026-11-01")) }, Err(BACKWARDS), (Some("2026-12-03"), Some("2026-12-09"))),
        ];
        for (name, wish, said, (start, due)) in cases {
            assert_eq!(apply(&mut items, &wish), said.map(String::from).map_err(String::from), "moving {name} should answer that");
            assert_eq!((items[0].start, items[0].due), (start.map(day), due.map(day)), "moving {name} should leave those days");
        }
        assert_eq!(apply(&mut items, &Days { item: "ghost".into(), start: None, due: Some(day("2026-12-07")) }), Err(ITEM_GONE.into()), "an item that is gone should be reported");
    }

    #[test]
    fn a_bar_dropped_in_another_row_swaps_that_area_and_keeps_the_others() {
        let areas = |items: &[Item], at: usize| items[at].areas.iter().cloned().collect::<Vec<_>>().join(" ");
        let wish = |item: &str, from: &str, to: &str| Retag { item: item.into(), from: from.into(), to: to.into() };
        let inside = Item { project: Some("shed".into()), ..task("paint", &["home"], "2026-11-20") };
        let elsewhere = Item { project: Some("shed".into()), ..task("permit", &["admin"], "2026-11-20") };
        let mut items = vec![task("tap", &["home", "money"], "2026-11-20"), task("shed", &["home"], "2026-11-20"), inside, elsewhere];
        let cases = [
            ("to another row", wish("tap", "home", "work"), "Moved to #work: task tap", 0, "money work"),
            ("to a row it is already in", wish("tap", "work", "money"), "Moved to #money: task tap", 0, "money"),
            ("to the row without an area", wish("tap", "money", ""), "Moved out of #money: task tap", 0, ""),
            ("out of the row without an area", wish("tap", "", "home"), "Moved to #home: task tap", 0, "home"),
            ("a project", wish("shed", "home", "garden"), "Moved to #garden: task shed", 2, "garden"),
        ];
        for (name, retagged, said, at, left) in cases {
            assert_eq!(retag(&mut items, &retagged), Ok(said.to_string()), "dropping {name} should answer that");
            assert_eq!(areas(&items, at), left, "dropping {name} should leave those areas");
        }
        assert_eq!(areas(&items, 3), "admin", "a project's task in another row should stay where it is");
        assert_eq!(retag(&mut items, &wish("ghost", "home", "work")), Err(ITEM_GONE.into()), "an item that is gone should be reported");
    }
}
