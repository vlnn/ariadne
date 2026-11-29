use crate::capture::{self, Draft};
use crate::item::{format_day, Item, Kind, Status};
use crate::store::Store;
use crate::view::{area_counts, rows, suggestions, Query, Row, Scope};
use chrono::NaiveDate;
use serde_json::{json, Value};

const EXPORTS: [&str; 3] = ["pdf", "md", "org"];
const COMMANDS: [(&str, &str); 8] = [
    ("today", "Items picked for today, done ones included"),
    ("suggested", "Carried over, due soon, and the oldest item of untouched areas"),
    ("all", "Every open item"),
    ("add", "Capture the rest of the line as a new item"),
    ("pdf", "Write a PDF overview of the items listed"),
    ("md", "Export the items listed as Markdown"),
    ("org", "Export the items listed as Org"),
    ("window", "Open the Areas window"),
];

#[derive(Debug, PartialEq)]
pub enum Mode {
    Browse,
    Capture,
    Export(&'static str),
    Window,
}

#[derive(Debug, PartialEq)]
pub struct Input {
    pub mode: Mode,
    pub scope: Option<Scope>,
    pub rest: String,
}

fn split_word(text: &str) -> (&str, &str) {
    let text = text.trim_start();
    text.split_once(char::is_whitespace).map_or((text, ""), |(word, rest)| (word, rest.trim_start()))
}

fn mode_of(word: &str) -> Option<Mode> {
    match word {
        "add" => Some(Mode::Capture),
        "window" => Some(Mode::Window),
        _ => EXPORTS.into_iter().find(|export| *export == word).map(Mode::Export),
    }
}

fn scope_of(word: &str) -> Option<Scope> {
    match word {
        "today" => Some(Scope::Today),
        "suggested" | "sug" => Some(Scope::Suggested),
        "all" => Some(Scope::All),
        _ => None,
    }
}

pub fn parse_input(text: &str) -> Input {
    if let Some(line) = text.trim_start().strip_prefix('+') {
        return Input { mode: Mode::Capture, scope: None, rest: line.trim().to_string() };
    }
    let (first, after_first) = split_word(text);
    let (mode, text) = mode_of(first).map_or((Mode::Browse, text), |mode| (mode, after_first));
    if mode == Mode::Capture {
        return Input { mode, scope: None, rest: text.trim().to_string() };
    }
    let (word, after_word) = split_word(text);
    let (scope, rest) = scope_of(word).map_or((None, text), |scope| (Some(scope), after_word));
    Input { mode, scope, rest: rest.trim().to_string() }
}

fn hint(title: &str, subtitle: &str) -> Value {
    json!({ "title": title, "subtitle": subtitle, "valid": false })
}

fn completion(title: &str, subtitle: &str, completed: &str) -> Value {
    json!({ "title": title, "subtitle": subtitle, "valid": false, "autocomplete": completed })
}

fn command_rows(text: &str) -> Vec<Value> {
    let typed = text.trim();
    let understood = scope_of(typed).is_some() || mode_of(typed).is_some();
    let is_prefix = |word: &str| !understood && typed.chars().count() >= 2 && word.starts_with(typed);
    let matching = COMMANDS.into_iter().filter(|(word, _)| is_prefix(word));
    matching.map(|(word, about)| completion(word, about, &format!("{word} "))).collect()
}

fn area_rows(text: &str, items: &[Item]) -> Vec<Value> {
    let Some(typed) = text.rsplit(char::is_whitespace).next().and_then(|word| word.strip_prefix('#')) else {
        return Vec::new();
    };
    let before = &text[..text.len() - typed.len() - 1];
    let typed = typed.to_lowercase();
    let counts = area_counts(items);
    let matching = counts.iter().filter(|(area, _)| area.starts_with(&typed) && **area != typed);
    matching.map(|(area, count)| completion(&format!("#{area}"), &format!("{count} open"), &format!("{before}#{area} "))).collect()
}

fn glyph(item: &Item, today: NaiveDate) -> &'static str {
    match (item.status, item.kind) {
        (Status::Done, _) => "✓",
        (Status::Dropped, _) => "✗",
        (_, Kind::Idea) => "✦",
        (_, Kind::Project) => "▸",
        _ if item.is_picked_for(today) => "☀︎",
        _ => "○",
    }
}

