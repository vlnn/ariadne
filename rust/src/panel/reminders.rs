use super::{acting_row, action, entry, entry_row, joined, list_ids, put_row, save_row, search_view, status, unsaveable, Entry, Ids, Spot, NOTHING, QUIET};
use crate::remind::{self, Reminder, Wanted};
use crate::store::Store;
use chrono::NaiveDate;
use serde_json::{json, Value};

pub const SET: &str = "remind";
pub const ONE: &str = "rem:";
pub const ALL_VIEW: &str = "remall";
pub const EDIT_VIEW: &str = "remedit:";
const WORD: &str = "reminders";
const SHORT_WORD: &str = "rem";
const GLYPH: &str = "alarm";
const REPEAT_GLYPH: &str = "repeat";
const ROW_KEYS: &str = "↩ what to do with it\n{all} actions for every reminder listed\n⎋ close";
const HOME_KEYS: &str = "↩ what to do with it\n⎋ close";
const EDIT_HINT: &str = "Change the reminder · ↩ replaces it · ⌃[ cancels";
const HOW: &str = "a time first sets one: +15m tea · 21:00 stand up · daily 9:00 standup · every 45m water until 18:00";
const NEEDS_TEXT: &str = "type what to remind you of after the time · words before a time start the clock back then instead";

fn first_word(typed: &str) -> String {
    typed.split_whitespace().next().unwrap_or_default().to_lowercase()
}

pub fn listing(typed: &str) -> Option<Vec<String>> {
    let asked = [WORD, SHORT_WORD].contains(&first_word(typed).as_str());
    asked.then(|| typed.split_whitespace().skip(1).map(str::to_string).collect())
}

fn glyph(repeats: bool) -> &'static str {
    if repeats {
        REPEAT_GLYPH
    } else {
        GLYPH
    }
}

fn ending(until: Option<chrono::NaiveDateTime>, store: &Store) -> Option<String> {
    until.map(|until| format!("until {}", remind::spoken(until, store.now)))
}

fn when(store: &Store, reminder: &Reminder) -> String {
    let timing = remind::timing(&reminder.rule, reminder.at, store.now);
    let next = reminder.rule.repeats().then(|| format!("next {}", remind::spoken(reminder.at, store.now)));
    let skipped = reminder.skip.then(|| "that one is skipped".to_string());
    joined([Some(timing), next, Some(remind::until(reminder.at, store.now)), skipped, ending(reminder.until, store)])
}

fn reminder_row(store: &Store, reminder: &Reminder) -> Value {
    let mut row = entry_row(&entry(&format!("{ONE}{}", reminder.id), glyph(reminder.rule.repeats()), &format!("⏰ {}", reminder.text), &when(store, reminder)));
    row["d_keys"] = json!(ROW_KEYS);
    row
}

fn set_row(store: &Store, chosen: &Wanted) -> Value {
    let timing = remind::timing(&chosen.rule, chosen.at, store.now);
    if !chosen.problem.is_empty() {
        return entry_row(&entry(NOTHING, GLYPH, &format!("Remind {timing}: …"), NEEDS_TEXT));
    }
    let first = chosen.rule.repeats().then(|| format!("first {}", remind::spoken(chosen.at, store.now)));
    let note = joined([first, Some(remind::until(chosen.at, store.now)), ending(chosen.until, store), Some("in big letters then".to_string())]);
    acting_row(SET, glyph(chosen.rule.repeats()), &format!("Remind {timing}: {}", chosen.text), &note)
}

fn counted(number: usize) -> String {
    match number {
        1 => "1 reminder".to_string(),
        number => format!("{number} reminders"),
    }
}

fn listed_rows(store: &Store, words: &[String]) -> (Vec<Value>, String) {
    let found = store.reminders.matching(words);
    if found.is_empty() {
        return (vec![entry_row(&entry(NOTHING, GLYPH, "No reminders waiting", HOW))], String::new());
    }
    (found.iter().map(|reminder| reminder_row(store, reminder)).collect(), format!("{} waiting", counted(found.len())))
}

