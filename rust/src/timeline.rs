use crate::board;
use crate::clock;
use crate::days::Window;
use crate::item::{format_day, parse_day, Item, Status};
use crate::journal::{format_moment, Block, Target};
use crate::store::Store;
use chrono::{NaiveDate, NaiveDateTime};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const VIEW: &str = "timeline";
pub const FROM: &str = "from:timeline ";
pub const HINT: &str = "Timeline: filter, or a window such as week or 2026-12 first  ·  drag a bar to another row to change its area, along its row or by an end to move its days, double-click it to edit  ·  ⌃[ back";
const ITEM_GONE: &str = "That item is not in the file any more";
const BACKWARDS: &str = "An item cannot start after it is due";
const SERIES: usize = 8;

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

#[derive(Debug, Clone, PartialEq)]
pub enum Wish {
    Move(Days),
    Retag(Retag),
    Edit(String),
}

#[derive(Debug, PartialEq)]
pub struct Asked {
    pub stamp: String,
    pub look: String,
    pub wish: Wish,
}

fn wish_of(field: &dyn Fn(&str) -> String) -> Option<Wish> {
    let item = Some(field("item")).filter(|id| !id.is_empty())?;
    if !field("edit").is_empty() {
        return Some(Wish::Edit(item));
    }
    if !field("retag").is_empty() {
        let retag = Retag { item, from: field("from"), to: field("to") };
        return Some(Wish::Retag(retag)).filter(|retag| !matches!(retag, Wish::Retag(Retag { from, to, .. }) if from == to));
    }
    let days = Days { item, start: parse_day(&field("start")), due: parse_day(&field("due")) };
    Some(Wish::Move(days)).filter(|_| !field("start").is_empty() || !field("due").is_empty())
}

// the timeline's page reports a drag or a double click the way the board does, and says how it was looking at the time
pub fn asked(url: &str) -> Option<Asked> {
    let fields = board::fields(url);
    let field = |name: &str| fields.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).unwrap_or_default();
    let stamp = Some(field(board::STAMP)).filter(|stamp| !stamp.is_empty())?;
    Some(Asked { stamp, look: field("look"), wish: wish_of(&field)? })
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

fn minute(moment: NaiveDateTime) -> i64 {
    moment.and_utc().timestamp().div_euclid(60)
}

fn stretch(block: &Block, now: NaiveDateTime) -> Value {
    json!([minute(block.start), minute(block.end.unwrap_or(now))])
}

fn item_form(item: &Item, blocks: &[&Block], store: &Store) -> Value {
    let running = store.journal.running(store.now).is_some_and(|block| block.target.same(&Target::Item(item.id.clone())));
    json!({
        "id": item.id,
        "text": item.text,
        "kind": item.kind.name(),
        "status": item.status.name(),
        "areas": item.areas,
        "begins": format_day(item.begins()),
        "due": item.due.map(format_day),
        "done": item.done.map(format_day),
        "picked": item.is_open() && item.today.is_some_and(|day| day <= store.today()),
        "running": running,
        "blocks": blocks.iter().map(|block| stretch(block, store.now)).collect::<Vec<_>>(),
    })
}

fn line_form(block: &Block, line: &str, store: &Store) -> Value {
    json!({ "text": clock::line_text(line), "areas": clock::areas_of(&block.target, &store.items), "at": stretch(block, store.now) })
}

// the glance gives each of the eight busiest areas a colour of its own: the timeline keeps those and shares the rest out
fn slots(areas: &[&String], ranked: &[String]) -> Vec<usize> {
    let known = |area: &&String| ranked.iter().take(SERIES).position(|name| name == *area).map(|rank| rank + 1);
    let mut spare = (ranked.len().min(SERIES)..).map(|next| next % SERIES + 1);
    areas.iter().map(|area| known(area).unwrap_or_else(|| spare.next().unwrap_or(1))).collect()
}

fn area_forms(items: &[&Item], lines: &[Value], ranked: &[String]) -> Vec<Value> {
    let of_lines = lines.iter().flat_map(|line| line["areas"].as_array().cloned().unwrap_or_default()).filter_map(|area| area.as_str().map(String::from));
    let names: std::collections::BTreeSet<String> = items.iter().flat_map(|item| item.areas.iter().cloned()).chain(of_lines).collect();
    let names: Vec<&String> = names.iter().collect();
    names.iter().zip(slots(&names, ranked)).map(|(name, slot)| json!({ "name": name, "slot": slot })).collect()
}

