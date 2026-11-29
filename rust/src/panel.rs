use crate::capture::{self, Draft};
use crate::export::{self, Delivery};
use crate::item::{format_day, Item, Kind, Status};
use crate::render;
use crate::search::{self, Search};
use crate::store::Store;
use crate::view::{area_counts, Row};
use chrono::{Days, NaiveDate};
use serde_json::{json, Map, Value};

pub const CAPTURE: &str = "capture";
const SEARCH_VIEW: &str = "";
const ALL_VIEW: &str = "all";
const ONE_VIEW: &str = "one:";
const QUIET: &str = "secondaryLabelColor";
const SEARCH_KEYS: &str = "↩ actions for this item\n⇧↩ actions for everything listed\n⎋ close";
const MENU_KEYS: &str = "↩ do it\n↑ ↓ choose, type to narrow\n⎋ back to the search";
const NOTHING_SELECTED: &str = "Nothing is selected";

pub struct Spot<'a> {
    pub typed: &'a str,
    pub selected: &'a str,
    pub view: &'a str,
    pub back: &'a str,
}

struct Entry {
    key: &'static str,
    glyph: &'static str,
    title: String,
    note: String,
}

type Ids = Map<String, Value>;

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

fn joined(parts: impl IntoIterator<Item = Option<String>>) -> String {
    parts.into_iter().flatten().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("  ·  ")
}

fn tags(item: &Item) -> String {
    item.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ")
}

fn meta(row: &Row, today: NaiveDate) -> String {
    let due = row.item.due.map(|due| format!("due {}", format_day(due)));
    let picked = (row.item.is_open() && row.item.is_picked_for(today)).then(|| "today".to_string());
    joined([Some(tags(row.item)), due, picked, row.reason.clone()])
}

fn facts(item: &Item) -> String {
    let state = format!("{} {}", item.status.name(), item.kind.name());
    let created = format!("created {}", format_day(item.created));
    let done = item.done.map(|done| format!("done {}", format_day(done)));
    joined([Some(state), Some(created), done])
}

fn item_row(row: &Row, today: NaiveDate) -> Value {
    json!({
        "uid": row.item.id,
        "mark.image": symbol(item_symbol(row.item, today)),
        "title.text": row.item.text,
        "meta.text": meta(row, today),
        "d_title": row.item.text,
        "d_meta": format!("{}\n{}", meta(row, today), facts(row.item)),
        "d_keys": SEARCH_KEYS,
    })
}

