use super::{acting_row, action, back_in_view, entry, entry_row, item_row, joined, list_ids, returned, status, time_filter, windowed, Ids, Spot, FROM_BLOCKS, GONE, NOTHING, QUIET};
use crate::capture;
use crate::clock;
use crate::item::Item;
use crate::journal::{self, Target};
use crate::observed::{self, Rules, Stretch};
use crate::search;
use crate::store::Store;
use crate::undo;
use crate::view::Row;
use chrono::{Duration, NaiveDate};
use serde_json::{json, Value};

pub const VIEW: &str = "observed";
pub const FROM: &str = "from:observed ";
pub const LOG: &str = "log:";
pub const LOG_ALL: &str = "log-all";
pub const SEEN: &str = "seen:";
pub const HINT: &str = "today yesterday week or a date · ⌥↑ ⌥↓ earlier, later · then words · ↩ logs a stretch · {all} logs every stretch listed · ⌃[ back";
const LOG_HINT: &str = "Type to find a task or a project, or a new task with #area ^project · ↩ logs the time on it · ⌃[ back";
const KEYS: &str = "↩ log this stretch on a task or a project\n{all} log every stretch listed\n⌃[ back to the list";
const LOG_KEYS: &str = "↩ log the time on it\n⌃[ back to what daybook saw";
const PART_KEYS: &str = "↩ log it on a task or a project\n⌃[ back to the list";
const SUGGESTED: &str = "log-suggested";
const NEW_TASK: &str = "log-new";
const NOT_SET: &str = "Set Daybook program in the workflow's configuration to see what daybook saw";
const NOTHING_SEEN: &str = "Daybook saw nothing then";
const STRETCH_GONE: &str = "That stretch is not among what daybook saw any more";
const NOTHING_TO_LOG: &str = "Nothing listed is both unlogged and suggested";
const REMEMBERED: &str = "as last time";
const BY_DAYBOOK: &str = "daybook's task";

#[derive(Debug, PartialEq)]
enum Logged {
    Nowhere,
    On(Target),
    Partly,
}

fn logged(store: &Store, stretch: &Stretch) -> Logged {
    let blocks = store.journal.blocks_within(stretch.start, stretch.end, store.now);
    let whole = journal::spent(&blocks, store.now) == stretch.end - stretch.start;
    match blocks.first() {
        None => Logged::Nowhere,
        Some(first) if whole && blocks.iter().all(|block| block.target.same(&first.target)) => Logged::On(first.target.clone()),
        Some(_) => Logged::Partly,
    }
}

fn item_named<'a>(store: &'a Store, text: &str) -> Option<&'a Item> {
    store.items.iter().find(|item| item.text.to_lowercase() == text.trim().to_lowercase())
}

// the item a stretch is most likely for: the one the same thing was logged on last, or else the one named as daybook's task
fn suggested<'a>(store: &'a Store, rules: &Rules, stretch: &Stretch) -> Option<(&'a Item, &'static str)> {
    let remembered = rules.item_for(&stretch.seen).and_then(|id| store.items.iter().find(|item| item.id == id));
    let by_daybook = || stretch.task.as_deref().and_then(|task| item_named(store, task));
    remembered.map(|item| (item, REMEMBERED)).or_else(|| by_daybook().map(|item| (item, BY_DAYBOOK)))
}

fn span(stretch: &Stretch) -> String {
    format!("{}–{}  ·  {}", clock::clock_time(stretch.start), clock::clock_time(stretch.end), clock::hm(stretch.end - stretch.start))
}

fn state(store: &Store, rules: &Rules, stretch: &Stretch) -> (&'static str, String) {
    match (logged(store, stretch), suggested(store, rules, stretch)) {
        (Logged::On(target), _) => ("checkmark.circle", format!("on {}", clock::name(&target, &store.items))),
        (Logged::Partly, _) => ("circle.lefthalf.filled", "partly logged".to_string()),
        (Logged::Nowhere, Some((item, why))) => ("questionmark.circle", format!("unlogged  ·  {why}: {}", item.text)),
        (Logged::Nowhere, None) => ("circle", "unlogged".to_string()),
    }
}

