use crate::item::{format_day, Item, Kind, Status};
use crate::store::Store;
use crate::view::{area_counts, rows, suggestions, Query, Row, Scope};
use chrono::NaiveDate;
use serde_json::{json, Value};

fn symbol(name: &str) -> Value {
    json!({ "type": "symbol", "src": name })
}

fn item_symbol(item: &Item, today: NaiveDate) -> &'static str {
    match (item.status, item.kind) {
        (Status::Done, _) => "checkmark.circle.fill",
        (Status::Dropped, _) => "xmark.circle",
        (_, Kind::Idea) => "lightbulb",
        (_, Kind::Project) => "folder",
        _ if item.is_picked_for(today) => "sun.max.fill",
        _ => "circle",
    }
}

fn meta(row: &Row, today: NaiveDate) -> String {
    let areas = row.item.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ");
    let due = row.item.due.map(|due| format!("due {}", format_day(due)));
    let picked = (row.item.is_open() && row.item.is_picked_for(today)).then(|| "today".to_string());
    let parts = [Some(areas), due, picked, row.reason.clone()];
    parts.into_iter().flatten().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("  ·  ")
}

fn item_row(row: &Row, today: NaiveDate) -> Value {
    json!({
        "uid": row.item.id,
        "mark.image": symbol(item_symbol(row.item, today)),
        "title.text": row.item.text,
        "meta.text": meta(row, today),
    })
}

fn scope_row(scope: &Scope, glyph: &str, count: usize) -> Value {
    json!({
        "uid": scope.uid(),
        "scope": scope.uid(),
        "glyph.image": symbol(glyph),
        "name.text": scope.title(),
        "count.text": count.to_string(),
    })
}

fn scope_rows(items: &[Item], today: NaiveDate) -> Vec<Value> {
    let picked = items.iter().filter(|item| item.is_open() && item.is_picked_for(today)).count();
    let open = items.iter().filter(|item| item.is_open()).count();
    let mut rows = vec![
        scope_row(&Scope::Today, "sun.max", picked),
        scope_row(&Scope::Suggested, "sparkles", suggestions(items, today).len()),
        scope_row(&Scope::All, "tray.full", open),
    ];
    rows.extend(area_counts(items).into_iter().map(|(area, count)| scope_row(&Scope::Area(area), "number", count)));
    rows
}

fn summary(store: &Store, shown: usize) -> String {
    let open = store.items.iter().filter(|item| item.is_open()).count();
    format!("{shown} shown  ·  {open} open  ·  {}", store.path().display())
}

fn status(text: &str, colour: &str) -> Value {
    json!({ "text": text, "colour": colour })
}

fn empty_note(scope: &Scope, query_text: &str) -> &'static str {
    match scope {
        _ if !query_text.trim().is_empty() => "No match. ⌘↩ captures this line as a new item",
        Scope::Today => "Nothing picked for today. Press ↩ on an item in Suggested or All open",
        Scope::Suggested => "No suggestions: nothing is carried over, due soon or waiting in an untouched area",
        _ => "No items here. Type a line and press ⌘↩ to capture one",
    }
}

pub fn items_only(store: &Store, scope: &Scope, query_text: &str, today: NaiveDate) -> Value {
    let rows = rows(&store.items, scope, &Query::parse(query_text), today);
    let data: Vec<Value> = rows.iter().map(|row| item_row(row, today)).collect();
    json!({ "update": { "ids": {
        "items": { "data": { "src": data }, "placeholder": empty_note(scope, query_text) },
        "status": status(&summary(store, rows.len()), "secondaryLabelColor"),
    } } })
}

pub fn load(store: &Store, scope: &Scope, query_text: &str, today: NaiveDate) -> Value {
    let mut action = items_only(store, scope, query_text, today);
    action["update"]["ids"]["scopes"] = json!({ "data": { "src": scope_rows(&store.items, today) } });
    action
}

pub fn start(store: &Store, scope: &Scope, query_text: &str, today: NaiveDate) -> Value {
    let mut action = load(store, scope, query_text, today);
    action["update"]["ids"]["scopes"]["select"] = json!(scope.uid());
    action
}

pub fn with_status(mut action: Value, text: &str) -> Value {
    action["update"]["ids"]["status"] = status(text, "labelColor");
    action
}

pub fn with_cleared_query(mut action: Value) -> Value {
    action["update"]["ids"]["query"] = json!({ "text": "" });
    action
}