fn draft_note(draft: &Draft) -> String {
    let areas = if draft.areas.is_empty() { "#inbox".to_string() } else { draft.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ") };
    let due = draft.due.map(|due| format!("due {}", format_day(due)));
    let picked = draft.today.then(|| "on today's list".to_string());
    joined([Some(format!("new {} in {areas}", draft.kind.name())), due, picked])
}

fn capture_row(draft: &Draft) -> Value {
    json!({
        "uid": CAPTURE,
        "mark.image": symbol("plus.circle"),
        "title.text": format!("Capture: {}", draft.text),
        "meta.text": draft_note(draft),
        "d_title": draft.text,
        "d_meta": draft_note(draft),
        "d_keys": "↩ capture it as a new item\n⎋ close",
    })
}

fn entry_row(entry: &Entry) -> Value {
    json!({
        "uid": entry.key,
        "mark.image": symbol(entry.glyph),
        "title.text": entry.title,
        "meta.text": entry.note,
        "d_title": entry.title,
        "d_meta": entry.note,
        "d_keys": MENU_KEYS,
    })
}

fn detail_of(row: Option<&Value>) -> [(&'static str, Value); 3] {
    let text = |key: &str| row.and_then(|row| row.get(key)).cloned().unwrap_or(json!(""));
    [("d_title", json!({ "text": text("d_title") })), ("d_meta", json!({ "text": text("d_meta") })), ("d_keys", json!({ "text": text("d_keys") }))]
}

fn list_ids(rows: Vec<Value>, placeholder: &str) -> Ids {
    let mut ids = Ids::new();
    ids.extend(detail_of(rows.first()).map(|(id, value)| (id.to_string(), value)));
    let select = rows.first().and_then(|row| row.get("uid")).cloned().unwrap_or(json!(""));
    ids.insert("items".into(), json!({ "data": { "src": rows }, "select": select, "placeholder": placeholder }));
    ids
}

fn status(text: &str, colour: &str) -> Value {
    json!({ "text": text, "colour": colour })
}

fn empty_note(search: &Search) -> &'static str {
    match search.flag {
        None if search.query.is_empty() => "Nothing for today and nothing to suggest. Type a line and press ↩ to capture it",
        None => "No match. Add some plain words to capture this line as a new item",
        _ => "Nothing here",
    }
}

fn search_ids(store: &Store, typed: &str, today: NaiveDate) -> Ids {
    let search = search::parse(typed);
    let found = search::found(&store.items, &search, today);
    let mut rows: Vec<Value> = found.iter().map(|row| item_row(row, today)).collect();
    rows.extend(search::draft(&search, today).map(|draft| capture_row(&draft)));
    let mut ids = list_ids(rows, empty_note(&search));
    ids.insert("status".into(), status(&format!("{} found  ·  {}", found.len(), search::describe(&search)), QUIET));
    ids
}

struct Stats {
    open: usize,
    picked: usize,
    done_today: usize,
    overdue: usize,
    due_soon: usize,
    done_week: usize,
    projects: usize,
    ideas: usize,
}

fn count(items: &[Item], test: impl Fn(&Item) -> bool) -> usize {
    items.iter().filter(|item| test(item)).count()
}

fn stats(items: &[Item], today: NaiveDate) -> Stats {
    let week_ago = today.checked_sub_days(Days::new(6)).unwrap_or(today);
    let soon = today.checked_add_days(Days::new(3)).unwrap_or(today);
    let open = |item: &Item| item.is_open();
    Stats {
        open: count(items, open),
        picked: count(items, |item| open(item) && item.is_picked_for(today)),
        done_today: count(items, |item| item.done == Some(today)),
        overdue: count(items, |item| open(item) && item.due.is_some_and(|due| due < today)),
        due_soon: count(items, |item| open(item) && item.due.is_some_and(|due| due >= today && due <= soon)),
        done_week: count(items, |item| item.done.is_some_and(|done| done >= week_ago)),
        projects: count(items, |item| open(item) && item.kind == Kind::Project),
        ideas: count(items, |item| open(item) && item.kind == Kind::Idea),
    }
}

fn area_row(area: &str, open: usize, most: usize, picked: usize) -> Value {
    let today = if picked > 0 { format!("{picked} today") } else { String::new() };
    json!({
        "uid": area,
        "aname.text": format!("#{area}"),
        "abar.progress": open as f64 / most.max(1) as f64,
        "acount.text": open.to_string(),
        "atoday.text": today,
    })
}

fn area_rows(items: &[Item], today: NaiveDate) -> Vec<Value> {
    let counts = area_counts(items);
    let most = counts.values().copied().max().unwrap_or(0);
    let picked = |area: &str| count(items, |item| item.is_open() && item.is_picked_for(today) && item.areas.contains(area));
    counts.iter().map(|(area, open)| area_row(area, *open, most, picked(area))).collect()
}

fn overview_ids(items: &[Item], today: NaiveDate) -> Ids {
    let stats = stats(items, today);
    let line = |text: String| json!({ "text": text });
    let mut ids = Ids::new();
    ids.insert("o_today".into(), line(format!("{} on today's list  ·  {} done today", stats.picked, stats.done_today)));
    ids.insert("o_due".into(), line(format!("{} overdue  ·  {} due within 3 days", stats.overdue, stats.due_soon)));
    ids.insert("o_open".into(), line(format!("{} open  ·  {} projects  ·  {} ideas", stats.open, stats.projects, stats.ideas)));
    ids.insert("o_week".into(), line(format!("{} done in the last 7 days", stats.done_week)));
    ids.insert("areastats".into(), json!({ "data": { "src": area_rows(items, today) } }));
    ids
}

fn action(view: &str, back: &str, ids: Ids) -> Value {
    json!({ "variables": { "view": view, "back": back }, "update": { "ids": ids } })
}

fn search_view(store: &Store, typed: &str, today: NaiveDate, message: Option<&str>) -> Value {
    let mut ids = search_ids(store, typed, today);
    ids.insert("query".into(), json!({ "text": typed }));
    ids.extend(overview_ids(&store.items, today));
    ids.insert("notice".into(), status(message.unwrap_or_default(), "labelColor"));
    action(SEARCH_VIEW, "", ids)
}

fn item_entries(item: &Item, today: NaiveDate) -> Vec<Entry> {
    let entry = |key, glyph, title: &str| Entry { key, glyph, title: title.to_string(), note: item.text.clone() };
    let picked = item.is_picked_for(today);
    let mut entries = Vec::new();
    if item.is_open() {
        entries.push(entry("today", "sun.max", if picked { "Take off today's list" } else { "Put on today's list" }));
    }
    if item.status != Status::Dropped {
        entries.push(entry("done", "checkmark.circle", if item.is_open() { "Mark done" } else { "Reopen" }));
        entries.push(entry("drop", "xmark.circle", "Drop"));
    }
    entries.push(entry("copy", "doc.on.doc", "Copy its text"));
    entries.push(Entry { key: "every", glyph: "square.stack", title: "Everything listed…".into(), note: "the same for all items of the search  ·  ⇧↩".into() });
    entries
}

fn counted(number: usize) -> String {
    if number == 1 {
        "1 item".to_string()
    } else {
        format!("{number} items")
    }
}

fn found_entries(found: &[Row], described: &str, today: NaiveDate) -> Vec<Entry> {
    let tally = |test: fn(&Item, NaiveDate) -> bool| found.iter().filter(|row| test(row.item, today)).count();
    let batch: [(&'static str, &'static str, &str, usize); 5] = [
        ("all-today", "sun.max", "Put on today's list", tally(|item, today| item.is_open() && !item.is_picked_for(today))),
        ("all-untoday", "sun.min", "Take off today's list", tally(|item, today| item.is_open() && item.is_picked_for(today))),
        ("all-done", "checkmark.circle", "Mark done", tally(|item, _| item.is_open())),
        ("all-reopen", "arrow.uturn.backward.circle", "Reopen", tally(|item, _| item.status == Status::Done)),
        ("all-drop", "xmark.circle", "Drop", tally(|item, _| item.is_open())),
    ];
    let note = |number: usize| format!("{} of the {} found  ·  {described}", number, found.len());
    let mut entries: Vec<Entry> = batch.into_iter().filter(|(.., number)| *number > 0).map(|(key, glyph, title, number)| Entry { key, glyph, title: format!("{title}: {}", counted(number)), note: note(number) }).collect();
    let exports = [("pdf", "doc.richtext", "PDF overview for the tablet"), ("md", "doc.plaintext", "Markdown export"), ("org", "doc.text", "Org export")];
    entries.extend(exports.into_iter().filter(|_| !found.is_empty()).map(|(key, glyph, title)| Entry { key, glyph, title: title.to_string(), note: format!("{}, grouped by area  ·  {described}", counted(found.len())) }));
    entries
}

fn narrowed(entries: Vec<Entry>, typed: &str) -> Vec<Entry> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    entries.into_iter().filter(|entry| words.iter().all(|word| entry.title.to_lowercase().contains(word))).collect()
}