pub fn rows(store: &Store, typed: &str) -> Option<(Vec<Value>, String)> {
    if let Some(chosen) = remind::wanted(typed, store.now) {
        return Some((vec![set_row(store, &chosen)], String::new()));
    }
    listing(typed).map(|words| listed_rows(store, &words))
}

fn soon_row(store: &Store, reminder: &Reminder) -> Value {
    let mut row = reminder_row(store, reminder);
    row["d_keys"] = json!(HOME_KEYS);
    row
}

pub fn soon_rows(store: &Store) -> Vec<Value> {
    store.reminders.soon(store.now).iter().map(|reminder| soon_row(store, reminder)).collect()
}

pub fn put_rows(typed: &str) -> Vec<Value> {
    let word = typed.trim().to_lowercase();
    let begun = word.chars().count() >= 2 && WORD.starts_with(&word) && word != WORD && word != SHORT_WORD && !typed.trim().contains(' ');
    if begun {
        vec![put_row(WORD, GLYPH, "every reminder waiting, next first · words after it narrow the list")]
    } else {
        Vec::new()
    }
}

pub fn is_menu(view: &str) -> bool {
    view == ALL_VIEW || view.starts_with(ONE)
}

fn found<'a>(store: &'a Store, id: &str) -> Result<&'a Reminder, String> {
    store.reminders.find(id).ok_or_else(|| "That reminder is not waiting any more".to_string())
}

fn ending_entries(store: &Store, reminder: &Reminder) -> Vec<Entry> {
    if !reminder.rule.repeats() {
        return vec![entry("rem-cancel", "xmark.circle", "Cancel it", "it will not be shown")];
    }
    let next = remind::spoken(reminder.at, store.now);
    let skip = entry("rem-skip", "forward.end", "Skip the next one", &format!("stays quiet at {next}, then carries on"));
    let unskip = entry("rem-unskip", "backward.end", "Do not skip the next one", &format!("shows at {next} after all"));
    let stop = entry("rem-stop", "xmark.circle", "Stop it", &format!("no more of: {}", remind::said(reminder, store.now)));
    vec![if reminder.skip { unskip } else { skip }, stop]
}

fn one_entries(store: &Store, reminder: &Reminder) -> Vec<Entry> {
    let alike = store.reminders.same_text(&reminder.text).len();
    let edit = entry("rem-edit", "pencil", "Edit…", &format!("comes back into the line as you typed it: {}", reminder.typed));
    let every = entry("rem-every", "xmark.circle.fill", &format!("Stop all {alike} with this text"), "every reminder waiting that says the same, repeating or not");
    let show = entry("rem-show", "textformat.size", "Show it now", "a test in big letters · the schedule is untouched");
    std::iter::once(edit).chain(ending_entries(store, reminder)).chain(std::iter::once(every).filter(|_| alike > 1)).chain([show]).collect()
}

fn all_entries(store: &Store, back: &str) -> (Vec<Entry>, String) {
    let listed = store.reminders.matching(&listing(back).unwrap_or_default());
    if listed.is_empty() {
        return (vec![entry(NOTHING, GLYPH, "No reminders listed", HOW)], "No reminders listed".to_string());
    }
    let texts: Vec<&str> = listed.iter().map(|reminder| reminder.text.as_str()).collect();
    let title = if listed.len() == 1 { "Stop this reminder".to_string() } else { format!("Stop these {}", counted(listed.len())) };
    let stop = entry("rem-stop-all", "xmark.circle.fill", &title, &texts.join(" · "));
    (vec![stop], format!("Actions for {} listed", counted(listed.len())))
}

pub fn entries_of(store: &Store, view: &str, back: &str) -> Result<(Vec<Entry>, String), String> {
    match view.strip_prefix(ONE) {
        Some(id) => {
            let reminder = found(store, id)?;
            Ok((one_entries(store, reminder), format!("Reminder  ·  {}  ·  {}", remind::said(reminder, store.now), remind::until(reminder.at, store.now))))
        }
        None => Ok(all_entries(store, back)),
    }
}

