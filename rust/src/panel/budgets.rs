use super::{acting_row, entry, entry_row, search_view, wants, Entry, Spot, NOTHING};
use crate::budget::{self, Asked, Budget, Period};
use crate::clock::hm;
use crate::days::Window;
use crate::glance::Meter;
use crate::search;
use crate::store::Store;
use chrono::{Duration, NaiveDate};
use serde_json::{json, Value};

pub const SET: &str = "budget";
pub const PUT_LINE: &str = "set:";
pub const LIST: &str = "budget";
const GLYPH: &str = "gauge";
pub const ONE: &str = "bud:";
const ROW_KEYS: &str = "↩ change or remove it\n⎋ close";
const NOT_SET: &str = "That budget is not set any more";

pub fn spent(store: &Store, period: Period, what: &str, day: NaiveDate) -> Duration {
    let window = period.window(day, store.starts);
    let search = search::parse(what, &store.items);
    let counted = store.journal.blocks_within(window.since, window.until, store.now).into_iter().filter(|block| wants(store, &search, &block.target));
    counted.fold(Duration::zero(), |sum, block| sum + block.length(store.now))
}

fn this(period: Period) -> &'static str {
    match period {
        Period::Day => "today",
        Period::Week => "this week",
        Period::Month => "this month",
    }
}

fn share(spent: Duration, target: Duration) -> i64 {
    spent.num_seconds() * 100 / target.num_seconds().max(1)
}

fn progress(spent: Duration, budget: &Budget) -> String {
    let met = if spent >= budget.target { "  ·  met" } else { "" };
    format!("{} of {} {}  ·  {}%{met}", hm(spent), hm(budget.target), this(budget.period), share(spent, budget.target))
}

fn budget_row(store: &Store, budget: &Budget) -> Value {
    let done = spent(store, budget.period, &budget.what, store.today());
    let title = format!("{} · a {}", budget.what, budget.period.name());
    let mut row = entry_row(&entry(&format!("{PUT_LINE}{}", budget::line_of(budget)), GLYPH, &title, &progress(done, budget)));
    row["d_keys"] = json!(ROW_KEYS);
    row
}

fn list_rows(store: &Store) -> (Vec<Value>, String) {
    if store.budgets.is_empty() {
        return (vec![entry_row(&entry(NOTHING, GLYPH, "No budgets yet", budget::HOW))], String::new());
    }
    let told = if store.budgets.len() == 1 { "1 budget".to_string() } else { format!("{} budgets", store.budgets.len()) };
    (store.budgets.iter().map(|budget| budget_row(store, budget)).collect(), told)
}

fn set_row(store: &Store, asked: &Asked) -> Value {
    let had = budget::existing(&store.budgets, asked);
    let so_far = format!("{} logged {} so far", hm(spent(store, asked.period, &asked.what, store.today())), this(asked.period));
    let named = format!("{} a {}", asked.what, asked.period.name());
    match (asked.target, had) {
        (None, None) => entry_row(&entry(NOTHING, GLYPH, &format!("There is no budget on {named}"), budget::HOW)),
        (None, Some(old)) => acting_row(SET, GLYPH, &format!("Remove the budget on {named}"), &format!("it was {}", hm(old.target))),
        (Some(target), had) => {
            let replaces = had.map(|old| format!("  ·  replaces {}", hm(old.target))).unwrap_or_default();
            acting_row(SET, GLYPH, &format!("Budget {}: {} a {}", asked.what, hm(target), asked.period.name()), &format!("{so_far}{replaces}  ·  shown at the top of the glance"))
        }
    }
}

fn only_the_word(typed: &str) -> bool {
    typed.split_whitespace().count() == 1
}

pub fn rows(store: &Store, typed: &str) -> Option<(Vec<Value>, String)> {
    if !budget::is_asked(typed) {
        return None;
    }
    if only_the_word(typed) {
        return Some(list_rows(store));
    }
    budget::parse(typed).ok().map(|asked| (vec![set_row(store, &asked)], String::new()))
}