fn menu_ids(entries: Vec<Entry>, typed: &str, heading: &str) -> Ids {
    let rows = narrowed(entries, typed).iter().map(entry_row).collect();
    let mut ids = list_ids(rows, "No such action. ⎋ goes back to the search");
    ids.insert("status".into(), status(heading, QUIET));
    ids
}

fn entries_of(store: &Store, view: &str, back: &str, today: NaiveDate) -> Result<(Vec<Entry>, String), String> {
    if let Some(id) = view.strip_prefix(ONE_VIEW) {
        let item = store.items.iter().find(|item| item.id == id).ok_or("That item is not in the file any more")?;
        return Ok((item_entries(item, today), format!("Actions for: {}", item.text)));
    }
    let search = search::parse(back);
    let found = search::found(&store.items, &search, today);
    let heading = format!("Actions for all {} listed  ·  {}", found.len(), search::describe(&search));
    Ok((found_entries(&found, &search::describe(&search), today), heading))
}

fn menu_view(store: &Store, view: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let (entries, heading) = entries_of(store, view, back, today)?;
    let mut ids = menu_ids(entries, "", &heading);
    ids.insert("query".into(), json!({ "text": "" }));
    ids.insert("notice".into(), status("", "labelColor"));
    Ok(action(view, back, ids))
}

