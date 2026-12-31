use crate::panel::{self, Spot};
use crate::store::Store;
use crate::timewords;
use chrono::NaiveDate;
use serde_json::{json, Value};

const ACTIONS: [&str; 15] = ["capture", "clock", "start-line", "claim-line", "claim-awake-line", "split", "undo", "nudges-on", "nudges-off", "bar-install", "demo-on", "demo-off", "demo-anew", "remind", "budget"];
const PANEL: &str = "panel";
const ACT: &str = "act";
const SEPARATOR: char = '\t';

const LOGGED_LINE: &str = "line:";

#[derive(Debug, PartialEq)]
enum Does {
    Nothing,
    Completes(String),
    OpensPanel(String),
    Acts,
    StartsItem,
    StartsLine,
}

fn does(uid: &str, typed: &str) -> Does {
    let rest = |prefix: &str| uid.strip_prefix(prefix).map(str::to_string);
    if uid.split(':').next() == Some("none") {
        return Does::Nothing;
    }
    if let Some(token) = rest("put:") {
        return Does::Completes(panel::completed(typed, &token));
    }
    if let Some(line) = rest("set:") {
        return Does::Completes(line);
    }
    if let Some(view) = rest("view:") {
        return Does::OpensPanel(view);
    }
    if uid.starts_with("rem:") || uid.starts_with("article:") {
        return Does::OpensPanel(typed.to_string());
    }
    if uid.starts_with(LOGGED_LINE) {
        return Does::StartsLine;
    }
    if ACTIONS.contains(&uid) {
        return Does::Acts;
    }
    Does::StartsItem
}

// an item whose clock cannot start from here opens in the panel, where its menu says what can be done
fn what_enter_does(store: &Store, uid: &str, typed: &str) -> Does {
    match does(uid, typed) {
        Does::StartsItem if !panel::starts_from_the_line(store, uid, typed) => Does::OpensPanel(typed.to_string()),
        other => other,
    }
}

fn opening(line: &str) -> Value {
    json!({ "arg": line, "variables": { "action": PANEL } })
}

fn acting(uid: &str, typed: &str) -> Value {
    json!({ "arg": format!("{uid}{SEPARATOR}{typed}"), "variables": { "action": ACT } })
}

fn with(mut item: Value, more: Value) -> Value {
    if let (Some(item), Some(more)) = (item.as_object_mut(), more.as_object()) {
        item.extend(more.clone());
    }
    item
}

fn start_hint(store: &Store, typed: &str) -> String {
    match timewords::parse(typed, store.now).at {
        Some(at) => format!("↩ start the clock from {}", at.format("%H:%M")),
        None => "↩ start the clock".to_string(),
    }
}

fn joined(parts: [&str; 2]) -> String {
    parts.iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join("  ·  ")
}

fn item_of(store: &Store, row: &Value, typed: &str) -> Value {
    let text = |key: &str| row[key].as_str().unwrap_or_default();
    let (uid, title, meta) = (text("uid"), text("title.text"), text("meta.text"));
    let shown = |subtitle: &str| json!({ "title": title, "subtitle": subtitle, "valid": true, "mods": { "cmd": with(opening(typed), json!({ "subtitle": "Open the panel with this line" })) } });
    match what_enter_does(store, uid, typed) {
        Does::Nothing => json!({ "title": title, "subtitle": meta, "valid": false }),
        Does::Completes(line) => json!({ "title": title, "subtitle": meta, "valid": false, "autocomplete": line }),
        Does::OpensPanel(line) => with(shown(&joined([meta, "↩ in the panel"])), opening(&line)),
        Does::Acts | Does::StartsLine => with(shown(meta), acting(uid, typed)),
        Does::StartsItem => with(shown(&joined([meta, &start_hint(store, typed)])), acting(uid, typed)),
    }
}