pub fn is_menu(view: &str) -> bool {
    view.starts_with(ONE)
}

fn line_behind(view: &str) -> &str {
    view.strip_prefix(ONE).unwrap_or(view)
}

fn asked_in(store: &Store, view: &str) -> Result<(Asked, Budget), String> {
    let asked = budget::parse(line_behind(view)).map_err(|_| NOT_SET.to_string())?;
    let found = budget::existing(&store.budgets, &asked).cloned().ok_or(NOT_SET)?;
    Ok((asked, found))
}

pub fn entries_of(store: &Store, view: &str) -> Result<(Vec<Entry>, String), String> {
    let (asked, found) = asked_in(store, view)?;
    let named = format!("{} a {}", asked.what, asked.period.name());
    let told = progress(spent(store, found.period, &found.what, store.today()), &found);
    let change = entry("bud-change", "pencil", "Change its length…", &format!("comes back into the line: {}  ·  a new length replaces it", line_behind(view)));
    let remove = entry("bud-remove", "xmark.circle", "Remove it", &format!("no more budget on {named}  ·  the time logged stays"));
    Ok((vec![change, remove], format!("Budget  ·  {named}  ·  {told}")))
}

fn removed(store: &mut Store, view: &str) -> Result<String, String> {
    let (asked, _) = asked_in(store, view)?;
    let message = budget::set(&mut store.budgets, &Asked { target: None, ..asked })?;
    budget::save(&store.dir, &store.budgets)?;
    Ok(message)
}

pub fn pick(store: &mut Store, view: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    match spot.selected {
        "bud-change" => Ok(search_view(store, line_behind(view), today, None)),
        "bud-remove" => {
            let message = removed(store, view)?;
            Ok(search_view(store, LIST, today, Some(&message)))
        }
        other => Err(format!("unknown action {other:?}")),
    }
}

pub fn hint_rows(typed: &str) -> Vec<Value> {
    match budget::parse(typed) {
        Err(problem) if budget::is_asked(typed) && !only_the_word(typed) => vec![entry_row(&entry(&format!("{NOTHING}:budget"), GLYPH, "A budget is not complete yet", &problem))],
        _ => Vec::new(),
    }
}

pub fn set(store: &mut Store, typed: &str) -> Result<String, String> {
    let message = budget::set(&mut store.budgets, &budget::parse(typed)?)?;
    budget::save(&store.dir, &store.budgets)?;
    Ok(message)
}

fn periods_shown(window: Window) -> &'static [Period] {
    match window.days() {
        ..=1 => &[Period::Day, Period::Week, Period::Month],
        ..=7 => &[Period::Week, Period::Month],
        _ => &[Period::Month],
    }
}

pub fn meters(store: &Store, window: Window) -> Vec<Meter> {
    let shown = |budget: &&Budget| periods_shown(window).contains(&budget.period);
    let meter = |budget: &Budget| Meter { what: budget.what.clone(), period: budget.period.name(), spent: spent(store, budget.period, &budget.what, window.day), target: budget.target };
    let mut found: Vec<&Budget> = store.budgets.iter().filter(shown).collect();
    found.sort_by_key(|budget| periods_shown(window).iter().position(|period| *period == budget.period));
    found.into_iter().map(meter).collect()
}

#[cfg(test)]
mod tests {
    use super::super::{all, enter, leave, start, typed, Spot};
    use super::*;
    use crate::journal::fixtures::{at, journal, line};
    use crate::journal::Target;

    fn store(name: &str, budgets: &[&str]) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-budgets-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let mut journal = journal(&[("09:00", line("parser #lexer")), ("11:00", line("mail #work")), ("11:30", line("strings #lexer")), ("12:00", Target::Stop)]);
        journal.dir = dir.clone();
        let mut made = Vec::new();
        for typed in budgets {
            budget::set(&mut made, &budget::parse(typed).unwrap()).unwrap();
        }
        Store { dir: dir.clone(), items: Vec::new(), journal, now: at("15:00"), starts: Duration::zero(), aliases: Default::default(), reminders: crate::remind::Reminders::empty(&dir), power: Default::default(), seen: Default::default(), budgets: made, resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
    }

