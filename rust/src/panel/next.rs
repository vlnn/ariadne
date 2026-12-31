use super::{closing, entry, entry_row, item_row, joined, list_ids, menu_view, overview_ids, start_item, startable_item, status, Ids, NOTHING_SELECTED, ONE_VIEW, OPEN_VIEW, QUIET, VIEW_ROW_KEYS};
use crate::guide;
use crate::search::{self, Search};
use crate::store::Store;
use crate::view::Row;
use chrono::NaiveDate;
use serde_json::{json, Value};

pub const VIEW: &str = "next";
pub const FROM: &str = "from:next ";
pub const HINT: &str = "↩ starts the clock · {drop} drops · {today} today · {done} done · type to narrow · ⌃[ back";
const KEYS: &str = "↩ start the clock, and the panel closes\n{today} today · {done} done · {drop} drop · {edit} edit\n{capture} menu · {all} all listed · ⌃[ back";
const NOTHING_WAITS: &str = "Nothing is waiting. ⌃[ goes back to the list";

pub fn everything(filter: &str) -> String {
    format!("{} +sug", filter.trim()).trim().to_string()
}

fn asked(store: &Store, filter: &str) -> Search {
    search::parse(&everything(filter), &store.items)
}

fn summary(found: usize, search: &Search) -> String {
    let narrowed = if search.words.is_empty() { String::new() } else { format!(" · {}", search.words) };
    format!("{found} waiting  ·  Next{narrowed}")
}

fn keyed(mut row: Value) -> Value {
    row["d_keys"] = json!(KEYS);
    row
}

pub fn ids(store: &Store, filter: &str, today: NaiveDate) -> Ids {
    let search = asked(store, filter);
    let rows: Vec<Value> = search::found(&store.items, &search, today).iter().map(|row| keyed(item_row(store, row, today))).collect();
    let counted = summary(rows.len(), &search);
    let mut ids = list_ids(rows, NOTHING_WAITS);
    ids.extend(overview_ids(store, today));
    ids.insert("status".into(), status(&counted, QUIET));
    ids
}

fn first_note(first: &Row) -> String {
    joined([Some(format!("first: {}", first.item.text)), first.reason.clone()])
}

pub fn waiting_row(store: &Store, today: NaiveDate) -> Option<Value> {
    let rows = search::found(&store.items, &asked(store, ""), today);
    let view = guide::view_named(VIEW)?;
    let title = format!("{}: {} waiting", view.title, rows.len());
    let mut row = entry_row(&entry(&format!("{OPEN_VIEW}{VIEW}"), view.glyph, &title, &first_note(rows.first()?)));
    row["d_keys"] = json!(VIEW_ROW_KEYS);
    Some(row)
}

pub fn started(store: &mut Store, id: &str, today: NaiveDate) -> Result<Value, String> {
    startable_item(store, id)?;
    Ok(closing(&start_item(store, id, None, today)?))
}

pub fn menu(store: &Store, id: &str, filter: &str, today: NaiveDate) -> Result<Value, String> {
    if id.is_empty() {
        return Err(NOTHING_SELECTED.into());
    }
    menu_view(store, &format!("{ONE_VIEW}{id}"), &format!("{FROM}{filter}"), today)
}

#[cfg(test)]
mod tests {
    use super::super::{all, enter, leave, open_view, opened_in, shortcut, start, start_in, typed, Spot, CAPTURE};
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::item::{Item, Kind};
    use crate::journal::Target;
    use chrono::Duration;
    use serde_json::json;

    const TODAY: &str = "2026-11-29";

    fn waiting_items() -> Vec<Item> {
        let mut carried = task("carried", &["home"], "2026-11-20");
        carried.today = Some(day("2026-11-28"));
        let mut overdue = task("overdue", &["admin"], "2026-11-03");
        overdue.due = Some(day("2026-11-20"));
        let mut picked = task("picked", &["work"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let mut idea = task("idea", &["home"], "2026-11-04");
        idea.kind = Kind::Idea;
        vec![carried, overdue, picked, idea, task("tap", &["home"], "2026-11-05"), task("fern", &["garden"], "2026-11-06")]
    }

    fn store_of(name: &str, items: Vec<Item>) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-next-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let journal = crate::journal::Journal::empty(&dir);
        let reminders = crate::remind::Reminders::empty(&dir);
        Store { dir, items, journal, now: day(TODAY).and_hms_opt(15, 0, 0).unwrap(), starts: Duration::zero(), aliases: Default::default(), reminders, power: Default::default(), seen: Default::default(), budgets: Vec::new(), resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
    }

    fn store(name: &str) -> Store {
        store_of(name, waiting_items())
    }

    fn today() -> NaiveDate {
        day(TODAY)
    }

    fn spot<'a>(typed: &'a str, selected: &'a str, view: &'a str, back: &'a str) -> Spot<'a> {
        Spot { typed, selected, view, back }
    }

    fn rows(action: &Value) -> Vec<Value> {
        action["update"]["ids"]["items"]["data"]["src"].as_array().cloned().unwrap_or_default()
    }

    fn uids(action: &Value) -> Vec<String> {
        rows(action).iter().map(|row| row["uid"].as_str().unwrap().to_string()).collect()
    }

    fn text_of<'a>(action: &'a Value, id: &str) -> &'a str {
        action["update"]["ids"][id]["text"].as_str().unwrap_or_default()
    }

