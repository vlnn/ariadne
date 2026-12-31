use super::{acting_row, clock_line, closing, entry, joined, line_matches, returned, start_line, time_note, timed, Entry, Spot, Typed};
use crate::clock;
use crate::journal::Target;
use crate::resume::{self, Offered, Why};
use crate::search::Search;
use crate::store::Store;
use chrono::{NaiveDate, NaiveDateTime};
use serde_json::{json, Value};

pub const ROW: &str = "line:";
const ROW_KEYS: &str = "↩ menu · ⇥ into the line\n{drop} drop it from the list\n⎋ close";
const DROP_NOTE: &str = "its time stays logged  ·  clocking it again brings it back";

pub fn is_menu(view: &str) -> bool {
    view.starts_with(ROW)
}

fn line_behind(view: &str) -> &str {
    view.strip_prefix(ROW).unwrap_or(view)
}

fn offered(store: &Store) -> Vec<Offered> {
    resume::offered(&store.journal, &store.resume, store.now, store.starts)
}

fn offer_of(store: &Store, line: &str) -> Option<Why> {
    offered(store).into_iter().find(|offer| resume::same(&offer.text, line)).map(|offer| offer.why)
}

pub fn is_offered(store: &Store, line: &str) -> bool {
    offer_of(store, line).is_some()
}

fn lead(why: Why) -> &'static str {
    match why {
        Why::Kept => "kept",
        Why::Repeats => "repeats",
        Why::Fresh => "logged before",
    }
}

fn row(store: &Store, line: &str, at: Option<NaiveDateTime>, lead: &str) -> Value {
    let target = Target::Line(line.to_string());
    let note = joined([Some(lead.to_string()), Some(clock::effect(&store.journal, &target, at, store.now, &store.items)), time_note(store, &target)]);
    let mut row = acting_row(&format!("{ROW}{line}"), "play.circle", &format!("Resume: {line}"), &note);
    row["d_keys"] = json!(ROW_KEYS);
    row
}

pub fn previous_row(store: &Store, line: &str, lead: &str) -> Option<Value> {
    is_offered(store, line).then(|| row(store, line, None, lead))
}

pub fn rows(store: &Store, search: &Search, typed: &Typed) -> Vec<Value> {
    if search.flag.is_some() || search.query.is_empty() {
        return Vec::new();
    }
    let asked = offered(store).into_iter().filter(|offer| line_matches(search, &offer.text));
    asked.map(|offer| row(store, &offer.text, typed.at, lead(offer.why))).collect()
}

fn stays(why: Option<Why>) -> &'static str {
    match why {
        Some(Why::Kept) => "it is kept until you drop it",
        Some(Why::Repeats) => "it repeats, so it stays while it is clocked in two weeks of the last 30 days",
        _ => "it leaves the list 7 days after its last clock",
    }
}

fn keeping_entry(store: &Store, line: &str) -> Entry {
    if store.resume.is_kept(line) {
        entry("release", "pin.slash", "Stop keeping it", "it stays only while it is fresh or repeats")
    } else {
        entry("keep", "pin", "Keep it in the list", "it stays offered however long ago it was clocked")
    }
}

pub fn entries_of(store: &Store, view: &str, back: &str) -> Result<(Vec<Entry>, String), String> {
    let line = line_behind(view);
    let effect = clock::effect(&store.journal, &Target::Line(line.to_string()), timed(store, clock_line(back)).at, store.now, &store.items);
    let start = entry("start", "play.circle", "Start the clock", &effect);
    let drop = entry("drop", "xmark.circle", "Drop it from the list", DROP_NOTE);
    Ok((vec![start, keeping_entry(store, line), drop], format!("Free line: {line}  ·  {}", stays(offer_of(store, line)))))
}

fn marked(store: &mut Store, back: &str, today: NaiveDate, message: &str, mark: impl FnOnce(&mut resume::Marks)) -> Result<Value, String> {
    mark(&mut store.resume);
    resume::save(&store.dir, &store.resume)?;
    Ok(returned(store, back, today, Some(message)))
}