    fn listed(action: &Value) -> Vec<(String, String, String)> {
        let rows = action["update"]["ids"]["items"]["data"]["src"].as_array().cloned().unwrap_or_default();
        let text = |row: &Value, key: &str| row[key].as_str().unwrap_or_default().to_string();
        rows.iter().map(|row| (text(row, "uid"), text(row, "title.text"), text(row, "meta.text"))).collect()
    }

    fn today() -> NaiveDate {
        at("15:00").date()
    }

    #[test]
    fn counts_the_time_a_budget_is_for() {
        let store = store("spent", &[]);
        for (what, minutes) in [("#lexer", 150), ("#work", 30), ("parser", 120), ("#nothing", 0), ("^shed", 0)] {
            assert_eq!(spent(&store, Period::Week, what, today()), Duration::minutes(minutes), "{what} should have {minutes} minutes this week");
        }
        assert_eq!(spent(&store, Period::Day, "#lexer", today().pred_opt().unwrap()), Duration::zero(), "another day should count its own blocks only");
    }

    #[test]
    fn a_budget_line_offers_to_set_it_and_enter_keeps_it() {
        let mut store = store("set", &[]);
        let offered = start(&store, "budget week #lexer 10h", today());
        assert_eq!(listed(&offered), [("budget".to_string(), "Budget #lexer: 10:00 a week".to_string(), "2:30 logged this week so far  ·  shown at the top of the glance".to_string())], "a complete budget line should offer one row");
        let done = enter(&mut store, &Spot { typed: "budget week #lexer 10h", selected: "budget", view: "", back: "" }, today()).unwrap();
        assert_eq!(done["update"]["ids"]["notice"]["text"], "Budget on #lexer a week: 10:00", "↩ should set the budget and say so");
        assert_eq!(listed(&done), [("set:budget week #lexer 10h".to_string(), "#lexer · a week".to_string(), "2:30 of 10:00 this week  ·  25%".to_string())], "the list of budgets should follow, with progress");
        assert!(std::fs::read_to_string(store.dir.join("budgets.edn")).unwrap().contains(":what \"#lexer\" :minutes 600"), "the budget should be in budgets.edn");
    }

    #[test]
    fn a_budget_says_when_it_is_met_and_zero_removes_it() {
        let mut store = store("remove", &["budget day #lexer 2h"]);
        let listing = start(&store, "budget", today());
        assert_eq!(listed(&listing)[0].2, "2:30 of 2:00 today  ·  125%  ·  met", "a budget that is reached should say so");
        let removal = start(&store, "budget day #lexer 0", today());
        assert_eq!(listed(&removal)[0].1, "Remove the budget on #lexer a day", "a zero length should offer to remove it");
        enter(&mut store, &Spot { typed: "budget day #lexer 0", selected: "budget", view: "", back: "" }, today()).unwrap();
        assert!(store.budgets.is_empty(), "the budget should be gone");
    }

    #[test]
    fn an_unfinished_budget_line_explains_and_stays_capturable() {
        let store = store("hint", &[]);
        let rows = listed(&start(&store, "budget review for the board", today()));
        assert_eq!((rows[0].0.as_str(), rows[0].2.as_str()), ("none:budget", "end with a length: 10h, 45m, 1h30m · or 0 to remove the budget"), "a budget without a length should say what is missing");
        assert!(rows.iter().any(|row| row.0 == "capture"), "the same line should still be capturable as an item");
    }