fn window_form(window: Option<Window>) -> Value {
    window.map_or(Value::Null, |window| json!([minute(window.since), minute(window.until)]))
}

pub struct Shown<'a> {
    pub items: Vec<&'a Item>,
    pub wanted: &'a dyn Fn(&Target) -> bool,
    pub window: Option<Window>,
    pub look: &'a str,
    pub ranked: Vec<String>,
}

pub fn data(store: &Store, shown: &Shown) -> Value {
    let blocks = store.journal.blocks();
    let mut of_item: BTreeMap<&str, Vec<&Block>> = BTreeMap::new();
    let mut lines = Vec::new();
    for block in &blocks {
        match &block.target {
            Target::Item(id) => of_item.entry(id.as_str()).or_default().push(block),
            Target::Line(line) if (shown.wanted)(&block.target) => lines.push(line_form(block, line, store)),
            _ => {}
        }
    }
    let drawn: Vec<&Item> = shown.items.iter().copied().filter(|item| item.status != Status::Dropped).collect();
    let reminders: Vec<Value> = store.reminders.pending.iter().map(|reminder| json!({ "at": minute(reminder.at), "text": reminder.text })).collect();
    json!({
        "now": minute(store.now),
        "today": format_day(store.today()),
        "stamp": format_moment(store.now),
        "window": window_form(shown.window),
        "look": shown.look,
        "areas": area_forms(&drawn, &lines, &shown.ranked),
        "items": drawn.iter().map(|item| item_form(item, of_item.get(item.id.as_str()).map_or(&[][..], Vec::as_slice), store)).collect::<Vec<_>>(),
        "lines": lines,
        "reminders": reminders,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};

    const URL: &str = "about:blank?ariadne-drop=7&look=%7B%22px%22%3A40%7D&item=tap";

    fn days(start: Option<&str>, due: Option<&str>) -> Days {
        Days { item: "tap".into(), start: start.map(day), due: due.map(day) }
    }

    #[test]
    fn reads_what_the_page_asks_for() {
        let cases = [
            ("a dragged end", "&due=2026-12-07", Some(Wish::Move(days(None, Some("2026-12-07"))))),
            ("a dragged bar", "&start=2026-12-03&due=2026-12-07", Some(Wish::Move(days(Some("2026-12-03"), Some("2026-12-07"))))),
            ("a double click", "&edit=1", Some(Wish::Edit("tap".into()))),
            ("a bar dropped in another row", "&retag=1&from=home&to=work", Some(Wish::Retag(Retag { item: "tap".into(), from: "home".into(), to: "work".into() }))),
            ("a bar dropped in the row without an area", "&retag=1&from=home&to=", Some(Wish::Retag(Retag { item: "tap".into(), from: "home".into(), to: String::new() }))),
            ("a bar dropped in its own row", "&retag=1&from=home&to=home", None),
            ("a page that names no days", "", None),
        ];
        for (name, tail, wish) in cases {
            let read = asked(&format!("{URL}{tail}"));
            assert_eq!(read.as_ref().map(|asked| asked.wish.clone()), wish, "{name} should be read as that wish");
            assert!(read.iter().all(|asked| asked.stamp == "7" && asked.look == "{\"px\":40}"), "{name} should carry its stamp and how the page was looking");
        }
        assert_eq!(asked("about:blank?item=tap&due=2026-12-07"), None, "a page without the stamp should ask for nothing");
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

    #[test]
    fn the_busiest_areas_keep_the_glance_colours_and_the_rest_share_what_is_left() {
        let names: Vec<String> = ["admin", "home", "idle", "work"].iter().map(|name| name.to_string()).collect();
        let areas: Vec<&String> = names.iter().collect();
        let ranked = vec!["work".to_string(), "home".to_string()];
        assert_eq!(slots(&areas, &ranked), [3, 2, 4, 1], "ranked areas should take their rank and the others the next colours in turn");
    }
}