fn edit_row(store: &Store, line: &str) -> Value {
    match remind::wanted(line, store.now) {
        Some(chosen) if chosen.problem.is_empty() => {
            let timing = remind::timing(&chosen.rule, chosen.at, store.now);
            save_row(&format!("Replace with {timing}: {}", chosen.text), &joined([Some(remind::until(chosen.at, store.now)), ending(chosen.until, store)]))
        }
        Some(_) => unsaveable("Nothing to remind of yet", NEEDS_TEXT),
        None => unsaveable("That is not a reminder", HOW),
    }
}

pub fn edit_ids(store: &Store, line: &str) -> Ids {
    let mut ids = list_ids(vec![edit_row(store, line)], "");
    ids.insert("status".into(), status("Editing a reminder", QUIET));
    ids
}

fn edit_view(store: &Store, id: &str, back: &str) -> Result<Value, String> {
    let typed = found(store, id)?.typed.clone();
    let mut ids = edit_ids(store, &typed);
    ids.insert("query".into(), json!({ "text": typed, "placeholder": EDIT_HINT }));
    ids.insert("notice".into(), status("", "labelColor"));
    Ok(action(&format!("{EDIT_VIEW}{id}"), back, ids))
}

pub fn set(store: &mut Store, typed: &str) -> Result<String, String> {
    let chosen = remind::wanted(typed, store.now).ok_or("That is not a reminder")?;
    remind::set(&mut store.reminders, &chosen, typed, store.now)
}

fn acted(store: &mut Store, id: &str, key: &str) -> Result<String, String> {
    let now = store.now;
    match key {
        "rem-cancel" => remind::cancel(&mut store.reminders, id, now),
        "rem-skip" => remind::skip_next(&mut store.reminders, id, now),
        "rem-unskip" => remind::keep_next(&mut store.reminders, id, now),
        "rem-stop" => remind::stop_all(&mut store.reminders, &[id.to_string()]),
        "rem-every" => {
            let alike = store.reminders.same_text(&found(store, id)?.text);
            remind::stop_all(&mut store.reminders, &alike)
        }
        "rem-show" => {
            found(store, id)?;
            remind::show_now(id);
            Ok("Showing it in big letters".to_string())
        }
        other => Err(format!("unknown action {other:?}")),
    }
}

pub fn pick(store: &mut Store, id: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    if spot.selected == "rem-edit" {
        return edit_view(store, id, spot.back);
    }
    let message = acted(store, id, spot.selected)?;
    Ok(search_view(store, spot.back, today, Some(&message)))
}

pub fn pick_all(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    if spot.selected != "rem-stop-all" {
        return Err(format!("unknown action {:?}", spot.selected));
    }
    let listed: Vec<String> = store.reminders.matching(&listing(spot.back).unwrap_or_default()).iter().map(|reminder| reminder.id.clone()).collect();
    let message = remind::stop_all(&mut store.reminders, &listed)?;
    Ok(search_view(store, spot.back, today, Some(&message)))
}

pub fn replaced(store: &mut Store, id: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let line = spot.typed.replace('\n', "");
    let chosen = remind::wanted(&line, store.now).ok_or("That is not a reminder")?;
    let now = store.now;
    let message = remind::replace(&mut store.reminders, id, &chosen, &line, now)?;
    Ok(search_view(store, spot.back, today, Some(&message)))
}

#[cfg(test)]
mod tests {
    use super::super::{all, enter, start, typed, Spot};
    use super::*;
    use crate::remind::fixtures::{moment, reminders};
    use chrono::Duration;

    const NOW: &str = "2026-11-30T15:00:40";

    fn store(name: &str, lines: &[&str]) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-reminding-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let journal = crate::journal::Journal::empty(&dir);
        let reminders = reminders(&dir, lines, moment(NOW));
        Store { dir, items: Vec::new(), journal, now: moment(NOW), starts: Duration::zero(), aliases: Default::default(), reminders, power: Default::default(), seen: Default::default(), budgets: Vec::new(), resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
    }

    fn spot<'a>(typed: &'a str, selected: &'a str, view: &'a str, back: &'a str) -> Spot<'a> {
        Spot { typed, selected, view, back }
    }