    #[test]
    fn the_glance_gets_the_budgets_of_the_periods_it_shows() {
        let store = store("meters", &["budget month #lexer 40h", "budget week #lexer 10h", "budget day mail 1h"]);
        let named = |window: Window| meters(&store, window).iter().map(|meter| (meter.what.clone(), meter.period, meter.spent.num_minutes())).collect::<Vec<_>>();
        assert_eq!(named(Period::Day.window(today(), Duration::zero())), [("mail".to_string(), "day", 30), ("#lexer".to_string(), "week", 150), ("#lexer".to_string(), "month", 150)], "a day should show its day, week and month budgets, nearest first");
        assert_eq!(named(Period::Month.window(today(), Duration::zero())), [("#lexer".to_string(), "month", 150)], "a month should show month budgets only");
    }

    #[test]
    fn enter_on_a_budget_opens_its_menu() {
        let mut store = store("menu", &["budget day #lexer 2h"]);
        let menu = enter(&mut store, &Spot { typed: "budget", selected: "set:budget day #lexer 2h", view: "", back: "" }, today()).unwrap();
        assert_eq!(menu["variables"], json!({ "view": "bud:budget day #lexer 2h", "back": "budget" }), "↩ on a budget should open its menu and remember the list");
        assert_eq!(listed(&menu).iter().map(|row| (row.0.as_str(), row.1.as_str())).collect::<Vec<_>>(), [("bud-change", "Change its length…"), ("bud-remove", "Remove it")], "the menu should offer to change or remove the budget");
        assert_eq!(menu["update"]["ids"]["status"]["text"], "Budget  ·  #lexer a day  ·  2:30 of 2:00 today  ·  125%  ·  met", "the heading should name the budget and its progress");
    }

    #[test]
    fn a_budget_menu_changes_or_removes_the_budget() {
        let mut store = store("menuacts", &["budget day #lexer 2h", "budget week mail 1h"]);
        let change = enter(&mut store, &Spot { typed: "", selected: "bud-change", view: "bud:budget day #lexer 2h", back: "budget" }, today()).unwrap();
        assert_eq!((change["variables"]["view"].as_str(), change["update"]["ids"]["query"]["text"].as_str()), (Some(""), Some("budget day #lexer 2h")), "Change should bring the budget's line into the list to retype its length");
        let removed = enter(&mut store, &Spot { typed: "", selected: "bud-remove", view: "bud:budget day #lexer 2h", back: "budget" }, today()).unwrap();
        assert_eq!(removed["update"]["ids"]["notice"]["text"], "Removed the budget on #lexer a day", "Remove should say what it removed");
        assert_eq!(listed(&removed).iter().map(|row| row.1.as_str()).collect::<Vec<_>>(), ["mail · a week"], "the list of budgets should follow, without the one removed");
        assert!(!std::fs::read_to_string(store.dir.join("budgets.edn")).unwrap().contains("#lexer"), "the removal should be saved");
        let gone = enter(&mut store, &Spot { typed: "", selected: "bud-remove", view: "bud:budget day #lexer 2h", back: "budget" }, today());
        assert_eq!(gone, Err("That budget is not set any more".to_string()), "a budget removed meanwhile should be refused");
    }

    #[test]
    fn a_budget_menu_narrows_goes_back_and_has_no_menu_for_all() {
        let store = store("menukeys", &["budget day #lexer 2h"]);
        let narrowed = typed(&store, &Spot { typed: "rem", selected: "", view: "bud:budget day #lexer 2h", back: "budget" }, today()).unwrap();
        assert_eq!(listed(&narrowed).iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), ["bud-remove"], "typing in the menu should narrow it");
        let back = leave(&store, &Spot { typed: "", selected: "", view: "bud:budget day #lexer 2h", back: "budget" }, today());
        assert_eq!(back["update"]["ids"]["query"]["text"], "budget", "⌃[ should return to the list of budgets");
        let every = all(&store, &Spot { typed: "", selected: "", view: "bud:budget day #lexer 2h", back: "budget" }, today()).unwrap();
        assert!(every.get("variables").is_none(), "⌘⇧↩ in a budget's menu should not open the menu for items");
    }
}