fn narrowing(store: &Store, spot: &Spot, typed: &str, today: NaiveDate) -> Result<Value, String> {
    let (entries, heading) = entries_of(store, spot.view, spot.back, today)?;
    Ok(json!({ "update": { "ids": menu_ids(entries, typed, &heading) } }))
}

pub fn start(store: &Store, typed: &str, today: NaiveDate) -> Value {
    search_view(store, typed, today, None)
}

pub fn typed(store: &Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let shifted = spot.typed.contains('\n');
    let text = spot.typed.replace('\n', "");
    match (spot.view, shifted) {
        (SEARCH_VIEW, true) => menu_view(store, ALL_VIEW, &text, today),
        (SEARCH_VIEW, false) => Ok(json!({ "update": { "ids": search_ids(store, &text, today) } })),
        (_, true) => menu_view(store, spot.view, spot.back, today),
        (_, false) => narrowing(store, spot, &text, today),
    }
}

pub fn all(store: &Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let back = if spot.view == SEARCH_VIEW { spot.typed } else { spot.back };
    menu_view(store, ALL_VIEW, back, today)
}

pub fn leave(store: &Store, spot: &Spot, today: NaiveDate) -> Value {
    if spot.view == SEARCH_VIEW {
        json!({ "finish": {} })
    } else {
        search_view(store, spot.back, today, None)
    }
}

fn change_one(store: &mut Store, id: &str, key: &str, today: NaiveDate) -> Result<String, String> {
    let item = store.find_mut(id)?;
    let message = match key {
        "today" => {
            item.toggle_today(today);
            if item.is_picked_for(today) { "On today's list" } else { "Off today's list" }
        }
        "done" => {
            item.toggle_done(today);
            if item.is_open() { "Reopened" } else { "Done" }
        }
        "drop" => {
            item.drop_it();
            "Dropped"
        }
        other => return Err(format!("unknown action {other:?}")),
    };
    let message = format!("{message}: {}", item.text);
    store.save().map(|_| message)
}

fn applies(key: &str, item: &Item, today: NaiveDate) -> bool {
    match key {
        "all-today" => item.is_open() && !item.is_picked_for(today),
        "all-untoday" => item.is_open() && item.is_picked_for(today),
        "all-done" | "all-drop" => item.is_open(),
        "all-reopen" => item.status == Status::Done,
        _ => false,
    }
}

fn change(key: &str, item: &mut Item, today: NaiveDate) {
    match key {
        "all-today" | "all-untoday" => item.toggle_today(today),
        "all-done" | "all-reopen" => item.toggle_done(today),
        _ => item.drop_it(),
    }
}

fn change_found(store: &mut Store, back: &str, key: &'static str, today: NaiveDate) -> Result<String, String> {
    let search = search::parse(back);
    let ids: Vec<String> = search::found(&store.items, &search, today).iter().filter(|row| applies(key, row.item, today)).map(|row| row.item.id.clone()).collect();
    for id in &ids {
        change(key, store.find_mut(id)?, today);
    }
    let verb = match key {
        "all-today" => "Put on today's list",
        "all-untoday" => "Took off today's list",
        "all-done" => "Marked done",
        "all-reopen" => "Reopened",
        _ => "Dropped",
    };
    store.save().map(|_| format!("{verb}: {}", counted(ids.len())))
}

fn export_found(store: &Store, back: &str, format: &str, today: NaiveDate) -> Result<Delivery, String> {
    let search = search::parse(back);
    let found = search::found(&store.items, &search, today);
    let title = format!("{} · {}", search::describe(&search), format_day(today));
    let overview = render::overview(&found, &search.query, title);
    export::deliver(export::write(&store.dir, &overview, format)?, format)
}

fn after_export(store: &Store, back: &str, delivery: Delivery, today: NaiveDate) -> Value {
    match delivery {
        Delivery::Sent(message) => search_view(store, back, today, Some(&message)),
        Delivery::Open(path) => {
            let shown = path.display().to_string();
            let mut action = search_view(store, back, today, Some(&format!("Wrote {shown}")));
            action["open"] = json!({ "type": "file", "src": shown });
            action
        }
    }
}