fn details(row: &Row) -> String {
    let areas = row.item.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ");
    let due = row.item.due.map(|due| format!("due {}", format_day(due)));
    let parts = [Some(areas), due, row.reason.clone()];
    parts.into_iter().flatten().collect::<Vec<_>>().join("  ·  ")
}

fn act(action: &str, text: &str) -> Value {
    json!({ "action": action, "query": text })
}

fn modifier(action: &str, subtitle: &str, text: &str) -> Value {
    json!({ "subtitle": subtitle, "variables": act(action, text) })
}

fn done_key(item: &Item) -> &'static str {
    if item.is_open() {
        "done"
    } else {
        "reopen"
    }
}

fn item_row(row: &Row, text: &str, today: NaiveDate) -> Value {
    let picked = row.item.is_picked_for(today);
    let enter = if picked { "↩ off today" } else { "↩ today" };
    let done = if row.item.is_open() { "Mark done" } else { "Reopen" };
    json!({
        "title": format!("{} {}", glyph(row.item, today), row.item.text),
        "subtitle": format!("{}  ·  {enter}  ⇧↩ {}  ⌥↩ drop", details(row), done_key(row.item)),
        "arg": row.item.id,
        "variables": act("today", text),
        "mods": {
            "shift": modifier("done", &format!("{done}: {}", row.item.text), text),
            "alt": modifier("drop", &format!("Drop: {}", row.item.text), text),
        },
    })
}

fn describe(draft: &Draft) -> String {
    let areas = if draft.areas.is_empty() { "#inbox".to_string() } else { draft.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ") };
    let due = draft.due.map(|due| format!("  ·  due {}", format_day(due))).unwrap_or_default();
    let today = if draft.today { "  ·  on today's list" } else { "" };
    format!("New {} in {areas}{due}{today}  ·  ↩ to capture", draft.kind.name())
}

fn capture_row(line: &str, text: &str, today: NaiveDate) -> Option<Value> {
    let draft = capture::parse(line, today);
    draft.text.chars().any(char::is_alphanumeric).then(|| {
        json!({
            "title": format!("+ {}", draft.text),
            "subtitle": describe(&draft),
            "arg": line,
            "variables": act("add", text),
        })
    })
}

fn export_row(format: &str, scope: &Scope, input: &Input, count: usize) -> Value {
    let filter = if input.rest.is_empty() { String::new() } else { format!("  ·  {}", input.rest) };
    json!({
        "title": format!("Write {} of {count} items", format.to_uppercase()),
        "subtitle": format!("{}{filter}  ·  grouped by area", scope.title()),
        "arg": input.rest,
        "valid": count > 0,
        "variables": { "action": format, "scope": scope.uid(), "query": "" },
    })
}

fn listed<'a>(store: &'a Store, input: &Input, today: NaiveDate) -> (Scope, Vec<Row<'a>>) {
    let query = Query::parse(&input.rest);
    let fallback = if input.rest.is_empty() && input.mode == Mode::Browse { None } else { Some(Scope::All) };
    match input.scope.clone().or(fallback) {
        Some(scope) => {
            let rows = rows(&store.items, &scope, &query, today);
            (scope, rows)
        }
        None => (Scope::Today, home(store, today)),
    }
}

fn home(store: &Store, today: NaiveDate) -> Vec<Row<'_>> {
    let mut picked = rows(&store.items, &Scope::Today, &Query::default(), today);
    picked.retain(|row| row.item.is_open());
    picked.extend(suggestions(&store.items, today));
    picked
}

fn empty_hint(input: &Input) -> Value {
    match input.scope {
        Some(Scope::Today) => hint("Nothing picked for today", "Type sug for suggestions, or any words to search"),
        Some(Scope::Suggested) => hint("No suggestions", "Nothing is carried over, due soon or waiting in an untouched area"),
        _ if input.rest.is_empty() => hint("No items yet", "Type a line and press ↩ to capture it, e.g. Renew passport #admin due:+3"),
        _ => hint("No match", "Remove the leading command word to capture this line as a new item"),
    }
}