fn stretch_row(store: &Store, rules: &Rules, stretch: &Stretch) -> Value {
    let (glyph, state) = state(store, rules, stretch);
    let day = stretch.start.format("%a %-d %b").to_string();
    let uid = format!("{SEEN}{}", journal::format_moment(stretch.start));
    let mut row = entry_row(&entry(&uid, glyph, &format!("{}  ·  {}", span(stretch), stretch.seen), &joined([Some(day), Some(state.clone())])));
    row["d_title"] = json!(stretch.what);
    row["d_meta"] = json!(joined([Some(span(stretch)), Some(state), stretch.task.as_ref().map(|task| format!("{BY_DAYBOOK}: {task}"))]));
    row["d_keys"] = json!(KEYS);
    row
}

fn matches(store: &Store, stretch: &Stretch, words: &str) -> bool {
    let on = match logged(store, stretch) {
        Logged::On(target) => clock::name(&target, &store.items),
        _ => "unlogged".to_string(),
    };
    let told = format!("{} {} {} {on}", stretch.seen, stretch.what, stretch.task.as_deref().unwrap_or_default()).to_lowercase();
    words.split_whitespace().all(|word| told.contains(&word.to_lowercase()))
}

fn listed(store: &Store, filter: &str) -> (Vec<Stretch>, String) {
    let (window, label, words) = windowed(store, filter);
    let seen = observed::to_review(&store.seen.between(window.since, window.until.min(store.now)));
    (seen.into_iter().filter(|stretch| matches(store, stretch, &words)).collect(), label)
}

// what of a stretch the clock has nothing for: the time view lists these among its blocks
fn unlogged_parts(store: &Store, stretch: &Stretch) -> Vec<Stretch> {
    let blocks = store.journal.blocks_within(stretch.start, stretch.end, store.now);
    let ends = blocks.iter().map(|block| block.end.unwrap_or(stretch.end));
    let free_from = [stretch.start].into_iter().chain(ends);
    let free_until = blocks.iter().map(|block| block.start).chain([stretch.end]);
    free_from.zip(free_until).filter(|(from, until)| until > from).map(|(start, end)| Stretch { start, end, ..stretch.clone() }).collect()
}

fn unlogged_in_time(store: &Store, filter: &str) -> Vec<Stretch> {
    let (window, _, words) = windowed(store, filter);
    let seen = observed::to_review(&store.seen.between(window.since, window.until.min(store.now)));
    let told = |stretch: &Stretch| format!("{} {}", stretch.seen, stretch.what).to_lowercase();
    let wanted = |stretch: &Stretch| words.split_whitespace().all(|word| told(stretch).contains(&word.to_lowercase()));
    seen.iter().filter(|stretch| wanted(stretch)).flat_map(|stretch| unlogged_parts(store, stretch)).collect()
}

fn part_row(store: &Store, rules: &Rules, part: &Stretch) -> Value {
    let mut row = stretch_row(store, rules, part);
    row["mark.image"] = json!({ "type": "symbol", "src": "eye" });
    row["d_keys"] = json!(PART_KEYS);
    row
}

// the rows of what daybook saw and the clock did not log, each with the moment it began, for the time view to sort among its blocks
pub fn unlogged_rows(store: &Store, filter: &str) -> Vec<(chrono::NaiveDateTime, Value)> {
    let rules = rules_of(store);
    unlogged_in_time(store, filter).iter().map(|part| (part.start, part_row(store, &rules, part))).collect()
}

fn rules_of(store: &Store) -> Rules {
    observed::load_rules(&store.dir).unwrap_or_default()
}

pub fn ids(store: &Store, filter: &str) -> Ids {
    let (stretches, label) = listed(store, filter);
    let rules = rules_of(store);
    let rows = stretches.iter().rev().map(|stretch| stretch_row(store, &rules, stretch)).collect();
    let unlogged = stretches.iter().filter(|stretch| logged(store, stretch) == Logged::Nowhere).count();
    let mut ids = list_ids(rows, if store.seen.is_known() { NOTHING_SEEN } else { NOT_SET });
    ids.insert("status".into(), status(&format!("{} stretches  ·  {unlogged} unlogged  ·  {label}", stretches.len()), QUIET));
    ids
}

pub fn is_log(view: &str) -> bool {
    view == LOG_ALL || view.starts_with(LOG)
}

fn filter_of(back: &str) -> &str {
    back.strip_prefix(FROM).unwrap_or_default()
}

fn covered(store: &Store, view: &str, back: &str) -> Result<Vec<Stretch>, String> {
    let stretches = match back.strip_prefix(FROM_BLOCKS) {
        Some(blocks) => unlogged_in_time(store, time_filter(blocks)),
        None => listed(store, filter_of(back)).0,
    };
    if view == LOG_ALL {
        return Ok(stretches);
    }
    let start = journal::parse_moment(&view[LOG.len()..]).ok_or(STRETCH_GONE)?;
    stretches.into_iter().find(|stretch| stretch.start == start).map(|stretch| vec![stretch]).ok_or_else(|| STRETCH_GONE.to_string())
}