fn copied(store: &Store, id: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let text = store.items.iter().find(|item| item.id == id).map(|item| item.text.clone()).ok_or("That item is not in the file any more")?;
    let mut action = search_view(store, back, today, Some("Copied"));
    action["copy"] = json!({ "type": "text", "src": text });
    Ok(action)
}

fn pick_for_one(store: &mut Store, id: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    match spot.selected {
        "every" => menu_view(store, ALL_VIEW, spot.back, today),
        "copy" => copied(store, id, spot.back, today),
        key => {
            let message = change_one(store, id, key, today)?;
            Ok(search_view(store, spot.back, today, Some(&message)))
        }
    }
}

fn pick_for_found(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    if let Some(format) = export::FORMATS.into_iter().find(|format| *format == spot.selected) {
        let delivery = export_found(store, spot.back, format, today)?;
        return Ok(after_export(store, spot.back, delivery, today));
    }
    let keys = ["all-today", "all-untoday", "all-done", "all-reopen", "all-drop"];
    let key = keys.into_iter().find(|key| *key == spot.selected).ok_or_else(|| format!("unknown action {:?}", spot.selected))?;
    let message = change_found(store, spot.back, key, today)?;
    Ok(search_view(store, spot.back, today, Some(&message)))
}

fn captured(store: &mut Store, line: &str, today: NaiveDate) -> Result<Value, String> {
    let message = capture::record(store, &search::parse(line).words, today)?;
    Ok(search_view(store, "", today, Some(&message)))
}

pub fn enter(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let typed = spot.typed.replace('\n', "");
    match (spot.view, spot.selected) {
        (_, "") => Err(NOTHING_SELECTED.into()),
        (SEARCH_VIEW, CAPTURE) => captured(store, &typed, today),
        (SEARCH_VIEW, id) => menu_view(store, &format!("{ONE_VIEW}{id}"), &typed, today),
        (ALL_VIEW, _) => pick_for_found(store, spot, today),
        (view, _) => pick_for_one(store, view.strip_prefix(ONE_VIEW).unwrap_or_default(), spot, today),
    }
}