fn browse(store: &Store, text: &str, input: &Input, today: NaiveDate) -> Vec<Value> {
    let (scope, rows) = listed(store, input, today);
    let mut feedback = Vec::new();
    if let Mode::Export(format) = input.mode {
        feedback.push(export_row(format, &scope, input, rows.len()));
    }
    feedback.extend(rows.iter().map(|row| item_row(row, text, today)));
    if input.mode == Mode::Browse && input.scope.is_none() {
        feedback.extend(capture_row(&input.rest, text, today));
    }
    feedback
}

fn mode_rows(store: &Store, text: &str, input: &Input, today: NaiveDate) -> Vec<Value> {
    match input.mode {
        Mode::Capture => capture_row(&input.rest, text, today).into_iter().collect(),
        Mode::Window => vec![json!({ "title": "Open the Areas window", "arg": input.rest, "variables": act("window", "") })],
        _ => browse(store, text, input, today),
    }
}

pub fn feedback(store: &Store, text: &str, today: NaiveDate) -> Value {
    let input = parse_input(text);
    let mut items = command_rows(text);
    if input.mode != Mode::Capture {
        items.extend(area_rows(text, &store.items));
    }
    items.extend(mode_rows(store, text, &input, today));
    if items.is_empty() {
        items.push(empty_hint(&input));
    }
    json!({ "items": items })
}