fn total(stretches: &[Stretch]) -> Duration {
    stretches.iter().fold(Duration::zero(), |total, stretch| total + (stretch.end - stretch.start))
}

fn described(stretches: &[Stretch]) -> String {
    match stretches {
        [one] => format!("{}  ·  {}", span(one), one.seen),
        many => format!("{} stretches  ·  {}", many.len(), clock::hm(total(many))),
    }
}

fn to_suggest<'a>(store: &'a Store, rules: &Rules, stretches: &[Stretch]) -> Vec<(Stretch, &'a Item, &'static str)> {
    let unlogged = stretches.iter().filter(|stretch| logged(store, stretch) == Logged::Nowhere);
    unlogged.filter_map(|stretch| suggested(store, rules, stretch).map(|(item, why)| (stretch.clone(), item, why))).collect()
}

fn log_row(mut row: Value) -> Value {
    row["d_keys"] = json!(LOG_KEYS);
    row
}

fn suggestion_rows(store: &Store, stretches: &[Stretch], today: NaiveDate) -> Vec<Value> {
    let rules = rules_of(store);
    let suggested = to_suggest(store, &rules, stretches);
    match (stretches, suggested.as_slice()) {
        (_, []) => Vec::new(),
        ([_], [(_, item, why)]) => vec![log_row(item_row(store, &Row { item, reason: Some(why.to_string()) }, today))],
        _ => {
            let names: Vec<&str> = suggested.iter().map(|(_, item, _)| item.text.as_str()).collect();
            let mut named: Vec<&str> = Vec::new();
            names.into_iter().for_each(|name| if !named.contains(&name) { named.push(name) });
            vec![acting_row(SUGGESTED, "wand.and.stars", &format!("Log {} unlogged stretches on what is suggested", suggested.len()), &named.join("  ·  "))]
        }
    }
}

fn found_rows(store: &Store, text: &str, today: NaiveDate, shown: &[Value]) -> Vec<Value> {
    let every_open_item = search::widened(search::parse(text, &store.items));
    let already = |row: &Row| shown.iter().any(|shown| shown["uid"] == row.item.id.as_str());
    search::found(&store.items, &every_open_item, today).iter().filter(|row| !already(row)).map(|row| log_row(item_row(store, row, today))).collect()
}

fn new_task_row(text: &str) -> Option<Value> {
    (!text.trim().is_empty()).then(|| log_row(acting_row(NEW_TASK, "plus.circle", &format!("New task: {}", text.trim()), "adds it, and logs the time on it")))
}

pub fn log_ids(store: &Store, view: &str, back: &str, text: &str, today: NaiveDate) -> Ids {
    let stretches = match covered(store, view, back) {
        Ok(stretches) => stretches,
        Err(problem) => return list_ids(vec![entry_row(&entry(NOTHING, "pencil", "That cannot be done", &problem))], ""),
    };
    let mut rows = if text.trim().is_empty() { suggestion_rows(store, &stretches, today) } else { Vec::new() };
    rows.extend(found_rows(store, text, today, &rows));
    rows.extend(new_task_row(text));
    let mut ids = list_ids(rows, "Type to find a task or a project");
    ids.insert("status".into(), status(&format!("Log  ·  {}", described(&stretches)), QUIET));
    ids
}

pub fn log_view(store: &Store, view: &str, back: &str, today: NaiveDate) -> Value {
    let mut ids = log_ids(store, view, back, "", today);
    ids.insert("query".into(), json!({ "text": "", "placeholder": LOG_HINT }));
    ids.insert("notice".into(), status("", "labelColor"));
    action(view, back, ids)
}

pub fn opened_on(store: &Store, selected: &str, typed: &str, today: NaiveDate) -> Value {
    log_view(store, &format!("{LOG}{}", &selected[SEEN.len()..]), &format!("{FROM}{typed}"), today)
}

pub fn opened_from_time(store: &Store, selected: &str, time_back: &str, today: NaiveDate) -> Value {
    log_view(store, &format!("{LOG}{}", &selected[SEEN.len()..]), &format!("{FROM_BLOCKS}{time_back}"), today)
}