    fn listed(action: &Value) -> Vec<(String, String)> {
        let rows = action["update"]["ids"]["items"]["data"]["src"].as_array().cloned().unwrap_or_default();
        rows.iter().map(|row| (row["uid"].as_str().unwrap_or_default().to_string(), row["title.text"].as_str().unwrap_or_default().to_string())).collect()
    }

    fn uids(action: &Value) -> Vec<String> {
        listed(action).into_iter().map(|(uid, _)| uid).collect()
    }

    const TODAY: &str = "2026-11-30";

    fn today() -> NaiveDate {
        NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap()
    }

    fn texts(store: &Store) -> Vec<&str> {
        store.reminders.pending.iter().map(|reminder| reminder.text.as_str()).collect()
    }

    #[test]
    fn a_time_first_offers_one_row_that_sets_the_reminder() {
        let mut store = store("set", &[]);
        let offered = start(&store, "21:00 stand up", today());
        assert_eq!(listed(&offered), [("remind".to_string(), "Remind 21:00: stand up".to_string())], "a time first should offer only the reminder row");
        assert_eq!(offered["update"]["ids"]["items"]["data"]["src"][0]["meta.text"], "in 5:59  ·  in big letters then", "the row should say how long until then");
        let done = enter(&mut store, &spot("21:00 stand up", "remind", "", ""), today()).unwrap();
        assert_eq!(done["update"]["ids"]["notice"]["text"], "Reminder set for 21:00: stand up", "↩ should set the reminder and say so");
        assert_eq!(texts(&store), ["stand up"], "the reminder should be waiting");
        assert!(std::fs::read_to_string(store.dir.join("reminders.edn")).unwrap().contains(":typed \"21:00 stand up\""), "the reminder should be in reminders.edn as typed");
    }

    #[test]
    fn a_repeat_row_says_when_it_first_fires_and_when_it_ends() {
        let store = store("repeat", &[]);
        let offered = start(&store, "every 45m drink water until 18:00", today());
        let row = &offered["update"]["ids"]["items"]["data"]["src"][0];
        assert_eq!(row["title.text"], "Remind every 45 min: drink water", "a repeat should be named by its rule");
        assert_eq!(row["meta.text"], "first 15:45  ·  in 44 min  ·  until 18:00  ·  in big letters then", "a repeat should say its first firing and its end");
    }

    #[test]
    fn a_time_alone_asks_for_the_text() {
        let mut store = store("alone", &[]);
        assert_eq!(listed(&start(&store, "21:00", today())), [("none".to_string(), "Remind 21:00: …".to_string())], "a time alone should ask for the text");
        assert!(enter(&mut store, &spot("21:00", "remind", "", ""), today()).is_err(), "a reminder without text should not be set");
    }

    #[test]
    fn lines_that_only_look_like_reminders_stay_what_they_were() {
        let store = store("plain", &[]);
        for line in ["daily standup", "remind sara about jokes", "standup notes"] {
            let rows = uids(&start(&store, line, today()));
            assert!(rows.contains(&"capture".to_string()) && !rows.contains(&"remind".to_string()), "{line:?} should still be capturable as an item, got {rows:?}");
        }
    }

    #[test]
    fn the_home_list_shows_what_is_due_soon() {
        let store = store("home", &["21:00 stand up", "daily 9:00 standup", "every 45m drink water"]);
        let rows = listed(&start(&store, "", today()));
        assert_eq!(rows, [("rem:r3".to_string(), "⏰ drink water".to_string()), ("rem:r1".to_string(), "⏰ stand up".to_string())], "home should show one-shots and repeats due within the hour, next first");
    }