pub fn failure(message: &str) -> Value {
    json!({ "items": [hint("Areas cannot read its data", message)] })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};
    use std::path::PathBuf;

    const TODAY: &str = "2026-11-29";

    fn store() -> Store {
        let mut picked = task("picked", &["work"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let mut finished = task("finished", &["work"], "2026-11-02");
        finished.today = Some(day(TODAY));
        finished.toggle_done(day(TODAY));
        let mut overdue = task("overdue", &["admin"], "2026-11-03");
        overdue.due = Some(day("2026-11-20"));
        let mut idea = task("idea", &["home"], "2026-11-04");
        idea.kind = Kind::Idea;
        let items = vec![picked, finished, overdue, idea, task("tap", &["home"], "2026-11-05")];
        Store { dir: PathBuf::from("/data"), items }
    }

    fn titles(text: &str) -> Vec<String> {
        let feedback = feedback(&store(), text, day(TODAY));
        feedback["items"].as_array().unwrap().iter().map(|row| row["title"].as_str().unwrap().to_string()).collect()
    }

    fn first(text: &str) -> Value {
        feedback(&store(), text, day(TODAY))["items"][0].clone()
    }

    #[test]
    fn parses_mode_scope_and_rest() {
        for (text, mode, scope, rest) in [
            ("", Mode::Browse, None, ""),
            ("tap #home", Mode::Browse, None, "tap #home"),
            ("sug", Mode::Browse, Some(Scope::Suggested), ""),
            ("today tap", Mode::Browse, Some(Scope::Today), "tap"),
            ("pdf", Mode::Export("pdf"), None, ""),
            ("org all #home", Mode::Export("org"), Some(Scope::All), "#home"),
            ("add today is the day", Mode::Capture, None, "today is the day"),
            ("+ pdf notes", Mode::Capture, None, "pdf notes"),
            ("+pdf notes", Mode::Capture, None, "pdf notes"),
            ("window", Mode::Window, None, ""),
        ] {
            let expected = Input { mode, scope, rest: rest.to_string() };
            assert_eq!(parse_input(text), expected, "parse_input should split {text:?} into mode, scope and rest");
        }
    }

    #[test]
    fn empty_input_lists_open_picks_then_suggestions() {
        let expected = ["☀︎ task picked", "○ task overdue", "○ task tap"];
        assert_eq!(titles(""), expected, "an empty line should show today's open picks, then suggestions");
    }

    #[test]
    fn words_search_all_open_items_and_offer_capture_last() {
        assert_eq!(titles("task #home"), ["○ task tap", "✦ task idea", "+ task"], "words should list matches, then a capture row");
        assert_eq!(titles("brand new"), ["+ brand new"], "unmatched words should leave only the capture row");
    }

    #[test]
    fn scope_words_list_that_scope_without_capture() {
        assert_eq!(titles("today"), ["☀︎ task picked", "✓ task finished"], "today should include items finished today");
        assert_eq!(titles("sug"), ["○ task overdue", "○ task tap"], "sug should list suggestions");
        assert_eq!(titles("all idea"), ["✦ task idea"], "all with words should filter every open item");
    }

    #[test]
    fn item_rows_carry_the_action_for_each_key() {
        let row = first("all tap");
        let actions = [&row["variables"], &row["mods"]["shift"]["variables"], &row["mods"]["alt"]["variables"]];
        let expected = ["today", "done", "drop"].map(|action| json!({ "action": action, "query": "all tap" }));
        assert_eq!(actions.map(Value::clone), expected, "↩, ⇧↩ and ⌥↩ should carry today, done and drop with the typed line");
        assert_eq!(row["arg"], "tap", "an item row should pass the item id");
    }

    #[test]
    fn subtitles_show_areas_due_reason_and_keys() {
        let subtitle = first("sug")["subtitle"].as_str().unwrap().to_string();
        let expected = "#admin  ·  due 2026-11-20  ·  overdue since 2026-11-20  ·  ↩ today  ⇧↩ done  ⌥↩ drop";
        assert_eq!(subtitle, expected, "a suggestion should show areas, due date, reason and keys");
    }

    #[test]
    fn finished_items_offer_to_reopen() {
        let rows = feedback(&store(), "today", day(TODAY));
        let subtitle = rows["items"][1]["subtitle"].as_str().unwrap();
        assert_eq!(subtitle, "#work  ·  ↩ off today  ⇧↩ reopen  ⌥↩ drop", "a finished item should offer reopen on ⇧↩");
    }

    #[test]
    fn capture_rows_preview_the_parsed_item() {
        for text in ["add Buy milk #home due:+2 !today", "+ Buy milk #home due:+2 !today"] {
            let row = first(text);
            assert_eq!(row["title"], "+ Buy milk", "{text:?} should preview the captured text");
            let expected = "New task in #home  ·  due 2026-12-01  ·  on today's list  ·  ↩ to capture";
            assert_eq!(row["subtitle"], expected, "{text:?} should preview areas, due date and today flag");
            assert_eq!(row["arg"], "Buy milk #home due:+2 !today", "{text:?} should pass the raw line to capture");
            assert_eq!(row["variables"]["action"], "add", "{text:?} should capture on ↩");
        }
    }

    #[test]
    fn export_rows_lead_the_items_they_cover() {
        assert_eq!(titles("pdf #home"), ["Write PDF of 2 items", "○ task tap", "✦ task idea"], "pdf should head the matching items");
        let row = first("org today");
        let expected = json!({ "action": "org", "scope": "today", "query": "" });
        assert_eq!(row["variables"], expected, "an export row should carry its format and scope");
        assert_eq!(first("md zzz")["valid"], false, "an export of nothing should not be actionable");
        assert_eq!(first("pdf")["variables"]["scope"], "all", "a bare export should cover every open item");
    }

    #[test]
    fn completes_command_words_from_two_letters() {
        let row = first("su");
        assert_eq!((row["title"].clone(), row["autocomplete"].clone(), row["valid"].clone()), (json!("suggested"), json!("suggested "), json!(false)), "su should offer suggested");
        let rows = feedback(&store(), "a", day(TODAY));
        let completions = rows["items"].as_array().unwrap().iter().filter(|row| row.get("autocomplete").is_some()).count();
        assert_eq!(completions, 0, "one letter should search, not complete");
    }

    #[test]
    fn completes_area_names_in_place() {
        let feedback = feedback(&store(), "pdf #ho", day(TODAY));
        let row = &feedback["items"][0];
        assert_eq!((row["title"].clone(), row["autocomplete"].clone()), (json!("#home"), json!("pdf #home ")), "#ho should complete to #home in place");
        assert_eq!(titles("#"), ["#admin", "#home", "#work"], "a bare # should list every area");
    }

    #[test]
    fn explains_empty_results() {
        for (text, expected) in [("today zzz", "Nothing picked for today"), ("all zzz", "No match")] {
            assert_eq!(titles(text), [expected], "{text:?} should explain the empty list");
        }
        let empty = Store { dir: PathBuf::from("/data"), items: Vec::new() };
        let feedback = feedback(&empty, "", day(TODAY));
        assert_eq!(feedback["items"][0]["title"], "No items yet", "an empty database should invite capture");
    }

    #[test]
    fn window_row_opens_the_window() {
        assert_eq!(first("window")["variables"]["action"], "window", "window should route to the window");
    }
}