fn back_where_it_came_from(store: &Store, back: &str, today: NaiveDate, message: Option<&str>) -> Result<Value, String> {
    if back.starts_with(FROM_BLOCKS) {
        return Ok(returned(store, back, today, message));
    }
    back_in_view(store, VIEW, filter_of(back), today, message)
}

pub fn opened_on_all(store: &Store, typed: &str, today: NaiveDate) -> Value {
    log_view(store, LOG_ALL, &format!("{FROM}{typed}"), today)
}

fn new_task(store: &mut Store, line: &str, today: NaiveDate) -> Result<String, String> {
    capture::record(store, &search::parse(line, &store.items).words, today)?;
    store.items.last().map(|item| item.id.clone()).ok_or_else(|| GONE.to_string())
}

fn text_of(store: &Store, id: &str) -> Result<String, String> {
    store.items.iter().find(|item| item.id == id).map(|item| item.text.clone()).ok_or_else(|| GONE.to_string())
}

type Choice = (Stretch, String);

fn chosen(store: &mut Store, spot: &Spot, stretches: Vec<Stretch>, today: NaiveDate) -> Result<(Vec<Choice>, String), String> {
    let on_one = |store: &Store, id: String| {
        let said = format!("Logged {} on {}", described(&stretches), text_of(store, &id)?);
        Ok((stretches.iter().map(|stretch| (stretch.clone(), id.clone())).collect(), said))
    };
    match spot.selected {
        SUGGESTED => {
            let pairs: Vec<Choice> = to_suggest(store, &rules_of(store), &stretches).into_iter().map(|(stretch, item, _)| (stretch, item.id.clone())).collect();
            let said = format!("Logged {} unlogged stretches on what was suggested", pairs.len());
            Ok((pairs, said))
        }
        NEW_TASK => {
            let id = new_task(store, &spot.typed.replace('\n', ""), today)?;
            on_one(store, id)
        }
        id => on_one(store, id.to_string()),
    }
}

fn remembered(store: &Store, choices: &[Choice]) -> Result<(), String> {
    let mut rules = observed::load_rules(&store.dir)?;
    choices.iter().for_each(|(stretch, id)| rules.remember(&stretch.seen, id));
    observed::save_rules(&store.dir, &rules)
}

pub fn logged_on(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let stretches = covered(store, spot.view, spot.back)?;
    let (choices, said) = chosen(store, spot, stretches, today)?;
    if choices.is_empty() {
        return Err(NOTHING_TO_LOG.into());
    }
    let lay = |transitions: Vec<journal::Transition>, (stretch, id): &Choice| journal::laid_over(&transitions, stretch.start, stretch.end, Target::Item(id.clone()), store.now);
    let transitions = choices.iter().fold(store.journal.transitions.clone(), lay);
    undo::apply(&mut store.journal, &said, transitions)?;
    if spot.selected != SUGGESTED {
        remembered(store, &choices)?;
    }
    back_where_it_came_from(store, spot.back, today, Some(&said))
}

pub fn left(store: &Store, back: &str, today: NaiveDate) -> Result<Value, String> {
    back_where_it_came_from(store, back, today, None)
}

#[cfg(test)]
mod tests {
    use super::super::{all, enter, leave, open_view, step, typed};
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::item::Kind;
    use crate::journal::fixtures::{at, line};
    use crate::observed::fixtures::saw;
    use crate::observed::Seen;

    const TODAY: &str = "2026-11-29";

    fn items() -> Vec<Item> {
        let mut shed = task("shed", &["home"], "2026-11-01");
        shed.kind = Kind::Project;
        vec![task("tap", &["home"], "2026-11-05"), task("fern", &["garden"], "2026-11-06"), shed]
    }

    fn with_task(stretch: Stretch, task: &str) -> Stretch {
        Stretch { task: Some(task.to_string()), ..stretch }
    }