    #[test]
    fn the_word_reminders_lists_them_and_more_words_narrow() {
        let store = store("list", &["21:00 stand up", "daily 9:00 standup", "every 45m drink water"]);
        for (line, expected) in [("reminders", vec!["rem:r3", "rem:r1", "rem:r2"]), ("rem", vec!["rem:r3", "rem:r1", "rem:r2"]), ("reminders stand", vec!["rem:r1", "rem:r2"]), ("rem WATER", vec!["rem:r3"]), ("rem nothing", vec!["none"])] {
            assert_eq!(uids(&start(&store, line, today())), expected, "{line:?} should list {expected:?}");
        }
        let listing = start(&store, "reminders", today());
        assert_eq!(listing["update"]["ids"]["status"]["text"], "3 reminders waiting", "the status should count them");
        assert_eq!(listing["update"]["ids"]["items"]["data"]["src"][2]["meta.text"], "daily 09:00  ·  next tomorrow 09:00  ·  in 17:59", "a repeat should say its rule and its next firing");
        assert!(uids(&start(&store, "remi", today())).contains(&"put:reminders".to_string()), "a begun word should offer to complete to reminders");
    }

    #[test]
    fn enter_on_a_reminder_opens_its_menu() {
        let mut store = store("menu", &["21:00 stand up", "daily 9:00 standup"]);
        let once = enter(&mut store, &spot("reminders", "rem:r1", "", ""), today()).unwrap();
        assert_eq!((once["variables"]["view"].as_str(), once["variables"]["back"].as_str()), (Some("rem:r1"), Some("reminders")), "↩ should open the reminder's menu and remember the list");
        assert_eq!(uids(&once), ["rem-edit", "rem-cancel", "rem-show"], "a one-shot should offer edit, cancel and show");
        let repeat = enter(&mut store, &spot("", "rem:r2", "", ""), today()).unwrap();
        assert_eq!(uids(&repeat), ["rem-edit", "rem-skip", "rem-stop", "rem-show"], "a repeat should offer to skip the next one or stop");
        let narrowed = typed(&store, &spot("sk", "", "rem:r2", ""), today()).unwrap();
        assert_eq!(uids(&narrowed), ["rem-skip"], "typing in the menu should narrow it");
    }

    #[test]
    fn cancel_skip_and_stop_do_what_they_say() {
        let mut store = store("acts", &["21:00 stand up", "daily 9:00 standup", "every 45m drink water"]);
        let cancelled = enter(&mut store, &spot("", "rem-cancel", "rem:r1", "reminders"), today()).unwrap();
        assert_eq!(cancelled["update"]["ids"]["notice"]["text"], "Cancelled 21:00: stand up", "cancel should say what it cancelled");
        assert_eq!(uids(&cancelled), ["rem:r3", "rem:r2"], "after an action the list it came from should be back");
        let skipped = enter(&mut store, &spot("", "rem-skip", "rem:r2", "reminders"), today()).unwrap();
        assert_eq!(skipped["update"]["ids"]["notice"]["text"], "Skipping tomorrow 09:00: standup", "skip should name the firing it skips");
        assert!(store.reminders.find("r2").is_some_and(|reminder| reminder.skip), "a skipped repeat should stay waiting, marked");
        let stopped = enter(&mut store, &spot("", "rem-stop", "rem:r3", "reminders"), today()).unwrap();
        assert_eq!(stopped["update"]["ids"]["notice"]["text"], "Stopped 1 reminder: drink water", "stop should end the repeat");
        assert_eq!(texts(&store), ["standup"], "only the skipped repeat should be left");
    }

    #[test]
    fn reminders_with_the_same_text_can_be_stopped_together() {
        let mut store = store("alike", &["21:00 tea", "+15 Tea", "daily 9:00 standup"]);
        let menu = enter(&mut store, &spot("", "rem:r1", "", ""), today()).unwrap();
        assert!(listed(&menu).contains(&("rem-every".to_string(), "Stop all 2 with this text".to_string())), "two alike should be offered together");
        let stopped = enter(&mut store, &spot("", "rem-every", "rem:r1", ""), today()).unwrap();
        assert_eq!(stopped["update"]["ids"]["notice"]["text"], "Stopped 2 reminders", "both should be stopped");
        assert_eq!(texts(&store), ["standup"], "the other reminder should stay");
    }