    fn place(action: &Value) -> (&str, &str, &str) {
        (action["variables"]["view"].as_str().unwrap_or_default(), action["variables"]["back"].as_str().unwrap_or_default(), text_of(action, "query"))
    }

    #[test]
    fn lists_what_waits_with_its_reason_and_its_keys() {
        let store = store("lists");
        let action = open_view(&store, VIEW, "", today()).unwrap();
        assert_eq!(uids(&action), ["carried", "overdue", "fern"], "next should list carried over, then due, then the oldest of each uncovered area");
        let shown: Vec<(String, String)> = rows(&action).iter().map(|row| (row["meta.text"].as_str().unwrap().to_string(), row["d_keys"].as_str().unwrap().to_string())).collect();
        let expected = ["#home  ·  carried over from 2026-11-28", "#admin  ·  due 2026-11-20  ·  overdue since 2026-11-20", "#garden  ·  oldest in #garden"].map(|meta| (meta.to_string(), crate::keys::spell(KEYS)));
        assert_eq!(shown, expected, "each row should say why it waits and which keys act on it");
        assert_eq!((place(&action), text_of(&action, "status")), ((VIEW, "", ""), "3 waiting  ·  Next"), "next should be a view of its own and count what waits");
        assert_eq!(action["update"]["ids"]["query"]["placeholder"], HINT, "the line should say what the keys do");
        assert_eq!(text_of(&action, "o_today"), "1 on today's list  ·  0 done today", "the pane should hold the overview, as the hotkey opens here first");
    }

    #[test]
    fn the_line_narrows_what_waits() {
        let store = store("narrows");
        for (filter, expected, status) in [
            ("#home", vec!["carried"], "1 waiting  ·  Next · #home"),
            ("fern", vec!["fern"], "1 waiting  ·  Next · fern"),
            ("#a #g", vec!["overdue", "fern"], "2 waiting  ·  Next · #a #g"),
            ("#home +all", vec!["carried"], "1 waiting  ·  Next · #home"),
            ("zzz", vec![], "0 waiting  ·  Next · zzz"),
        ] {
            let action = typed(&store, &spot(filter, "", VIEW, ""), today()).unwrap();
            assert_eq!((uids(&action), text_of(&action, "status")), (expected.iter().map(|id| id.to_string()).collect(), status), "{filter:?} should narrow next to {expected:?}");
        }
        let nothing = typed(&store, &spot("zzz", "", VIEW, ""), today()).unwrap();
        assert_eq!(nothing["update"]["ids"]["items"]["placeholder"], NOTHING_WAITS, "an empty next should say so");
    }

    #[test]
    fn enter_starts_the_clock_at_once_and_closes_the_panel() {
        let mut store = store("starts");
        let started = enter(&mut store, &spot("#admin", "overdue", VIEW, ""), today()).unwrap();
        assert_eq!(started, json!({ "finish": { "args": ["task overdue from 15:00"] } }), "↩ in next should start the clock without a menu and close the panel");
        assert_eq!(store.journal.running(store.now).map(|block| block.target), Some(Target::Item("overdue".into())), "the clock should run on the item");
        assert!(store.items.iter().any(|item| item.id == "overdue" && item.is_picked_for(today())), "starting should put the item on today's list");
        let gone = enter(&mut store, &spot("", "nobody", VIEW, ""), today());
        assert!(gone.is_err() && store.journal.running(store.now).is_some_and(|block| block.target == Target::Item("overdue".into())), "↩ on an item that is gone should be refused and leave the clock alone");
    }

    #[test]
    fn an_item_key_acts_and_returns_to_what_still_waits() {
        for (key, notice, left) in [
            ("drop", "Dropped: task carried  ·  +dropped lists it", vec!["overdue", "fern", "tap"]),
            ("done", "Done: task carried", vec!["overdue", "fern", "tap"]),
            ("today", "On today's list: task carried", vec!["overdue", "fern"]),
        ] {
            let mut store = store(key);
            let back = shortcut(&mut store, key, &spot("", "carried", VIEW, ""), today()).unwrap();
            assert_eq!((place(&back), text_of(&back, "notice"), uids(&back)), ((VIEW, "", ""), notice, left.iter().map(|id| id.to_string()).collect()), "{key} should act on the item and list what still waits");
        }
        let mut store = store("filtered");
        let back = shortcut(&mut store, "drop", &spot("#home", "carried", VIEW, ""), today()).unwrap();
        assert_eq!((place(&back), uids(&back)), ((VIEW, "", "#home"), vec!["tap".to_string()]), "a key should keep the filter of next");
    }