    fn morning() -> Vec<Stretch> {
        vec![saw("09:00", "09:30", "Mail"), saw("09:30", "10:00", "break"), saw("10:00", "11:00", "Editor shed"), with_task(saw("11:00", "11:20", "Browser docs"), "Task Fern"), saw("11:20", "12:00", "Mail")]
    }

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-seen-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let mut journal = crate::journal::Journal::empty(&dir);
        journal.record(at("10:00"), line("mail #work"), at("10:00"));
        journal.record(at("10:30"), Target::Stop, at("10:30"));
        let reminders = crate::remind::Reminders::empty(&dir);
        Store { dir, items: items(), journal, now: day(TODAY).and_hms_opt(15, 0, 0).unwrap(), starts: Duration::zero(), aliases: Default::default(), reminders, power: Default::default(), seen: Seen::Given(morning()), budgets: Vec::new(), resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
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

    fn shown(action: &Value) -> Vec<(String, String)> {
        rows(action).iter().map(|row| (row["title.text"].as_str().unwrap().to_string(), row["meta.text"].as_str().unwrap().to_string())).collect()
    }

    fn text_of<'a>(action: &'a Value, id: &str) -> &'a str {
        action["update"]["ids"][id]["text"].as_str().unwrap_or_default()
    }

    fn place(action: &Value) -> (&str, &str) {
        (action["variables"]["view"].as_str().unwrap_or_default(), action["variables"]["back"].as_str().unwrap_or_default())
    }

    fn blocks(store: &Store) -> Vec<(String, String, String)> {
        let clock = |moment: chrono::NaiveDateTime| moment.format("%H:%M").to_string();
        store.journal.blocks().iter().map(|block| (clock(block.start), block.end.map_or("now".to_string(), clock), clock::name(&block.target, &store.items))).collect()
    }

    fn block(start: &str, end: &str, name: &str) -> (String, String, String) {
        (start.to_string(), end.to_string(), name.to_string())
    }

    const MAIL_LATE: &str = "seen:2026-11-29T11:20";
    const DOCS: &str = "seen:2026-11-29T11:00";

    #[test]
    fn lists_what_daybook_saw_newest_first_with_where_its_time_went() {
        let store = store("lists");
        let action = open_view(&store, VIEW, "", today()).unwrap();
        let expected = [
            ("11:20–12:00  ·  0:40  ·  Mail", "Sun 29 Nov  ·  unlogged"),
            ("11:00–11:20  ·  0:20  ·  Browser docs", "Sun 29 Nov  ·  unlogged  ·  daybook's task: task fern"),
            ("10:00–11:00  ·  1:00  ·  Editor shed", "Sun 29 Nov  ·  partly logged"),
            ("09:00–09:30  ·  0:30  ·  Mail", "Sun 29 Nov  ·  unlogged"),
        ]
        .map(|(title, meta)| (title.to_string(), meta.to_string()));
        assert_eq!(shown(&action), expected, "each stretch at the computer should be a row that says whether its time is logged, and on what it is suggested");
        assert_eq!(uids(&action)[0], MAIL_LATE, "a row should be known by the minute its stretch began");
        assert_eq!(text_of(&action, "status"), "4 stretches  ·  3 unlogged  ·  today", "the status should count the stretches and the unlogged among them");
        assert_eq!((place(&action), &action["update"]["ids"]["query"]["placeholder"]), ((VIEW, ""), &json!(HINT)), "it should be a view of its own whose line says what the keys do");
        assert_eq!(rows(&action)[2]["d_title"], "Editor shed · window", "the pane should show the window daybook saw");
    }

    #[test]
    fn says_what_is_missing_when_nothing_can_be_listed() {
        let mut unset = store("unset");
        unset.seen = Seen::Unknown;
        let mut idle = store("idle");
        idle.seen = Seen::Given(Vec::new());
        for (store, expected, why) in [(unset, NOT_SET, "without the setting the list should say how to set it"), (idle, NOTHING_SEEN, "with nothing seen the list should say so")] {
            assert_eq!(open_view(&store, VIEW, "", today()).unwrap()["update"]["ids"]["items"]["placeholder"], expected, "{why}");
        }
    }

    #[test]
    fn words_narrow_the_list_and_a_window_word_picks_the_days() {
        let store = store("narrows");
        for (line, expected, why) in [
            ("mail", vec![MAIL_LATE, "seen:2026-11-29T09:00"], "a word should keep the stretches it is in"),
            ("MAIL unlogged", vec![MAIL_LATE, "seen:2026-11-29T09:00"], "several words should all have to be there, whatever their case"),
            ("fern", vec![DOCS], "a word of daybook's task should find the stretch"),
            ("today docs", vec![DOCS], "a window word should lead the line and the rest narrow it"),
            ("yesterday", vec![], "another day should list only what was seen then"),
            ("chat", vec![], "a word in nothing should leave nothing"),
        ] {
            assert_eq!(uids(&typed(&store, &spot(line, "", VIEW, ""), today()).unwrap()), expected, "{why}");
        }
        let stepped = step(&store, &spot("mail", "", VIEW, ""), -1, today()).unwrap();
        assert_eq!(text_of(&stepped, "query"), "yesterday mail", "⌥↑ should step the window back and keep the words");
    }

    #[test]
    fn a_stretch_is_logged_on_the_task_chosen_and_the_list_comes_back() {
        let mut store = store("logs");
        let log = enter(&mut store, &spot("mail", MAIL_LATE, VIEW, ""), today()).unwrap();
        assert_eq!(place(&log), ("log:2026-11-29T11:20", "from:observed mail"), "↩ on a stretch should open the choice of what to log it on, keeping the filter");
        assert_eq!(text_of(&log, "status"), "Log  ·  11:20–12:00  ·  0:40  ·  Mail", "the status should name the stretch");
        assert_eq!(text_of(&log, "query"), "", "the line should be empty, to type the task in");
        let found = typed(&store, &spot("tap", "", "log:2026-11-29T11:20", "from:observed mail"), today()).unwrap();
        assert_eq!(uids(&found), ["tap", "log-new"], "typing should find the task, and offer a new one after it");
        let back = enter(&mut store, &spot("tap", "tap", "log:2026-11-29T11:20", "from:observed mail"), today()).unwrap();
        assert_eq!(blocks(&store), [block("10:00", "10:30", "mail #work"), block("11:20", "12:00", "task tap")], "the stretch's time should be a block on the task");
        assert_eq!((place(&back), text_of(&back, "query"), text_of(&back, "notice")), ((VIEW, ""), "mail", "Logged 11:20–12:00  ·  0:40  ·  Mail on task tap"), "the list should come back filtered as it was and say what was logged");
        assert_eq!(shown(&back)[0].1, "Sun 29 Nov  ·  on task tap", "the stretch should now say what it is logged on");
        crate::undo::undo(&mut store.journal).unwrap();
        assert_eq!(blocks(&store), [block("10:00", "10:30", "mail #work")], "undo should take the block back");
    }

    #[test]
    fn the_choice_lists_every_open_task_and_project_before_anything_is_typed() {
        let mut store = store("everything");
        store.items[1].today = Some(today());
        store.items.push(Item { status: crate::item::Status::Done, ..task("gone", &["home"], "2026-11-02") });
        let one = enter(&mut store, &spot("", MAIL_LATE, VIEW, ""), today()).unwrap();
        let every = all(&store, &spot("", "", VIEW, ""), today()).unwrap();
        for (log, why) in [(&one, "for one stretch"), (&every, "for every stretch listed")] {
            let mut listed: Vec<String> = uids(log).into_iter().filter(|uid| uid != SUGGESTED).collect();
            listed.sort();
            assert_eq!(listed, ["fern", "shed", "tap"], "{why}, every open task and project should be there to choose from, picked for today or not, and nothing finished");
        }
        let narrowed = typed(&store, &spot("#garden", "", LOG_ALL, "from:observed "), today()).unwrap();
        assert_eq!(uids(&narrowed), ["fern", NEW_TASK], "a filter should narrow them as in the list");
    }

    #[test]
    fn logged_time_is_moved_to_the_task_chosen() {
        let mut store = store("moves");
        enter(&mut store, &spot("shed", "shed", "log:2026-11-29T10:00", "from:observed "), today()).unwrap();
        assert_eq!(blocks(&store), [block("10:00", "11:00", "task shed")], "time already logged in the stretch should go to the project chosen");
    }

    #[test]
    fn what_a_thing_was_logged_on_is_suggested_the_next_time_it_is_seen() {
        let mut store = store("remembers");
        enter(&mut store, &spot("tap", "tap", "log:2026-11-29T11:20", "from:observed "), today()).unwrap();
        let list = open_view(&store, VIEW, "", today()).unwrap();
        assert_eq!(shown(&list)[3].1, "Sun 29 Nov  ·  unlogged  ·  as last time: task tap", "the other stretch of the same thing should be suggested the same task");
        let log = enter(&mut store, &spot("", "seen:2026-11-29T09:00", VIEW, ""), today()).unwrap();
        assert_eq!(uids(&log)[0], "tap", "the suggested task should lead the choice, so ↩ ↩ logs on it");
        assert_eq!(rows(&log)[0]["meta.text"].as_str().map(|meta| meta.contains("as last time")), Some(true), "the row should say why it is suggested");
        assert_eq!(uids(&log).iter().filter(|uid| *uid == "tap").count(), 1, "the suggested task should not be listed twice");
    }

    #[test]
    fn every_stretch_listed_is_logged_at_once() {
        let mut store = store("all");
        let log = all(&store, &spot("mail", "", VIEW, ""), today()).unwrap();
        assert_eq!((place(&log), text_of(&log, "status")), ((LOG_ALL, "from:observed mail"), "Log  ·  2 stretches  ·  1:10"), "the shortcut for all should open the choice for every stretch listed");
        let back = enter(&mut store, &spot("fern", "fern", LOG_ALL, "from:observed mail"), today()).unwrap();
        assert_eq!(blocks(&store), [block("09:00", "09:30", "task fern"), block("10:00", "10:30", "mail #work"), block("11:20", "12:00", "task fern")], "each stretch listed should be a block on the task, and the rest stay");
        assert_eq!(text_of(&back, "notice"), "Logged 2 stretches  ·  1:10 on task fern", "the list should say how much was logged");
        crate::undo::undo(&mut store.journal).unwrap();
        assert_eq!(blocks(&store).len(), 1, "one undo should take all of them back");
    }

    #[test]
    fn the_unlogged_stretches_go_where_they_are_suggested_in_one_step() {
        let mut store = store("suggested");
        enter(&mut store, &spot("tap", "tap", "log:2026-11-29T11:20", "from:observed "), today()).unwrap();
        let log = all(&store, &spot("", "", VIEW, ""), today()).unwrap();
        assert_eq!(uids(&log)[0], SUGGESTED, "with nothing typed the choice for all should lead with what is suggested");
        assert_eq!((rows(&log)[0]["title.text"].as_str(), rows(&log)[0]["meta.text"].as_str()), (Some("Log 2 unlogged stretches on what is suggested"), Some("task tap  ·  task fern")), "the row should count the stretches and name the tasks");
        assert!(!uids(&typed(&store, &spot("fern", "", LOG_ALL, "from:observed "), today()).unwrap()).contains(&SUGGESTED.to_string()), "once a task is typed the suggestions should step aside");
        enter(&mut store, &spot("", SUGGESTED, LOG_ALL, "from:observed "), today()).unwrap();
        assert_eq!(blocks(&store), [block("09:00", "09:30", "task tap"), block("10:00", "10:30", "mail #work"), block("11:00", "11:20", "task fern"), block("11:20", "12:00", "task tap")], "each unlogged stretch should go on its own suggestion, and logged time stay as it was");
        let nothing_left = enter(&mut store, &spot("", SUGGESTED, LOG_ALL, "from:observed "), today());
        assert_eq!(nothing_left, Err(NOTHING_TO_LOG.to_string()), "with nothing unlogged and suggested there should be nothing to do");
    }

    #[test]
    fn a_new_task_is_added_and_the_time_logged_on_it() {
        let mut store = store("new");
        let found = typed(&store, &spot("Fix the gutter #home", "", "log:2026-11-29T11:20", "from:observed "), today()).unwrap();
        assert_eq!((uids(&found), rows(&found)[0]["title.text"].as_str()), (vec![NEW_TASK.to_string()], Some("New task: Fix the gutter #home")), "a line that finds nothing should offer to add it");
        enter(&mut store, &spot("Fix the gutter #home", NEW_TASK, "log:2026-11-29T11:20", "from:observed "), today()).unwrap();
        let added = store.items.last().unwrap();
        assert_eq!((added.text.as_str(), added.areas.iter().map(String::as_str).collect::<Vec<_>>()), ("Fix the gutter", vec!["home"]), "the task should be added with its area");
        assert_eq!(blocks(&store)[1], block("11:20", "12:00", "Fix the gutter"), "the stretch should be logged on the new task");
        assert_eq!(observed::load_rules(&store.dir).unwrap().item_for("mail"), Some(added.id.as_str()), "the new task should be remembered for what was seen");
    }

    #[test]
    fn the_time_view_lists_what_was_seen_and_not_logged_among_its_blocks() {
        let store = store("time");
        let action = open_view(&store, "time", "", today()).unwrap();
        let expected = [
            ("11:20–12:00  ·  0:40  ·  Mail", "Sun 29 Nov  ·  unlogged"),
            ("11:00–11:20  ·  0:20  ·  Browser docs", "Sun 29 Nov  ·  unlogged  ·  daybook's task: task fern"),
            ("10:30–11:00  ·  0:30  ·  Editor shed", "Sun 29 Nov  ·  unlogged"),
            ("10:00–10:30  ·  0:30  ·  mail #work", "Sun 29 Nov  ·  #work"),
            ("09:00–09:30  ·  0:30  ·  Mail", "Sun 29 Nov  ·  unlogged"),
        ]
        .map(|(title, meta)| (title.to_string(), meta.to_string()));
        assert_eq!(shown(&action), expected, "the blocks and the unlogged time daybook saw should be one list, newest first, with a stretch cut to what the clock left free");
        assert_eq!(uids(&action), [MAIL_LATE, DOCS, "seen:2026-11-29T10:30", "block:2026-11-29T10:00", "seen:2026-11-29T09:00"], "a block should stay a block and what was seen be known by when it began");
        assert_eq!(text_of(&action, "status"), "1 blocks  ·  0:30  ·  today  ·  4 seen, unlogged", "the status should count what is unlogged beside the blocks");
        assert_eq!(rows(&action)[0]["mark.image"]["src"], "eye", "what was seen should be marked apart from the blocks");
    }

    #[test]
    fn the_time_view_is_as_it_was_without_daybook_and_filters_what_was_seen_by_its_words() {
        let mut unset = store("timeunset");
        unset.seen = Seen::Unknown;
        assert_eq!(uids(&open_view(&unset, "time", "", today()).unwrap()), ["block:2026-11-29T10:00"], "without daybook the time view should list only the blocks");
        assert_eq!(text_of(&open_view(&unset, "time", "", today()).unwrap(), "status"), "1 blocks  ·  0:30  ·  today", "and count only them");
        let store = store("timewords");
        for (line, expected, why) in [
            ("editor", vec!["seen:2026-11-29T10:30"], "a word should keep what was seen under that name"),
            ("#work", vec!["block:2026-11-29T10:00"], "an area should keep its blocks and nothing seen, which has none"),
            ("yesterday", vec![], "another day should list what belongs to it"),
        ] {
            assert_eq!(uids(&typed(&store, &spot(line, "", "time", ""), today()).unwrap()), expected, "{why}");
        }
    }

    #[test]
    fn unlogged_time_is_logged_from_the_time_view_and_the_blocks_come_back() {
        let mut store = store("timelogs");
        let log = enter(&mut store, &spot("editor", "seen:2026-11-29T10:30", "time", ""), today()).unwrap();
        assert_eq!((place(&log), text_of(&log, "status")), (("log:2026-11-29T10:30", "from:time editor"), "Log  ·  10:30–11:00  ·  0:30  ·  Editor shed"), "↩ on what was seen should ask what to log its free part on");
        let back = enter(&mut store, &spot("shed", "shed", "log:2026-11-29T10:30", "from:time editor"), today()).unwrap();
        assert_eq!(blocks(&store), [block("10:00", "10:30", "mail #work"), block("10:30", "11:00", "task shed")], "only the free part should be logged, beside the block that was there");
        assert_eq!((place(&back), text_of(&back, "query"), text_of(&back, "notice")), (("time", ""), "editor", "Logged 10:30–11:00  ·  0:30  ·  Editor shed on task shed"), "the time view should come back filtered as it was and say what was logged");
        let left = leave(&store, &spot("", "", "log:2026-11-29T11:20", "from:time "), today());
        assert_eq!(place(&left), ("time", ""), "⌃[ in the choice should lead back to the time view");
    }

    #[test]
    fn leaving_the_choice_or_a_stretch_that_is_gone_leads_back_to_the_list() {
        let mut store = store("leaves");
        let back = leave(&store, &spot("tap", "", "log:2026-11-29T11:20", "from:observed mail"), today());
        assert_eq!((place(&back), text_of(&back, "query")), ((VIEW, ""), "mail"), "⌃[ in the choice should lead back to the list as it was filtered");
        let gone = typed(&store, &spot("", "", "log:2026-11-29T08:00", "from:observed "), today()).unwrap();
        assert_eq!(rows(&gone)[0]["meta.text"], STRETCH_GONE, "a stretch daybook no longer reports should say so");
        assert_eq!(enter(&mut store, &spot("", "tap", "log:2026-11-29T08:00", "from:observed "), today()), Err(STRETCH_GONE.to_string()), "and nothing should be logged for it");
        assert_eq!(enter(&mut store, &spot("", "nobody", "log:2026-11-29T11:20", "from:observed "), today()), Err(GONE.to_string()), "an item that is gone should not be logged on");
        assert_eq!(blocks(&store).len(), 1, "the journal should be as it was");
    }
}