pub fn dropped(store: &mut Store, line: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let now = store.now;
    marked(store, back, today, &format!("Dropped from the list: {line}  ·  its time stays logged"), |marks| marks.drop(line, now))
}

pub fn dropped_in(store: &mut Store, view: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    dropped(store, line_behind(view), back, today)
}

pub fn pick(store: &mut Store, view: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let line = line_behind(view);
    match spot.selected {
        "start" => Ok(closing(&start_line(store, line, timed(store, clock_line(spot.back)).at)?)),
        "keep" => marked(store, spot.back, today, &format!("Kept in the list: {line}"), |marks| marks.keep(line)),
        "release" => marked(store, spot.back, today, &format!("No longer kept: {line}"), |marks| marks.release(line)),
        "drop" => dropped(store, line, spot.back, today),
        other => Err(format!("unknown action {other:?}")),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{all, enter, leave, shortcut, start, typed, Spot, NOT_A_LIST, START_LINE};
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::journal::fixtures::{item, line};
    use crate::journal::{parse_moment, Target};
    use crate::keys;
    use chrono::{Duration, NaiveDateTime};

    const TODAY: &str = "2026-11-29";
    const MAIL: &str = "line:mail #work";

    fn moment(text: &str) -> NaiveDateTime {
        parse_moment(text).unwrap()
    }

    // retro: once, long ago · standup: in two weeks · mail: yesterday · tea: long ago, but kept
    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-resume-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let mut journal = crate::journal::Journal::empty(&dir);
        let clocked = [("2026-09-01T09:00", "tea"), ("2026-11-10T09:00", "retro #work"), ("2026-11-10T10:00", "standup #work"), ("2026-11-20T10:00", "standup #work"), ("2026-11-28T09:00", "mail #work")];
        for (at, text) in clocked {
            journal.record(moment(at), line(text), moment(at));
            journal.record(moment(at) + Duration::minutes(30), Target::Stop, moment(at));
        }
        let mut resume = crate::resume::Marks::default();
        resume.keep("tea");
        let reminders = crate::remind::Reminders::empty(&dir);
        Store { dir, items: vec![task("tap", &["home"], "2026-11-05")], journal, now: day(TODAY).and_hms_opt(15, 0, 0).unwrap(), starts: Duration::zero(), aliases: Default::default(), reminders, power: Default::default(), seen: Default::default(), budgets: Vec::new(), resume, scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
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

    fn lines(action: &Value) -> Vec<String> {
        uids(action).into_iter().filter(|uid| uid.starts_with(ROW)).collect()
    }

    fn text_of<'a>(action: &'a Value, id: &str) -> &'a str {
        action["update"]["ids"][id]["text"].as_str().unwrap_or_default()
    }

    fn place(action: &Value) -> (&str, &str, &str) {
        (action["variables"]["view"].as_str().unwrap_or_default(), action["variables"]["back"].as_str().unwrap_or_default(), text_of(action, "query"))
    }

    fn lead(action: &Value, uid: &str) -> String {
        let row = rows(action).into_iter().find(|row| row["uid"] == uid).unwrap();
        row["meta.text"].as_str().unwrap().split("  ·  ").next().unwrap().to_string()
    }

    #[test]
    fn the_list_offers_the_lines_that_are_fresh_repeating_or_kept() {
        let store = store("offers");
        let work = start(&store, "#work", today());
        assert_eq!(lines(&work), [MAIL, "line:standup #work"], "the list should offer the fresh line and the repeating one, and not the one-off of weeks ago");
        assert_eq!((lead(&work, MAIL), lead(&work, "line:standup #work")), ("logged before".to_string(), "repeats".to_string()), "a row should say why the line is still offered");
        let tea = start(&store, "tea", today());
        assert_eq!((lines(&tea), lead(&tea, "line:tea")), (vec!["line:tea".to_string()], "kept".to_string()), "a kept line should be offered however old it is");
        let keys: Vec<Value> = rows(&work).into_iter().filter(|row| row["uid"] == MAIL).map(|row| row["d_keys"].clone()).collect();
        assert_eq!(keys, [keys::spell(ROW_KEYS)], "a line's row should name the menu and the drop key");
    }

    #[test]
    fn a_day_or_today_in_the_line_leaves_the_free_lines_out() {
        let store = store("dated");
        for filter in ["#work !fri", "#work !today", "#work due:+3"] {
            assert_eq!(lines(&start(&store, filter, today())), Vec::<String>::new(), "{filter:?} asks for items with a day, which no free line has");
        }
    }

    #[test]
    fn a_line_that_was_cleaned_away_is_offered_to_start_afresh() {
        let store = store("afresh");
        for (line, starts, why) in [("retro #work", true, "a line that is no longer offered should start as a new one"), ("mail #work", false, "a line that is offered should not be started twice")] {
            let listed = typed(&store, &spot(line, "", "", ""), today()).unwrap();
            assert_eq!(uids(&listed).contains(&START_LINE.to_string()), starts, "{why}");
        }
    }

    #[test]
    fn enter_on_a_line_opens_its_menu_and_leaves_the_clock_alone() {
        for (uid, line, entries, heading) in [
            (MAIL, "mail", ["start", "keep", "drop"], "Free line: mail #work  ·  it leaves the list 7 days after its last clock"),
            ("line:standup #work", "standup", ["start", "keep", "drop"], "Free line: standup #work  ·  it repeats, so it stays while it is clocked in two weeks of the last 30 days"),
            ("line:tea", "tea", ["start", "release", "drop"], "Free line: tea  ·  it is kept until you drop it"),
        ] {
            let mut store = store("menu");
            let menu = enter(&mut store, &spot(line, uid, "", ""), today()).unwrap();
            assert_eq!((place(&menu), uids(&menu), text_of(&menu, "status")), ((uid, line, ""), entries.map(str::to_string).to_vec(), heading), "↩ on {uid} should open its menu and say how long it stays");
            assert_eq!(store.journal.running(store.now), None, "opening the menu of {uid} should not start the clock");
        }
    }

    #[test]
    fn start_in_the_menu_starts_the_clock_from_the_time_in_the_line() {
        for (back, said) in [("mail", "mail #work from 15:00"), ("mail -20m", "mail #work from 14:40")] {
            let mut store = store("starts");
            let started = enter(&mut store, &spot("", "start", MAIL, back), today()).unwrap();
            assert_eq!(started["finish"]["args"][0], said, "Start the clock after {back:?} should start the line then and close the panel");
            assert_eq!(store.journal.running(store.now).map(|block| block.target), Some(line("mail #work")), "the clock should run on the line");
        }
    }

    #[test]
    fn keep_release_and_drop_say_so_return_to_the_list_and_are_saved() {
        for (view, typed_line, entry, notice, left) in [
            (MAIL, "#work", "keep", "Kept in the list: mail #work", vec![MAIL, "line:standup #work"]),
            (MAIL, "#work", "drop", "Dropped from the list: mail #work  ·  its time stays logged", vec!["line:standup #work"]),
            ("line:standup #work", "#work", "drop", "Dropped from the list: standup #work  ·  its time stays logged", vec![MAIL]),
            ("line:tea", "tea", "release", "No longer kept: tea", vec![]),
            ("line:tea", "tea", "drop", "Dropped from the list: tea  ·  its time stays logged", vec![]),
        ] {
            let mut store = store(entry);
            let back = enter(&mut store, &spot("", entry, view, typed_line), today()).unwrap();
            assert_eq!((place(&back), text_of(&back, "notice"), lines(&back)), (("", "", typed_line), notice, left.iter().map(|uid| uid.to_string()).collect()), "{entry} on {view} should say so and return to the list");
            assert_eq!(crate::resume::load(&store.dir), Ok(store.resume.clone()), "{entry} on {view} should be saved");
        }
        let mut store = store("kept");
        enter(&mut store, &spot("", "keep", MAIL, "#work"), today()).unwrap();
        assert_eq!(lead(&start(&store, "#work", today()), MAIL), "kept", "a kept line should say so in its row");
        assert!(enter(&mut store, &spot("", "nonsense", MAIL, "#work"), today()).is_err(), "an entry the menu does not have should be refused");
    }

    #[test]
    fn the_drop_key_drops_a_line_in_the_list_and_in_its_menu() {
        for (pressed_at, why) in [(spot("#work", MAIL, "", ""), "in the list"), (spot("", "", MAIL, "#work"), "in the line's menu")] {
            let mut store = store("dropkey");
            let back = shortcut(&mut store, "drop", &pressed_at, today()).unwrap();
            assert_eq!((place(&back), text_of(&back, "notice"), lines(&back)), (("", "", "#work"), "Dropped from the list: mail #work  ·  its time stays logged", vec!["line:standup #work".to_string()]), "the drop key {why} should drop the line and keep the typed line");
        }
        let mut store = store("otherkeys");
        assert!(shortcut(&mut store, "done", &spot("#work", MAIL, "", ""), today()).is_err(), "a key for items should still ask for an item on a line");
    }

    #[test]
    fn the_menu_is_left_for_the_list_and_is_not_a_list_itself() {
        let store = store("leave");
        assert_eq!(place(&leave(&store, &spot("", "", MAIL, "mail"), today())), ("", "", "mail"), "stepping back from the menu should return to the list as it was typed");
        let pressed = all(&store, &spot("", "", MAIL, "mail"), today()).unwrap();
        assert_eq!(text_of(&pressed, "notice"), keys::spell(NOT_A_LIST), "the key for everything listed should have nothing to act on in a line's menu");
        let narrowed = typed(&store, &spot("dr", "", MAIL, "mail"), today()).unwrap();
        assert_eq!(uids(&narrowed), ["drop"], "typing in the menu should narrow its entries");
    }

    #[test]
    fn the_previous_line_is_not_offered_once_it_is_dropped() {
        let mut store = store("previous");
        let (nine, ten) = (moment("2026-11-29T09:00"), moment("2026-11-29T10:00"));
        store.journal.record(nine, line("mail #work"), nine);
        store.journal.record(ten, item("tap"), ten);
        assert_eq!(lines(&start(&store, "", today())), [MAIL], "the line the clock was on before should lead the list");
        store.resume.drop("mail #work", store.now);
        assert_eq!(lines(&start(&store, "", today())), Vec::<String>::new(), "a dropped line should not come back as the previous one");
    }

    #[test]
    fn what_the_clock_was_on_before_is_offered_for_a_week() {
        for (clocked_before, uid, offered, why) in [
            (item("tap"), "tap", true, "an item clocked within 7 days should lead the list"),
            (line("errand"), "line:errand", true, "a line clocked within 7 days should lead the list"),
        ] {
            let mut store = store("previous-week");
            let (before, last) = (moment("2026-11-24T09:00"), moment("2026-11-24T10:00"));
            store.journal.record(before, clocked_before.clone(), before);
            store.journal.record(last, line("mail #work"), last);
            assert_eq!(uids(&start(&store, "", today())).contains(&uid.to_string()), offered, "{why}");
            store.now = moment("2026-12-02T15:00");
            assert!(!uids(&start(&store, "", day("2026-12-02"))).contains(&uid.to_string()), "{uid} should not lead the list more than 7 days after its clock");
        }
        let mut store = store("previous-repeats");
        store.now = moment("2026-12-02T15:00");
        store.journal.record(moment("2026-11-22T09:00"), line("standup #work"), moment("2026-11-22T09:00"));
        store.journal.record(moment("2026-11-22T10:00"), line("mail #work"), moment("2026-11-22T10:00"));
        assert_eq!(lines(&start(&store, "", day("2026-12-02"))), ["line:standup #work"], "a line that repeats should still lead the list after its week");
    }

    #[test]
    fn a_line_is_listed_once_when_it_is_also_the_previous_one() {
        let mut store = store("once");
        let (nine, ten) = (moment("2026-11-29T09:00"), moment("2026-11-29T10:00"));
        store.journal.record(nine, line("mail #work"), nine);
        store.journal.record(ten, item("tap"), ten);
        store.scope = "#work".into();
        assert_eq!(lines(&start(&store, "", today())), [MAIL, "line:standup #work"], "the panel opened inside a filter should not offer the previous line a second time");
    }
}