fn panel_item(typed: &str) -> Value {
    let subtitle = if typed.is_empty() { "The list, the menus and the views · or type here: a new item, a search, a time first for a reminder" } else { "Open the panel with this line" };
    with(json!({ "title": "Open Ariadne", "subtitle": subtitle, "valid": true }), opening(typed))
}

pub fn listed(store: &Store, typed: &str, today: NaiveDate) -> Value {
    let rows = panel::start(store, typed, today)["update"]["ids"]["items"]["data"]["src"].as_array().cloned().unwrap_or_default();
    let found: Vec<Value> = rows.iter().map(|row| item_of(store, row, typed)).collect();
    let items: Vec<Value> = if typed.trim().is_empty() { std::iter::once(panel_item(typed)).chain(found).collect() } else { found.into_iter().chain([panel_item(typed)]).collect() };
    json!({ "items": items })
}

pub fn acted(store: &mut Store, arg: &str, today: NaiveDate) -> Result<String, String> {
    let (uid, typed) = arg.split_once(SEPARATOR).ok_or("line-act takes a row and the line, tab separated")?;
    let view = format!("one:{uid}");
    let spot = match does(uid, typed) {
        Does::Acts => Spot { typed, selected: uid, view: "", back: "" },
        Does::StartsItem => Spot { typed: "", selected: "start", view: &view, back: typed },
        Does::StartsLine => Spot { typed: "", selected: "start", view: uid, back: typed },
        _ => return Err(format!("{uid} is not something to act on")),
    };
    panel::enter(store, &spot, today).map(|action| panel::said(&action))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::task;
    use crate::journal::fixtures::{at, journal};
    use chrono::Duration;

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-line-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let mut journal = journal(&[]);
        journal.dir = dir.clone();
        let items = vec![task("pass", &["admin"], "2026-11-20")];
        Store { dir: dir.clone(), items, journal, now: at("15:00"), starts: Duration::zero(), aliases: Default::default(), reminders: crate::remind::Reminders::empty(&dir), power: Default::default(), seen: Default::default(), budgets: Vec::new(), resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
    }

    fn today() -> NaiveDate {
        at("15:00").date()
    }

    fn titled(list: &Value, title: &str) -> Value {
        list["items"].as_array().unwrap().iter().find(|item| item["title"].as_str().is_some_and(|found| found.starts_with(title))).cloned().unwrap_or(Value::Null)
    }

    #[test]
    fn nothing_typed_leads_with_the_panel() {
        let list = listed(&store("empty"), "", today());
        let first = &list["items"][0];
        assert_eq!((first["title"].as_str(), first["arg"].as_str(), first["variables"]["action"].as_str()), (Some("Open Ariadne"), Some(""), Some("panel")), "ari and ↩ should open the panel");
        let waiting = titled(&list, "Next: 1 waiting");
        assert_eq!((waiting["arg"].as_str(), waiting["variables"]["action"].as_str()), (Some("next"), Some("panel")), "what waits should follow as one row that opens next in the panel");
        assert_eq!(list["items"].as_array().unwrap().len(), 2, "the suggestions themselves should stay in next");
    }

    #[test]
    fn a_typed_line_lists_what_the_panel_would_and_says_what_enter_does() {
        let store = store("typed");
        let list = listed(&store, "buy felt #home", today());
        let capture = titled(&list, "Capture");
        assert_eq!((capture["arg"].as_str(), capture["variables"]["action"].as_str()), (Some("capture\tbuy felt #home"), Some("act")), "the capture row should act on ↩");
        assert_eq!(capture["mods"]["cmd"]["variables"]["action"], "panel", "⌘↩ should open the panel with the line");
        let item = titled(&listed(&store, "task pass -10m", today()), "task pass");
        assert_eq!((item["arg"].as_str(), item["subtitle"].as_str().map(|subtitle| subtitle.ends_with("↩ start the clock from 14:50"))), (Some("pass\ttask pass -10m"), Some(true)), "an item should start its clock on ↩ and say from when");
        let last = list["items"].as_array().unwrap().last().unwrap();
        assert_eq!((last["title"].as_str(), last["arg"].as_str()), (Some("Open Ariadne"), Some("buy felt #home")), "the panel should be offered last, with the line");
    }

    #[test]
    fn choices_complete_the_line_and_views_open_in_the_panel() {
        let store = store("choices");
        let area = titled(&listed(&store, "#", today()), "#admin");
        assert_eq!((area["valid"].as_bool(), area["autocomplete"].as_str()), (Some(false), Some("#admin ")), "a choice should complete the line");
        let view = titled(&listed(&store, "glance", today()), "Glance");
        assert_eq!((view["arg"].as_str(), view["variables"]["action"].as_str()), (Some("glance"), Some("panel")), "a view should open in the panel");
        let filtered = titled(&listed(&store, "glance week", today()), "Glance: week");
        assert_eq!((filtered["arg"].as_str(), filtered["variables"]["action"].as_str()), (Some("glance week"), Some("panel")), "a view with its filter should open in the panel with both");
        assert_eq!(listed(&store, "glance week", today())["items"][0]["title"], "Glance: week", "a view with its filter should be the first result, so ↩ opens it");
        assert_eq!((view["arg"].as_str(), view["variables"]["action"].as_str()), (Some("glance"), Some("panel")), "a view should open in the panel");
        assert_eq!(titled(&listed(&store, "21:00", today()), "Remind")["valid"], false, "a row that only explains should not be actionable");
        let help = titled(&listed(&store, "? undo", today()), "undo");
        assert_eq!((help["arg"].as_str(), help["variables"]["action"].as_str()), (Some("? undo"), Some("panel")), "a help line should open in the panel, where ↩ opens its article");
    }

    #[test]
    fn acting_does_what_enter_does_in_the_panel_and_returns_the_notice() {
        let mut store = store("act");
        assert_eq!(acted(&mut store, "capture\tbuy felt #home", today()), Ok("Captured task “buy felt” in #home".to_string()), "capture should save the item and say so");
        assert_eq!(acted(&mut store, "pass\ttask pass -10m", today()), Ok("task pass from 14:50".to_string()), "an item should start ten minutes back");
        assert_eq!(acted(&mut store, "remind\t+15 tea", today()), Ok("Reminder set for 15:15: tea".to_string()), "a time first should set a reminder");
        let before = store.now - chrono::Duration::hours(3);
        store.journal.record(before, crate::journal::Target::Line("mail #work".into()), before);
        store.journal.record(before + chrono::Duration::minutes(30), crate::journal::Target::Stop, before);
        let resume = titled(&listed(&store, "mail -5m", today()), "Resume: mail #work");
        assert_eq!(resume["variables"]["action"].as_str(), Some("act"), "a line logged before should be resumed from Alfred's line at once, without its menu");
        assert_eq!(acted(&mut store, "line:mail #work\tmail -5m", today()), Ok("mail #work from 14:55".to_string()), "↩ on it should start the line, at the time typed");
        assert!(acted(&mut store, "put:#admin\t#", today()).is_err() && acted(&mut store, "capture", today()).is_err(), "what cannot be acted on should be refused");
    }

    #[test]
    fn an_item_whose_clock_cannot_start_opens_the_panel() {
        let mut store = store("unstartable");
        store.items[0].toggle_done(today());
        let finished = titled(&listed(&store, "+done pass", today()), "task pass");
        assert_eq!((finished["variables"]["action"].as_str(), finished["arg"].as_str()), (Some("panel"), Some("+done pass")), "a finished item should open in the panel, where its menu offers Reopen");
        assert!(acted(&mut store, "pass\t+done pass", today()).is_err() && store.journal.running(store.now).is_none(), "its clock should not start");
        store.items[0].toggle_done(today());
        let later = titled(&listed(&store, "task pass 23:00", today()), "task pass");
        assert_eq!(later["variables"]["action"], "panel", "a time that has not happened yet should not be offered as a start");
    }
}