pub fn failure(message: &str) -> Value {
    json!({ "update": { "ids": { "notice": status(message, "systemRedColor") } }, "sound": { "src": "Basso" } })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::store::Store;

    const TODAY: &str = "2026-11-29";

    fn store(name: &str) -> Store {
        let mut picked = task("picked", &["work"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let mut overdue = task("overdue", &["admin"], "2026-11-03");
        overdue.due = Some(day("2026-11-20"));
        let mut idea = task("idea", &["home"], "2026-11-04");
        idea.kind = Kind::Idea;
        let mut finished = task("finished", &["home"], "2026-11-02");
        finished.toggle_done(day("2026-11-27"));
        let dir = std::env::temp_dir().join(format!("areas-panel-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        Store { dir, items: vec![picked, overdue, idea, finished, task("tap", &["home"], "2026-11-05")] }
    }

    fn spot<'a>(typed: &'a str, selected: &'a str, view: &'a str, back: &'a str) -> Spot<'a> {
        Spot { typed, selected, view, back }
    }

    fn uids(action: &Value) -> Vec<String> {
        let rows = action["update"]["ids"]["items"]["data"]["src"].as_array().unwrap();
        rows.iter().map(|row| row["uid"].as_str().unwrap().to_string()).collect()
    }

    fn text_of<'a>(action: &'a Value, id: &str) -> &'a str {
        action["update"]["ids"][id]["text"].as_str().unwrap()
    }

    #[test]
    fn starts_with_picks_then_suggestions_and_the_overview() {
        let store = store("start");
        let action = start(&store, "", day(TODAY));
        assert_eq!(uids(&action), ["picked", "overdue", "tap"], "start should list today's picks, then suggestions");
        assert_eq!(action["variables"], json!({ "view": "", "back": "" }), "start should be in the search view");
        assert_eq!(action["update"]["ids"]["items"]["select"], "picked", "start should select the first row");
        let lines = ["o_today", "o_due", "o_open", "o_week"].map(|id| text_of(&action, id).to_string());
        let expected = ["1 on today's list  ·  0 done today", "1 overdue  ·  0 due within 3 days", "4 open  ·  0 projects  ·  1 ideas", "1 done in the last 7 days"];
        assert_eq!(lines, expected, "start should fill the overview counts");
    }

    #[test]
    fn overview_lists_areas_with_bars_scaled_to_the_busiest() {
        let store = store("areas");
        let action = start(&store, "", day(TODAY));
        let expected = json!([
            { "uid": "admin", "aname.text": "#admin", "abar.progress": 0.5, "acount.text": "1", "atoday.text": "" },
            { "uid": "home", "aname.text": "#home", "abar.progress": 1.0, "acount.text": "2", "atoday.text": "" },
            { "uid": "work", "aname.text": "#work", "abar.progress": 0.5, "acount.text": "1", "atoday.text": "1 today" },
        ]);
        assert_eq!(action["update"]["ids"]["areastats"]["data"]["src"], expected, "the overview should list each area's open and today counts");
    }

    #[test]
    fn typing_filters_the_list_and_offers_capture_last() {
        let store = store("typing");
        let action = typed(&store, &spot("task #home", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["tap", "idea", CAPTURE], "typing should list matches, then the capture row");
        assert_eq!(text_of(&action, "status"), "2 found  ·  Open · task #home", "typing should summarise the search");
        assert!(action["update"]["ids"].get("query").is_none(), "typing should not rewrite the field");
        assert_eq!(text_of(&action, "d_title"), "task tap", "typing should show the first row in the side pane");
    }

    #[test]
    fn an_area_prefix_lists_every_area_it_starts() {
        let mut store = store("prefix");
        store.items.push(task("weekly", &["week"], "2026-11-06"));
        let action = typed(&store, &spot("#w", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["picked", "weekly"], "#w should list items of #work and #week, and offer no capture");
    }

    #[test]
    fn enter_on_an_item_opens_its_menu_and_remembers_the_search() {
        let mut store = store("menu");
        let action = enter(&mut store, &spot("task", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["today", "done", "drop", "copy", "every"], "↩ should list the item's actions");
        assert_eq!(action["variables"], json!({ "view": "one:tap", "back": "task" }), "↩ should remember the item and the search");
        assert_eq!(text_of(&action, "query"), "", "↩ should clear the field for narrowing");
        assert_eq!(text_of(&action, "status"), "Actions for: task tap", "↩ should say whose actions these are");
    }

    #[test]
    fn menus_only_offer_what_fits() {
        let mut store = store("fits");
        let finished = enter(&mut store, &spot("+done", "finished", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&finished), ["done", "drop", "copy", "every"], "a finished item should not offer today");
        let titles: Vec<&str> = finished["update"]["ids"]["items"]["data"]["src"].as_array().unwrap().iter().map(|row| row["title.text"].as_str().unwrap()).collect();
        assert_eq!(titles[0], "Reopen", "a finished item should offer Reopen");
    }

    #[test]
    fn typing_in_a_menu_narrows_its_entries() {
        let store = store("narrow");
        let action = typed(&store, &spot("dr", "today", "one:tap", "task"), day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["drop"], "typing in a menu should narrow the entries");
        assert!(action.get("variables").is_none(), "narrowing should stay in the menu");
    }

    #[test]
    fn picking_an_entry_acts_and_returns_to_the_search() {
        let mut store = store("pick");
        let action = enter(&mut store, &spot("", "today", "one:tap", "task"), day(TODAY)).unwrap();
        assert!(store.items[4].is_picked_for(day(TODAY)), "picking today should put the item on today's list");
        assert_eq!(action["variables"], json!({ "view": "", "back": "" }), "picking should return to the search view");
        assert_eq!(text_of(&action, "query"), "task", "picking should restore the search text");
        assert_eq!(text_of(&action, "notice"), "On today's list: task tap", "picking should report what happened");
        assert_eq!(Store::open(store.dir.clone()).unwrap().items, store.items, "picking should save the file");
    }

    #[test]
    fn shift_enter_opens_the_menu_for_everything_listed() {
        let store = store("shift");
        for action in [typed(&store, &spot("task\n", "tap", "", ""), day(TODAY)).unwrap(), all(&store, &spot("task", "tap", "", ""), day(TODAY)).unwrap()] {
            assert_eq!(uids(&action), ["all-today", "all-untoday", "all-done", "all-drop", "pdf", "md", "org"], "⇧↩ should list the batch actions that fit");
            assert_eq!(action["variables"], json!({ "view": "all", "back": "task" }), "⇧↩ should remember the search without the line break");
            assert_eq!(text_of(&action, "query"), "", "⇧↩ should clear the field, line break included");
        }
        let titles = typed(&store, &spot("task\n", "", "", ""), day(TODAY)).unwrap();
        let first = &titles["update"]["ids"]["items"]["data"]["src"][0];
        assert_eq!((first["title.text"].as_str().unwrap(), first["meta.text"].as_str().unwrap()), ("Put on today's list: 3 items", "3 of the 4 found  ·  Open · task"), "a batch entry should say how many it takes");
    }

    #[test]
    fn batch_actions_change_every_item_they_fit() {
        let mut store = store("batch");
        let action = enter(&mut store, &spot("", "all-today", "all", "#home"), day(TODAY)).unwrap();
        let picked: Vec<bool> = store.items.iter().map(|item| item.is_picked_for(day(TODAY))).collect();
        assert_eq!(picked, [true, false, true, false, true], "the batch should pick every open #home item and leave the rest");
        assert_eq!(text_of(&action, "notice"), "Put on today's list: 2 items", "the batch should report its count");
        assert_eq!(text_of(&action, "query"), "#home", "the batch should return to its search");
    }

    #[test]
    fn exports_open_the_written_file() {
        let mut store = store("export");
        let action = enter(&mut store, &spot("", "org", "all", "#home"), day(TODAY)).unwrap();
        let path = store.dir.join("export").join("Open-home-2026-11-29.org");
        assert_eq!(action["open"], json!({ "type": "file", "src": path.display().to_string() }), "an export should open its file");
        let written = std::fs::read_to_string(path).unwrap();
        assert_eq!(written, "#+TITLE: Open · #home · 2026-11-29\n\n* home\n** TODO task tap\n** task idea :idea:\n", "an export should cover the items listed");
    }

    #[test]
    fn enter_on_the_capture_row_adds_the_item() {
        let mut store = store("capture");
        let action = enter(&mut store, &spot("Buy milk #home due:+1", CAPTURE, "", ""), day(TODAY)).unwrap();
        let added = store.items.last().unwrap();
        assert_eq!((added.text.as_str(), added.due), ("Buy milk", Some(day("2026-11-30"))), "↩ on the capture row should add the parsed item");
        assert_eq!(text_of(&action, "query"), "", "capture should clear the field");
        assert_eq!(text_of(&action, "notice"), "Captured task “Buy milk” in #home", "capture should confirm what it added");
    }

    #[test]
    fn every_entry_and_copy_work_from_an_item_menu() {
        let mut store = store("every");
        let every = enter(&mut store, &spot("", "every", "one:tap", "#home"), day(TODAY)).unwrap();
        assert_eq!(every["variables"], json!({ "view": "all", "back": "#home" }), "Everything listed… should open the batch menu for the same search");
        let copy = enter(&mut store, &spot("", "copy", "one:tap", "#home"), day(TODAY)).unwrap();
        assert_eq!(copy["copy"], json!({ "type": "text", "src": "task tap" }), "Copy should put the item's text on the clipboard");
    }

    #[test]
    fn failures_show_in_the_notice_line() {
        let action = failure("boom");
        assert_eq!((text_of(&action, "notice"), action["sound"]["src"].as_str()), ("boom", Some("Basso")), "failure should show the message and play the error sound");
    }

    #[test]
    fn escape_leaves_a_menu_then_closes() {
        let store = store("leave");
        let back = leave(&store, &spot("dr", "drop", "one:tap", "task"), day(TODAY));
        assert_eq!((back["variables"].clone(), text_of(&back, "query")), (json!({ "view": "", "back": "" }), "task"), "⎋ in a menu should restore the search");
        assert_eq!(leave(&store, &spot("task", "tap", "", ""), day(TODAY)), json!({ "finish": {} }), "⎋ in the search should close the panel");
    }

    #[test]
    fn refuses_to_act_without_a_selection() {
        let mut store = store("nothing");
        let error = enter(&mut store, &spot("zzz +all", "", "", ""), day(TODAY)).err();
        assert_eq!(error.as_deref(), Some(NOTHING_SELECTED), "↩ with nothing selected should say so");
        let gone = enter(&mut store, &spot("", "today", "one:missing", ""), day(TODAY));
        assert!(gone.is_err(), "acting on a vanished item should fail cleanly");
    }
}