pub fn with_open_file(mut action: Value, path: &str) -> Value {
    action["open"] = json!({ "type": "file", "src": path });
    action
}

pub fn failure(message: &str) -> Value {
    json!({
        "update": { "ids": { "status": status(message, "systemRedColor") } },
        "sound": { "src": "Basso" },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};
    use std::path::PathBuf;

    const TODAY: &str = "2026-11-29";

    fn store() -> Store {
        let mut picked = task("picked", &["home", "admin"], "2026-11-01");
        picked.today = Some(day(TODAY));
        picked.due = Some(day("2026-12-01"));
        let mut idea = task("idea", &["home"], "2026-11-02");
        idea.kind = Kind::Idea;
        Store { dir: PathBuf::from("/data"), items: vec![picked, idea, task("plain", &["work"], "2026-11-03")] }
    }

    #[test]
    fn starts_with_scope_counts_and_a_selected_scope() {
        let action = start(&store(), &Scope::Area("home".into()), "", day(TODAY));
        let scopes = &action["update"]["ids"]["scopes"];
        let listed: Vec<(String, String)> = scopes["data"]["src"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| (row["uid"].as_str().unwrap().to_string(), row["count.text"].as_str().unwrap().to_string()))
            .collect();
        let expected = [("today", "1"), ("suggested", "1"), ("all", "3"), ("area:admin", "1"), ("area:home", "2"), ("area:work", "1")];
        let expected: Vec<(String, String)> = expected.iter().map(|(uid, count)| (uid.to_string(), count.to_string())).collect();
        assert_eq!(listed, expected, "start should list fixed scopes then areas with open counts");
        assert_eq!(scopes["select"], "area:home", "start should select the opening scope");
        let reload = load(&store(), &Scope::All, "", day(TODAY));
        assert!(reload["update"]["ids"]["scopes"].get("select").is_none(), "load should leave the scope selection to the UI");
    }

    #[test]
    fn renders_item_rows_with_symbols_and_meta() {
        let action = items_only(&store(), &Scope::Area("home".into()), "", day(TODAY));
        let expected = json!([
            { "uid": "picked", "mark.image": { "type": "symbol", "src": "sun.max.fill" }, "title.text": "task picked",
              "meta.text": "#admin #home  ·  due 2026-12-01  ·  today" },
            { "uid": "idea", "mark.image": { "type": "symbol", "src": "lightbulb" }, "title.text": "task idea", "meta.text": "#home" },
        ]);
        assert_eq!(action["update"]["ids"]["items"]["data"]["src"], expected, "items_only should render one row per visible item");
    }

    #[test]
    fn shows_suggestion_reasons_in_meta() {
        let action = items_only(&store(), &Scope::Suggested, "", day(TODAY));
        let meta = action["update"]["ids"]["items"]["data"]["src"][0]["meta.text"].as_str().unwrap();
        assert_eq!(meta, "#work  ·  oldest in #work", "a suggestion row should say why it is suggested");
    }

    #[test]
    fn filtering_leaves_the_scope_list_alone() {
        let action = items_only(&store(), &Scope::All, "plain", day(TODAY));
        assert!(action["update"]["ids"].get("scopes").is_none(), "items_only should not touch the scope list");
        let status = action["update"]["ids"]["status"]["text"].as_str().unwrap();
        assert_eq!(status, "1 shown  ·  3 open  ·  /data/items.edn", "items_only should summarise counts and the data file");
    }

    #[test]
    fn explains_an_empty_list_by_scope_and_query() {
        for (scope, query, expected) in [
            (Scope::Today, "", "Nothing picked for today"),
            (Scope::Suggested, "", "No suggestions"),
            (Scope::All, "", "No items here"),
            (Scope::Area("home".into()), " ", "No items here"),
            (Scope::Today, "zzz", "No match"),
        ] {
            let action = items_only(&store(), &scope, query, day(TODAY));
            let note = action["update"]["ids"]["items"]["placeholder"].as_str().unwrap();
            assert!(note.starts_with(expected), "an empty {scope:?} list with query {query:?} should say {expected:?}, got {note:?}");
        }
    }

    #[test]
    fn failure_reports_in_the_status_line() {
        let action = failure("boom");
        assert_eq!(action["update"]["ids"]["status"]["text"], "boom", "failure should show the message in the status line");
        assert_eq!(action["sound"]["src"], "Basso", "failure should play the error sound");
    }
}