    #[test]
    fn edit_brings_the_line_back_and_enter_replaces_the_reminder() {
        let mut store = store("edit", &["21:00 stand up"]);
        let editing = enter(&mut store, &spot("", "rem-edit", "rem:r1", "reminders"), today()).unwrap();
        assert_eq!((editing["variables"]["view"].as_str(), editing["update"]["ids"]["query"]["text"].as_str()), (Some("remedit:r1"), Some("21:00 stand up")), "edit should put what was typed back into the line");
        let retyped = typed(&store, &spot("22:30 stand up", "", "remedit:r1", "reminders"), today()).unwrap();
        assert_eq!(listed(&retyped), [("save".to_string(), "Replace with 22:30: stand up".to_string())], "a changed line should offer to replace");
        let broken = typed(&store, &spot("stand up", "", "remedit:r1", "reminders"), today()).unwrap();
        assert_eq!(listed(&broken), [("none".to_string(), "That is not a reminder".to_string())], "a line without a time should not be saveable");
        let replaced = enter(&mut store, &spot("22:30 stand up", "save", "remedit:r1", "reminders"), today()).unwrap();
        assert_eq!(replaced["update"]["ids"]["notice"]["text"], "Replaced with 22:30: stand up", "↩ should replace the reminder");
        assert_eq!(store.reminders.pending.iter().map(|reminder| reminder.at).collect::<Vec<_>>(), [moment("2026-11-30T22:30:00")], "only the new time should be waiting");
    }

    #[test]
    fn shift_enter_on_the_list_stops_everything_listed() {
        let mut store = store("all", &["21:00 stand up", "daily 9:00 standup", "every 45m drink water"]);
        let menu = all(&store, &spot("rem stand", "", "", ""), today()).unwrap();
        assert_eq!((menu["variables"]["view"].as_str(), listed(&menu)), (Some("remall"), vec![("rem-stop-all".to_string(), "Stop these 2 reminders".to_string())]), "⌘⇧↩ should offer to stop what is listed");
        let stopped = enter(&mut store, &spot("", "rem-stop-all", "remall", "rem stand"), today()).unwrap();
        assert_eq!(stopped["update"]["ids"]["notice"]["text"], "Stopped 2 reminders", "the listed reminders should be stopped");
        assert_eq!(texts(&store), ["drink water"], "what was not listed should stay");
    }

    #[test]
    fn a_skipped_repeat_can_be_shown_after_all() {
        let mut store = store("unskip", &["daily 9:00 standup"]);
        enter(&mut store, &spot("", "rem-skip", "rem:r1", "reminders"), today()).unwrap();
        let menu = enter(&mut store, &spot("reminders", "rem:r1", "", ""), today()).unwrap();
        assert_eq!(uids(&menu), ["rem-edit", "rem-unskip", "rem-stop", "rem-show"], "a skipped repeat should offer to take the skip back");
        let kept = enter(&mut store, &spot("", "rem-unskip", "rem:r1", "reminders"), today()).unwrap();
        assert_eq!(kept["update"]["ids"]["notice"]["text"], "Not skipping tomorrow 09:00: standup", "taking the skip back should name the firing");
        assert!(store.reminders.find("r1").is_some_and(|reminder| !reminder.skip), "the repeat should fire next time again");
    }

    #[test]
    fn shift_enter_in_a_reminder_menu_stays_with_the_reminders_listed() {
        let store = store("menuall", &["21:00 stand up", "every 45m drink water"]);
        for view in ["rem:r1", ALL_VIEW] {
            let menu = all(&store, &spot("", "", view, "rem stand"), today()).unwrap();
            assert_eq!((menu["variables"]["view"].as_str(), listed(&menu)), (Some("remall"), vec![("rem-stop-all".to_string(), "Stop this reminder".to_string())]), "⌘⇧↩ in {view:?} should offer the reminders listed, not items");
        }
    }

    #[test]
    fn a_reminder_on_the_home_list_does_not_promise_actions_for_all() {
        let store = store("homekeys", &["+15 tea"]);
        let home = start(&store, "", today());
        let listing = start(&store, "rem", today());
        let keys = |action: &Value| action["update"]["ids"]["items"]["data"]["src"][0]["d_keys"].as_str().unwrap_or_default().to_string();
        assert_eq!((keys(&home), keys(&listing)), (HOME_KEYS.to_string(), crate::keys::spell(ROW_KEYS)), "⌘⇧↩ should be offered only where it acts on reminders");
    }
}