    #[test]
    fn command_enter_opens_the_menu_and_every_way_out_of_it_leads_back() {
        let mut store = store("menu");
        let menu = shortcut(&mut store, CAPTURE, &spot("#home", "carried", VIEW, ""), today()).unwrap();
        assert_eq!((place(&menu), text_of(&menu, "status")), (("one:carried", "from:next #home", ""), "Actions for: task carried"), "⌘↩ should open the item's menu and remember next with its filter");
        let returns = [
            ("leaving the menu", leave(&store, &spot("", "", "one:carried", "from:next #home"), today())),
            ("saving an edit", crate::panel::draft::saved(&mut store, "carried", "task carried #home", "from:next #home", today())),
            ("an entry", enter(&mut store, &spot("", "today", "one:carried", "from:next #home"), today()).unwrap()),
        ];
        for (what, back) in returns {
            assert_eq!(place(&back), (VIEW, "", "#home"), "{what} should return to next with its filter");
        }
        let started = enter(&mut store, &spot("", "start", "one:tap", "from:next #home"), today()).unwrap();
        assert_eq!(started["finish"]["args"][0], "task tap from 15:00", "Start the clock in that menu should start now, not read the way back as a line");
        let nothing = shortcut(&mut store, CAPTURE, &spot("", "", VIEW, ""), today());
        assert!(nothing.is_err(), "⌘↩ with nothing selected should say so");
    }

    #[test]
    fn everything_listed_is_what_waits() {
        let mut store = store("everything");
        let menu = all(&store, &spot("#home", "", VIEW, ""), today()).unwrap();
        assert_eq!((place(&menu), text_of(&menu, "status")), (("all", "#home +sug", ""), "Actions for all 1 listed  ·  Suggested · #home"), "⌘⇧↩ in next should act on what waits");
        let from_a_menu = enter(&mut store, &spot("", "every", "one:carried", "from:next "), today()).unwrap();
        assert_eq!((place(&from_a_menu), text_of(&from_a_menu, "status")), (("all", "+sug", ""), "Actions for all 3 listed  ·  Suggested"), "Everything listed… should take what next lists");
    }

    #[test]
    fn the_list_counts_what_waits_and_opens_next() {
        let mut store = store("counted");
        let home = start(&store, "", today());
        assert_eq!(uids(&home), ["picked", "view:next"], "the list should hold today's picks and one row for what waits");
        let row = &rows(&home)[1];
        assert_eq!((row["title.text"].as_str(), row["meta.text"].as_str()), (Some("Next: 3 waiting"), Some("first: task carried  ·  carried over from 2026-11-28")), "the row should count what waits and name the first");
        let opened = enter(&mut store, &spot("", "view:next", "", ""), today()).unwrap();
        assert_eq!((place(&opened), uids(&opened)), ((VIEW, "", ""), vec!["carried".to_string(), "overdue".to_string(), "fern".to_string()]), "↩ on the row should open next");
        for (typed_line, why) in [("+today", "a named list"), ("#home", "a filtered list"), ("task", "a search")] {
            assert!(!uids(&start(&store, typed_line, today())).contains(&"view:next".to_string()), "{why} should not carry the row");
        }
        let settled = store_of("settled", waiting_items().into_iter().filter(|item| item.id == "picked").collect());
        assert_eq!(uids(&start(&settled, "", today())), ["picked"], "with nothing waiting there should be no row");
    }

    #[test]
    fn the_panel_can_open_in_next() {
        let store = store("opens");
        let before = start_in(&store, "next", today()).unwrap();
        assert_eq!((place(&before), uids(&before)), ((VIEW, "", ""), vec!["carried".to_string(), "overdue".to_string(), "fern".to_string()]), "the hotkey should fill next before the panel shows");
        assert_eq!(before["update"]["ids"]["query"], json!({ "placeholder": HINT }), "loading before the panel shows should leave the line alone");
        let after = opened_in(&store, "next #home", today()).unwrap();
        assert_eq!((place(&after), uids(&after)), ((VIEW, "", "#home"), vec!["carried".to_string()]), "a filter after the view's name should open it filtered");
        assert!(start_in(&store, "nowhere", today()).is_err(), "a view that does not exist should be refused");
    }
}
