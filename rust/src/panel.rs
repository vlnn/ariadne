use crate::amend;
use crate::ask;
use crate::board;
use crate::timeline;
use crate::capture::{self, Draft};
use crate::charts;
use crate::clock;
use crate::edit::{self, Patch};
use crate::days::{self, Window};
use crate::demo;
use crate::export::{self, Delivery};
use crate::gaps;
use crate::glance;
use crate::guide::{self, Topic, View};
use crate::html;
use crate::item::{format_day, Item, Kind, Status};
use crate::journal::{self, Block, Target, Transition};
use crate::keys;
use crate::project;
use crate::render;
use crate::retag;
use crate::search::{self, Search};
use crate::split;
use crate::store::Store;
use crate::timewords::{self, Typed};
use crate::undo;
use crate::view::Row;
use chrono::{Days, Duration, NaiveDate};
use serde_json::{json, Map, Value};

mod budgets;
pub mod draft;
mod next;
mod reminders;
mod resume;

pub const CAPTURE: &str = "capture";
const SEARCH_VIEW: &str = "";
const ALL_VIEW: &str = "all";
const ONE_VIEW: &str = "one:";
const ADD_VIEW: &str = "add:";
const ADD_TASK: &str = "add-task:";
const ADD_TASK_KEYS: &str = "↩ type the task\n⎋ close";
const EDIT_ALL_VIEW: &str = "editall";
const HELP_VIEW: &str = "help";
const STATS_VIEW: &str = "stats";
const TIME_VIEW: &str = "time";
const BOARD_VIEW: &str = "board";
const BOARD_HINT: &str = "Filter with words, #area, !kind · drag a card to move it, double-click it to edit · {all} actions for these · ⌃[ back to the list";
const GLANCE_VIEW: &str = "glance";
const RETAG_VIEW: &str = "retag";
const FROM_GLANCE: &str = "from:glance";
const RETAG_HINT: &str = "#area adds · -#area removes · on the free lines of the blocks listed · ↩ applies · ⌃[ back";
const BLOCK_VIEW: &str = "block:";
const UNDO: &str = "undo";
const SPLIT: &str = "split";
const NUDGES_ON: &str = "nudges-on";
const NUDGES_OFF: &str = "nudges-off";
const BAR_INSTALL: &str = "bar-install";
const DEMO: &str = "demo";
const DEMO_ON: &str = "demo-on";
const DEMO_OFF: &str = "demo-off";
const DEMO_ANEW: &str = "demo-anew";
const DEMO_GLYPH: &str = "theatermasks";
const DEMO_NAME: &str = "Demo data";
const PUT: &str = "put:";
const PUT_KEYS: &str = "↩ or ⇥ put it in the line\n⎋ close";
const NOTHING_OPEN: &str = "nothing open";
const KINDS: [(&str, Kind); 3] = [("!task", Kind::Task), ("!idea", Kind::Idea), ("!project", Kind::Project)];
const FLAGS: [(&str, &str); 5] = [("+today", "everything picked for today, finished ones included"), ("+all", "every open item"), ("+sug", "suggestions only"), ("+done", "finished items, newest first"), ("+dropped", "dropped items, to restore them")];
const DROPPED_HINT: &str = "+dropped lists it";
const DAYS_SHOWN: i64 = 7;
const CLAIM_LINE: &str = "claim-line";
const CLAIM_AWAKE_LINE: &str = "claim-awake-line";
const BLOCK_HINT: &str = "start HH:MM · end HH:MM · delete · or new text for a free line · ⌃[ back";
const TIME_HINT: &str = "today yesterday week lastweek month lastmonth or a date · ⌥↑ ⌥↓ earlier, later · then words, #area · ⌃[ back";
const BLOCK_KEYS: &str = "↩ edit this block\n{all} retag every block listed\n⌃[ back to the list";
const TASKS_SHOWN: usize = 8;
const OPEN_VIEW: &str = "view:";
const SAVE: &str = "save";
const NOTHING: &str = "none";
const SEARCH_HINT: &str = "Search · #area ^project !idea +today +all +done · ? for help · or type a new item";
const MENU_HINT: &str = "Pick what to do · type to narrow · → do it · ← back";
const ADD_HINT: &str = "Type the task, with #area, !kind, due:+3 if you like · ↩ adds it · ⌃[ cancels";
const EDIT_ALL_HINT: &str = "#area adds · -#area removes · !idea !project !task · due:+3 · due:none · !today";
const HELP_HINT: &str = "Type to narrow the help · ↩ opens a line's article · ⌃[ back to the list";
const ARTICLE: &str = "article:";
const FROM_HELP: &str = "from:help";
const ARTICLE_HINT: &str = "Type to search the help again · ⌃[ back";
const ASKING: &str = "none:asking";
const UNANSWERED: &str = "none:unanswered";
const ASKING_TITLE: &str = "Asking the chat model…";
const ASKING_NOTE: &str = "the help lines that answer will be here in a moment";
const UNANSWERED_TITLE: &str = "The chat model did not answer";
const NO_HELP: &str = "No help on that. ⌃[ goes back to the list";
const ASKING_BEAT: u64 = 1;
const BEAT: u64 = 30;
const HELP_KEYS: &str = "↩ read more, with examples\ntype to narrow\n⌃[ back to the list";
const ARTICLE_KEYS: &str = "type to search the help again\n⌃[ back";
const VIEW_HINT: &str = "Filter with words, #area, !kind · {all} actions for these · ⌃[ back to the list";
const SAVE_KEYS: &str = "↩ save\n⌃[ cancel";
const GONE: &str = "That item is not in the file any more";
const QUIET: &str = "secondaryLabelColor";
const SEARCH_KEYS: &str = "↩ menu · ⇥ into the line · {edit} edit\n{done} done · {today} today · {drop} drop\n{all} actions for everything listed · ⎋ close";
const ACT_KEYS: &str = "↩ do it\n⎋ close";
const CLOCK: &str = "clock";
const START_LINE: &str = "start-line";
const LINE_KEYS: [&str; 2] = [CAPTURE, START_LINE];
const DROP: &str = "drop";
const ITEM_KEYS: [&str; 4] = ["done", "today", "edit", DROP];
const NO_ITEM: &str = "Select an item first: {done}, {today}, {edit} and {drop} act on an item";
const MENU_KEYS: &str = "↩ do it\n↑ ↓ choose, type to narrow\n⌃[ back to the list";
const NOTHING_SELECTED: &str = "Nothing is selected";
const COMMANDS: [(&str, &str, &str); 5] = [
    ("budget", "gauge", "the budgets with the time logged so far · or set one: budget week #area 10h"),
    ("undo", "arrow.uturn.backward", "take back the last edit of a block or the last claim"),
    ("nudges", "bell", "turn on or off a notification saying what the clock thinks you are doing"),
    ("bar", "menubar.rectangle", "install the SwiftBar plugin that shows the clock in the menu bar"),
    (DEMO, DEMO_GLYPH, "switch to made-up data that shows every feature, and back to your own"),
];
const FROM_STATS: &str = "from:stats ";
const FROM_BOARD: &str = "from:board ";
const FROM_MENU: &str = "menu:";
const FROM_TASKS: &str = "tasks:";
const FROM_BLOCKS: &str = "from:time ";
const BLOCK_RESUME: &str = "block-resume";
const BLOCK_ITEM: &str = "block-item";
const RESUME_KEYS: &str = "↩ start the clock, and the panel closes\n⌃[ back to the blocks";
const NOT_A_LIST: &str = "{all} acts on the items listed, and this line lists none";
const VIEW_ROW_KEYS: &str = "↩ open it\n⎋ close";
const STATS_KEYS: &str = "↩ menu · {done} done · {today} today · {drop} drop · {edit} edit\n{all} actions for everything listed\n⌃[ back to the list";

#[derive(Clone, Copy)]
pub struct Spot<'a> {
    pub typed: &'a str,
    pub selected: &'a str,
    pub view: &'a str,
    pub back: &'a str,
}

struct Entry {
    key: String,
    glyph: &'static str,
    title: String,
    note: String,
}

fn entry(key: &str, glyph: &'static str, title: &str, note: &str) -> Entry {
    Entry { key: key.to_string(), glyph, title: title.to_string(), note: note.to_string() }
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

fn target_of(item: &Item) -> Target {
    Target::Item(item.id.clone())
}

fn clock_note(store: &Store, target: &Target) -> Option<String> {
    let running = store.journal.running(store.now).filter(|block| block.target.same(target))?;
    Some(format!("▶ {} since {}", clock::hm(running.length(store.now)), clock::clock_time(running.start)))
}

fn time_note(store: &Store, target: &Target) -> Option<String> {
    let today = clock::spent_on(&store.journal, target, Some(store.today_window()), store.now);
    let total = clock::spent_on(&store.journal, target, None, store.now);
    (total > Duration::zero()).then(|| format!("{} today  ·  {} in all", clock::hm(today), clock::hm(total)))
}

fn project_note(store: &Store, item: &Item) -> Option<String> {
    if item.kind == Kind::Project {
        return project::progress(&store.items, item);
    }
    project::of(&store.items, item).map(|project| format!("^{}", project.text))
}

fn project_time(store: &Store, item: &Item) -> Option<String> {
    let tasks = project::tasks(&store.items, item);
    let spent = tasks.iter().fold(Duration::zero(), |total, task| total + clock::spent_on(&store.journal, &target_of(task), None, store.now));
    (item.kind == Kind::Project && spent > Duration::zero()).then(|| format!("{} on its tasks", clock::hm(spent)))
}

fn item_row(store: &Store, row: &Row, today: NaiveDate) -> Value {
    let target = target_of(row.item);
    let running = clock_note(store, &target);
    let mark = if running.is_some() { "play.circle.fill" } else { item_symbol(row.item, today) };
    let shown = joined([running, Some(meta(row, today)), project_note(store, row.item)]);
    let details = [Some(shown.clone()), Some(facts(row.item)), time_note(store, &target), project_time(store, row.item)];
    json!({
        "uid": row.item.id,
        "mark.image": symbol(mark),
        "title.text": row.item.text,
        "meta.text": shown,
        "d_title": row.item.text,
        "d_meta": details.into_iter().flatten().collect::<Vec<_>>().join("\n"),
        "d_keys": SEARCH_KEYS,
    })
}

fn acting_row(uid: &str, glyph: &'static str, title: &str, note: &str) -> Value {
    let mut row = entry_row(&entry(uid, glyph, title, note));
    row["d_keys"] = json!(ACT_KEYS);
    row
}

fn running_row(store: &Store) -> Option<Value> {
    let running = store.journal.running(store.now)?;
    let note = format!("↩ stops it  ·  {} since {}", clock::hm(running.length(store.now)), clock::clock_time(running.start));
    Some(acting_row(CLOCK, "stop.circle", &format!("▶ {}", clock::name(&running.target, &store.items)), &note))
}

fn previous_rows(store: &Store, today: NaiveDate) -> Vec<Value> {
    let Some(previous) = store.journal.previous_task(store.now) else {
        return Vec::new();
    };
    let since = format!("the clock was on it from {}", clock::clock_time(previous.at));
    match &previous.target {
        Target::Line(line) => resume::previous_row(store, line, &since).into_iter().collect(),
        Target::Item(id) => {
            let is_fresh = store.now - previous.at <= Duration::days(crate::resume::FRESH_DAYS);
            let open = store.items.iter().find(|item| item.id == *id && item.is_open() && is_fresh);
            open.map(|item| item_row(store, &Row { item, reason: Some(since) }, today)).into_iter().collect()
        }
        Target::Stop => Vec::new(),
    }
}

fn line_matches(search: &Search, line: &str) -> bool {
    let folded = line.to_lowercase();
    let areas = clock::areas_of(&Target::Line(line.to_string()), &[]);
    let in_area = search.query.areas.is_empty() || areas.iter().any(|area| search.query.wants_area(area));
    let is_loose = search.query.kinds.is_empty() && search.query.projects.is_empty() && !search.query.asks_for_a_day();
    in_area && is_loose && search.query.words.iter().all(|word| folded.contains(word))
}

fn start_row(store: &Store, typed: &Typed) -> Value {
    if !typed.problem.is_empty() {
        return entry_row(&entry(NOTHING, "play.slash", "The clock cannot start", &typed.problem));
    }
    let target = clock::linked(&typed.line, &store.items);
    let note = clock::effect(&store.journal, &target, typed.at, store.now, &store.items);
    acting_row(START_LINE, "play.circle", &format!("Start the clock: {}", clock::name(&target, &store.items)), &note)
}

fn gap(store: &Store) -> Option<chrono::NaiveDateTime> {
    gaps::since(&store.journal, store.today_window(), store.now)
}

fn gap_note(store: &Store, since: chrono::NaiveDateTime) -> String {
    format!("the whole gap  ·  {}", clock::hm(store.now - since))
}

fn gap_row(store: &Store) -> Option<Value> {
    let since = gap(store)?;
    let title = format!("Unclaimed {} since {}", clock::hm(store.now - since), clock::clock_time(since));
    let note = "type what you were doing: the row under Start claims the whole gap  ·  or split it: lunch 30, chat 15, review";
    Some(entry_row(&entry(&format!("{NOTHING}:gap"), "hourglass", &title, note)))
}

fn woke(store: &Store) -> Option<chrono::NaiveDateTime> {
    gap(store).and_then(|since| gaps::woke(&store.power, since, store.now))
}

fn awake_note(store: &Store, since: chrono::NaiveDateTime) -> String {
    format!("since the display came on  ·  {}", clock::hm(store.now - since))
}

fn claim_rows(store: &Store, typed: &Typed) -> Vec<Value> {
    let Some(since) = gap(store).filter(|_| typed.at.is_none() && typed.problem.is_empty()) else {
        return Vec::new();
    };
    let target = clock::linked(&typed.line, &store.items);
    let title = |from: chrono::NaiveDateTime| format!("Start the clock: {} since {}", clock::name(&target, &store.items), clock::clock_time(from));
    let awake = woke(store).map(|from| acting_row(CLAIM_AWAKE_LINE, "play.circle", &title(from), &awake_note(store, from)));
    awake.into_iter().chain([acting_row(CLAIM_LINE, "play.circle", &title(since), &gap_note(store, since))]).collect()
}

fn split_starts(store: &Store, parts: &[gaps::Part]) -> Result<Vec<(chrono::NaiveDateTime, String)>, String> {
    let running = store.journal.running(store.now).map(|block| format!("{} is running, so there is no unclaimed time to split", clock::name(&block.target, &store.items)));
    let since = gap(store).ok_or_else(|| running.unwrap_or_else(|| "There is no unclaimed time since a stop today".to_string()))?;
    gaps::claim(parts, since, store.now)
}

fn split_row(store: &Store, parts: &[gaps::Part]) -> Value {
    match split_starts(store, parts) {
        Ok(starts) => acting_row(SPLIT, "rectangle.split.3x1", &format!("Claim since {}", clock::clock_time(starts[0].0)), &gaps::described(&starts)),
        Err(problem) => entry_row(&entry(NOTHING, "rectangle.split.3x1", "Nothing to claim", &problem)),
    }
}

fn undo_row(store: &Store) -> Value {
    match undo::last(&store.journal.dir) {
        Some(said) => acting_row(UNDO, "arrow.uturn.backward", &format!("Undo: {said}"), "takes back the last edit of a block or the last claim"),
        None => entry_row(&entry(NOTHING, "arrow.uturn.backward", "Nothing to undo", "edits of blocks and claims can be taken back, newest first")),
    }
}

fn nudges_row(installed: bool, chosen: &crate::nudge::Settings, state: &str) -> Value {
    let rhythm = crate::nudge::describe(chosen);
    if installed {
        acting_row(NUDGES_OFF, "bell.slash", "Turn nudges off", &format!("they are on: {rhythm}  ·  {state}"))
    } else {
        acting_row(NUDGES_ON, "bell", "Turn nudges on", &format!("{rhythm}: a notification saying what the clock thinks you are doing"))
    }
}

fn bar_row() -> Value {
    acting_row(BAR_INSTALL, "menubar.rectangle", "Install the menu bar plugin", "needs SwiftBar: the running task and its time, or the unclaimed counter, in the menu bar")
}

fn demo_rows(store: &Store) -> Vec<Value> {
    if !demo::is_on(&store.dir) {
        return vec![acting_row(DEMO_ON, DEMO_GLYPH, "Switch to the demo", "made-up items, weeks of time, budgets and reminders that show every feature  ·  your own data waits untouched")];
    }
    let made = demo::made(&store.dir).map_or_else(String::new, |made| format!("  ·  made {}", made.format("%a %-d %b")));
    vec![
        acting_row(DEMO_OFF, "arrow.uturn.backward", "Leave the demo", &format!("back to your own data  ·  what you changed in the demo goes with it{made}")),
        acting_row(DEMO_ANEW, DEMO_GLYPH, "Make the demo anew", "fresh made-up data, counted from now  ·  what you changed in the demo is lost"),
    ]
}

// with nothing typed, the demo's list ends by saying whose data this is and how to leave it
fn demo_put(store: &Store) -> Option<Value> {
    demo::is_on(&store.dir).then(|| put_row(DEMO, DEMO_GLYPH, "this is the demo: nothing here is yours  ·  ↩ puts the word in the line, to leave it or make it anew"))
}

fn found_status(store: &Store, found: usize, search: &Search) -> String {
    let told = format!("{found} found  ·  {}", search::describe(search));
    if demo::is_on(&store.dir) {
        format!("{DEMO_NAME}  ·  {told}")
    } else {
        told
    }
}

fn special_rows(store: &Store, typed: &str) -> Option<Vec<Value>> {
    match typed.trim() {
        DEMO => return Some(demo_rows(store)),
        UNDO => return Some(vec![undo_row(store)]),
        "nudges" | "nudge" => {
            let chosen = crate::nudge::from_env();
            let state = crate::nudge::right_now(&store.journal, &store.items, store.now, store.today(), &chosen, Duration::zero());
            return Some(vec![nudges_row(crate::nudge::installed(), &chosen, &state)]);
        }
        "bar" => return Some(vec![bar_row()]),
        _ => {}
    }
    gaps::split(typed).map(|parts| vec![split_row(store, &parts)])
}

fn begins(word: &str, typed: &str) -> bool {
    let begun = typed.trim().to_lowercase();
    begun.chars().count() >= 2 && word.starts_with(&begun) && word != begun
}

// a command is a word typed alone: its first letters offer it, as a view's name and reminders are offered
fn command_puts(typed: &str) -> Vec<Value> {
    COMMANDS.iter().filter(|(word, ..)| begins(word, typed)).map(|(word, glyph, note)| put_row(word, glyph, note)).collect()
}

fn timed(store: &Store, raw: &str) -> Typed {
    let typed = timewords::parse(raw, store.now);
    if typed.line.is_empty() {
        Typed { line: raw.split_whitespace().collect::<Vec<_>>().join(" "), at: None, problem: String::new() }
    } else {
        typed
    }
}

fn draft_note(draft: &Draft) -> String {
    let areas = if draft.areas.is_empty() { "#inbox".to_string() } else { draft.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ") };
    let due = draft.due.map(|due| format!("due {}", format_day(due)));
    let picked = draft.today.then(|| "on today's list".to_string());
    joined([Some(format!("new {} in {areas}", draft.kind.name())), due, picked])
}

fn in_project(store: &Store, draft: &Draft) -> Result<Option<String>, String> {
    let id = project::resolve(&store.items, draft.project.as_deref())?;
    Ok(id.and_then(|id| store.items.iter().find(|item| item.id == id)).map(|project| format!("in ^{}", project.text)))
}

fn draft_line(store: &Store, draft: &Draft) -> Result<String, String> {
    let project = in_project(store, draft)?;
    let inherits = draft.areas.is_empty() && project.is_some();
    let note = if inherits { draft_note(draft).replace(" in #inbox", "") } else { draft_note(draft) };
    Ok(joined([Some(note), project]))
}

fn capture_row(store: &Store, draft: &Draft) -> Value {
    let note = match draft_line(store, draft) {
        Ok(note) => note,
        Err(problem) => return entry_row(&entry(NOTHING, "plus.circle", "Cannot capture this yet", &problem)),
    };
    json!({
        "uid": CAPTURE,
        "mark.image": symbol("plus.circle"),
        "title.text": format!("Capture: {}", draft.text),
        "meta.text": note,
        "d_title": draft.text,
        "d_meta": note,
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
        "d_keys": if only_explains(&entry.key) { "" } else { MENU_KEYS },
    })
}

fn only_explains(uid: &str) -> bool {
    uid.split(':').next() == Some(NOTHING)
}

fn detail_of(row: Option<&Value>) -> [(&'static str, Value); 3] {
    let text = |key: &str| row.and_then(|row| row.get(key)).cloned().unwrap_or(json!(""));
    [("d_title", json!({ "text": text("d_title") })), ("d_meta", json!({ "text": text("d_meta") })), ("d_keys", json!({ "text": text("d_keys") }))]
}

fn with_its_keys_spelled(mut row: Value) -> Value {
    if let Some(named) = row["d_keys"].as_str().map(keys::spell) {
        row["d_keys"] = json!(named);
    }
    row
}

fn list_ids(rows: Vec<Value>, placeholder: &str) -> Ids {
    let rows: Vec<Value> = rows.into_iter().map(with_its_keys_spelled).collect();
    let mut ids = Ids::new();
    ids.extend(detail_of(rows.first()).map(|(id, value)| (id.to_string(), value)));
    let select = rows.first().and_then(|row| row.get("uid")).cloned().unwrap_or(json!(""));
    ids.insert("items".into(), json!({ "data": { "src": rows }, "select": select, "placeholder": placeholder, "hidden": false }));
    ids.insert("canvas".into(), json!({ "opacity": 0.0 }));
    ids
}

fn canvas_ids(page: String) -> Ids {
    let mut ids = list_ids(Vec::new(), "");
    ids.insert("items".into(), json!({ "data": { "src": [] }, "select": "", "hidden": true }));
    ids.insert("canvas".into(), json!({ "text": page, "opacity": 1.0 }));
    ids
}

fn opening_row(uid: &str, view: &View, title: &str) -> Value {
    let mut row = entry_row(&entry(uid, view.glyph, title, &keys::spell(view.note)));
    row["d_keys"] = json!(VIEW_ROW_KEYS);
    row
}

fn view_row(view: &View) -> Value {
    opening_row(&format!("{OPEN_VIEW}{}", view.name), view, view.title)
}

fn filtered_view_row(view: &View, filter: &str) -> Value {
    opening_row(&format!("{OPEN_VIEW}{} {filter}", view.name), view, &format!("{}: {filter}", view.title))
}

fn view_and_filter(asked: &str) -> (&str, &str) {
    asked.split_once(' ').unwrap_or((asked, ""))
}

fn status(text: &str, colour: &str) -> Value {
    json!({ "text": text, "colour": colour })
}

fn empty_note(search: &Search) -> &'static str {
    match search.flag {
        None if search.query.is_empty() => "Nothing picked for today and nothing waiting. Type a line and press ↩ to capture it",
        None => "No match. Add some plain words to capture this line as a new item",
        _ => "Nothing here",
    }
}

fn command_rows(store: &Store, typed: &str) -> Option<(Vec<Value>, String)> {
    let asked = reminders::rows(store, typed).or_else(|| budgets::rows(store, typed));
    asked.or_else(|| special_rows(store, typed).map(|rows| (rows, String::new())))
}

fn is_its_own_command(store: &Store, typed: &str) -> bool {
    reminders::rows(store, typed).is_some() || crate::budget::is_asked(typed) || special_rows(store, typed).is_some() || guide::exact(typed).is_some() || asks_help(store, typed)
}

// the filter a hotkey opened the panel with is not in the line: it joins what is typed, before a time at the end
pub fn scoped(store: &Store, typed: &str) -> String {
    let scope = store.scope.as_str();
    let already = typed.split_whitespace().any(|word| word.eq_ignore_ascii_case(scope));
    if scope.is_empty() || already || is_its_own_command(store, typed) {
        return typed.to_string();
    }
    let line = timewords::parse(typed, store.now).line;
    match typed.trim().strip_prefix(line.as_str()).filter(|_| !line.is_empty()) {
        Some(time) => format!("{line} {scope}{time}"),
        None => format!("{} {scope}", typed.trim()).trim().to_string(),
    }
}

fn unscoped(store: &Store, line: &str) -> String {
    let scope = store.scope.as_str();
    let bare = line.split_whitespace().filter(|word| !word.eq_ignore_ascii_case(scope)).collect::<Vec<_>>().join(" ");
    if !scope.is_empty() && scoped(store, &bare) == line {
        bare
    } else {
        line.to_string()
    }
}

// the search the list shows for a line: inside the hotkey's filter, without a time at the end
fn listed_line(store: &Store, typed: &str) -> String {
    timed(store, &scoped(store, typed)).line
}

// stats, board and timeline show every open item unless the filter names a list
fn every_open_item(store: &Store, filter: &str) -> String {
    match search::parse(filter, &store.items).flag {
        Some(_) => filter.trim().to_string(),
        None => format!("{} +all", filter.trim()).trim().to_string(),
    }
}

// stats, next and the board keep their place: a menu or an edit opened there leads back there, with the view's filter
fn list_view_behind(back: &str) -> Option<(&'static str, &str)> {
    let ways = [(FROM_STATS, STATS_VIEW), (next::FROM, next::VIEW), (FROM_BOARD, BOARD_VIEW), (timeline::FROM, timeline::VIEW)];
    ways.into_iter().find_map(|(way, view)| back.strip_prefix(way).map(|filter| (view, filter)))
}

fn everything_behind(store: &Store, back: &str) -> String {
    match list_view_behind(back) {
        Some((next::VIEW, filter)) => next::everything(filter),
        Some((_, filter)) => every_open_item(store, filter),
        None => listed_line(store, back),
    }
}

fn clock_line(back: &str) -> &str {
    if list_view_behind(back).is_some() || back.starts_with(FROM_BLOCKS) {
        ""
    } else {
        back
    }
}

fn start_rows(store: &Store, clocked: &Typed) -> Vec<Value> {
    if resume::is_offered(store, &clocked.line) {
        return Vec::new();
    }
    std::iter::once(start_row(store, clocked)).chain(claim_rows(store, clocked)).collect()
}

fn backfills(clocked: &Typed) -> bool {
    clocked.at.is_some() && clocked.problem.is_empty()
}

// a line that ends with a time is meant for the clock, so it is not offered as a new item: the capture key still captures it
fn new_line_rows(store: &Store, draft: &Draft, clocked: &Typed) -> Vec<Value> {
    let capture = (!backfills(clocked)).then(|| capture_row(store, draft));
    capture.into_iter().chain(start_rows(store, clocked)).collect()
}

// the project whose marker is all the line holds: the list is then that project and its tasks
fn project_alone<'a>(store: &'a Store, line: &str) -> Option<&'a Item> {
    let marker = line.trim().to_lowercase();
    let is_it = |item: &&Item| item.kind == Kind::Project && item.status != Status::Dropped && project::marker(item).to_lowercase() == marker;
    store.items.iter().find(is_it)
}

fn add_task_row(project: &Item) -> Value {
    let mut row = entry_row(&entry(&format!("{ADD_TASK}{}", project.id), "plus.circle", &format!("Add a task to {}…", project.text), &format!("a new item inside {}", project::marker(project))));
    row["d_keys"] = json!(ADD_TASK_KEYS);
    row
}

fn with_a_task_to_add(store: &Store, mut rows: Vec<Value>, line: &str) -> Vec<Value> {
    if let Some(project) = project_alone(store, line) {
        let under_it = rows.iter().position(|row| row["uid"] == project.id.as_str()).map_or(0, |at| at + 1);
        rows.insert(under_it, add_task_row(project));
    }
    rows
}

fn search_ids(store: &Store, raw: &str, today: NaiveDate) -> Ids {
    let within = scoped(store, raw);
    let (typed, typed_within) = (raw, within.as_str());
    let clocked = timed(store, typed_within);
    let search = search::parse(&clocked.line, &store.items);
    if let Some((rows, told)) = command_rows(store, typed) {
        let mut ids = list_ids(rows, "");
        ids.insert("status".into(), status(&told, QUIET));
        return ids;
    }
    let found = search::found(&store.items, &search, today);
    let unscoped_line = timed(store, typed).line;
    let unscoped = search::parse(&unscoped_line, &store.items);
    let at_home = unscoped.flag.is_none() && unscoped.query.is_empty();
    let mut rows: Vec<Value> = guide::exact(typed).into_iter().map(view_row).collect();
    rows.extend(guide::with_filter(typed).map(|(view, filter)| filtered_view_row(view, filter)));
    rows.extend(help_rows(store, typed));
    rows.extend(budgets::hint_rows(typed));
    let puts = completions(store, typed, today);
    let lists_projects = puts.iter().any(|row| row["uid"].as_str().is_some_and(|uid| uid.starts_with("put:^")));
    rows.extend(puts);
    if at_home {
        rows.extend(gap_row(store));
        rows.extend(running_row(store));
        rows.extend(reminders::soon_rows(store));
        rows.extend(previous_rows(store, today));
    }
    let shown: Vec<&str> = rows.iter().filter_map(|row| row["uid"].as_str()).collect();
    let listed_once = |row: &&Row| !shown.contains(&row.item.id.as_str()) && !(lists_projects && row.item.kind == Kind::Project);
    let fresh: Vec<Value> = found.iter().filter(listed_once).map(|row| item_row(store, row, today)).collect();
    rows.extend(with_a_task_to_add(store, fresh, &unscoped_line));
    if search::lists_the_picks(&search) {
        rows.extend(next::waiting_row(store, today));
    }
    let resumed: Vec<Value> = resume::rows(store, &search, &clocked).into_iter().filter(|row| !rows.iter().any(|shown| shown["uid"] == row["uid"])).collect();
    rows.extend(resumed);
    rows.extend(guide::rough(typed).into_iter().map(view_row));
    rows.extend(reminders::put_rows(typed));
    rows.extend(command_puts(typed));
    let has_words = !unscoped.query.words.is_empty();
    let free_text = search::draft(&search::parse(typed_within, &store.items), today).filter(|_| guide::exact(typed).is_none() && has_words);
    rows.extend(free_text.iter().flat_map(|draft| new_line_rows(store, draft, &clocked)));
    rows.extend(demo_put(store).filter(|_| at_home));
    let mut ids = list_ids(rows, empty_note(&search));
    ids.insert("status".into(), status(&found_status(store, found.len(), &search), QUIET));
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

fn everyone(_: &Target) -> bool {
    true
}

fn overview_ids(store: &Store, today: NaiveDate) -> Ids {
    let items = &store.items;
    let stats = stats(items, today);
    let line = |text: String| json!({ "text": text });
    let mut ids = Ids::new();
    ids.insert("o_today".into(), line(format!("{} on today's list  ·  {} done today", stats.picked, stats.done_today)));
    ids.insert("o_due".into(), line(format!("{} overdue  ·  {} due within 3 days", stats.overdue, stats.due_soon)));
    ids.insert("o_open".into(), line(format!("{} open  ·  {} projects  ·  {} ideas", stats.open, stats.projects, stats.ideas)));
    ids.insert("o_week".into(), line(format!("{} done in the last 7 days", stats.done_week)));
    ids.insert("o_clock".into(), line(clock::status(&store.journal, items, store.today_window(), store.now)));
    let everything: Vec<&Item> = items.iter().collect();
    let time = clock::by_area(&store.journal, items, store.today_window(), store.now, &everyone);
    let sections = [charts::area_rows(&everything, today), charts::time_rows("time", "TIME TODAY", &time)].concat();
    ids.insert("areastats".into(), json!({ "data": { "src": sections } }));
    ids
}

fn action(view: &str, back: &str, ids: Ids) -> Value {
    json!({ "variables": { "view": view, "back": back }, "update": { "ids": ids } })
}

fn search_view(store: &Store, typed: &str, today: NaiveDate, message: Option<&str>) -> Value {
    let mut ids = search_ids(store, typed, today);
    ids.insert("query".into(), json!({ "text": typed, "placeholder": SEARCH_HINT }));
    ids.extend(overview_ids(store, today));
    ids.insert("notice".into(), status(message.unwrap_or_default(), "labelColor"));
    action(SEARCH_VIEW, "", ids)
}

fn clock_entry(store: &Store, item: &Item, back: &str) -> Option<Entry> {
    let target = target_of(item);
    if let Some(note) = clock_note(store, &target) {
        return Some(entry("stop", "stop.circle", "Stop the clock", &note));
    }
    let typed = timed(store, clock_line(back));
    let note = if typed.problem.is_empty() { clock::effect(&store.journal, &target, typed.at, store.now, &store.items) } else { typed.problem.clone() };
    let key = if typed.problem.is_empty() { "start" } else { NOTHING };
    item.is_open().then(|| entry(key, "play.circle", "Start the clock", &note))
}

fn claim_entries(store: &Store, item: &Item, back: &str) -> Vec<Entry> {
    let Some(since) = gap(store).filter(|_| item.is_open() && timed(store, clock_line(back)).at.is_none()) else {
        return Vec::new();
    };
    let title = |from: chrono::NaiveDateTime| format!("Start the clock since {}", clock::clock_time(from));
    let awake = woke(store).map(|from| entry("claim-awake", "play.circle", &title(from), &awake_note(store, from)));
    awake.into_iter().chain([entry("claim", "play.circle", &title(since), &gap_note(store, since))]).collect()
}

// first in an open project's menu, but after Stop while its clock runs; a finished project keeps Reopen first
fn place_of_adding(project: &Item, entries: &[Entry]) -> usize {
    let stops = entries.first().is_some_and(|entry| entry.key == "stop");
    match (project.is_open(), stops) {
        (true, true) => 1,
        (true, false) => 0,
        (false, _) => entries.len(),
    }
}

fn item_entries(store: &Store, item: &Item, back: &str, today: NaiveDate) -> Vec<Entry> {
    let own = |key, glyph, title| entry(key, glyph, title, &item.text);
    let picked = item.is_picked_for(today);
    let mut entries: Vec<Entry> = clock_entry(store, item, back).into_iter().chain(claim_entries(store, item, back)).collect();
    if item.is_open() {
        entries.push(own("today", "sun.max", if picked { "Take off today's list" } else { "Put on today's list" }));
    }
    if item.status != Status::Dropped {
        entries.push(own("done", "checkmark.circle", if item.is_open() { "Mark done" } else { "Reopen" }));
        entries.push(own("drop", "xmark.circle", "Drop"));
    } else {
        entries.push(own("restore", "arrow.uturn.backward.circle", "Restore"));
    }
    if item.kind == Kind::Project {
        let note = project::progress(&store.items, item).unwrap_or_else(|| format!("none yet: add {} to a task", project::marker(item)));
        entries.push(entry("tasks", "list.bullet", "Its tasks…", &note));
        entries.extend(views_of_its_tasks(item));
    }
    if item.kind == Kind::Project && item.status != Status::Dropped {
        let add = entry("add", "plus.circle", "Add a task…", &format!("a new item inside {}  ·  clock the task, not the whole project", project::marker(item)));
        entries.insert(place_of_adding(item, &entries), add);
    }
    entries.push(own("edit", "pencil", "Edit…"));
    entries.push(own("copy", "doc.on.doc", "Copy its text"));
    if !back.starts_with(FROM_BLOCKS) {
        entries.push(entry("every", "square.stack", "Everything listed…", &keys::spell("the same for all items of the search  ·  {all}")));
    }
    entries
}

fn views_of_its_tasks(project: &Item) -> impl Iterator<Item = Entry> {
    let marker = project::marker(project);
    let views = guide::VIEWS.iter().filter(|view| view.name != HELP_VIEW);
    views.map(move |view| entry(&format!("{OPEN_VIEW}{} {marker}", view.name), view.glyph, &format!("{} of its tasks", view.title), &format!("the project and its tasks  ·  {marker}")))
}

fn counted(number: usize) -> String {
    if number == 1 {
        "1 item".to_string()
    } else {
        format!("{number} items")
    }
}

fn batch_entries(found: &[Row], described: &str, today: NaiveDate) -> Vec<Entry> {
    let tally = |test: fn(&Item, NaiveDate) -> bool| found.iter().filter(|row| test(row.item, today)).count();
    let batch = [
        ("all-today", "sun.max", "Put on today's list", tally(|item, today| item.is_open() && !item.is_picked_for(today))),
        ("all-untoday", "sun.min", "Take off today's list", tally(|item, today| item.is_open() && item.is_picked_for(today))),
        ("all-done", "checkmark.circle", "Mark done", tally(|item, _| item.is_open())),
        ("all-reopen", "arrow.uturn.backward.circle", "Reopen", tally(|item, _| item.status == Status::Done)),
        ("all-drop", "xmark.circle", "Drop", tally(|item, _| item.is_open())),
        ("all-restore", "arrow.uturn.backward.circle", "Restore", tally(|item, _| item.status == Status::Dropped)),
    ];
    let note = |number: usize| format!("{number} of the {} found  ·  {described}", found.len());
    let fitting = batch.into_iter().filter(|(.., number)| *number > 0);
    fitting.map(|(key, glyph, title, number)| entry(key, glyph, &format!("{title}: {}", counted(number)), &note(number))).collect()
}

fn whole_list_entries(found: &[Row], described: &str) -> Vec<Entry> {
    let note = format!("{}  ·  {described}", counted(found.len()));
    let grouped = format!("{}, grouped by area  ·  {described}", counted(found.len()));
    let mut entries = vec![
        entry("edit-all", "pencil", "Edit all…", &format!("add or remove areas, set kind or due date  ·  {note}")),
        entry("copy-all", "doc.on.doc", "Copy their text", &format!("one line each  ·  {note}")),
        entry("pdf", "doc.richtext", "PDF overview for the tablet", &grouped),
        entry("md", "doc.plaintext", "Markdown export", &grouped),
        entry("org", "doc.text", "Org export", &grouped),
    ];
    let views = guide::VIEWS.iter().filter(|view| view.name != HELP_VIEW);
    entries.extend(views.map(|view| entry(&format!("{OPEN_VIEW}{}", view.name), view.glyph, &format!("{} of these", view.title), &note)));
    entries
}

fn found_entries(found: &[Row], described: &str, today: NaiveDate) -> Vec<Entry> {
    let mut entries = batch_entries(found, described, today);
    if !found.is_empty() {
        entries.extend(whole_list_entries(found, described));
    }
    entries
}

fn narrowed(entries: Vec<Entry>, typed: &str) -> Vec<Entry> {
    let words: Vec<String> = typed.split_whitespace().map(str::to_lowercase).collect();
    entries.into_iter().filter(|entry| words.iter().all(|word| entry.title.to_lowercase().contains(word))).collect()
}

fn menu_ids(entries: Vec<Entry>, typed: &str, heading: &str) -> Ids {
    let rows = narrowed(entries, typed).iter().map(entry_row).collect();
    let mut ids = list_ids(rows, "No such action. ⌃[ goes back to the list");
    ids.insert("status".into(), status(heading, QUIET));
    ids
}

fn item_of<'a>(store: &'a Store, id: &str) -> Result<&'a Item, String> {
    store.items.iter().find(|item| item.id == id).ok_or_else(|| GONE.to_string())
}

fn entries_of(store: &Store, view: &str, back: &str, today: NaiveDate) -> Result<(Vec<Entry>, String), String> {
    if reminders::is_menu(view) {
        return reminders::entries_of(store, view, back);
    }
    if resume::is_menu(view) {
        return resume::entries_of(store, view, back);
    }
    if budgets::is_menu(view) {
        return budgets::entries_of(store, view);
    }
    if let Some(id) = view.strip_prefix(ONE_VIEW) {
        let item = item_of(store, id)?;
        return Ok((item_entries(store, item, back, today), format!("Actions for: {}", item.text)));
    }
    let search = search::parse(back, &store.items);
    let found = search::found(&store.items, &search, today);
    let heading = format!("Actions for all {} listed  ·  {}", found.len(), search::describe(&search));
    Ok((found_entries(&found, &search::describe(&search), today), heading))
}

fn spans_of(store: &Store, targets: &[Target]) -> Vec<(String, Duration)> {
    let on = |window: Option<Window>| targets.iter().fold(Duration::zero(), |total, target| total + clock::spent_on(&store.journal, target, window, store.now));
    vec![("today".to_string(), on(Some(store.today_window()))), ("this week".to_string(), on(Some(store.week_window()))), ("in all".to_string(), on(None))]
}

fn days_of(store: &Store, targets: &[Target]) -> Vec<(String, Duration)> {
    let day = |back: i64| days::today(store.now - Duration::days(back), store.starts);
    let on = |window: Window| targets.iter().fold(Duration::zero(), |total, target| total + clock::spent_on(&store.journal, target, Some(window), store.now));
    (0..DAYS_SHOWN).rev().map(|back| (day(back).day.format("%a %-d").to_string(), on(day(back)))).collect()
}

fn item_sections(store: &Store, item: &Item) -> Vec<Value> {
    let tasks = project::tasks(&store.items, item);
    let targets: Vec<Target> = std::iter::once(item).chain(tasks.iter().copied()).map(target_of).collect();
    let spans = spans_of(store, &targets);
    if spans.iter().all(|(_, span)| span.is_zero()) {
        return charts::span_rows("its", "NO TIME LOGGED ON IT YET", &[("in all".to_string(), Duration::zero())]);
    }
    let per_task: Vec<(String, Duration)> = tasks.iter().map(|task| (task.text.clone(), clock::spent_on(&store.journal, &target_of(task), None, store.now))).collect();
    let its_tasks = if tasks.is_empty() { Vec::new() } else { charts::span_rows("tasks", "TIME ON ITS TASKS", &per_task) };
    [charts::span_rows("its", "TIME ON IT", &spans), charts::span_rows("days", "LAST 7 DAYS", &days_of(store, &targets)), its_tasks].concat()
}

fn menu_view(store: &Store, view: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let (entries, heading) = entries_of(store, view, back, today)?;
    let mut ids = menu_ids(entries, "", &heading);
    if let Some(item) = view.strip_prefix(ONE_VIEW).and_then(|id| item_of(store, id).ok()) {
        ids.insert("areastats".into(), json!({ "data": { "src": item_sections(store, item) } }));
    }
    ids.insert("query".into(), json!({ "text": "", "placeholder": MENU_HINT }));
    ids.insert("notice".into(), status("", "labelColor"));
    Ok(action(view, back, ids))
}

fn listed(store: &Store, filter: &str, today: NaiveDate) -> (Search, Vec<Value>) {
    let search = search::widened(search::parse(filter, &store.items));
    let rows = search::found(&store.items, &search, today).iter().map(|row| item_row(store, row, today)).collect();
    (search, rows)
}

fn concerned<'a>(store: &'a Store, search: &Search) -> Vec<&'a Item> {
    store.items.iter().filter(|item| item.status != Status::Dropped && search.query.matches(item, store.today())).collect()
}

fn wants(store: &Store, search: &Search, target: &Target) -> bool {
    match target {
        Target::Item(id) => store.items.iter().any(|item| item.id == *id && search.query.matches(item, store.today())),
        Target::Line(line) => line_matches(search, line),
        Target::Stop => false,
    }
}

fn week_time(store: &Store, search: &Search) -> Vec<(String, String)> {
    let wanted = |target: &Target| wants(store, search, target);
    let totals = clock::by_area(&store.journal, &store.items, store.week_window(), store.now, &wanted);
    totals.into_iter().filter(|(_, span)| *span > Duration::zero()).map(|(area, span)| (area, clock::hm(span))).collect()
}

fn windowed(store: &Store, filter: &str) -> (Window, String, String) {
    let mut words = filter.split_whitespace();
    let first = words.next().unwrap_or_default();
    match days::asked(first, store.now, store.starts) {
        Some((window, label)) => (window, label, words.collect::<Vec<_>>().join(" ")),
        None => (store.today_window(), "today".to_string(), filter.trim().to_string()),
    }
}

fn block_span(block: &Block, now: chrono::NaiveDateTime) -> String {
    let end = block.end.map_or("now".to_string(), clock::clock_time);
    format!("{}–{end}  ·  {}", clock::clock_time(block.start), clock::hm(block.length(now)))
}

fn block_row(store: &Store, block: &Block) -> Value {
    let what = clock::name(&block.target, &store.items);
    let areas = clock::areas_of(&block.target, &store.items).iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ");
    let day = block.start.format("%a %-d %b").to_string();
    let glyph = if block.end.is_none() { "play.circle.fill" } else { "clock" };
    let mut row = entry_row(&entry(&format!("{BLOCK_VIEW}{}", journal::format_moment(block.at)), glyph, &format!("{}  ·  {what}", block_span(block, store.now)), &joined([Some(day), Some(areas)])));
    row["d_title"] = json!(what);
    row["d_keys"] = json!(BLOCK_KEYS);
    row
}

fn by_task(store: &Store, blocks: &[Block]) -> Vec<(String, Duration)> {
    let mut totals: Vec<(String, Duration)> = Vec::new();
    for block in blocks {
        let what = clock::name(&block.target, &store.items);
        match totals.iter_mut().find(|(known, _)| *known == what) {
            Some((_, total)) => *total += block.length(store.now),
            None => totals.push((what, block.length(store.now))),
        }
    }
    totals.sort_by_key(|(_, total)| std::cmp::Reverse(*total));
    totals.truncate(TASKS_SHOWN);
    totals
}

fn by_day(store: &Store, window: Window, wanted: &dyn Fn(&Target) -> bool) -> Vec<(String, Duration)> {
    let total = |day: &Window| {
        let blocks: Vec<Block> = store.journal.blocks_within(day.since, day.until, store.now).into_iter().filter(|block| wanted(&block.target)).collect();
        journal::spent(&blocks, store.now)
    };
    window.each_day().iter().map(|day| (day.day.format("%a %-d").to_string(), total(day))).collect()
}

fn time_sections(store: &Store, window: Window, blocks: &[Block], wanted: &dyn Fn(&Target) -> bool) -> Vec<Value> {
    let areas = clock::by_area(&store.journal, &store.items, window, store.now, wanted);
    let days = if window.days() > 1 { charts::span_rows("day", "BY DAY", &by_day(store, window, wanted)) } else { Vec::new() };
    [charts::time_rows("time", "TIME BY AREA", &areas), charts::span_rows("task", "TIME BY TASK", &by_task(store, blocks)), days].concat()
}

fn time_ids(store: &Store, filter: &str) -> Ids {
    let (window, label, rest) = windowed(store, filter);
    let search = search::parse(&rest, &store.items);
    let wanted = |target: &Target| search.query.is_empty() || wants(store, &search, target);
    let blocks: Vec<Block> = store.journal.blocks_within(window.since, window.until, store.now).into_iter().filter(|block| wanted(&block.target)).collect();
    let rows = blocks.iter().rev().map(|block| block_row(store, block)).collect();
    let mut ids = list_ids(rows, "Nothing was logged then");
    ids.insert("areastats".into(), json!({ "data": { "src": time_sections(store, window, &blocks, &wanted) } }));
    let total = clock::hm(journal::spent(&blocks, store.now));
    ids.insert("status".into(), status(&format!("{} blocks  ·  {total}  ·  {label}", blocks.len()), QUIET));
    ids
}

fn drawing(store: &Store) -> glance::Drawing<'_> {
    let theme = glance::theme(&std::env::var("alfred_theme_background").unwrap_or_default());
    glance::Drawing { items: &store.items, now: store.now, today: store.today(), ranked: glance::ranked(&store.journal, store.now, &store.items), backfilled: glance::backfilled(&store.journal), theme, meters: Vec::new(), work: store.work.clone() }
}

fn glance_page(store: &Store, filter: &str) -> (String, String) {
    let (window, label, rest) = windowed(store, filter);
    let search = search::parse(&rest, &store.items);
    let wanted = |target: &Target| search.query.is_empty() || wants(store, &search, target);
    let blocks: Vec<Block> = store.journal.blocks_within(window.since, window.until, store.now).into_iter().filter(|block| wanted(&block.target)).collect();
    let keys = keys::spell("↩ edit its blocks  ·  {all} retag them  ·  ⌥↑ ⌥↓ earlier, later");
    let told = format!("Glance  ·  {label}  ·  {}  ·  {keys}", clock::hm(journal::spent(&blocks, store.now)));
    let drawing = glance::Drawing { meters: budgets::meters(store, window), ..drawing(store) };
    (glance::drawn(window, &label, &blocks, &drawing), told)
}

fn glance_ids(store: &Store, filter: &str) -> Ids {
    let (page, told) = glance_page(store, filter);
    let mut ids = canvas_ids(page);
    ids.insert("status".into(), status(&told, QUIET));
    ids
}

type Stepping = fn(&str, i64, chrono::NaiveDateTime, Duration) -> String;

fn stepped_line(store: &Store, typed: &str, by: i64, stepping: Stepping) -> String {
    let first = typed.split_whitespace().next().filter(|word| days::period(word, store.today()).is_some());
    let rest = first.map_or(typed.trim(), |word| typed.trim_start()[word.len()..].trim());
    format!("{} {rest}", stepping(first.unwrap_or_default(), by, store.now, store.starts)).trim().to_string()
}

fn takes_a_window(view: &str) -> bool {
    view == TIME_VIEW || view == GLANCE_VIEW
}

pub fn step(store: &Store, spot: &Spot, by: i64, today: NaiveDate) -> Result<Value, String> {
    let stepping: Stepping = match spot.view {
        timeline::VIEW => days::stepped_ahead,
        view if takes_a_window(view) => days::stepped,
        _ => return Ok(nothing_to_do()),
    };
    let line = stepped_line(store, &spot.typed.replace('\n', ""), by, stepping);
    let mut ids = view_ids(store, spot.view, &line, today)?;
    ids.insert("query".into(), json!({ "text": line }));
    Ok(json!({ "variables": { "line": line }, "update": { "ids": ids } }))
}

fn blocks_shown(store: &Store, filter: &str) -> Vec<Block> {
    let (window, _, rest) = windowed(store, filter);
    let search = search::parse(&rest, &store.items);
    let wanted = |target: &Target| search.query.is_empty() || wants(store, &search, target);
    store.journal.blocks_within(window.since, window.until, store.now).into_iter().filter(|block| wanted(&block.target)).collect()
}

fn time_back(spot: &Spot, typed: &str) -> String {
    if spot.view == GLANCE_VIEW || spot.back == FROM_GLANCE {
        format!("{FROM_GLANCE} {typed}")
    } else {
        typed.to_string()
    }
}

fn time_filter(back: &str) -> &str {
    back.strip_prefix(FROM_GLANCE).map_or(back, str::trim_start)
}

fn back_in_time(store: &Store, back: &str, today: NaiveDate) -> Result<Value, String> {
    let mut opened = open_view(store, TIME_VIEW, time_filter(back), today)?;
    if back.starts_with(FROM_GLANCE) {
        opened["variables"]["back"] = json!(FROM_GLANCE);
    }
    Ok(opened)
}

fn retagging(store: &Store, back: &str, text: &str) -> Result<retag::Plan, String> {
    let change = retag::parse(text, &store.aliases)?;
    retag::plan(&store.journal, &blocks_shown(store, time_filter(back)), &change)
}

fn retag_ids(store: &Store, back: &str, text: &str) -> Ids {
    let listed = blocks_shown(store, time_filter(back)).len();
    let row = match retagging(store, back, text) {
        Ok(plan) => save_row(&plan.said, &plan.note),
        Err(problem) if text.trim().is_empty() => unsaveable(&format!("Retag the {listed} blocks listed"), &problem),
        Err(problem) => unsaveable("That cannot be done", &problem),
    };
    let mut ids = list_ids(vec![row], "");
    ids.insert("status".into(), status(&format!("Retagging {listed} blocks  ·  {}", windowed(store, time_filter(back)).1), QUIET));
    ids
}

fn retag_view(store: &Store, back: &str) -> Value {
    let mut ids = retag_ids(store, back, "");
    ids.insert("query".into(), json!({ "text": "", "placeholder": RETAG_HINT }));
    ids.insert("notice".into(), status("", "labelColor"));
    action(RETAG_VIEW, back, ids)
}

fn retagged(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let plan = retagging(store, spot.back, &spot.typed.replace('\n', ""))?;
    undo::apply(&mut store.journal, &plan.said, plan.transitions)?;
    let mut action = back_in_time(store, spot.back, today)?;
    action["update"]["ids"]["notice"] = status(&plan.said, "labelColor");
    Ok(action)
}

fn block_at(view: &str) -> Result<chrono::NaiveDateTime, String> {
    journal::parse_moment(&view[BLOCK_VIEW.len()..]).ok_or_else(|| "That block is not in the journal any more".to_string())
}

fn edited_block(store: &Store, view: &str) -> Option<Block> {
    let at = block_at(view).ok()?;
    store.journal.blocks().into_iter().find(|block| block.at == at)
}

fn starter_row(line: &str, note: &str) -> Value {
    entry_row(&entry(&format!("{}{line}", budgets::PUT_LINE), "pencil", line, &format!("{note}  ·  ↩ puts this in the line to change")))
}

fn hint_rows(store: &Store, view: &str) -> Vec<Value> {
    let Some(block) = edited_block(store, view) else {
        return vec![unsaveable("That block is not in the journal any more", "⌃[ goes back to the list of blocks")];
    };
    let (start, end) = (clock::clock_time(block.start), clock::clock_time(block.end.unwrap_or(store.now)));
    let ends = if block.end.is_some() { format!("it ends at {end} now: earlier leaves the time untracked, later takes from what follows") } else { "it is still running: an end stops it there".to_string() };
    let changes = [
        starter_row(&format!("start {start}"), &format!("it starts at {start} now: earlier takes from what was before, later leaves the time untracked")),
        starter_row(&format!("end {end}"), &ends),
        starter_row("delete", "this block becomes untracked time"),
    ];
    changes.into_iter().chain(resume_block_row(store, &block)).chain([naming_row(store, &block)]).collect()
}

fn item_behind<'a>(store: &'a Store, block: &Block) -> Option<&'a Item> {
    match &block.target {
        Target::Item(id) => store.items.iter().find(|item| item.id == *id),
        _ => None,
    }
}

fn resumable(store: &Store, block: &Block) -> bool {
    let startable = match &block.target {
        Target::Item(_) => item_behind(store, block).is_some_and(Item::is_open),
        Target::Line(_) => true,
        Target::Stop => false,
    };
    startable && block.end.is_some()
}

fn resume_block_row(store: &Store, block: &Block) -> Option<Value> {
    let note = clock::effect(&store.journal, &block.target, None, store.now, &store.items);
    let mut row = acting_row(BLOCK_RESUME, "play.circle", &format!("Start the clock on it again: {}", clock::name(&block.target, &store.items)), &note);
    row["d_keys"] = json!(RESUME_KEYS);
    resumable(store, block).then_some(row)
}

// a free line is renamed right here; an item's block leads to the item, whose menu renames, finishes and picks it
fn naming_row(store: &Store, block: &Block) -> Value {
    match item_behind(store, block) {
        Some(item) => entry_row(&entry(BLOCK_ITEM, "arrow.turn.down.right", "Its item…", &format!("the menu of: {}  ·  rename it with Edit…  ·  then back to the blocks", item.text))),
        None => entry_row(&entry(&format!("{NOTHING}:rename"), "pencil", "any other text", "renames a free line")),
    }
}

fn resumed_block(store: &mut Store, view: &str, today: NaiveDate) -> Result<Value, String> {
    let block = edited_block(store, view).filter(|block| resumable(store, block)).ok_or("That block cannot be resumed")?;
    let started = match &block.target {
        Target::Item(id) => start_item(store, id, None, today)?,
        target => clock::start(&mut store.journal, target.clone(), None, store.now, &store.items)?,
    };
    Ok(closing(&started))
}

fn item_of_block(store: &Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let block = edited_block(store, spot.view).ok_or("That block is not in the journal any more")?;
    let item = item_behind(store, &block).ok_or(GONE)?;
    menu_view(store, &format!("{ONE_VIEW}{}", item.id), &format!("{FROM_BLOCKS}{}", spot.back), today)
}

fn block_title(store: &Store, view: &str) -> String {
    match edited_block(store, view) {
        Some(block) => format!("Editing  ·  {}  ·  {}–{}  ·  {}", clock::name(&block.target, &store.items), clock::clock_time(block.start), block.end.map_or("now".to_string(), clock::clock_time), clock::hm(block.length(store.now))),
        None => "Editing one block".to_string(),
    }
}

fn planned(store: &Store, view: &str, text: &str) -> Result<Option<amend::Plan>, String> {
    let at = block_at(view)?;
    match amend::parse(text, at) {
        Some(change) => amend::plan(&store.journal, at, &change, store.now, &store.items).map(Some),
        None => Ok(None),
    }
}

fn block_ids(store: &Store, view: &str, text: &str) -> Ids {
    let rows = match planned(store, view, text) {
        Ok(Some(plan)) => vec![save_row(&plan.said, "↩ does it  ·  undo takes it back")],
        Ok(None) => hint_rows(store, view),
        Err(problem) => vec![unsaveable("That cannot be done", &problem)],
    };
    let mut ids = list_ids(rows, "");
    ids.insert("status".into(), status(&block_title(store, view), QUIET));
    ids
}

fn block_view(store: &Store, view: &str, back: &str) -> Value {
    let mut ids = block_ids(store, view, "");
    ids.insert("query".into(), json!({ "text": "", "placeholder": BLOCK_HINT }));
    ids.insert("notice".into(), status("", "labelColor"));
    action(view, back, ids)
}

fn stats_ids(store: &Store, filter: &str, today: NaiveDate) -> Ids {
    let (search, mut rows) = listed(store, filter, today);
    for row in &mut rows {
        row["d_keys"] = json!(STATS_KEYS);
    }
    let summary = format!("{} listed  ·  Stats · {}", rows.len(), search::describe(&search));
    let mut ids = list_ids(rows, "Nothing matches");
    let wanted = |target: &Target| wants(store, &search, target);
    let today_time = clock::by_area(&store.journal, &store.items, store.today_window(), store.now, &wanted);
    let week_time = clock::by_area(&store.journal, &store.items, store.week_window(), store.now, &wanted);
    let sections = [charts::time_rows("time", "TIME TODAY", &today_time), charts::time_rows("week", "TIME THIS WEEK", &week_time), charts::stats_rows(&concerned(store, &search), today)].concat();
    ids.insert("areastats".into(), json!({ "data": { "src": sections } }));
    ids.insert("status".into(), status(&summary, QUIET));
    ids
}

const STRIP_COLOURS: split::Colours = split::Colours { work: "#2a78d6", other: "var(--soft)" };

fn split_within(store: &Store, window: Window) -> split::Split {
    split::of(&store.journal.blocks_within(window.since, window.until, store.now), store.now, &store.items, &store.work)
}

fn work_strip(store: &Store) -> String {
    split::strip(&[("Today", split_within(store, store.today_window())), ("This week", split_within(store, store.week_window()))], STRIP_COLOURS)
}

fn board_ids(store: &Store, filter: &str, today: NaiveDate, scroll: u32) -> Ids {
    let search = search::widened(search::parse(filter, &store.items));
    let found = search::found(&store.items, &search, today);
    let title = format!("Board · {}", search::describe(&search));
    let mut ids = canvas_ids(html::board(&render::overview(&found, &search.query, title.clone()), &work_strip(store), today, scroll));
    ids.insert("status".into(), status(&format!("{} items  ·  {title}", found.len()), QUIET));
    ids
}

fn dropped(store: &mut Store, drop: &board::Drop, today: NaiveDate) -> Result<String, String> {
    let before = store.items.clone();
    let told = board::apply(&mut store.items, drop, today).and_then(|message| store.save().map(|_| message));
    if told.is_err() {
        store.items = before;
    }
    told
}


fn board_after(store: &Store, filter: &str, scroll: u32, told: Result<String, String>, today: NaiveDate) -> Value {
    let mut ids = board_ids(store, filter, today, scroll);
    let notice = match &told {
        Ok(message) => status(message, "labelColor"),
        Err(problem) => status(problem, "systemRedColor"),
    };
    ids.insert("notice".into(), notice);
    json!({ "update": { "ids": ids } })
}

// the page has left the board to report the double click, and ⎋ only closes the sheet: the board is drawn again behind it
fn edit_from_board(store: &Store, id: &str, asked: &board::Asked, filter: &str, today: NaiveDate) -> Result<Value, String> {
    let sheet = draft::opened(store, id, &format!("{FROM_BOARD}{filter}"), today)?;
    Ok(draft::over(board_after(store, filter, asked.scroll, Ok(String::new()), today), sheet))
}

fn granted(store: &mut Store, asked: &board::Asked, filter: &str, today: NaiveDate) -> Value {
    let told = match &asked.wish {
        board::Wish::Drop(drop) => dropped(store, drop, today),
        board::Wish::Edit(id) => match edit_from_board(store, id, asked, filter, today) {
            Ok(editing) => return editing,
            Err(problem) => Err(problem),
        },
    };
    board_after(store, filter, asked.scroll, told, today)
}

// the canvas reports every page it goes to: only what the board's own page asks is acted on, and each time once
pub fn moved(store: &mut Store, url: &str, spot: &Spot, last: &str, today: NaiveDate) -> Result<Value, String> {
    if spot.view == timeline::VIEW {
        return Ok(moved_on_the_timeline(store, url, spot, last, today));
    }
    let Some(asked) = board::asked(url).filter(|asked| spot.view == BOARD_VIEW && asked.stamp != last) else {
        return Ok(nothing_to_do());
    };
    let mut answer = granted(store, &asked, &spot.typed.replace('\n', ""), today);
    answer["variables"]["dropped"] = json!(asked.stamp);
    Ok(answer)
}

// a window word leads the timeline's filter, as it does the glance's: without one the page keeps looking where it was
fn timeline_window(store: &Store, filter: &str) -> (Option<Window>, String) {
    let first = filter.split_whitespace().next().unwrap_or_default();
    match days::asked(first, store.now, store.starts) {
        Some((window, _)) => (Some(window), filter.trim_start()[first.len()..].trim().to_string()),
        None => (None, filter.trim().to_string()),
    }
}

fn timeline_ids(store: &Store, filter: &str, look: &str) -> Ids {
    let (window, rest) = timeline_window(store, filter);
    let search = search::parse(&rest, &store.items);
    let title = if filter.trim().is_empty() { "Timeline".to_string() } else { format!("Timeline · {}", filter.trim()) };
    let wanted = |target: &Target| search.query.is_empty() || wants(store, &search, target);
    let shown = timeline::Shown { items: concerned(store, &search), wanted: &wanted, window, look, ranked: glance::ranked(&store.journal, store.now, &store.items) };
    let mut ids = canvas_ids(html::timeline(&timeline::data(store, &shown), &title, &work_strip(store)));
    ids.insert("status".into(), status(&format!("{title}  ·  {} items  ·  ⌥↑ ⌥↓ earlier, later", shown.items.len()), QUIET));
    ids
}

fn timeline_after(store: &Store, filter: &str, look: &str, told: Result<String, String>) -> Value {
    let mut ids = timeline_ids(store, filter, look);
    let notice = match &told {
        Ok(message) => status(message, "labelColor"),
        Err(problem) => status(problem, "systemRedColor"),
    };
    ids.insert("notice".into(), notice);
    json!({ "update": { "ids": ids } })
}

fn changed_on_the_timeline(store: &mut Store, change: impl FnOnce(&mut [Item]) -> Result<String, String>) -> Result<String, String> {
    let before = store.items.clone();
    let told = change(&mut store.items).and_then(|message| store.save().map(|_| message));
    if told.is_err() {
        store.items = before;
    }
    told
}

fn granted_on_the_timeline(store: &mut Store, asked: &timeline::Asked, filter: &str, today: NaiveDate) -> Value {
    let told = match &asked.wish {
        timeline::Wish::Move(days) => changed_on_the_timeline(store, |items| timeline::apply(items, days)),
        timeline::Wish::Retag(retag) => changed_on_the_timeline(store, |items| timeline::retag(items, retag)),
        timeline::Wish::Edit(id) => match draft::opened(store, id, &format!("{}{filter}", timeline::FROM), today) {
            Ok(sheet) => return draft::over(timeline_after(store, filter, &asked.look, Ok(String::new())), sheet),
            Err(problem) => Err(problem),
        },
    };
    timeline_after(store, filter, &asked.look, told)
}

fn moved_on_the_timeline(store: &mut Store, url: &str, spot: &Spot, last: &str, today: NaiveDate) -> Value {
    let Some(asked) = timeline::asked(url).filter(|asked| asked.stamp != last) else {
        return nothing_to_do();
    };
    let mut answer = granted_on_the_timeline(store, &asked, &spot.typed.replace('\n', ""), today);
    answer["variables"]["dropped"] = json!(asked.stamp);
    answer
}

fn last_token(typed: &str) -> &str {
    if typed.ends_with(char::is_whitespace) {
        return "";
    }
    typed.split_whitespace().last().unwrap_or_default()
}

fn put_row(token: &str, glyph: &'static str, note: &str) -> Value {
    let mut row = entry_row(&entry(&format!("{PUT}{token}"), glyph, token, note));
    row["d_keys"] = json!(PUT_KEYS);
    row
}

fn only_itself(tokens: &[String], typed: &str) -> bool {
    tokens.len() == 1 && tokens[0] == typed.to_lowercase()
}

fn offered(tokens: Vec<(String, String)>, typed: &str, glyph: &'static str) -> Vec<Value> {
    let names: Vec<String> = tokens.iter().map(|(token, _)| token.clone()).collect();
    if only_itself(&names, typed) {
        return Vec::new();
    }
    tokens.iter().map(|(token, note)| put_row(token, glyph, note)).collect()
}

fn known_areas(store: &Store) -> std::collections::BTreeSet<String> {
    let on_items = store.items.iter().flat_map(|item| item.areas.iter().cloned());
    let on_the_clock = store.journal.blocks().into_iter().flat_map(|block| clock::areas_of(&block.target, &[]));
    on_items.chain(on_the_clock).collect()
}

fn area_puts(store: &Store, token: &str, today: NaiveDate) -> Vec<Value> {
    let prefix = token[1..].to_lowercase();
    let mut counts: std::collections::BTreeMap<&str, (usize, usize)> = std::collections::BTreeMap::new();
    for item in store.items.iter().filter(|item| item.is_open()) {
        for area in item.areas.iter().filter(|area| area.starts_with(&prefix)) {
            let entry = counts.entry(area).or_default();
            *entry = (entry.0 + 1, entry.1 + usize::from(item.is_picked_for(today)));
        }
    }
    let note = |open: usize, picked: usize| if picked > 0 { format!("{open} open  ·  {picked} today") } else { format!("{open} open") };
    let in_use = counts.iter().map(|(area, (open, picked))| (format!("#{area}"), note(*open, *picked)));
    let known = known_areas(store);
    let quiet = known.iter().filter(|area| area.starts_with(&prefix) && !counts.contains_key(area.as_str())).map(|area| (format!("#{area}"), NOTHING_OPEN.to_string()));
    offered(in_use.chain(quiet).collect(), token, "number")
}

fn project_puts(store: &Store, token: &str) -> Vec<Value> {
    let ids = project::matching(&store.items, &[token[1..].to_string()]);
    let projects = store.items.iter().filter(|item| ids.contains(&item.id) && item.is_open());
    let named: Vec<(String, String)> = projects.map(|item| (project::marker(item), joined([Some(item.text.clone()), project::progress(&store.items, item)]))).collect();
    if named.len() < 2 {
        return Vec::new();
    }
    offered(named, token, "folder")
}

fn kind_puts(store: &Store, token: &str) -> Vec<Value> {
    let fitting = KINDS.iter().filter(|(name, _)| name.starts_with(&token.to_lowercase()));
    let counted = |kind: Kind| store.items.iter().filter(|item| item.is_open() && item.kind == kind).count();
    offered(fitting.map(|(name, kind)| (name.to_string(), format!("{} open", counted(*kind)))).collect(), token, "square.stack.3d.up")
}

fn flag_puts(token: &str) -> Vec<Value> {
    let fitting = FLAGS.iter().filter(|(name, _)| name.starts_with(&token.to_lowercase()));
    offered(fitting.map(|(name, note)| (name.to_string(), note.to_string())).collect(), token, "line.3.horizontal.decrease")
}

fn completions(store: &Store, typed: &str, today: NaiveDate) -> Vec<Value> {
    let token = last_token(typed);
    match token.chars().next() {
        Some('#') => area_puts(store, token, today),
        Some('^') => project_puts(store, token),
        Some('!') => kind_puts(store, token),
        Some('+') if !token[1..].starts_with(|c: char| c.is_ascii_digit()) => flag_puts(token),
        _ => Vec::new(),
    }
}

pub fn completed(typed: &str, token: &str) -> String {
    let kept = &typed[..typed.len() - last_token(typed).len()];
    format!("{kept}{token} ")
}

fn listed_uids(ids: &Ids) -> Vec<String> {
    let rows = ids["items"]["data"]["src"].as_array().cloned().unwrap_or_default();
    rows.iter().filter_map(|row| row["uid"].as_str().map(str::to_string)).collect()
}

fn time_at_the_end<'a>(store: &Store, line: &'a str) -> &'a str {
    let words = timewords::parse(line, store.now).line;
    line.trim().strip_prefix(words.as_str()).filter(|_| !words.is_empty()).unwrap_or_default()
}

fn extended_to(store: &Store, line: &str, uid: &str) -> Option<String> {
    let timed = |text: &str| format!("{text}{}", time_at_the_end(store, line));
    if let Some(token) = uid.strip_prefix(PUT) {
        return Some(completed(line, token));
    }
    if let Some(logged) = uid.strip_prefix(resume::ROW) {
        return Some(timed(logged));
    }
    store.items.iter().find(|item| item.id == uid).map(|item| timed(&item.text))
}

fn extended(store: &Store, line: &str, selected: &str, today: NaiveDate) -> Option<String> {
    let listed = listed_uids(&search_ids(store, line, today));
    let selected_first = listed.iter().filter(|uid| *uid == selected).chain(&listed);
    selected_first.into_iter().find_map(|uid| extended_to(store, line, uid))
}

fn told(message: &str, line: Option<&str>) -> Value {
    let mut ids = Ids::new();
    ids.insert("notice".into(), status(message, QUIET));
    ids.extend(line.map(|line| ("query".to_string(), json!({ "text": line }))));
    json!({ "update": { "ids": ids } })
}

// ⇥ arrives as its own key, or as a tab the field let into the line: either way no tab stays there
pub fn tab(store: &Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let line = spot.typed.replace(['\n', '\t'], "");
    let rewritten = spot.typed.contains('\t').then_some(line.as_str());
    if spot.view != SEARCH_VIEW {
        return Ok(rewritten.map_or_else(nothing_to_do, |line| told("", Some(line))));
    }
    match extended(store, &line, spot.selected, today) {
        Some(longer) => Ok(search_view(store, &longer, today, None)),
        None => Ok(told(&format!("Nothing to extend “{line}” to"), rewritten)),
    }
}

fn help_entries() -> Vec<Entry> {
    let lines = guide::TOPICS.iter().enumerate().map(|(number, topic)| entry(&format!("{ARTICLE}{number}"), "info.circle", &keys::spell(topic.title), &keys::spell(topic.note)));
    let views = guide::VIEWS.iter().filter(|view| view.name != HELP_VIEW).map(|view| entry(&format!("{OPEN_VIEW}{}", view.name), view.glyph, view.title, &keys::spell(view.note)));
    lines.chain(views).collect()
}

fn explains(entry: &Entry, words: &[String]) -> bool {
    let text = format!("{} {}", entry.title, entry.note).to_lowercase();
    words.iter().all(|word| text.contains(word.as_str()))
}

fn help_about(term: &str) -> Vec<Entry> {
    let words: Vec<String> = term.split_whitespace().map(str::to_lowercase).collect();
    help_entries().into_iter().filter(|entry| explains(entry, &words)).collect()
}

fn asked_about(typed: &str) -> Option<&str> {
    let (first, term) = typed.trim_start().split_once(char::is_whitespace)?;
    (matches!(first.to_lowercase().as_str(), "?" | "help") && !term.trim().is_empty()).then_some(term.trim())
}

fn help_row(entry: &Entry) -> Value {
    let mut row = entry_row(entry);
    if entry.key.starts_with(ARTICLE) {
        row["d_keys"] = json!(HELP_KEYS);
    }
    row
}

fn question_of(typed: &str) -> Option<&str> {
    asked_about(typed).filter(|_| typed.trim_start().starts_with('?'))
}

fn in_full(entry: &Entry) -> String {
    let examples = topic_of(&entry.key).map(|topic| topic.examples).unwrap_or_default();
    let typed = examples.iter().map(|(typed, does)| format!("{}: {}", keys::spell(typed), keys::spell(does)));
    [format!("{}. {}", entry.title, entry.note)].into_iter().chain(typed).collect::<Vec<_>>().join("\n")
}

pub fn help_lines() -> Vec<ask::Line> {
    help_entries().iter().map(|entry| ask::Line { key: entry.key.clone(), text: in_full(entry) }).collect()
}

fn seconds(store: &Store) -> i64 {
    store.now.and_utc().timestamp()
}

fn named(keys: &[String]) -> Vec<Value> {
    let entries = help_entries();
    keys.iter().filter_map(|key| entries.iter().find(|entry| entry.key == *key)).map(help_row).collect()
}

fn told_by_model(store: &Store, question: &str) -> Vec<Value> {
    let Some(chat) = &store.chat else {
        return Vec::new();
    };
    match ask::told(chat, &help_lines(), question, seconds(store)) {
        ask::Told::Lines(keys) => named(&keys),
        ask::Told::Waiting => vec![entry_row(&entry(ASKING, "sparkles", ASKING_TITLE, ASKING_NOTE))],
        ask::Told::Failed(reason) => vec![entry_row(&entry(UNANSWERED, "exclamationmark.bubble", UNANSWERED_TITLE, &reason))],
    }
}

fn help_rows(store: &Store, typed: &str) -> Vec<Value> {
    let lines: Vec<Value> = asked_about(typed).map(help_about).unwrap_or_default().iter().map(help_row).collect();
    match question_of(typed) {
        Some(question) if lines.is_empty() => told_by_model(store, question),
        _ => lines,
    }
}

fn asks_help(store: &Store, typed: &str) -> bool {
    let explained = asked_about(typed).is_some_and(|term| !help_about(term).is_empty());
    explained || (store.chat.is_some() && question_of(typed).is_some())
}

fn topic_of(key: &str) -> Result<&'static Topic, String> {
    let number = key.strip_prefix(ARTICLE).and_then(|number| number.parse::<usize>().ok());
    number.and_then(|number| guide::TOPICS.get(number)).ok_or_else(|| format!("no help article {key:?}"))
}

// the line stays as it was under an article, so leaving it or typing on returns to where it was opened
fn article_view(key: &str, opened_from: &str) -> Result<Value, String> {
    let topic = topic_of(key)?;
    let title = keys::spell(topic.title);
    let mut ids = canvas_ids(html::article(topic, keys::spell));
    let shown = [("d_title", title.clone()), ("d_meta", keys::spell(topic.note)), ("d_keys", ARTICLE_KEYS.to_string())];
    ids.extend(shown.map(|(id, text)| (id.to_string(), json!({ "text": text }))));
    ids.insert("query".into(), json!({ "placeholder": ARTICLE_HINT }));
    ids.insert("status".into(), status(&format!("Help  ·  {title}"), QUIET));
    ids.insert("notice".into(), status("", "labelColor"));
    Ok(action(key, opened_from, ids))
}

fn typed_over_article(store: &Store, spot: &Spot, text: &str, today: NaiveDate) -> Value {
    let (view, mut ids, hint) = match spot.back {
        FROM_HELP => (HELP_VIEW, help_ids(store, text), HELP_HINT),
        _ => (SEARCH_VIEW, search_ids(store, text, today), SEARCH_HINT),
    };
    let rewritten = spot.typed.contains('\n').then(|| ("text".to_string(), json!(text)));
    let field: Map<String, Value> = rewritten.into_iter().chain([("placeholder".to_string(), json!(hint))]).collect();
    ids.insert("query".into(), Value::Object(field));
    action(view, "", ids)
}

fn left_article(store: &Store, spot: &Spot, today: NaiveDate) -> Value {
    let line = spot.typed.replace('\n', "");
    match spot.back {
        FROM_HELP => open_view(store, HELP_VIEW, &line, today).unwrap_or_else(|problem| failure(&problem)),
        _ => search_view(store, &line, today, None),
    }
}

fn help_ids(store: &Store, typed: &str) -> Ids {
    let lines: Vec<Value> = help_about(typed).iter().map(help_row).collect();
    let rows = if lines.is_empty() && !typed.trim().is_empty() { told_by_model(store, typed) } else { lines };
    let mut ids = list_ids(rows, NO_HELP);
    ids.insert("status".into(), status("Help", QUIET));
    ids
}

fn view_ids(store: &Store, name: &str, filter: &str, today: NaiveDate) -> Result<Ids, String> {
    match name {
        HELP_VIEW => Ok(help_ids(store, filter)),
        STATS_VIEW => Ok(stats_ids(store, filter, today)),
        next::VIEW => Ok(next::ids(store, filter, today)),
        TIME_VIEW => Ok(time_ids(store, filter)),
        GLANCE_VIEW => Ok(glance_ids(store, filter)),
        BOARD_VIEW => Ok(board_ids(store, filter, today, 0)),
        timeline::VIEW => Ok(timeline_ids(store, filter, "")),
        other => Err(format!("unknown view {other:?}")),
    }
}

fn open_view(store: &Store, name: &str, filter: &str, today: NaiveDate) -> Result<Value, String> {
    let mut ids = view_ids(store, name, filter, today)?;
    let hint = match name {
        HELP_VIEW => HELP_HINT,
        TIME_VIEW | GLANCE_VIEW => TIME_HINT,
        next::VIEW => next::HINT,
        BOARD_VIEW => BOARD_HINT,
        timeline::VIEW => timeline::HINT,
        _ => VIEW_HINT,
    };
    ids.insert("query".into(), json!({ "text": filter, "placeholder": hint }));
    ids.insert("notice".into(), status("", "labelColor"));
    let mut opened = action(name, "", ids);
    if name == GLANCE_VIEW {
        opened["variables"]["line"] = json!(filter);
    }
    Ok(opened)
}

fn save_row(title: &str, note: &str) -> Value {
    let mut row = entry_row(&entry(SAVE, "checkmark.circle", title, note));
    row["d_keys"] = json!(SAVE_KEYS);
    row
}

fn unsaveable(title: &str, note: &str) -> Value {
    entry_row(&entry(NOTHING, "pencil", title, note))
}

// the line of a new task with its project's marker, unless the line names a project itself
fn line_in_project(project: &Item, line: &str, today: NaiveDate) -> String {
    match capture::parse(line, today).project {
        Some(_) => line.to_string(),
        None => format!("{} {}", line.trim(), project::marker(project)),
    }
}

fn add_row(store: &Store, project: &Item, line: &str, today: NaiveDate) -> Value {
    let draft = capture::parse(&line_in_project(project, line, today), today);
    if draft.text.is_empty() {
        return unsaveable("Type the task", &format!("it becomes a new item inside {}", project.text));
    }
    match draft_line(store, &draft) {
        Ok(note) => save_row(&format!("Add to {}: {}", project.text, draft.text), &note),
        Err(problem) => unsaveable("Cannot add this yet", &problem),
    }
}

fn add_ids(store: &Store, view: &str, line: &str, today: NaiveDate) -> Result<Ids, String> {
    let project = item_of(store, &view[ADD_VIEW.len()..])?;
    let mut ids = list_ids(vec![add_row(store, project, line, today)], "");
    ids.insert("status".into(), status(&format!("Adding a task to: {}", project.text), QUIET));
    Ok(ids)
}

fn add_view(store: &Store, id: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let view = format!("{ADD_VIEW}{id}");
    let mut ids = add_ids(store, &view, "", today)?;
    ids.insert("query".into(), json!({ "text": "", "placeholder": ADD_HINT }));
    ids.insert("notice".into(), status("", "labelColor"));
    Ok(action(&view, back, ids))
}

fn added(store: &mut Store, view: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let project = item_of(store, &view[ADD_VIEW.len()..])?;
    let (line, marker) = (line_in_project(project, &spot.typed.replace('\n', ""), today), project::marker(project));
    let message = capture::record(store, &line, today)?;
    Ok(search_view(store, &marker, today, Some(&message)))
}

fn patch_row(store: &Store, patch: &Patch, number: usize) -> Value {
    if let Err(problem) = patch.link(&store.items) {
        return unsaveable("That cannot be done", &problem);
    }
    if patch.is_empty() {
        unsaveable(&format!("Type what to change on {}", counted(number)), EDIT_ALL_HINT)
    } else {
        save_row(&format!("Change {}", counted(number)), &patch.describe())
    }
}

fn edit_all_ids(store: &Store, back: &str, line: &str, today: NaiveDate) -> Ids {
    let search = search::parse(back, &store.items);
    let number = search::found(&store.items, &search, today).len();
    let mut ids = list_ids(vec![patch_row(store, &edit::parse_patch(line, today), number)], "");
    ids.insert("status".into(), status(&format!("Editing all {number} listed  ·  {}", search::describe(&search)), QUIET));
    ids
}

fn edit_all_view(store: &Store, back: &str, today: NaiveDate) -> Value {
    let mut ids = edit_all_ids(store, back, "", today);
    ids.insert("query".into(), json!({ "text": "", "placeholder": EDIT_ALL_HINT }));
    ids.insert("notice".into(), status("", "labelColor"));
    action(EDIT_ALL_VIEW, back, ids)
}

fn is_menu(view: &str) -> bool {
    view == ALL_VIEW || view.starts_with(ONE_VIEW) || reminders::is_menu(view) || budgets::is_menu(view) || resume::is_menu(view)
}

fn retyped(store: &Store, spot: &Spot, text: &str, today: NaiveDate) -> Result<Ids, String> {
    match spot.view {
        SEARCH_VIEW => Ok(search_ids(store, text, today)),
        EDIT_ALL_VIEW => Ok(edit_all_ids(store, spot.back, text, today)),
        view if view.starts_with(ADD_VIEW) => add_ids(store, view, text, today),
        view if view.starts_with(BLOCK_VIEW) => Ok(block_ids(store, view, text)),
        view if view.starts_with(reminders::EDIT_VIEW) => Ok(reminders::edit_ids(store, text)),
        RETAG_VIEW => Ok(retag_ids(store, spot.back, text)),
        view if is_menu(view) => {
            let (entries, heading) = entries_of(store, view, spot.back, today)?;
            Ok(menu_ids(entries, text, &heading))
        }
        view => view_ids(store, view, text, today),
    }
}

fn takes_everything(view: &str) -> bool {
    view == SEARCH_VIEW || guide::view_named(view).is_some_and(|view| view.name != HELP_VIEW)
}

// a text the field holds before it gets the focus comes up selected, so a typed word would replace it:
// loading before the panel shows leaves the field alone, and the line is put in once it has opened
pub fn start(store: &Store, typed: &str, today: NaiveDate) -> Value {
    let mut action = search_view(store, typed, today, None);
    action["update"]["ids"]["query"] = json!({ "placeholder": SEARCH_HINT });
    action
}

pub fn opened(store: &Store, typed: &str, today: NaiveDate) -> Value {
    search_view(store, typed, today, None)
}

// a hotkey can open the panel in a view: `asked` is the view's name, and a filter may follow it
pub fn opened_in(store: &Store, asked: &str, today: NaiveDate) -> Result<Value, String> {
    let (name, filter) = view_and_filter(asked);
    open_view(store, name, filter, today)
}

pub fn start_in(store: &Store, asked: &str, today: NaiveDate) -> Result<Value, String> {
    let mut action = opened_in(store, asked, today)?;
    let hint = action["update"]["ids"]["query"]["placeholder"].take();
    action["update"]["ids"]["query"] = json!({ "placeholder": hint });
    Ok(action)
}

pub fn typed(store: &Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    if spot.typed.contains('\t') {
        return tab(store, spot, today);
    }
    let text = spot.typed.replace('\n', "");
    if spot.view.starts_with(ARTICLE) {
        return Ok(typed_over_article(store, spot, &text, today));
    }
    let ids = retyped(store, spot, &text, today)?;
    if spot.view == GLANCE_VIEW {
        return Ok(json!({ "variables": { "line": text }, "update": { "ids": ids } }));
    }
    Ok(json!({ "update": { "ids": ids } }))
}

fn rewrites_the_line(answer: &Value) -> bool {
    answer.get("finish").is_some() || answer.pointer("/update/ids/query/text").is_some()
}

fn with_the_line(mut answer: Value, line: &str) -> Value {
    if !rewrites_the_line(&answer) {
        answer["update"]["ids"]["query"]["text"] = json!(line);
    }
    answer
}

// the line is a text area: ⇥ and ↩ reach it as characters, and neither stays there
pub fn edited(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    if spot.typed.contains('\t') || !spot.typed.contains('\n') {
        return typed(store, spot, today);
    }
    let line = spot.typed.replace('\n', "");
    let returned = enter(store, &Spot { typed: &line, selected: spot.selected, view: spot.view, back: spot.back }, today)?;
    Ok(with_the_line(returned, &line))
}

fn search_of(store: &Store, view: &str, typed: &str) -> String {
    if takes_a_window(view) {
        windowed(store, typed).2
    } else {
        typed.replace('\n', "")
    }
}

fn not_a_list(spot: &Spot, typed: &str) -> Value {
    told(&keys::spell(NOT_A_LIST), spot.typed.contains('\n').then_some(typed))
}

fn without_the_line_break(spot: &Spot, typed: &str) -> Value {
    if spot.typed.contains('\n') {
        json!({ "update": { "ids": { "query": { "text": typed } } } })
    } else {
        nothing_to_do()
    }
}

fn lists_reminders(spot: &Spot, typed: &str) -> Option<String> {
    let line = if spot.view == SEARCH_VIEW { typed } else { spot.back };
    let asked = spot.view == SEARCH_VIEW || reminders::is_menu(spot.view);
    (asked && reminders::listing(line).is_some()).then(|| line.to_string())
}

pub fn all(store: &Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let typed = spot.typed.replace('\n', "");
    if let Some(listing) = lists_reminders(spot, &typed) {
        return menu_view(store, reminders::ALL_VIEW, &listing, today);
    }
    match spot.view {
        SEARCH_VIEW if command_rows(store, &typed).is_some() => Ok(not_a_list(spot, &typed)),
        SEARCH_VIEW => menu_view(store, ALL_VIEW, &listed_line(store, &typed), today),
        next::VIEW => menu_view(store, ALL_VIEW, &next::everything(&typed), today),
        view if budgets::is_menu(view) || resume::is_menu(view) => Ok(not_a_list(spot, &typed)),
        view if takes_a_window(view) => Ok(retag_view(store, &time_back(spot, &typed))),
        view if takes_everything(view) => menu_view(store, ALL_VIEW, &every_open_item(store, &typed), today),
        view if is_menu(view) && spot.back.starts_with(FROM_BLOCKS) => Ok(without_the_line_break(spot, &typed)),
        view if is_menu(view) => menu_view(store, ALL_VIEW, &everything_behind(store, spot.back), today),
        _ => Ok(nothing_to_do()),
    }
}

fn shows_now(store: &Store, line: &str) -> bool {
    let window = windowed(store, line).0;
    window.since <= store.now && store.now < window.until
}

fn is_asking(ids: &Ids) -> bool {
    ids.get("items").and_then(|items| items.pointer("/data/src/0/uid")) == Some(&json!(ASKING))
}

fn lists_items(answer: &Value) -> Option<&Ids> {
    answer.pointer("/update/ids").and_then(Value::as_object).filter(|ids| ids.contains_key("items"))
}

// with a chat model set: a question it is still reading is remembered in a variable, and the pulse quickens until a tick brings the answer
pub fn with_pulse(mut answer: Value, typed: Option<&str>) -> Value {
    let Some(asking) = lists_items(&answer).map(is_asking) else {
        return answer;
    };
    let line = answer.pointer("/update/ids/query/text").and_then(Value::as_str).or(typed).unwrap_or_default().replace('\n', "");
    answer["variables"]["asked"] = json!(if asking { line.as_str() } else { "" });
    if asking {
        answer["pulse"] = json!({ "interval": ASKING_BEAT });
    }
    answer
}

fn asked_again(store: &Store, view: &str, asked: &str) -> Option<Ids> {
    let asks = !asked.is_empty() && matches!(view, SEARCH_VIEW | HELP_VIEW);
    asks.then(|| retyped(store, &Spot { typed: asked, selected: "", view, back: "" }, asked, store.today()).ok()).flatten()
}

pub fn tick(store: &Store, view: &str, drawn: &str, line: &str, asked: &str) -> Value {
    let minute = clock::clock_time(store.now);
    let mut ids = Ids::new();
    ids.insert("o_clock".into(), json!({ "text": clock::status(&store.journal, &store.items, store.today_window(), store.now) }));
    if view == GLANCE_VIEW && drawn != minute && shows_now(store, line) {
        ids.insert("canvas".into(), json!({ "text": glance_page(store, line).0 }));
    }
    match asked_again(store, view, asked) {
        Some(still) if is_asking(&still) => json!({ "variables": { "drawn": minute }, "update": { "ids": ids }, "pulse": { "interval": ASKING_BEAT } }),
        Some(answer) => {
            ids.extend(answer);
            json!({ "variables": { "drawn": minute, "asked": "" }, "update": { "ids": ids }, "pulse": { "interval": BEAT } })
        }
        None => json!({ "variables": { "drawn": minute }, "update": { "ids": ids }, "pulse": { "interval": BEAT } }),
    }
}

pub fn ask_help(store: &Store, question: &str) {
    if let Some(chat) = &store.chat {
        ask::work(chat, &help_lines(), question, seconds(store));
    }
}

fn blocks_of_the_glance(store: &Store, line: &str, today: NaiveDate) -> Result<Value, String> {
    back_in_time(store, &format!("{FROM_GLANCE} {line}"), today)
}

fn tasks_view(store: &Store, id: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let mut listed = search_view(store, &project::marker(item_of(store, id)?), today, None);
    listed["variables"]["back"] = json!(format!("{FROM_TASKS}{id} {back}"));
    Ok(listed)
}

fn menu_behind<'a>(store: &'a Store, way_back: &'a str, came_from: &str) -> Option<(&'a Item, &'a str)> {
    let (id, back) = way_back.strip_prefix(came_from)?.split_once(' ')?;
    Some((item_of(store, id).ok()?, back))
}

fn menu_of(store: &Store, item: &Item, back: &str, today: NaiveDate) -> Option<Value> {
    menu_view(store, &format!("{ONE_VIEW}{}", item.id), back, today).ok()
}

// the way back holds only while the line still lists the project's tasks
fn menu_its_tasks_came_from(store: &Store, spot: &Spot, today: NaiveDate) -> Option<Value> {
    let (project, back) = menu_behind(store, spot.back, FROM_TASKS)?;
    let untouched = spot.typed.trim() == project::marker(project);
    untouched.then(|| menu_of(store, project, back, today)).flatten()
}

fn menu_a_view_came_from(store: &Store, spot: &Spot, today: NaiveDate) -> Option<Value> {
    let (item, back) = menu_behind(store, spot.back, FROM_MENU)?;
    menu_of(store, item, back, today)
}

fn opened_from(spot: &Spot, mut opened: Value) -> Value {
    if let Some(id) = spot.view.strip_prefix(ONE_VIEW) {
        opened["variables"]["back"] = json!(format!("{FROM_MENU}{id} {}", spot.back));
    }
    opened
}

pub fn leave(store: &Store, spot: &Spot, today: NaiveDate) -> Value {
    if let Some(menu) = menu_a_view_came_from(store, spot, today) {
        return menu;
    }
    match spot.view {
        SEARCH_VIEW => menu_its_tasks_came_from(store, spot, today).unwrap_or_else(|| json!({ "finish": {} })),
        TIME_VIEW if spot.back == FROM_GLANCE => open_view(store, GLANCE_VIEW, spot.typed, today).unwrap_or_else(|problem| failure(&problem)),
        view if view.starts_with(BLOCK_VIEW) || view == RETAG_VIEW => back_in_time(store, spot.back, today).unwrap_or_else(|problem| failure(&problem)),
        view if view.starts_with(ARTICLE) => left_article(store, spot, today),
        view if takes_everything(view) => search_view(store, &search_of(store, view, spot.typed), today, None),
        _ => returned(store, spot.back, today, None),
    }
}

fn settle_clock(store: &mut Store) -> Result<(), String> {
    let finished = store.journal.running(store.now).is_some_and(|block| match &block.target {
        Target::Item(id) => !store.items.iter().any(|item| item.id == *id && item.is_open()),
        _ => false,
    });
    if finished {
        clock::stop(&mut store.journal, store.now, &store.items)?;
    }
    Ok(())
}

fn start_item(store: &mut Store, id: &str, at: Option<chrono::NaiveDateTime>, today: NaiveDate) -> Result<String, String> {
    store.find_mut(id)?.today = Some(today);
    store.save()?;
    clock::start(&mut store.journal, Target::Item(id.to_string()), at, store.now, &store.items)
}

fn start_line(store: &mut Store, line: &str, at: Option<chrono::NaiveDateTime>) -> Result<String, String> {
    let target = store.target(line);
    clock::start(&mut store.journal, target, at, store.now, &store.items)
}

fn claim_split(store: &mut Store, typed: &str) -> Result<String, String> {
    let parts = gaps::split(typed).ok_or("That is not a split")?;
    let starts = split_starts(store, &parts)?;
    let said = format!("Claim since {}: {}", clock::clock_time(starts[0].0), gaps::described(&starts));
    let claimed = starts.iter().map(|(at, line)| Transition { at: *at, target: store.target(line), logged: journal::to_the_minute(store.now) });
    let all = store.journal.transitions.iter().cloned().chain(claimed).collect();
    undo::apply(&mut store.journal, &said, journal::tidied(all)).map(|_| said)
}

fn amended(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let plan = planned(store, spot.view, &spot.typed.replace('\n', ""))?.ok_or("Type start, end, delete or a new name first")?;
    undo::apply(&mut store.journal, &plan.said, plan.transitions)?;
    let mut action = back_in_time(store, spot.back, today)?;
    action["update"]["ids"]["notice"] = status(&plan.said, "labelColor");
    Ok(action)
}

fn stop_clock(store: &mut Store) -> Result<String, String> {
    clock::stop(&mut store.journal, store.now, &store.items)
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
        "restore" => {
            item.restore();
            "Restored"
        }
        other => return Err(format!("unknown action {other:?}")),
    };
    let message = joined([Some(format!("{message}: {}", item.text)), (key == "drop").then(|| DROPPED_HINT.to_string())]);
    store.save()?;
    settle_clock(store).map(|_| message)
}

fn applies(key: &str, item: &Item, today: NaiveDate) -> bool {
    match key {
        "all-today" => item.is_open() && !item.is_picked_for(today),
        "all-untoday" => item.is_open() && item.is_picked_for(today),
        "all-done" | "all-drop" => item.is_open(),
        "all-reopen" => item.status == Status::Done,
        "all-restore" => item.status == Status::Dropped,
        _ => false,
    }
}

fn change(key: &str, item: &mut Item, today: NaiveDate) {
    match key {
        "all-today" | "all-untoday" => item.toggle_today(today),
        "all-done" | "all-reopen" => item.toggle_done(today),
        "all-restore" => item.restore(),
        _ => item.drop_it(),
    }
}

fn change_found(store: &mut Store, back: &str, key: &'static str, today: NaiveDate) -> Result<String, String> {
    let search = search::parse(back, &store.items);
    let ids: Vec<String> = search::found(&store.items, &search, today).iter().filter(|row| applies(key, row.item, today)).map(|row| row.item.id.clone()).collect();
    for id in &ids {
        change(key, store.find_mut(id)?, today);
    }
    let verb = match key {
        "all-today" => "Put on today's list",
        "all-untoday" => "Took off today's list",
        "all-done" => "Marked done",
        "all-reopen" => "Reopened",
        "all-restore" => "Restored",
        _ => "Dropped",
    };
    store.save()?;
    settle_clock(store)?;
    Ok(format!("{verb}: {}", counted(ids.len())))
}

fn export_found(store: &Store, back: &str, format: &str, today: NaiveDate) -> Result<Delivery, String> {
    let search = search::parse(back, &store.items);
    let found = search::found(&store.items, &search, today);
    let title = format!("{} · {}", search::describe(&search), format_day(today));
    let mut overview = render::overview(&found, &search.query, title);
    overview.time = week_time(store, &search);
    export::deliver(export::write(&store.dir, &overview, format)?, format)
}

fn after_export(store: &Store, back: &str, delivery: Delivery, today: NaiveDate) -> Value {
    match delivery {
        Delivery::Sent(message) => returned(store, back, today, Some(&message)),
        Delivery::Open(path) => {
            let shown = path.display().to_string();
            let mut action = returned(store, back, today, Some(&format!("Wrote {shown}")));
            action["open"] = json!({ "type": "file", "src": shown });
            action
        }
    }
}

fn copied(store: &Store, id: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let text = item_of(store, id)?.text.clone();
    let mut action = returned(store, back, today, Some("Copied"));
    action["copy"] = json!({ "type": "text", "src": text });
    Ok(action)
}

fn copied_found(store: &Store, back: &str, today: NaiveDate) -> Value {
    let found = search::found(&store.items, &search::parse(back, &store.items), today);
    let text = found.iter().map(|row| row.item.text.as_str()).collect::<Vec<_>>().join("\n");
    let mut action = returned(store, back, today, Some(&format!("Copied {}", counted(found.len()))));
    action["copy"] = json!({ "type": "text", "src": text });
    action
}

fn startable_item(store: &Store, id: &str) -> Result<(), String> {
    let item = item_of(store, id)?;
    item.is_open().then_some(()).ok_or_else(|| format!("Not for a {} item: {}", item.status.name(), item.text))
}

// what ↩ on an item in Alfred's own line may do: start its clock, from the time in the line if it has one
pub fn starts_from_the_line(store: &Store, id: &str, typed: &str) -> bool {
    startable_item(store, id).is_ok() && timed(store, typed).problem.is_empty()
}

fn pick_for_one(store: &mut Store, id: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    match spot.selected {
        "every" => menu_view(store, ALL_VIEW, &everything_behind(store, spot.back), today),
        "copy" => copied(store, id, spot.back, today),
        "edit" => draft::opened(store, id, spot.back, today),
        "add" => add_view(store, id, spot.back, today),
        "tasks" => tasks_view(store, id, spot.back, today),
        "start" | "claim" | "claim-awake" => {
            startable_item(store, id)?;
            let at = match spot.selected {
                "claim" => gap(store),
                "claim-awake" => woke(store),
                _ => timed(store, clock_line(spot.back)).at,
            };
            Ok(closing(&start_item(store, id, at, today)?))
        }
        "stop" => Ok(closing(&stop_clock(store)?)),
        key => {
            let message = change_one(store, id, key, today)?;
            Ok(returned(store, spot.back, today, Some(&message)))
        }
    }
}

fn pick_for_found(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    if let Some(format) = export::FORMATS.into_iter().find(|format| *format == spot.selected) {
        let delivery = export_found(store, spot.back, format, today)?;
        return Ok(after_export(store, spot.back, delivery, today));
    }
    if let Some(name) = spot.selected.strip_prefix(OPEN_VIEW) {
        return open_view(store, name, spot.back, today);
    }
    match spot.selected {
        "edit-all" => Ok(edit_all_view(store, spot.back, today)),
        "copy-all" => Ok(copied_found(store, spot.back, today)),
        selected => {
            let keys = ["all-today", "all-untoday", "all-done", "all-reopen", "all-drop", "all-restore"];
            let key = keys.into_iter().find(|key| *key == selected).ok_or_else(|| format!("unknown action {selected:?}"))?;
            let message = change_found(store, spot.back, key, today)?;
            Ok(returned(store, spot.back, today, Some(&message)))
        }
    }
}

fn captured(store: &mut Store, line: &str, today: NaiveDate) -> Result<Value, String> {
    let message = capture::record(store, &search::parse(line, &store.items).words, today)?;
    Ok(search_view(store, "", today, Some(&message)))
}

fn saved_all(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let patch = edit::parse_patch(&spot.typed.replace('\n', ""), today);
    let ids: Vec<String> = search::found(&store.items, &search::parse(spot.back, &store.items), today).iter().map(|row| row.item.id.clone()).collect();
    let link = patch.link(&store.items)?;
    for id in &ids {
        patch.apply(store.find_mut(id)?, &link, today);
    }
    store.save()?;
    Ok(returned(store, spot.back, today, Some(&format!("Changed {}: {}", counted(ids.len()), patch.describe()))))
}

fn nothing_to_do() -> Value {
    json!({})
}

fn is_typed(line: &str) -> bool {
    !line.replace(['\n', '\t'], "").is_empty()
}

fn hint_of(ids: &mut Ids, typed: Option<&str>) -> Map<String, Value> {
    let placeholder = ids.get_mut("query").and_then(Value::as_object_mut).and_then(|query| query.remove("placeholder"));
    let line = ids.get("query").and_then(|query| query["text"].as_str()).or(typed);
    let text = placeholder.map(|text| ("text".to_string(), text.as_str().map_or(text.clone(), |hint| json!(keys::spell(hint)))));
    let hidden = line.map(|line| ("hidden".to_string(), json!(is_typed(line))));
    text.into_iter().chain(hidden).collect()
}

// the line is a text area, which has no placeholder of its own: a label behind it stands in
pub fn with_hint(mut answer: Value, typed: Option<&str>) -> Value {
    let Some(ids) = answer.pointer_mut("/update/ids").and_then(Value::as_object_mut) else {
        return answer;
    };
    let hint = hint_of(ids, typed);
    if ids.get("query").and_then(Value::as_object).is_some_and(Map::is_empty) {
        ids.remove("query");
    }
    if !hint.is_empty() {
        ids.insert("hint".into(), Value::Object(hint));
    }
    answer
}

// ↩ and the item keys write "Working…" before the helper answers: when there is nothing to do, that is taken off again
fn settled() -> Value {
    json!({ "update": { "ids": { "notice": status("", QUIET) } } })
}

fn back_in_view(store: &Store, view: &str, filter: &str, today: NaiveDate, message: Option<&str>) -> Result<Value, String> {
    let mut opened = open_view(store, view, filter, today)?;
    opened["update"]["ids"]["notice"] = status(message.unwrap_or_default(), "labelColor");
    Ok(opened)
}

fn back_in_blocks(store: &Store, back: &str, today: NaiveDate, message: Option<&str>) -> Result<Value, String> {
    let mut opened = back_in_time(store, back, today)?;
    opened["update"]["ids"]["notice"] = status(message.unwrap_or_default(), "labelColor");
    Ok(opened)
}

// where a menu or an edit was opened from: stats or next with its filter, or the list with the line as it was typed
fn returned(store: &Store, back: &str, today: NaiveDate, message: Option<&str>) -> Value {
    if let Some(blocks) = back.strip_prefix(FROM_BLOCKS) {
        return back_in_blocks(store, blocks, today, message).unwrap_or_else(|problem| failure(&problem));
    }
    match list_view_behind(back) {
        Some((view, filter)) => back_in_view(store, view, filter, today, message).unwrap_or_else(|problem| failure(&problem)),
        None => search_view(store, &unscoped(store, back), today, message),
    }
}

// starting or stopping the clock is the last thing done in the panel: it closes, and Alfred posts what happened
fn closing(message: &str) -> Value {
    json!({ "finish": { "args": [message] } })
}

pub fn said(action: &Value) -> String {
    let told = action["finish"]["args"][0].as_str().or_else(|| action["update"]["ids"]["notice"]["text"].as_str());
    told.unwrap_or_default().to_string()
}

fn moves_the_clock(selected: &str) -> bool {
    matches!(selected, CLOCK | SPLIT | CLAIM_LINE | CLAIM_AWAKE_LINE | START_LINE)
}

fn enter_in_list(store: &mut Store, spot: &Spot, typed: &str, today: NaiveDate) -> Result<Value, String> {
    let within = scoped(store, typed);
    let clocked = timed(store, &within);
    let acted = match spot.selected {
        "" => return Err(NOTHING_SELECTED.into()),
        CAPTURE => return captured(store, &within, today),
        put if put.starts_with(PUT) => return Ok(search_view(store, &completed(typed, &put[PUT.len()..]), today, None)),
        CLOCK => stop_clock(store)?,
        reminders::SET => reminders::set(store, typed)?,
        budgets::SET => {
            let message = budgets::set(store, typed)?;
            return Ok(search_view(store, budgets::LIST, today, Some(&message)));
        }
        row if row.starts_with(ADD_TASK) => return add_view(store, &row[ADD_TASK.len()..], typed, today),
        line if line.starts_with(budgets::PUT_LINE) => return menu_view(store, &format!("{}{}", budgets::ONE, &line[budgets::PUT_LINE.len()..]), typed, today),
        reminder if reminder.starts_with(reminders::ONE) => return menu_view(store, reminder, typed, today),
        UNDO => undo::undo(&mut store.journal)?,
        NUDGES_ON => crate::nudge::turn_on(&crate::nudge::from_env())?,
        NUDGES_OFF => crate::nudge::turn_off()?,
        BAR_INSTALL => crate::bar::install()?,
        DEMO_ON => demo::enter(store)?,
        DEMO_OFF => demo::leave(store)?,
        DEMO_ANEW => demo::renew(store)?,
        SPLIT => claim_split(store, typed)?,
        CLAIM_LINE => {
            let since = gap(store);
            start_line(store, &clocked.line, since)?
        }
        CLAIM_AWAKE_LINE => {
            let since = woke(store);
            start_line(store, &clocked.line, since)?
        }
        START_LINE => start_line(store, &clocked.line, clocked.at)?,
        line if resume::is_menu(line) => return menu_view(store, line, typed, today),
        id => return menu_view(store, &format!("{ONE_VIEW}{id}"), typed, today),
    };
    if moves_the_clock(spot.selected) {
        return Ok(closing(&acted));
    }
    Ok(search_view(store, "", today, Some(&acted)))
}

fn startable(clocked: &Typed) -> Result<(), String> {
    match (clocked.problem.as_str(), clocked.line.as_str()) {
        ("", "") => Err(timewords::NEEDS_TEXT.into()),
        ("", _) => Ok(()),
        (problem, _) => Err(problem.into()),
    }
}

fn started_as_typed(store: &mut Store, spot: &Spot, typed: &str, today: NaiveDate) -> Result<Value, String> {
    startable(&timewords::parse(typed, store.now))?;
    enter_in_list(store, &Spot { selected: START_LINE, ..*spot }, typed, today)
}

// the item a key acts on, and the search to return to: the selected row of a list, or the item whose menu is open
fn item_in_hand<'a>(spot: &'a Spot, typed: &str) -> Option<(&'a str, String)> {
    match spot.view {
        SEARCH_VIEW => Some((spot.selected, typed.to_string())),
        STATS_VIEW => Some((spot.selected, format!("{FROM_STATS}{typed}"))),
        next::VIEW => Some((spot.selected, format!("{}{typed}", next::FROM))),
        view => view.strip_prefix(ONE_VIEW).map(|id| (id, spot.back.to_string())),
    }
}

fn in_its_menu(store: &Store, id: &str, key: &str, back: &str, today: NaiveDate) -> Result<(), String> {
    let item = store.items.iter().find(|item| item.id == id).ok_or_else(|| keys::spell(NO_ITEM))?;
    let listed = item_entries(store, item, back, today).iter().any(|entry| entry.key == key);
    listed.then_some(()).ok_or_else(|| format!("Not for a {} item: {}", item.status.name(), item.text))
}

fn acted_on_item(store: &mut Store, key: &str, spot: &Spot, typed: &str, today: NaiveDate) -> Result<Value, String> {
    let Some((id, back)) = item_in_hand(spot, typed) else {
        return Ok(settled());
    };
    in_its_menu(store, id, key, &back, today)?;
    pick_for_one(store, id, &Spot { typed: "", selected: key, view: "", back: &back }, today)
}

pub fn is_key(verb: &str) -> bool {
    LINE_KEYS.contains(&verb) || ITEM_KEYS.contains(&verb)
}

pub fn shortcut(store: &mut Store, key: &str, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let typed = spot.typed.replace('\n', "");
    match (key, spot.view) {
        (CAPTURE, SEARCH_VIEW) => enter_in_list(store, &Spot { selected: CAPTURE, ..*spot }, &typed, today),
        (START_LINE, SEARCH_VIEW) => started_as_typed(store, spot, &typed, today),
        (CAPTURE, next::VIEW) => next::menu(store, spot.selected, &typed, today),
        (DROP, SEARCH_VIEW) if resume::is_menu(spot.selected) => resume::dropped_in(store, spot.selected, &typed, today),
        (DROP, view) if resume::is_menu(view) => resume::dropped_in(store, view, spot.back, today),
        (key, _) if ITEM_KEYS.contains(&key) => acted_on_item(store, key, spot, &typed, today),
        _ => Ok(settled()),
    }
}

pub fn enter(store: &mut Store, spot: &Spot, today: NaiveDate) -> Result<Value, String> {
    let typed = spot.typed.replace('\n', "");
    if only_explains(spot.selected) {
        return Ok(settled());
    }
    match spot.view {
        GLANCE_VIEW => blocks_of_the_glance(store, &typed, today),
        view if view != ALL_VIEW && spot.selected.starts_with(OPEN_VIEW) => {
            let (name, filter) = view_and_filter(&spot.selected[OPEN_VIEW.len()..]);
            open_view(store, name, filter, today).map(|opened| opened_from(spot, opened))
        }
        SEARCH_VIEW if spot.selected.starts_with(ARTICLE) => article_view(spot.selected, ""),
        HELP_VIEW if spot.selected.starts_with(ARTICLE) => article_view(spot.selected, FROM_HELP),
        SEARCH_VIEW => enter_in_list(store, spot, &typed, today),
        STATS_VIEW if !spot.selected.is_empty() => menu_view(store, &format!("{ONE_VIEW}{}", spot.selected), &format!("{FROM_STATS}{typed}"), today),
        next::VIEW if !spot.selected.is_empty() => next::started(store, spot.selected, today),
        TIME_VIEW if spot.selected.starts_with(BLOCK_VIEW) => Ok(block_view(store, spot.selected, &time_back(spot, &typed))),
        view if view.starts_with(BLOCK_VIEW) && spot.selected == SAVE => amended(store, spot, today),
        view if view.starts_with(BLOCK_VIEW) && spot.selected == BLOCK_RESUME => resumed_block(store, view, today),
        view if view.starts_with(BLOCK_VIEW) && spot.selected == BLOCK_ITEM => item_of_block(store, spot, today),
        view if view.starts_with(BLOCK_VIEW) && spot.selected.starts_with(budgets::PUT_LINE) => Ok(json!({ "update": { "ids": { "query": { "text": &spot.selected[budgets::PUT_LINE.len()..] } } } })),
        ALL_VIEW => pick_for_found(store, spot, today),
        RETAG_VIEW if spot.selected == SAVE => retagged(store, spot, today),
        reminders::ALL_VIEW => reminders::pick_all(store, spot, today),
        view if budgets::is_menu(view) && !spot.selected.is_empty() => budgets::pick(store, view, spot, today),
        view if resume::is_menu(view) && !spot.selected.is_empty() => resume::pick(store, view, spot, today),
        view if view.starts_with(reminders::ONE) && !spot.selected.is_empty() => reminders::pick(store, &view[reminders::ONE.len()..], spot, today),
        view if view.starts_with(reminders::EDIT_VIEW) && spot.selected == SAVE => reminders::replaced(store, &view[reminders::EDIT_VIEW.len()..], spot, today),
        EDIT_ALL_VIEW if spot.selected == SAVE => saved_all(store, spot, today),
        view if view.starts_with(ADD_VIEW) && spot.selected == SAVE => added(store, view, spot, today),
        view if view.starts_with(ONE_VIEW) && !spot.selected.is_empty() => pick_for_one(store, &view[ONE_VIEW.len()..], spot, today),
        _ => Ok(settled()),
    }
}

pub fn failure(message: &str) -> Value {
    json!({ "update": { "ids": { "notice": status(message, "systemRedColor"), "items": { "placeholder": message } } }, "sound": { "src": "Basso" } })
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
        let dir = std::env::temp_dir().join(format!("ariadne-panel-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let journal = crate::journal::Journal::empty(&dir);
        let items = vec![picked, overdue, idea, finished, task("tap", &["home"], "2026-11-05")];
        let reminders = crate::remind::Reminders::empty(&dir);
        Store { dir, items, journal, now: day(TODAY).and_hms_opt(15, 0, 0).unwrap(), starts: Duration::zero(), aliases: Default::default(), reminders, power: Default::default(), budgets: Vec::new(), resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
    }

    fn spot<'a>(typed: &'a str, selected: &'a str, view: &'a str, back: &'a str) -> Spot<'a> {
        Spot { typed, selected, view, back }
    }

    fn uids_or_none(action: &Value) -> Option<Vec<String>> {
        action["update"]["ids"]["items"]["data"]["src"].is_array().then(|| uids(action))
    }

    fn uids(action: &Value) -> Vec<String> {
        let rows = action["update"]["ids"]["items"]["data"]["src"].as_array().unwrap();
        rows.iter().map(|row| row["uid"].as_str().unwrap().to_string()).collect()
    }

    fn text_of<'a>(action: &'a Value, id: &str) -> &'a str {
        let closed_with = action["finish"]["args"][0].as_str().filter(|_| id == "notice");
        closed_with.or_else(|| action["update"]["ids"][id]["text"].as_str()).unwrap()
    }

    #[test]
    fn the_panel_closes_once_the_clock_is_started_or_stopped() {
        let mut store = day_of_work("closing");
        let started = enter(&mut store, &spot("", "start", "one:tap", ""), day(TODAY)).unwrap();
        assert_eq!(started, json!({ "finish": { "args": ["task tap from 15:00"] } }), "starting from a menu should close the panel and hand over what happened");
        let stopped = enter(&mut store, &spot("", CLOCK, "", ""), day(TODAY)).unwrap();
        assert_eq!(stopped["finish"]["args"][0], "Stopped task tap · 0:00", "stopping should close the panel too");
        let line = enter(&mut store, &spot("design", START_LINE, "", ""), day(TODAY)).unwrap();
        assert!(line["finish"]["args"][0].as_str().is_some_and(|told| told.starts_with("design")), "starting a free line should close the panel");
        let captured = enter(&mut store, &spot("buy felt", CAPTURE, "", ""), day(TODAY)).unwrap();
        assert!(captured["finish"].is_null() && said(&captured).starts_with("Captured"), "anything else should leave the panel open");
    }

    #[test]
    fn starts_with_picks_then_what_waits_and_the_overview() {
        let store = store("start");
        let action = start(&store, "", day(TODAY));
        assert_eq!(uids(&action), ["picked", "view:next"], "start should list today's picks, then one row for what waits in next");
        assert_eq!(text_of(&action, "status"), "1 found  ·  Today", "start should count the picks only");
        assert_eq!(action["variables"], json!({ "view": "", "back": "" }), "start should be in the search view");
        assert_eq!(action["update"]["ids"]["items"]["select"], "picked", "start should select the first row");
        let lines = ["o_today", "o_due", "o_open", "o_week"].map(|id| text_of(&action, id).to_string());
        let expected = ["1 on today's list  ·  0 done today", "1 overdue  ·  0 due within 3 days", "4 open  ·  0 projects  ·  1 ideas", "1 done in the last 7 days"];
        assert_eq!(lines, expected, "start should fill the overview counts");
    }

    #[test]
    fn overview_shows_only_the_area_section() {
        let store = store("areas");
        let action = start(&store, "", day(TODAY));
        let rows = action["update"]["ids"]["areastats"]["data"]["src"].as_array().unwrap();
        let shown: Vec<(&str, &str)> = rows.iter().map(|row| (row["aname.text"].as_str().unwrap(), row["acount.text"].as_str().unwrap())).collect();
        assert_eq!(shown, [("OPEN BY AREA", ""), ("#admin", "1"), ("#home", "2"), ("#work", "1 · 1☀︎")], "the overview should list each area's open count and today's picks");
    }

    #[test]
    fn lists_show_the_list_and_hide_the_canvas() {
        let store = store("layers");
        let action = start(&store, "", day(TODAY));
        let ids = &action["update"]["ids"];
        assert_eq!((ids["items"]["hidden"].clone(), ids["canvas"]["opacity"].clone()), (json!(false), json!(0.0)), "a list should be shown in front of a transparent canvas");
    }

    #[test]
    fn typing_filters_the_list_and_offers_capture_last() {
        let store = store("typing");
        let action = typed(&store, &spot("task #home", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["tap", "idea", CAPTURE, START_LINE], "typing should list matches, then the capture and start rows");
        assert_eq!(text_of(&action, "status"), "2 found  ·  Open · task #home", "typing should summarise the search");
        assert!(action["update"]["ids"].get("query").is_none(), "typing should not rewrite the field");
        assert_eq!(text_of(&action, "d_title"), "task tap", "typing should show the first row in the side pane");
    }

    #[test]
    fn an_area_prefix_lists_every_area_it_starts() {
        let mut store = store("prefix");
        store.items.push(task("weekly", &["week"], "2026-11-06"));
        let action = typed(&store, &spot("#w", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["put:#week", "put:#work", "picked", "weekly"], "#w should list the areas it starts, then items of #work and #week, and offer no capture");
    }

    #[test]
    fn enter_on_an_item_opens_its_menu_and_remembers_the_search() {
        let mut store = store("menu");
        let action = enter(&mut store, &spot("task", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["start", "today", "done", "drop", "edit", "copy", "every"], "↩ should list the item's actions, the clock first");
        assert_eq!(action["variables"], json!({ "view": "one:tap", "back": "task" }), "↩ should remember the item and the search");
        assert_eq!(text_of(&action, "query"), "", "↩ should clear the field for narrowing");
        assert_eq!(text_of(&action, "status"), "Actions for: task tap", "↩ should say whose actions these are");
    }

    #[test]
    fn menus_only_offer_what_fits() {
        let mut store = store("fits");
        let finished = enter(&mut store, &spot("+done", "finished", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&finished), ["done", "drop", "edit", "copy", "every"], "a finished item should not offer today");
        let titles: Vec<&str> = finished["update"]["ids"]["items"]["data"]["src"].as_array().unwrap().iter().map(|row| row["title.text"].as_str().unwrap()).collect();
        assert_eq!(titles[0], "Reopen", "a finished item should offer Reopen");
    }

    #[test]
    fn a_dropped_item_is_listed_under_its_own_flag_and_restored_from_its_menu() {
        let mut store = store("restore");
        store.items[4].drop_it();
        let listed = typed(&store, &spot("+dropped", "", "", ""), day(TODAY)).unwrap();
        assert_eq!((uids(&listed), text_of(&listed, "status")), (vec!["tap".to_string()], "1 found  ·  Dropped"), "+dropped should list what was dropped");
        let menu = enter(&mut store, &spot("+dropped", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&menu), ["restore", "edit", "copy", "every"], "a dropped item should offer Restore first");
        let restored = enter(&mut store, &spot("", "restore", "one:tap", "+dropped"), day(TODAY)).unwrap();
        assert_eq!((text_of(&restored, "notice"), store.items[4].status, uids(&restored).len()), ("Restored: task tap", Status::Open, 0), "Restore should reopen the item and take it off the dropped list");
    }

    #[test]
    fn everything_dropped_can_be_restored_at_once() {
        let mut store = store("restoreall");
        store.items[3].drop_it();
        store.items[4].drop_it();
        let menu = all(&store, &spot("+dropped #home", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&menu, "all-restore")["title.text"], "Restore: 2 items", "⌘⇧↩ on dropped items should offer to restore them");
        assert!(!uids(&menu).iter().any(|uid| ["all-done", "all-drop", "all-today"].contains(&uid.as_str())), "what is only for open items should not be offered");
        let restored = enter(&mut store, &spot("", "all-restore", "all", "+dropped #home"), day(TODAY)).unwrap();
        assert_eq!((text_of(&restored, "notice"), store.items[3].done, store.items[4].is_open()), ("Restored: 2 items", None, true), "the batch should reopen every dropped item listed");
    }

    #[test]
    fn the_dropped_list_is_offered_with_the_other_lists() {
        let store = store("droppedflag");
        let flags = typed(&store, &spot("+", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&flags)[4], "put:+dropped", "+ should offer the dropped list after the others");
        let said = enter(&mut store_with_a_dropped_tap(), &spot("", "drop", "one:picked", ""), day(TODAY)).unwrap();
        assert_eq!(text_of(&said, "notice"), "Dropped: task picked  ·  +dropped lists it", "dropping should say where the item went");
    }

    fn store_with_a_dropped_tap() -> Store {
        let mut store = store("droppedtap");
        store.items[4].drop_it();
        store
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
        assert_eq!(Store::open(store.dir.clone(), store.now, store.starts).unwrap().items, store.items, "picking should save the file");
    }

    #[test]
    fn shift_enter_opens_the_menu_for_everything_listed() {
        let store = store("shift");
        for action in [all(&store, &spot("task", "tap", "", ""), day(TODAY)).unwrap()] {
            let expected = ["all-today", "all-untoday", "all-done", "all-drop", "edit-all", "copy-all", "pdf", "md", "org", "view:stats", "view:board", "view:timeline", "view:glance", "view:time", "view:next"];
            assert_eq!(uids(&action), expected, "⌘⇧↩ should list the batch actions that fit, then edit, copy, exports and views");
            assert_eq!(action["variables"], json!({ "view": "all", "back": "task" }), "⌘⇧↩ should remember the search without the line break");
            assert_eq!(text_of(&action, "query"), "", "⌘⇧↩ should clear the field, line break included");
        }
        let titles = all(&store, &spot("task", "", "", ""), day(TODAY)).unwrap();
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
    fn a_view_name_typed_whole_is_the_first_row_and_roughly_typed_follows_the_items() {
        let mut store = store("offers");
        store.items.push(task("stamps", &["home"], "2026-11-06"));
        store.items[5].text = "stats for the club".into();
        let whole = typed(&store, &spot("stats", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&whole), ["view:stats", "stamps"], "a whole view name should lead the list and suppress capture");
        let rough = typed(&store, &spot("sta", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&rough), ["stamps", "view:stats", CAPTURE, START_LINE], "a roughly typed view name should follow the items");
        let help = typed(&store, &spot("?", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&help), ["view:help"], "? should offer the help");
    }

    #[test]
    fn help_lists_the_guide_and_the_views_and_narrows() {
        let mut store = store("help");
        let action = enter(&mut store, &spot("?", "view:help", "", ""), day(TODAY)).unwrap();
        let listed = uids(&action);
        assert_eq!(listed.len(), guide::TOPICS.len() + 6, "help should list every guide line and the six views");
        assert_eq!(&listed[listed.len() - 6..], ["view:stats", "view:board", "view:timeline", "view:glance", "view:time", "view:next"], "help should end with the views");
        assert_eq!((action["variables"].clone(), text_of(&action, "query")), (json!({ "view": "help", "back": "" }), ""), "help should be a view with an empty line");
        let narrowed = typed(&store, &spot("fills unclaimed", "", "help", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&narrowed), [format!("article:{}", topic_number("lunch 30"))], "typing in help should narrow its rows by what they say, not only by their titles");
        assert_eq!(row(&narrowed, &uids(&narrowed)[0])["d_keys"], HELP_KEYS, "a guide line should say that ↩ opens its article");
        let opened = enter(&mut store, &spot("", "view:board", "help", ""), day(TODAY)).unwrap();
        assert_eq!(opened["variables"], json!({ "view": "board", "back": "" }), "↩ on a view row in help should open it");
    }

    fn topic_number(title_start: &str) -> usize {
        guide::TOPICS.iter().position(|topic| keys::spell(topic.title).starts_with(title_start)).unwrap()
    }

    #[test]
    fn enter_on_a_guide_line_opens_its_article_over_the_line_as_it_is() {
        let mut store = store("article");
        let undo = format!("article:{}", topic_number("undo"));
        for (view, typed, opened_from) in [("help", "undo", "from:help"), ("help", "", "from:help"), ("", "? undo", "")] {
            let opened = enter(&mut store, &spot(typed, &undo, view, ""), day(TODAY)).unwrap();
            let ids = &opened["update"]["ids"];
            assert_eq!(opened["variables"], json!({ "view": undo, "back": opened_from }), "↩ on a guide line in {view:?} should open its article and remember where from");
            assert_eq!((ids["items"]["hidden"].clone(), ids["canvas"]["opacity"].clone()), (json!(true), json!(1.0)), "an article should hide the list and show the canvas");
            let page = ids["canvas"]["text"].as_str().unwrap();
            assert!(page.contains("<h2>undo</h2>") && page.contains("<h3>Examples</h3>") && page.contains("<code>undo ↩</code>"), "the article should show the topic with its examples: {page}");
            assert_eq!(ids["query"], json!({ "placeholder": ARTICLE_HINT }), "an article should leave the typed line alone and only say what typing does");
            assert_eq!((text_of(&opened, "d_title"), text_of(&opened, "status")), ("undo", "Help  ·  undo"), "the pane and the status should name the topic");
        }
    }

    #[test]
    fn an_article_goes_back_to_where_it_was_opened() {
        let store = store("article-back");
        let from_help = leave(&store, &spot("undo", "", "article:3", "from:help"), day(TODAY));
        assert_eq!((from_help["variables"].clone(), text_of(&from_help, "query"), uids(&from_help)[0].clone()), (json!({ "view": "help", "back": "" }), "undo", format!("article:{}", topic_number("undo"))), "⌃[ should return to the help, narrowed as before");
        assert!(uids(&from_help).len() < guide::TOPICS.len(), "the help should still be narrowed by the line");
        let from_list = leave(&store, &spot("? undo", "", "article:3", ""), day(TODAY));
        assert_eq!((from_list["variables"].clone(), text_of(&from_list, "query")), (json!({ "view": "", "back": "" }), "? undo"), "⌃[ should return to the list with the line that asked");
    }

    #[test]
    fn typing_over_an_article_searches_again_where_it_was_opened() {
        let store = store("article-typed");
        let in_help = typed(&store, &spot("retag", "", "article:3", "from:help"), day(TODAY)).unwrap();
        assert_eq!((in_help["variables"].clone(), uids(&in_help)), (json!({ "view": "help", "back": "" }), vec![format!("article:{}", topic_number("⌘⇧↩ in time"))]), "typing over an article opened in the help should narrow the help again");
        assert_eq!(in_help["update"]["ids"]["query"], json!({ "placeholder": HELP_HINT }), "the field should get the help's hint back and keep its text");
        let in_list = typed(&store, &spot("task", "", "article:3", ""), day(TODAY)).unwrap();
        assert_eq!((in_list["variables"].clone(), in_list["update"]["ids"]["canvas"]["opacity"].clone()), (json!({ "view": "", "back": "" }), json!(0.0)), "typing over an article opened from the list should search the items again");
        assert!(uids(&in_list).contains(&"tap".to_string()), "and the items found should be listed");
    }

    #[test]
    fn an_article_ignores_enter_the_menu_for_all_and_unknown_numbers() {
        let mut store = store("article-inert");
        assert_eq!(enter(&mut store, &spot("undo", "", "article:3", "from:help"), day(TODAY)).unwrap(), settled(), "↩ inside an article should do nothing");
        assert_eq!(all(&store, &spot("undo", "", "article:3", "from:help"), day(TODAY)).unwrap(), json!({}), "⌘⇧↩ inside an article should do nothing");
        assert!(enter(&mut store, &spot("", "article:999", "help", ""), day(TODAY)).is_err(), "an article that does not exist should be refused");
        let menu = enter(&mut store, &spot("", "article:3", "all", ""), day(TODAY));
        assert!(menu.map(|action| action["update"]["ids"]["canvas"]["text"].is_null()).unwrap_or(true), "only the list and the help should open articles");
    }

    #[test]
    fn every_guide_line_opens_an_article() {
        let mut store = store("articles");
        for number in 0..guide::TOPICS.len() {
            let opened = enter(&mut store, &spot("", &format!("article:{number}"), "help", ""), day(TODAY)).unwrap();
            let page = opened["update"]["ids"]["canvas"]["text"].as_str().unwrap();
            assert!(page.contains(&html::escaped(&keys::spell(guide::TOPICS[number].title))), "article {number} should be about its own topic");
        }
    }

    #[test]
    fn help_with_a_term_explains_it_above_the_usual_rows() {
        let store = store("help-term");
        for asked in ["? undo", "help undo", "HELP  Undo"] {
            let action = typed(&store, &spot(asked, "", "", ""), day(TODAY)).unwrap();
            let listed = uids(&action);
            assert_eq!(listed[0], format!("article:{}", topic_number("undo")), "{asked:?} should lead with the help on undo");
            assert_eq!(&listed[listed.len() - 2..], [CAPTURE, START_LINE], "{asked:?} should still end with capture and start rows");
        }
        let view = typed(&store, &spot("? glance", "", "", ""), day(TODAY)).unwrap();
        assert!(uids(&view).contains(&"view:glance".to_string()), "help on a view should offer the view itself");
    }

    #[test]
    fn a_task_that_begins_with_help_is_still_a_task() {
        let mut store = store("help-task");
        let action = typed(&store, &spot("help sara with jokes", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action), [CAPTURE, START_LINE], "words that no help line explains should list no help");
        assert_eq!(row(&action, CAPTURE)["title.text"], "Capture: help sara with jokes", "the whole line should be offered as a new item");
        enter(&mut store, &spot("help sara with jokes", CAPTURE, "", ""), day(TODAY)).unwrap();
        assert_eq!(store.items.last().map(|item| item.text.as_str()), Some("help sara with jokes"), "↩ should capture it with help in its text");
        let found = typed(&store, &spot("help sara", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&found)[0], store.items.last().unwrap().id, "and it should be found again by those words");
    }

    #[test]
    fn board_and_timeline_draw_on_the_canvas_and_follow_the_line() {
        let mut store = store("canvas");
        for (name, home, work) in [("board", "#home", "#work"), ("timeline", r#""name":"home""#, r#""name":"work""#)] {
            let opened = enter(&mut store, &spot(name, &format!("view:{name}"), "", ""), day(TODAY)).unwrap();
            let ids = &opened["update"]["ids"];
            assert_eq!((ids["items"]["hidden"].clone(), ids["canvas"]["opacity"].clone()), (json!(true), json!(1.0)), "{name} should hide the list and show the canvas");
            assert!(ids["canvas"]["text"].as_str().unwrap().contains(home), "{name} should draw the areas");
            let filtered = typed(&store, &spot("#w", "", name, ""), day(TODAY)).unwrap();
            let page = filtered["update"]["ids"]["canvas"]["text"].as_str().unwrap();
            assert!(page.contains(work) && !page.contains(home), "typing in {name} should filter it");
            let left = leave(&store, &spot("#w", "", name, ""), day(TODAY));
            assert_eq!((left["variables"].clone(), text_of(&left, "query")), (json!({ "view": "", "back": "" }), "#w"), "⎋ in {name} should return to the list with the same filter");
        }
    }

    fn timeline_page(answer: &Value) -> &str {
        answer["update"]["ids"]["canvas"]["text"].as_str().unwrap()
    }

    #[test]
    fn a_drag_on_the_timeline_moves_the_days_and_the_page_comes_back_looking_the_same() {
        let mut store = store("timelinedrag");
        let url = "about:blank?ariadne-drop=7&look=%7B%22ppm%22%3A0.5%7D&item=overdue&start=2026-11-10&due=2026-12-04";
        let answer = moved(&mut store, url, &spot("#admin\n", "", "timeline", ""), "", day(TODAY)).unwrap();
        let moved_item = store.items.iter().find(|item| item.id == "overdue").unwrap();
        assert_eq!((moved_item.start, moved_item.due), (Some(day("2026-11-10")), Some(day("2026-12-04"))), "the drag should set the start and the due day");
        assert_eq!((text_of(&answer, "notice"), answer["variables"].clone()), ("Moved: task overdue  ·  starts 2026-11-10  ·  due 2026-12-04", json!({ "dropped": "7" })), "the drag should be told and counted as acted on");
        let page = timeline_page(&answer);
        assert!(page.contains(r#""begins":"2026-11-10""#) && page.contains(r#""due":"2026-12-04""#) && !page.contains(r#""name":"home""#), "the page should come back with the new days, inside the line's filter");
        assert!(page.contains(r#""look":"{\"ppm\":0.5}""#), "the page should be told how it was looking, to look the same again");
        assert_eq!(Store::open(store.dir.clone(), store.now, store.starts).unwrap().items, store.items, "the move should be saved");
        assert_eq!(moved(&mut store, url, &spot("", "", "timeline", ""), "7", day(TODAY)).unwrap(), nothing_to_do(), "the same drag should not be acted on twice");
    }

    #[test]
    fn a_bar_dropped_in_another_row_of_the_timeline_changes_its_area() {
        let mut store = store("timelineretag");
        let url = "about:blank?ariadne-drop=9&item=tap&retag=1&from=home&to=admin";
        let answer = moved(&mut store, url, &spot("", "", "timeline", ""), "", day(TODAY)).unwrap();
        let areas: Vec<&String> = store.items.iter().find(|item| item.id == "tap").unwrap().areas.iter().collect();
        assert_eq!((areas, text_of(&answer, "notice")), (vec![&"admin".to_string()], "Moved to #admin: task tap"), "the drop should swap the area and say so");
        assert!(timeline_page(&answer).contains(r#""areas":["admin"],"begins":"2026-11-05""#), "the page should come back with the item in its new row");
        assert_eq!(Store::open(store.dir.clone(), store.now, store.starts).unwrap().items, store.items, "the new area should be saved");
    }

    #[test]
    fn a_drag_that_cannot_be_is_refused_and_says_why() {
        let mut store = store("timelinebad");
        let before = store.items.clone();
        let answer = moved(&mut store, "about:blank?ariadne-drop=8&item=overdue&start=2026-12-24", &spot("", "", "timeline", ""), "", day(TODAY)).unwrap();
        assert_eq!((text_of(&answer, "notice"), answer["update"]["ids"]["notice"]["colour"].as_str()), ("An item cannot start after it is due", Some("systemRedColor")), "a start after the due day should be refused in red");
        assert_eq!(store.items, before, "a refused drag should change nothing");
        assert!(timeline_page(&answer).contains("ARIADNE_TIMELINE"), "the timeline should be drawn again, since the page has left it");
    }

    #[test]
    fn a_double_click_on_the_timeline_opens_the_edit_sheet_and_saving_leads_back() {
        let mut store = store("timelineedit");
        let opened = moved(&mut store, "about:blank?ariadne-drop=9&item=tap&edit=1", &spot("#h\n", "", "timeline", ""), "8", day(TODAY)).unwrap();
        assert_eq!((opened["sheet"]["id"].as_str(), opened["variables"].clone()), (Some(draft::SHEET), json!({ draft::BACK: "from:timeline #h", "dropped": "9" })), "a double click should open the edit sheet and remember the timeline's filter");
        let saved = draft::saved(&mut store, "tap", "Fix the tap #home start:2026-12-01", "from:timeline #h", day(TODAY));
        assert_eq!((saved["variables"]["view"].as_str(), text_of(&saved, "query")), (Some("timeline"), "#h"), "saving should lead back to the timeline with its filter");
        assert!(timeline_page(&saved).contains(r#""begins":"2026-12-01""#), "the timeline should show the start day typed in the sheet");
    }

    #[test]
    fn the_timeline_takes_a_window_word_and_steps_from_this_month_without_one() {
        let store = store("timelinestep");
        let asked = open_view(&store, "timeline", "week #home", day(TODAY)).unwrap();
        let page = timeline_page(&asked);
        assert!(page.contains(r#""window":["#) && page.contains(r#""name":"home""#) && !page.contains(r#""name":"work""#), "a window word should tell the page where to look and leave the rest as the filter");
        assert!(timeline_page(&open_view(&store, "timeline", "#home", day(TODAY)).unwrap()).contains(r#""window":null"#), "without a window word the page should keep looking where it was");
        for (typed, by, line) in [("", -1, "lastmonth"), ("#home", 1, "2026-12 #home"), ("week #home", -1, "lastweek #home")] {
            let stepped = step(&store, &spot(typed, "", "timeline", ""), by, day(TODAY)).unwrap();
            assert_eq!((stepped["variables"]["line"].as_str(), text_of(&stepped, "query")), (Some(line), line), "a step from {typed:?} should put {line:?} in the line");
        }
        assert!(asked["update"]["ids"]["query"]["placeholder"].as_str().is_some_and(|hint| hint.contains("drag a bar to another row")), "the timeline's hint should mention dragging");
    }

    fn areas_of(store: &Store, id: &str) -> Vec<String> {
        store.items.iter().find(|item| item.id == id).unwrap().areas.iter().cloned().collect()
    }

    #[test]
    fn a_drop_on_the_board_is_saved_and_the_board_is_drawn_again() {
        let mut store = store("drop");
        let url = "about:blank?ariadne-drop=7&at=90&item=tap&from=home&under=&to=work&into=&before=picked";
        let answer = moved(&mut store, url, &spot("#w\n", "", "board", ""), "", day(TODAY)).unwrap();
        let page = answer["update"]["ids"]["canvas"]["text"].as_str().unwrap();
        assert_eq!((areas_of(&store, "tap"), text_of(&answer, "notice")), (vec!["work".to_string()], "Moved to #work: task tap"), "a drop should move the card and say so");
        assert!(page.find("data-id=\"tap\"") < page.find("data-id=\"picked\"") && !page.contains("#home"), "the board should come back with the card where it was dropped, inside the line's filter");
        assert!(page.contains("scrollTo(0, 90)"), "the board should come back where it was scrolled to");
        assert_eq!(answer["variables"], json!({ "dropped": "7" }), "the drop's stamp should be remembered");
        let reloaded = Store::open(store.dir.clone(), store.now, store.starts).unwrap();
        assert_eq!(areas_of(&reloaded, "tap"), ["work"], "a drop should be written to the file");
    }

    #[test]
    fn only_a_new_drop_on_the_board_is_acted_on() {
        let drop = "about:blank?ariadne-drop=7&item=tap&from=home&under=&to=work&into=&before=";
        let cases = [
            ("a page that is no drop", "about:blank", "board", ""),
            ("a page of another site", "https://example.com/?item=tap&to=work", "board", ""),
            ("a drop that was already acted on", drop, "board", "7"),
            ("a drop while another view is drawn", drop, "glance", ""),
        ];
        for (name, url, view, last) in cases {
            let mut store = store("nodrop");
            let answer = moved(&mut store, url, &spot("", "", view, ""), last, day(TODAY)).unwrap();
            assert_eq!((answer, areas_of(&store, "tap")), (json!({}), vec!["home".to_string()]), "{name} should change nothing and draw nothing");
        }
    }

    #[test]
    fn a_drop_that_fails_draws_the_board_as_it_is_and_says_why() {
        let mut store = store("baddrop");
        let url = "about:blank?ariadne-drop=8&item=tap&from=home&under=&to=home&into=idea&before=";
        let answer = moved(&mut store, url, &spot("", "", "board", ""), "7", day(TODAY)).unwrap();
        assert_eq!(answer["update"]["ids"]["notice"], json!({ "text": "That project is not in the file any more", "colour": "systemRedColor" }), "a refused drop should say why in red");
        assert!(answer["update"]["ids"]["canvas"]["text"].as_str().is_some_and(|page| page.contains("data-id=\"tap\"")), "the board should be drawn again, since the page has left it");
        assert_eq!(store.items.iter().find(|item| item.id == "tap").unwrap().project, None, "a refused drop should leave the item alone");
    }

    #[test]
    fn a_double_click_on_the_board_opens_the_edit_sheet_over_it_and_saving_leads_back() {
        let mut store = store("boardedit");
        let opened = moved(&mut store, "about:blank?ariadne-drop=9&at=30&item=tap&edit=1", &spot("#h\n", "", "board", ""), "8", day(TODAY)).unwrap();
        assert_eq!((opened["sheet"]["id"].as_str(), opened["variables"].clone()), (Some(draft::SHEET), json!({ draft::BACK: "from:board #h", "dropped": "9" })), "a double click should open the edit sheet, remember the board's filter and count as acted on");
        assert!(opened["sheet"]["root"]["components"].as_array().unwrap().iter().any(|part| part["text"] == "task tap #home"), "the sheet's field should hold the card");
        assert!(opened["update"]["ids"]["canvas"]["text"].as_str().is_some_and(|page| page.contains("data-id=\"tap\"")), "the board should be drawn again behind the sheet, since the page has left it and ⎋ only closes the sheet");
        assert_eq!((text_of(&opened, "notice"), opened.pointer("/update/ids/query")), ("", None), "the board's notice should be clear and its line untouched");
        let saved = draft::saved(&mut store, "tap", "Fix the tap #home", "from:board #h", day(TODAY));
        let page = saved["update"]["ids"]["canvas"]["text"].as_str().unwrap_or_default();
        assert_eq!((saved["variables"]["view"].as_str(), text_of(&saved, "query"), text_of(&saved, "notice")), (Some("board"), "#h", "Saved: Fix the tap"), "saving should lead back to the board with its filter and say what was saved");
        assert!(page.contains("</span>Fix the tap</div>"), "the board should show the new text");
    }

    #[test]
    fn a_double_click_on_a_card_that_is_gone_draws_the_board_and_says_so() {
        let mut store = store("boardeditgone");
        let answer = moved(&mut store, "about:blank?ariadne-drop=9&item=ghost&edit=1", &spot("", "", "board", ""), "", day(TODAY)).unwrap();
        assert_eq!((answer["update"]["ids"]["notice"]["colour"].as_str(), answer["variables"].clone()), (Some("systemRedColor"), json!({ "dropped": "9" })), "an edit that cannot open should say why in red and stay on the board");
        assert!(answer["update"]["ids"]["canvas"]["text"].as_str().is_some_and(|page| page.contains("data-id=\"tap\"")), "the board should be drawn again, since the page has left it");
    }

    #[test]
    fn the_board_says_in_the_line_that_its_cards_can_be_dragged() {
        let store = store("boardhint");
        let opened = open_view(&store, "board", "", day(TODAY)).unwrap();
        assert!(opened["update"]["ids"]["query"]["placeholder"].as_str().is_some_and(|hint| hint.contains("drag a card to move it, double-click it to edit")), "the board's hint should mention dragging and editing");
    }

    #[test]
    fn stats_keep_the_list_and_fill_the_side_pane_for_the_filter() {
        let mut store = store("stats");
        let opened = enter(&mut store, &spot("stats", "view:stats", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&opened), ["overdue", "picked", "tap", "idea"], "stats should list every open item");
        let filtered = typed(&store, &spot("#home", "", "stats", ""), day(TODAY)).unwrap();
        let rows = filtered["update"]["ids"]["areastats"]["data"]["src"].as_array().unwrap();
        let headings: Vec<&str> = rows.iter().filter(|row| row.get("abar.progress").is_none()).map(|row| row["aname.text"].as_str().unwrap()).collect();
        assert_eq!(headings, ["OPEN BY AREA", "OPEN BY KIND", "OPEN BY DUE DATE", "DONE PER WEEK", "OLDEST OPEN"], "stats should fill every section");
        assert_eq!(rows[1]["acount.text"], "2", "stats should count only what the filter lists");
        let menu = enter(&mut store, &spot("#home", "tap", "stats", ""), day(TODAY)).unwrap();
        assert_eq!(menu["variables"], json!({ "view": "one:tap", "back": "from:stats #home" }), "↩ on an item in stats should open its menu and remember stats");
    }

    #[test]
    fn views_open_from_the_batch_menu_with_its_search() {
        let mut store = store("these");
        let action = enter(&mut store, &spot("", "view:board", "all", "#home"), day(TODAY)).unwrap();
        assert_eq!((action["variables"].clone(), text_of(&action, "query")), (json!({ "view": "board", "back": "" }), "#home"), "Board of these should open the board with the search as its filter");
        let batch = all(&store, &spot("#home", "", "board", ""), day(TODAY)).unwrap();
        assert_eq!(batch["variables"], json!({ "view": "all", "back": "#home +all" }), "⌘⇧↩ in a view should open the batch menu for every open item of its filter");
    }

    #[test]
    fn edit_opens_a_sheet_over_the_menu_and_leaves_the_panel_as_it_is() {
        let mut store = store("edit");
        let opened = enter(&mut store, &spot("", "edit", "one:tap", "task"), day(TODAY)).unwrap();
        assert_eq!((opened["sheet"]["id"].as_str(), opened["variables"].clone()), (Some(draft::SHEET), json!({ draft::BACK: "task" })), "Edit… should open the sheet and remember the search to return to");
        assert!(opened.pointer("/update/ids/query").is_none() && opened.pointer("/update/ids/items").is_none(), "the panel's own line and list should stay as they are behind the sheet");
    }

    #[test]
    fn edit_all_applies_one_patch_to_everything_listed() {
        let mut store = store("editall");
        let opened = enter(&mut store, &spot("", "edit-all", "all", "#home"), day(TODAY)).unwrap();
        assert_eq!((opened["variables"].clone(), uids(&opened)), (json!({ "view": "editall", "back": "#home" }), vec![NOTHING.to_string()]), "Edit all… should wait for a change to be typed");
        let preview = typed(&store, &spot("#deep -#home due:+2", NOTHING, "editall", "#home"), day(TODAY)).unwrap();
        let row = &preview["update"]["ids"]["items"]["data"]["src"][0];
        assert_eq!((row["title.text"].as_str().unwrap(), row["meta.text"].as_str().unwrap()), ("Change 2 items", "add #deep  ·  remove #home  ·  due 2026-12-01"), "typing should preview the patch");
        let saved = enter(&mut store, &spot("#deep -#home due:+2", SAVE, "editall", "#home"), day(TODAY)).unwrap();
        let areas: Vec<Vec<&str>> = [2, 4].map(|index| store.items[index].areas.iter().map(String::as_str).collect()).into();
        assert_eq!(areas, [vec!["deep"], vec!["deep"]], "the patch should retag every listed item");
        assert_eq!(store.items[1].areas.iter().next().map(String::as_str), Some("admin"), "the patch should leave other items alone");
        assert_eq!(text_of(&saved, "notice"), "Changed 2 items: add #deep  ·  remove #home  ·  due 2026-12-01", "saving should report the patch");
    }

    #[test]
    fn copy_their_text_copies_one_line_per_item() {
        let mut store = store("copyall");
        let action = enter(&mut store, &spot("", "copy-all", "all", "#home"), day(TODAY)).unwrap();
        assert_eq!(action["copy"], json!({ "type": "text", "src": "task tap\ntask idea" }), "Copy their text should join the listed items");
    }

    #[test]
    fn a_line_break_in_the_line_is_return() {
        let cases = [
            ("task\n", "tap", "", "", "↩ on an item should open its menu"),
            ("\n", "view:glance", "all", "task", "↩ in the menu for everything listed should open the view it is on"),
            ("\n", "all-done", "all", "task", "↩ on a batch entry should do it"),
            ("\n", "today", "one:tap", "task", "↩ in an item's menu should do the entry it is on"),
        ];
        for (line, selected, view, back, why) in cases {
            let unbroken = line.replace('\n', "");
            let returned = enter(&mut store("break-enter"), &spot(&unbroken, selected, view, back), day(TODAY)).unwrap();
            let edited = edited(&mut store("break-enter"), &spot(line, selected, view, back), day(TODAY)).unwrap();
            assert_eq!((&edited["variables"], uids_or_none(&edited)), (&returned["variables"], uids_or_none(&returned)), "{why}");
            assert!(!text_of(&edited, "query").contains('\n'), "the line break should be taken out of the line");
        }
    }

    #[test]
    fn an_edit_without_a_line_break_or_tab_only_narrows_the_list() {
        let mut store = store("edited");
        let cases = [("task", "tap", "", "", "typing should list what it finds"), ("#h\t", "", "", "", "a tab should extend the line")];
        for (line, selected, view, back, why) in cases {
            let spot = spot(line, selected, view, back);
            assert_eq!(edited(&mut store, &spot, day(TODAY)).unwrap(), typed(&store, &spot, day(TODAY)).unwrap(), "{why}");
        }
    }

    #[test]
    fn a_begun_command_word_is_offered_to_complete() {
        let mut fresh = store("commandput");
        let store = store("commandwords");
        for (line, word) in [("bu", "budget"), ("budg", "budget"), ("un", "undo"), ("nu", "nudges"), ("nudg", "nudges"), ("ba", "bar"), ("de", "demo"), ("dem", "demo")] {
            let rows = typed(&store, &spot(line, "", "", ""), day(TODAY)).unwrap();
            assert!(uids(&rows).contains(&format!("put:{word}")), "{line:?} should offer {word}, got {:?}", uids(&rows));
            assert!(uids(&rows).contains(&CAPTURE.to_string()), "{line:?} should stay capturable as an item");
        }
        for line in ["b", "budget", "bar", "bark", "bu now", "undo", "d", "demo", "demolish"] {
            let rows = typed(&store, &spot(line, "", "", ""), day(TODAY)).unwrap();
            assert!(!uids(&rows).iter().any(|uid| COMMANDS.iter().any(|(word, ..)| *uid == format!("put:{word}"))), "{line:?} should offer no command word, got {:?}", uids(&rows));
        }
        let completed = enter(&mut fresh, &spot("bu", "put:budget", "", ""), day(TODAY)).unwrap();
        assert_eq!(text_of(&completed, "query"), "budget ", "↩ on the offer should complete the word");
        let extended = tab(&store, &spot("un", "put:undo", "", ""), day(TODAY)).unwrap();
        assert_eq!((text_of(&extended, "query"), uids(&extended)), ("undo ", vec![NOTHING.to_string()]), "⇥ should complete it too, and the command's own row should follow");
    }

    #[test]
    fn the_hint_shows_only_over_an_empty_line() {
        let update = |ids: Value| json!({ "update": { "ids": ids } });
        let cases = [
            (update(json!({ "query": { "text": "", "placeholder": "Search" } })), Some("old"), json!({ "query": { "text": "" }, "hint": { "text": "Search", "hidden": false } }), "a view's placeholder should become the hint, shown over the line it empties"),
            (update(json!({ "query": { "text": "#work ", "placeholder": "Search" } })), Some(""), json!({ "query": { "text": "#work " }, "hint": { "text": "Search", "hidden": true } }), "the hint should hide under a line the answer fills"),
            (update(json!({ "query": { "placeholder": "Read" } })), Some("tap"), json!({ "hint": { "text": "Read", "hidden": true } }), "a placeholder alone should leave the line untouched"),
            (update(json!({ "notice": { "text": "" } })), Some(""), json!({ "notice": { "text": "" }, "hint": { "hidden": false } }), "the hint should come back when the line is emptied by hand"),
            (update(json!({ "notice": { "text": "" } })), Some("t\n"), json!({ "notice": { "text": "" }, "hint": { "hidden": true } }), "the hint should hide under what is typed"),
            (update(json!({ "notice": { "text": "" } })), Some("\t"), json!({ "notice": { "text": "" }, "hint": { "hidden": false } }), "a lone tab or line break should not count as a typed line"),
            (update(json!({ "status": { "text": "9:00" } })), None, json!({ "status": { "text": "9:00" } }), "an answer that knows nothing of the line should leave the hint alone"),
        ];
        for (answer, typed, expected, why) in cases {
            assert_eq!(with_hint(answer, typed)["update"]["ids"], expected, "{why}");
        }
        assert_eq!(with_hint(json!({ "finish": {} }), Some("")), json!({ "finish": {} }), "an answer that updates nothing should stay as it is");
    }

    #[test]
    fn views_set_the_line_placeholder() {
        let mut store = store("hints");
        let placeholder = |action: &Value| action["update"]["ids"]["query"]["placeholder"].as_str().unwrap().to_string();
        let menu = enter(&mut store, &spot("", "tap", "", ""), day(TODAY)).unwrap();
        let back = leave(&store, &spot("", "", "one:tap", ""), day(TODAY));
        assert_eq!([placeholder(&menu), placeholder(&back)], [MENU_HINT, SEARCH_HINT], "each view should say what the line is for");
    }

    fn clocked(name: &str, entries: &[(&str, Target)]) -> Store {
        let mut store = store(name);
        for (time, target) in entries {
            let at = day(TODAY).and_hms_opt(time[..2].parse().unwrap(), time[3..].parse().unwrap(), 0).unwrap();
            store.journal.record(at, target.clone(), at);
        }
        store
    }

    fn row<'a>(action: &'a Value, uid: &str) -> &'a Value {
        let rows = action["update"]["ids"]["items"]["data"]["src"].as_array().unwrap();
        rows.iter().find(|row| row["uid"] == uid).unwrap_or_else(|| panic!("no row {uid}"))
    }

    fn line(text: &str) -> Target {
        Target::Line(text.to_string())
    }

    fn item(id: &str) -> Target {
        Target::Item(id.to_string())
    }

    #[test]
    fn the_running_task_and_the_one_before_lead_the_home_list() {
        let store = clocked("running", &[("13:00", line("mail #work")), ("14:20", item("tap"))]);
        let action = start(&store, "", day(TODAY));
        assert_eq!(uids(&action), [CLOCK, "line:mail #work", "picked", "view:next"], "the home list should start with the running task and the previous one");
        let running = row(&action, CLOCK);
        assert_eq!((running["title.text"].as_str().unwrap(), running["meta.text"].as_str().unwrap()), ("▶ task tap", "↩ stops it  ·  0:40 since 14:20"), "the running row should say what runs and for how long");
        assert_eq!(row(&start(&store, "+sug", day(TODAY)), "tap")["meta.text"], "▶ 0:40 since 14:20  ·  #home  ·  oldest in #home", "the running item should be marked where it is listed");
        assert_eq!(text_of(&action, "o_clock"), "▶ task tap · 0:40 since 14:20  ·  2:00 logged today", "the overview should show the clock");
    }

    #[test]
    fn a_previous_item_is_listed_once_with_why() {
        let store = clocked("previous", &[("13:00", item("tap")), ("14:20", line("mail"))]);
        let action = start(&store, "", day(TODAY));
        assert_eq!(uids(&action), [CLOCK, "tap", "picked", "view:next"], "a previous item should lead the list, above today's picks");
        assert_eq!(row(&action, "tap")["meta.text"], "#home  ·  the clock was on it from 13:00", "the previous item should say why it is on top");
    }

    #[test]
    fn enter_on_the_running_row_stops_the_clock() {
        let mut store = clocked("stop", &[("14:20", item("tap"))]);
        let action = enter(&mut store, &spot("", CLOCK, "", ""), day(TODAY)).unwrap();
        assert_eq!(text_of(&action, "notice"), "Stopped task tap · 0:40", "stopping should report what ran and how long");
        assert_eq!(store.journal.running(store.now), None, "nothing should run after stopping");
    }

    #[test]
    fn starting_from_an_item_menu_switches_the_clock_and_picks_the_item() {
        let mut store = clocked("switch", &[("14:20", line("mail"))]);
        let menu = enter(&mut store, &spot("task", "tap", "", ""), day(TODAY)).unwrap();
        let start_entry = row(&menu, "start");
        assert_eq!((start_entry["title.text"].as_str().unwrap(), start_entry["meta.text"].as_str().unwrap()), ("Start the clock", "from now  ·  ends mail at 15:00"), "the first entry should start the clock and say what it ends");
        let action = enter(&mut store, &spot("", "start", "one:tap", "task"), day(TODAY)).unwrap();
        assert_eq!(store.journal.running(store.now).map(|block| block.target), Some(item("tap")), "starting should switch the clock to the item");
        assert!(store.items[4].is_picked_for(day(TODAY)), "starting should put the item on today's list");
        assert_eq!(text_of(&action, "notice"), "task tap from 15:00", "starting should report what it did as the panel closes");
    }

    #[test]
    fn a_time_at_the_end_of_the_search_backfills_the_start() {
        let mut store = clocked("backfill", &[("13:00", line("mail"))]);
        let found = typed(&store, &spot("tap 14:05", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&found)[0], "tap", "a trailing time should not be part of the search");
        let menu = enter(&mut store, &spot("tap 14:05", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&menu, "start")["meta.text"], "from 14:05  ·  ends mail at 14:05", "the start entry should carry the typed time");
        enter(&mut store, &spot("", "start", "one:tap", "tap 14:05"), day(TODAY)).unwrap();
        let started = store.journal.transitions.last().unwrap();
        assert_eq!((started.at.format("%H:%M").to_string(), started.target.clone()), ("14:05".to_string(), item("tap")), "starting should record the typed time");
    }

    #[test]
    fn a_time_that_has_not_happened_cannot_start_the_clock() {
        let mut store = store("future");
        let menu = enter(&mut store, &spot("tap 18:00", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!((uids(&menu)[0].as_str(), row(&menu, NOTHING)["meta.text"].as_str().unwrap()), (NOTHING, "18:00 has not happened yet · a time first makes a reminder"), "a future time should disable the start entry and point at reminders");
        let free = typed(&store, &spot("coffee 18:00", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&free, NOTHING)["title.text"], "The clock cannot start", "a free line with a future time should not be startable");
    }

    #[test]
    fn the_running_item_offers_stop_and_finishing_it_stops_the_clock() {
        let mut store = clocked("finish", &[("14:20", item("tap"))]);
        let menu = enter(&mut store, &spot("", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!((uids(&menu)[0].as_str(), row(&menu, "stop")["meta.text"].as_str().unwrap()), ("stop", "▶ 0:40 since 14:20"), "the running item's menu should lead with Stop");
        enter(&mut store, &spot("", "done", "one:tap", ""), day(TODAY)).unwrap();
        assert_eq!(store.journal.running(store.now), None, "marking the running item done should stop the clock");
    }

    #[test]
    fn free_text_starts_the_clock_on_a_line_with_a_backfill() {
        let mut store = store("free");
        let offered = typed(&store, &spot("coffee #break -20m", "", "", ""), day(TODAY)).unwrap();
        let start_row = row(&offered, START_LINE);
        assert_eq!((start_row["title.text"].as_str().unwrap(), start_row["meta.text"].as_str().unwrap()), ("Start the clock: coffee #break", "from 14:40"), "plain words should offer to start the clock, with the time read off the end");
        let action = enter(&mut store, &spot("coffee #break -20m", START_LINE, "", ""), day(TODAY)).unwrap();
        let running = store.journal.running(store.now).unwrap();
        assert_eq!((running.target, running.start.format("%H:%M").to_string()), (line("coffee #break"), "14:40".to_string()), "↩ on it should start the line back then");
        assert_eq!(text_of(&action, "notice"), "coffee #break from 14:40", "starting a line should report it");
    }

    #[test]
    fn a_time_at_the_end_puts_start_first_and_leaves_capture_out() {
        let store = store("timed");
        for (asked, expected) in [("coffee", vec![CAPTURE, START_LINE]), ("coffee -20m", vec![START_LINE]), ("coffee 14:30", vec![START_LINE]), ("task -20m", vec!["overdue", "picked", "tap", "idea", START_LINE]), ("mail 23:59", vec![CAPTURE, NOTHING])] {
            let listed = uids(&typed(&store, &spot(asked, "", "", ""), day(TODAY)).unwrap());
            assert_eq!(listed, expected, "{asked:?} should list {expected:?}");
        }
    }

    #[test]
    fn command_return_captures_the_line_whatever_row_is_selected() {
        let mut store = store("keycapture");
        let captured = shortcut(&mut store, CAPTURE, &spot("task #home", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!(text_of(&captured, "notice"), "Captured task “task” in #home", "⌘↩ should capture the line though an item is selected");
        assert_eq!(store.items.len(), 6, "⌘↩ should add one item");
        let empty = shortcut(&mut store, CAPTURE, &spot("", "picked", "", ""), day(TODAY));
        assert_eq!(empty, Err("Type some text to capture".to_string()), "⌘↩ on an empty line should ask for text");
    }

    #[test]
    fn option_return_starts_the_clock_on_the_line_whatever_row_is_selected() {
        let mut store = store("keystart");
        let started = shortcut(&mut store, START_LINE, &spot("coffee #break -20m", "tap", "", ""), day(TODAY)).unwrap();
        let running = store.journal.running(store.now).unwrap();
        assert_eq!((running.target, running.start.format("%H:%M").to_string()), (line("coffee #break"), "14:40".to_string()), "⌥↩ should start the line back then");
        assert_eq!(started, json!({ "finish": { "args": ["coffee #break from 14:40"] } }), "⌥↩ should close the panel and say what started");
    }

    #[test]
    fn option_return_refuses_a_line_the_clock_cannot_start_on() {
        for (asked, problem) in [("", timewords::NEEDS_TEXT), ("-20m", timewords::NEEDS_TEXT), ("mail 23:59", "23:59 has not happened yet · a time first makes a reminder")] {
            let mut store = store("keyrefuse");
            let refused = shortcut(&mut store, START_LINE, &spot(asked, "", "", ""), day(TODAY));
            assert_eq!(refused, Err(problem.to_string()), "⌥↩ on {asked:?} should say {problem:?}");
            assert_eq!(store.journal.running(store.now), None, "⌥↩ on {asked:?} should not start the clock");
        }
    }

    #[test]
    fn the_line_keys_do_nothing_outside_the_list() {
        for (key, view) in [(CAPTURE, "one:tap"), (START_LINE, "one:tap"), (CAPTURE, TIME_VIEW), (START_LINE, EDIT_ALL_VIEW), (CAPTURE, ALL_VIEW)] {
            let mut store = store("keyelsewhere");
            let action = shortcut(&mut store, key, &spot("coffee", "", view, ""), day(TODAY)).unwrap();
            assert_eq!(action, settled(), "{key} in the view {view:?} should do nothing");
            assert_eq!((store.items.len(), store.journal.running(store.now)), (5, None), "{key} in the view {view:?} should change nothing");
        }
    }

    #[test]
    fn the_item_keys_act_on_the_selected_item_without_its_menu() {
        for (key, line, selected, told) in [("done", "task", "tap", "Done: task tap"), ("today", "task", "tap", "On today's list: task tap"), ("today", "", "picked", "Off today's list: task picked"), ("done", "+done", "finished", "Reopened: task finished")] {
            let mut store = store("itemkeys");
            let action = shortcut(&mut store, key, &spot(line, selected, "", ""), day(TODAY)).unwrap();
            assert_eq!(text_of(&action, "notice"), told, "{key} on {selected} should say {told:?}");
            assert_eq!((action["variables"].clone(), text_of(&action, "query")), (json!({ "view": "", "back": "" }), line), "{key} on {selected} should stay in the list with the line kept");
        }
    }

    #[test]
    fn the_item_keys_work_from_the_stats_list_and_from_an_item_menu() {
        for (view, selected, back) in [(STATS_VIEW, "tap", ""), ("one:tap", "drop", "task")] {
            let mut store = store("itemkeysviews");
            let action = shortcut(&mut store, "done", &spot("", selected, view, back), day(TODAY)).unwrap();
            assert_eq!(text_of(&action, "notice"), "Done: task tap", "⌘D in the view {view:?} should mark the item done");
        }
    }

    #[test]
    fn command_e_opens_the_edit_of_the_selected_item() {
        let mut store = store("itemkeyedit");
        let action = shortcut(&mut store, "edit", &spot("task", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!((action["sheet"]["id"].as_str(), action["variables"].clone()), (Some(draft::SHEET), json!({ draft::BACK: "task" })), "⌘E should open the edit sheet, with the search to return to");
    }

    #[test]
    fn the_item_keys_ask_for_an_item_on_any_other_row() {
        for selected in ["", CAPTURE, START_LINE, CLOCK, "view:stats", "line:mail #work", "put:#home", "none:gap", "gone"] {
            let mut store = store("itemkeysrows");
            let before = store.items.clone();
            let refused = shortcut(&mut store, "done", &spot("task", selected, "", ""), day(TODAY));
            assert_eq!(refused, Err(keys::spell(NO_ITEM)), "⌘D on the row {selected:?} should ask for an item");
            assert_eq!(store.items, before, "⌘D on the row {selected:?} should change nothing");
        }
    }

    #[test]
    fn the_item_keys_refuse_what_the_menu_does_not_offer() {
        let mut store = store("itemkeysoffer");
        let finished = shortcut(&mut store, "today", &spot("+done", "finished", "", ""), day(TODAY));
        assert_eq!(finished, Err("Not for a done item: task finished".to_string()), "⌘T should refuse a finished item, as its menu has no today entry");
        store.items[4].drop_it();
        let dropped = shortcut(&mut store, "done", &spot("", "", "one:tap", ""), day(TODAY));
        assert_eq!(dropped, Err("Not for a dropped item: task tap".to_string()), "⌘D should refuse a dropped item, as its menu has no done entry");
    }

    #[test]
    fn the_item_keys_do_nothing_where_no_item_is_in_hand() {
        for view in [TIME_VIEW, GLANCE_VIEW, ALL_VIEW, EDIT_ALL_VIEW, "block:2026-11-29T09:00:00", HELP_VIEW] {
            let mut store = store("itemkeysnowhere");
            let action = shortcut(&mut store, "done", &spot("", "tap", view, ""), day(TODAY)).unwrap();
            assert_eq!(action, settled(), "⌘D in the view {view:?} should do nothing");
            assert!(store.items[4].is_open(), "⌘D in the view {view:?} should leave the item open");
        }
    }

    #[test]
    fn knows_the_verbs_that_are_keys() {
        for (verb, expected) in [(CAPTURE, true), (START_LINE, true), ("done", true), ("today", true), ("edit", true), ("drop", true), ("restore", false), ("enter", false), ("", false)] {
            assert_eq!(is_key(verb), expected, "is_key({verb:?}) should be {expected}");
        }
    }

    #[test]
    fn a_view_name_with_words_after_it_leads_the_list_as_that_view_filtered() {
        let store = store("viewfilter");
        for (asked, uid, title) in [("time yesterday", "view:time yesterday", "Time: yesterday"), ("glance week #work", "view:glance week #work", "Glance: week #work"), ("board #home", "view:board #home", "Board: #home"), ("ribbon week", "view:glance week", "Glance: week")] {
            let action = typed(&store, &spot(asked, "", "", ""), day(TODAY)).unwrap();
            let rows = uids(&action);
            assert_eq!((rows[0].as_str(), row(&action, uid)["title.text"].as_str().unwrap()), (uid, title), "{asked:?} should lead with the view and say its filter");
            assert_eq!(action["update"]["ids"]["items"]["select"], uid, "{asked:?} should select the view, so ↩ opens it");
            assert_eq!(&rows[rows.len() - 2..], [CAPTURE, START_LINE], "{asked:?} should still end with capture and start rows");
        }
    }

    #[test]
    fn return_on_a_filtered_view_row_opens_the_view_with_the_filter_in_the_line() {
        for (selected, view, filter) in [("view:time yesterday", "time", "yesterday"), ("view:glance week #work", "glance", "week #work"), ("view:board #home", "board", "#home"), ("view:stats", "stats", "")] {
            let mut store = day_of_work("viewopen");
            let opened = enter(&mut store, &spot("as typed", selected, "", ""), day(TODAY)).unwrap();
            assert_eq!((opened["variables"]["view"].as_str().unwrap(), text_of(&opened, "query")), (view, filter), "↩ on {selected:?} should open {view} filtered by {filter:?}");
        }
    }

    #[test]
    fn a_filtered_view_shows_what_the_same_filter_typed_inside_it_shows() {
        let mut store = day_of_work("viewsame");
        let at_once = enter(&mut store, &spot("time yesterday", "view:time yesterday", "", ""), day(TODAY)).unwrap();
        let inside = typed(&store, &spot("yesterday", "", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(at_once["update"]["ids"]["status"], inside["update"]["ids"]["status"], "time yesterday in one line should show the same window as yesterday typed in the time view");
        assert_eq!(uids(&at_once), uids(&inside), "time yesterday in one line should list the same blocks");
        let glance = enter(&mut store, &spot("glance week", "view:glance week", "", ""), day(TODAY)).unwrap();
        assert_eq!(glance["variables"]["line"], "week", "the glance should remember its filter for the redraw");
    }

    #[test]
    fn words_matching_an_item_start_that_item_and_known_lines_are_resumed() {
        let mut store = clocked("resume", &[("09:00", line("mail #work")), ("09:30", Target::Stop)]);
        let exact = typed(&store, &spot("Task Tap", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&exact, START_LINE)["title.text"], "Start the clock: task tap", "a line that is an item's text should start that item");
        let known = typed(&store, &spot("mail", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&known), ["line:mail #work", CAPTURE, START_LINE, CLAIM_LINE], "a line logged before should be offered to resume, and the gap since the stop to be claimed");
        assert_eq!(row(&known, "line:mail #work")["meta.text"], "logged before  ·  from now  ·  0:30 today  ·  0:30 in all", "a resume row should show its time");
        let same = typed(&store, &spot("mail #work", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&same), ["line:mail #work", CAPTURE], "typing a known line whole should not offer to start it twice");
        let menu = enter(&mut store, &spot("mail", "line:mail #work", "", ""), day(TODAY)).unwrap();
        assert_eq!((heading(&menu).0, store.journal.running(store.now)), ("line:mail #work", None), "↩ on a resume row should open its menu, not start the clock");
        enter(&mut store, &spot("", "start", "line:mail #work", "mail"), day(TODAY)).unwrap();
        assert_eq!(store.journal.running(store.now).map(|block| block.target), Some(line("mail #work")), "↩ ↩ on a resume row should start that line");
    }

    #[test]
    fn time_appears_in_the_overview_and_in_stats_for_the_filter() {
        let store = clocked("time", &[("09:00", item("tap")), ("10:30", line("mail #work")), ("11:00", Target::Stop)]);
        let titles = |action: &Value| -> Vec<(String, String)> {
            let rows = action["update"]["ids"]["areastats"]["data"]["src"].as_array().unwrap();
            rows.iter().map(|row| (row["aname.text"].as_str().unwrap().to_string(), row["acount.text"].as_str().unwrap().to_string())).collect()
        };
        let overview = titles(&start(&store, "", day(TODAY)));
        let pair = |name: &str, count: &str| (name.to_string(), count.to_string());
        assert_eq!(&overview[overview.len() - 3..], [pair("TIME TODAY", ""), pair("#home", "1:30"), pair("#work", "0:30")], "the overview should end with time per area today");
        let stats = titles(&open_view(&store, STATS_VIEW, "#home", day(TODAY)).unwrap());
        assert_eq!(&stats[..4], [pair("TIME TODAY", ""), pair("#home", "1:30"), pair("TIME THIS WEEK", ""), pair("#home", "1:30")], "stats should lead with time for what the filter lists");
    }

    fn day_of_work(name: &str) -> Store {
        clocked(name, &[("09:00", line("mail #work")), ("10:00", item("tap")), ("11:00", Target::Stop), ("12:00", line("review #work")), ("13:00", Target::Stop)])
    }

    fn side(action: &Value) -> Vec<(String, String)> {
        let rows = action["update"]["ids"]["areastats"]["data"]["src"].as_array().unwrap();
        rows.iter().map(|row| (row["aname.text"].as_str().unwrap().to_string(), row["acount.text"].as_str().unwrap().to_string())).collect()
    }

    fn pair(name: &str, count: &str) -> (String, String) {
        (name.to_string(), count.to_string())
    }

    #[test]
    fn the_time_view_lists_blocks_newest_first_with_totals() {
        let store = day_of_work("time");
        let action = open_view(&store, TIME_VIEW, "", day(TODAY)).unwrap();
        assert_eq!(uids(&action), ["block:2026-11-29T12:00", "block:2026-11-29T10:00", "block:2026-11-29T09:00"], "the time view should list today's blocks, newest first");
        let newest = row(&action, "block:2026-11-29T12:00");
        assert_eq!((newest["title.text"].as_str().unwrap(), newest["meta.text"].as_str().unwrap()), ("12:00–13:00  ·  1:00  ·  review #work", "Sun 29 Nov  ·  #work"), "a block row should show its span, length, task, day and areas");
        assert_eq!(text_of(&action, "status"), "3 blocks  ·  3:00  ·  today", "the status should total the window");
        let expected = [pair("TIME BY AREA", ""), pair("#home", "1:00"), pair("#work", "2:00"), pair("TIME BY TASK", ""), pair("mail #work", "1:00"), pair("task tap", "1:00"), pair("review #work", "1:00")];
        assert_eq!(side(&action), expected, "the side pane should total time by area and by task");
    }

    #[test]
    fn the_board_the_timeline_and_the_glance_set_work_against_the_rest() {
        let logged = day_of_work("worksplit");
        let canvas = |store: &Store, name: &str| open_view(store, name, "", day(TODAY)).unwrap()["update"]["ids"]["canvas"]["text"].as_str().unwrap().to_string();
        for name in ["board", "timeline"] {
            let page = canvas(&logged, name);
            assert!(page.contains("<span class=\"when\">Today</span>") && page.contains("<span class=\"when\">This week</span>"), "{name} should lead with today's and this week's time: {page}");
            assert_eq!(page.matches("Work <b>2:00</b> <small>67%</small></span>").count(), 2, "{name} should give work's time and share in both windows");
            assert_eq!(page.matches("Other <b>1:00</b> <small>33%</small></span>").count(), 2, "{name} should give the rest's time and share in both windows");
        }
        assert!(canvas(&logged, GLANCE_VIEW).contains("<h2>Work and other</h2>") && canvas(&logged, GLANCE_VIEW).contains("Work <b>2:00</b> <small>67%</small>"), "the glance should split the day it draws");
        let aliased = Store { work: split::work_areas("#home", &logged.aliases), ..day_of_work("homesplit") };
        assert!(canvas(&aliased, "board").contains("Work <b>1:00</b> <small>33%</small>"), "the work areas setting should decide what counts as work");
        let unclocked = store("nosplit");
        assert!(!canvas(&unclocked, "board").contains("class=\"split"), "a board without logged time should have no split");
    }

    #[test]
    fn the_glance_draws_the_window_on_the_canvas() {
        let store = day_of_work("glance");
        let drawn = open_view(&store, GLANCE_VIEW, "", day(TODAY)).unwrap();
        let page = drawn["update"]["ids"]["canvas"]["text"].as_str().unwrap();
        assert!(page.contains("<div class=\"hero\">3:00<small>logged today · Sun 29 Nov</small>") && page.contains("<span>#work</span>"), "the glance should draw today with its total and bars");
        assert_eq!(text_of(&drawn, "status"), "Glance  ·  today  ·  3:00  ·  ↩ edit its blocks  ·  ⌘⇧↩ retag them  ·  ⌥↑ ⌥↓ earlier, later", "the status should total the window and name the stepping keys");
        let week = typed(&store, &spot("week #home", "", GLANCE_VIEW, ""), day(TODAY)).unwrap();
        let page = week["update"]["ids"]["canvas"]["text"].as_str().unwrap();
        assert!(page.contains("<div class=\"hero\">1:00<small>logged this week · 23–29 Nov</small>") && !page.contains("#work"), "a window word and a filter should narrow the glance");
        assert_eq!(week["variables"]["line"], "week #home", "the line should be remembered for the minute redraw");
        let ribbon = typed(&store, &spot("ribbon", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&ribbon)[0], "view:glance", "the old name should still offer the glance");
    }

    #[test]
    fn enter_in_the_glance_lists_its_blocks_for_editing_and_back_returns() {
        let mut store = day_of_work("glance-edit");
        let listed = enter(&mut store, &spot("today #work", "view:glance", GLANCE_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!((listed["variables"]["view"].as_str(), listed["update"]["ids"]["query"]["text"].as_str()), (Some("time"), Some("today #work")), "↩ in the glance should list the same window's blocks in the time view");
        assert!(uids(&listed).iter().all(|uid| uid.starts_with(BLOCK_VIEW)) && uids(&listed).len() == 2, "the blocks should be rows that ↩ edits");
        let back = leave(&store, &spot("today #work", "", TIME_VIEW, FROM_GLANCE), day(TODAY));
        assert_eq!((back["variables"]["view"].as_str(), back["update"]["ids"]["query"]["text"].as_str()), (Some("glance"), Some("today #work")), "⌃[ should return to the glance on the same window");
    }

    #[test]
    fn a_scope_joins_what_is_typed_without_being_in_the_line() {
        let mut store = day_of_work("scope");
        store.scope = "#home".to_string();
        for (typed, expected) in [("", "#home"), ("buy felt", "buy felt #home"), ("mail 14:30", "mail #home 14:30"), ("mail -20m", "mail #home -20m"), ("-20 mail", "-20 mail #home"), ("felt #HOME", "felt #HOME"), ("+15 tea", "+15 tea"), ("undo", "undo"), ("glance", "glance"), ("budget week #work 2h", "budget week #work 2h"), ("? undo", "? undo")] {
            assert_eq!(scoped(&store, typed), expected, "{typed:?} within #home should be read as {expected:?}");
        }
        let empty = start(&store, "", day(TODAY));
        assert!(uids(&empty).iter().all(|uid| uid != "capture") && text_of(&empty, "status").contains("#home"), "an empty line should list the scope's items and offer no capture");
        let typed_in = typed(&store, &spot("buy felt", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&typed_in, CAPTURE)["meta.text"], "new task in #home", "a new item should land in the scope's area");
        assert!(typed_in["update"]["ids"]["query"].is_null(), "typing should never rewrite the line");
        let done = enter(&mut store, &spot("buy felt", CAPTURE, "", ""), day(TODAY)).unwrap();
        assert_eq!(text_of(&done, "notice"), "Captured task “buy felt” in #home", "capture should add the scope's area");
    }

    #[test]
    fn a_prefilled_line_is_put_in_once_the_panel_is_open() {
        let store = day_of_work("opened");
        let filtered = opened(&store, "#w ", day(TODAY));
        assert_eq!(filtered["update"]["ids"]["query"]["text"], "#w ", "the filter should be set after the field has the focus, so it is not selected");
        assert!(start(&store, "#w ", day(TODAY))["update"]["ids"]["query"]["text"].is_null(), "loading before the panel shows should not touch the field");
    }

    #[test]
    fn stepping_moves_the_window_word_and_keeps_the_filter() {
        let store = day_of_work("step");
        for (view, line, by, expected) in [
            (GLANCE_VIEW, "", -1, "yesterday"),
            (GLANCE_VIEW, "#work", -1, "yesterday #work"),
            (GLANCE_VIEW, "yesterday #work", -1, "2026-11-27 #work"),
            (GLANCE_VIEW, "yesterday", 1, "today"),
            (GLANCE_VIEW, "today", 1, "today"),
            (TIME_VIEW, "week mail", -1, "lastweek mail"),
            (GLANCE_VIEW, "month", -1, "lastmonth"),
        ] {
            let moved = step(&store, &spot(line, "", view, ""), by, day(TODAY)).unwrap();
            assert_eq!((moved["update"]["ids"]["query"]["text"].as_str(), moved["variables"]["line"].as_str()), (Some(expected), Some(expected)), "stepping {line:?} by {by} in {view} should show {expected:?}");
        }
        let elsewhere = step(&store, &spot("tap", "", "", ""), -1, day(TODAY)).unwrap();
        assert_eq!(elsewhere, json!({}), "stepping outside glance and time should do nothing");
        let stepped = step(&store, &spot("", "", GLANCE_VIEW, ""), -1, day(TODAY)).unwrap();
        assert!(stepped["update"]["ids"]["canvas"]["text"].as_str().unwrap().contains("logged yesterday · Sat 28 Nov"), "the page should be redrawn for the new window");
    }

    #[test]
    fn the_tick_redraws_a_glance_of_now_once_a_minute() {
        let store = day_of_work("tick");
        let redrawn = tick(&store, GLANCE_VIEW, "14:59", "today", "");
        assert!(redrawn["update"]["ids"]["canvas"]["text"].is_string() && redrawn["variables"]["drawn"] == "15:00", "a new minute should redraw the glance and remember the minute");
        for (view, drawn, line, why) in [(GLANCE_VIEW, "15:00", "today", "the same minute"), (GLANCE_VIEW, "14:59", "yesterday", "a past window"), (TIME_VIEW, "14:59", "today", "another view"), ("", "", "", "the list")] {
            let quiet = tick(&store, view, drawn, line, "");
            assert!(quiet["update"]["ids"]["canvas"].is_null() && quiet["update"]["ids"]["o_clock"]["text"].is_string(), "{why} should only refresh the clock line");
        }
    }

    #[test]
    fn shift_enter_in_the_time_view_retags_the_blocks_listed() {
        let mut store = day_of_work("retag");
        let opened = all(&store, &spot("today #work", "", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!((opened["variables"]["view"].as_str(), opened["variables"]["back"].as_str()), (Some("retag"), Some("today #work")), "⌘⇧↩ in the time view should open the retagging and remember the window and filter");
        assert_eq!(uids(&opened), [NOTHING], "nothing typed should only explain");
        let asked = typed(&store, &spot("#deep -#work", "", RETAG_VIEW, "today #work"), day(TODAY)).unwrap();
        assert_eq!(row(&asked, SAVE)["title.text"], "Retag 2 blocks: +#deep -#work", "the row should say what will change before ↩");
        let odd = typed(&store, &spot("deep", "", RETAG_VIEW, "today #work"), day(TODAY)).unwrap();
        assert_eq!(row(&odd, NOTHING)["meta.text"], "deep is neither #area nor -#area", "anything but tags should be refused");
        let done = enter(&mut store, &spot("#deep -#work", SAVE, RETAG_VIEW, "today #work"), day(TODAY)).unwrap();
        assert_eq!((done["variables"]["view"].as_str(), text_of(&done, "notice")), (Some("time"), "Retag 2 blocks: +#deep -#work"), "↩ should apply and return to the time view");
        let lines: Vec<String> = store.journal.blocks().iter().map(|block| clock::name(&block.target, &store.items)).collect();
        assert_eq!(lines, ["mail #deep", "task tap", "review #deep"], "the free lines listed should carry the new tag and the item's block stay as it was");
        undo::undo(&mut store.journal).unwrap();
        assert_eq!(clock::name(&store.journal.blocks()[0].target, &store.items), "mail #work", "undo should take the retagging back");
        let back = leave(&store, &spot("", "", RETAG_VIEW, "today #work"), day(TODAY));
        assert_eq!(back["variables"]["view"], "time", "⌃[ should return to the time view");
    }

    #[test]
    fn a_block_offers_to_resume_it_and_leads_to_its_item() {
        let mut store = day_of_work("blockrows");
        let of_item = enter(&mut store, &spot("today", "block:2026-11-29T10:00", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(uids(&of_item), ["set:start 10:00", "set:end 11:00", "set:delete", BLOCK_RESUME, BLOCK_ITEM], "a block of an item should offer to resume it and to open the item");
        let of_line = enter(&mut store, &spot("today", "block:2026-11-29T09:00", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(uids(&of_line), ["set:start 09:00", "set:end 10:00", "set:delete", BLOCK_RESUME, "none:rename"], "a block of a free line should offer to resume it and say how to rename it");
        store.items[4].toggle_done(day(TODAY));
        let finished = enter(&mut store, &spot("today", "block:2026-11-29T10:00", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(uids(&finished)[3..], [BLOCK_ITEM], "a finished item cannot be resumed, but its menu can be opened");
    }

    #[test]
    fn a_running_block_is_not_offered_again() {
        let mut store = clocked("blockrunning", &[("14:00", line("mail #work"))]);
        let running = enter(&mut store, &spot("today", "block:2026-11-29T14:00", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert!(!uids(&running).contains(&BLOCK_RESUME.to_string()), "what is running should not be offered to resume");
    }

    #[test]
    fn resuming_a_block_starts_the_clock_on_what_it_logged() {
        for (block, told, target) in [("block:2026-11-29T10:00", "task tap from 15:00", item("tap")), ("block:2026-11-29T09:00", "mail #work from 15:00", line("mail #work"))] {
            let mut store = day_of_work("blockresume");
            let resumed = enter(&mut store, &spot("", BLOCK_RESUME, block, "today"), day(TODAY)).unwrap();
            assert_eq!(resumed, json!({ "finish": { "args": [told] } }), "resuming {block} should start the clock and close the panel");
            assert_eq!(store.journal.running(store.now).map(|running| running.target), Some(target), "the clock should run on what the block logged");
        }
    }

    #[test]
    fn the_item_of_a_block_opens_its_menu_and_returns_to_the_blocks() {
        let mut store = day_of_work("blockitem");
        let menu = enter(&mut store, &spot("", BLOCK_ITEM, "block:2026-11-29T10:00", "from:glance today"), day(TODAY)).unwrap();
        assert_eq!(menu["variables"], json!({ "view": "one:tap", "back": "from:time from:glance today" }), "the item's menu should remember the blocks it came from");
        assert_eq!(uids(&menu), ["start", "claim", "today", "done", "drop", "edit", "copy"], "the menu should not offer Everything listed…, as blocks are listed");
        assert_eq!(all(&store, &spot("", "", "one:tap", "from:time today"), day(TODAY)).unwrap(), json!({}), "⌘⇧↩ in that menu should do nothing");
        let left = leave(&store, &spot("", "", "one:tap", "from:time from:glance today"), day(TODAY));
        let done = enter(&mut store, &spot("", "done", "one:tap", "from:time from:glance today"), day(TODAY)).unwrap();
        for back in [&left, &done] {
            assert_eq!((back["variables"].clone(), text_of(back, "query")), (json!({ "view": "time", "back": "from:glance" }), "today"), "leaving the menu or acting in it should return to the blocks, one step from the glance");
        }
        assert_eq!(text_of(&done, "notice"), "Done: task tap", "the notice should say what was done");
    }

    #[test]
    fn the_time_view_takes_a_window_word_and_a_filter() {
        let store = day_of_work("window");
        let week = typed(&store, &spot("week #work", "", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(uids(&week).len(), 2, "a filter should keep only matching blocks");
        assert_eq!(text_of(&week, "status"), "2 blocks  ·  2:00  ·  this week", "the first word should pick the window");
        let days: Vec<(String, String)> = side(&week).into_iter().skip_while(|(name, _)| name != "BY DAY").collect();
        assert_eq!((days.len(), days.last().cloned()), (8, Some(pair("Sun 29", "2:00"))), "a range should add a line per day");
        let yesterday = typed(&store, &spot("yesterday", "", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(uids(&yesterday), Vec::<String>::new(), "another day should list its own blocks only");
        let left = leave(&store, &spot("week #work", "", TIME_VIEW, ""), day(TODAY));
        assert_eq!(text_of(&left, "query"), "#work", "leaving should keep the filter and drop the window word");
    }

    #[test]
    fn a_block_is_edited_from_the_time_view_and_the_edit_can_be_undone() {
        let mut store = day_of_work("amend");
        let before = store.journal.transitions.clone();
        let opened = enter(&mut store, &spot("", "block:2026-11-29T10:00", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(opened["variables"], json!({ "view": "block:2026-11-29T10:00", "back": "" }), "↩ on a block should open its edit list");
        assert_eq!(uids(&opened), ["set:start 10:00", "set:end 11:00", "set:delete", BLOCK_RESUME, BLOCK_ITEM], "with nothing typed the edit list should offer the block's own start and end");
        assert_eq!(text_of(&opened, "status"), "Editing  ·  task tap  ·  10:00–11:00  ·  1:00", "the status should name the block being edited");
        let put = enter(&mut store, &spot("", "set:end 11:00", "block:2026-11-29T10:00", ""), day(TODAY)).unwrap();
        assert_eq!(put["update"]["ids"]["query"]["text"], "end 11:00", "↩ on a time should put it in the line to change");
        let preview = typed(&store, &spot("end 10:40", "", "block:2026-11-29T10:00", ""), day(TODAY)).unwrap();
        assert_eq!(row(&preview, SAVE)["title.text"], "End task tap at 10:40 instead of 11:00", "typing should preview the edit");
        let refused = typed(&store, &spot("start 08:00", "", "block:2026-11-29T10:00", ""), day(TODAY)).unwrap();
        assert_eq!(row(&refused, NOTHING)["meta.text"], "mail #work starts at 09:00; this block cannot start before that", "an impossible edit should say why");
        let done = enter(&mut store, &spot("end 10:40", SAVE, "block:2026-11-29T10:00", ""), day(TODAY)).unwrap();
        assert_eq!((done["variables"].clone(), text_of(&done, "notice")), (json!({ "view": "time", "back": "" }), "End task tap at 10:40 instead of 11:00"), "saving should return to the time view and report");
        assert_eq!(row(&done, "block:2026-11-29T10:00")["title.text"], "10:00–10:40  ·  0:40  ·  task tap", "the block should show its new end");
        let offered = typed(&store, &spot("undo", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&offered, UNDO)["title.text"], "Undo: End task tap at 10:40 instead of 11:00", "undo should offer the last edit");
        let undone = enter(&mut store, &spot("undo", UNDO, "", ""), day(TODAY)).unwrap();
        assert_eq!((text_of(&undone, "notice"), store.journal.transitions.clone()), ("Undone: End task tap at 10:40 instead of 11:00", before), "undo should restore the journal");
        let nothing = typed(&store, &spot("undo", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&nothing, NOTHING)["title.text"], "Nothing to undo", "with no edits left undo should say so");
    }

    #[test]
    fn leaving_a_block_returns_to_the_time_view() {
        let store = day_of_work("leaveblock");
        let back = leave(&store, &spot("del", "", "block:2026-11-29T10:00", "week"), day(TODAY));
        assert_eq!((back["variables"].clone(), text_of(&back, "query")), (json!({ "view": "time", "back": "" }), "week"), "going back from a block should reopen the time view with its filter");
    }

    #[test]
    fn unclaimed_time_is_offered_on_the_home_list_and_on_start_rows() {
        let mut store = day_of_work("gap");
        let home = start(&store, "", day(TODAY));
        assert_eq!(row(&home, "none:gap")["title.text"], "Unclaimed 2:00 since 13:00", "the home list should lead with the unclaimed time");
        let free = typed(&store, &spot("design", "", "", ""), day(TODAY)).unwrap();
        let claim = row(&free, CLAIM_LINE);
        assert_eq!((claim["title.text"].as_str().unwrap(), claim["meta.text"].as_str().unwrap()), ("Start the clock: design since 13:00", "the whole gap  ·  2:00"), "free text should offer to claim the whole gap");
        let menu = enter(&mut store, &spot("", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&menu)[..2], ["start", "claim"], "an item's menu should offer the gap after Start");
        enter(&mut store, &spot("", "claim", "one:tap", ""), day(TODAY)).unwrap();
        let running = store.journal.running(store.now).unwrap();
        assert_eq!((running.target, running.start.format("%H:%M").to_string()), (item("tap"), "13:00".to_string()), "claiming should start the item where the gap began");
    }

    #[test]
    fn the_last_time_the_display_came_on_is_offered_between_now_and_the_whole_gap() {
        let mut store = day_of_work("awake");
        store.power = gaps::Power::Lines(vec!["2026-11-29 14:20:31 +0100 Notification        \tDisplay is turned on".to_string()]);
        let free = typed(&store, &spot("design", "", "", ""), day(TODAY)).unwrap();
        let rows = uids(&free);
        let from = rows.iter().position(|uid| uid == START_LINE).unwrap();
        assert_eq!(&rows[from..from + 3], [START_LINE, CLAIM_AWAKE_LINE, CLAIM_LINE], "the display-on claim should sit between from now and the whole gap");
        let awake = row(&free, CLAIM_AWAKE_LINE);
        assert_eq!((awake["title.text"].as_str().unwrap(), awake["meta.text"].as_str().unwrap()), ("Start the clock: design since 14:20", "since the display came on  ·  0:40"), "the row should say when the display came on");
        let menu = enter(&mut store, &spot("", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&menu)[..3], ["start", "claim-awake", "claim"], "an item's menu should offer the display-on claim too");
        enter(&mut store, &spot("design", CLAIM_AWAKE_LINE, "", ""), day(TODAY)).unwrap();
        let running = store.journal.running(store.now).unwrap();
        assert_eq!((running.target, running.start.format("%H:%M").to_string()), (line("design"), "14:20".to_string()), "claiming should start the line when the display came on");
    }

    #[test]
    fn a_split_claims_the_gap_for_several_things() {
        let mut store = day_of_work("split");
        let offered = typed(&store, &spot("lunch 30, chat 25, task tap", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&offered), [SPLIT], "a comma should make the line a split and nothing else");
        assert_eq!(row(&offered, SPLIT)["meta.text"], "lunch 13:00–13:30, chat 13:30–13:55, task tap from 13:55", "the split should be laid out before it is made");
        let action = enter(&mut store, &spot("lunch 30, chat 25, task tap", SPLIT, "", ""), day(TODAY)).unwrap();
        assert_eq!(text_of(&action, "notice"), "Claim since 13:00: lunch 13:00–13:30, chat 13:30–13:55, task tap from 13:55", "claiming should report the split");
        assert_eq!(store.journal.running(store.now).map(|block| block.target), Some(item("tap")), "the last part should keep running, linked to its item");
        let too_long = typed(&store, &spot("a 3h, b", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&too_long, NOTHING)["meta.text"], "task tap is running, so there is no unclaimed time to split", "a split with something running should say there is no gap");
        enter(&mut store, &spot("undo", UNDO, "", ""), day(TODAY)).unwrap();
        assert_eq!(store.journal.running(store.now), None, "undo should take the whole claim back");
        let over = typed(&store, &spot("a 3h, b", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&over, NOTHING)["meta.text"], "3:00 of parts is more than the 2:00 gap", "parts longer than the gap should be refused");
    }

    #[test]
    fn nudges_and_the_menu_bar_are_rows_of_their_own() {
        let chosen = crate::nudge::settings("", "", "");
        let off = nudges_row(false, &chosen, "");
        assert_eq!((off["uid"].as_str().unwrap(), off["title.text"].as_str().unwrap()), (NUDGES_ON, "Turn nudges on"), "with no agent installed the row should offer to turn nudges on");
        assert!(off["meta.text"].as_str().unwrap().starts_with("every 15 min, 09:00–19:00 weekdays"), "the row should say the rhythm from the settings");
        let on = nudges_row(true, &chosen, "quiet right now: it is outside 09:00–19:00 weekdays");
        assert_eq!(on["uid"], NUDGES_OFF, "with the agent installed the row should offer to turn them off");
        assert_eq!(on["meta.text"], "they are on: every 15 min, 09:00–19:00 weekdays  ·  quiet right now: it is outside 09:00–19:00 weekdays", "the row should say whether a nudge would come right now");
        let store = store("bar-row");
        let bar = typed(&store, &spot("bar", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&bar), [BAR_INSTALL], "typing bar should offer the menu bar plugin and nothing else");
    }

    #[test]
    fn demo_offers_the_switch_and_inside_it_the_way_back_first() {
        let mut store = store("demo-rows");
        store.save().unwrap();
        let own_items = store.items.len();
        let offered = typed(&store, &spot(" demo ", "", "", ""), day(TODAY)).unwrap();
        assert_eq!((uids(&offered), offered["update"]["ids"]["items"]["data"]["src"][0]["title.text"].as_str()), (vec![DEMO_ON.to_string()], Some("Switch to the demo")), "on your own data demo should offer the switch and nothing else");
        let entered = enter(&mut store, &spot("demo", DEMO_ON, "", ""), day(TODAY)).unwrap();
        assert!(text_of(&entered, "notice").starts_with("Demo data") && text_of(&entered, "status").starts_with("Demo data  ·  "), "↩ should answer with the demo's list, named as such in both bottom corners");
        assert_eq!((uids(&entered).first().map(String::as_str), uids(&entered).last().map(String::as_str)), (Some(CLOCK), Some("put:demo")), "the demo's list should lead with its running clock and end with the word that leaves it");
        let inside = typed(&store, &spot("demo", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&inside), [DEMO_OFF, DEMO_ANEW], "inside the demo the way back should come first, then making it anew");
        assert!(inside["update"]["ids"]["items"]["data"]["src"][0]["meta.text"].as_str().unwrap().contains("made Sun 29 Nov"), "the way back should say when the demo was made");
        let searched = typed(&store, &spot("tap", "", "", ""), day(TODAY)).unwrap();
        assert!(!uids(&searched).contains(&"put:demo".to_string()) && text_of(&searched, "status").starts_with("Demo data  ·  "), "a search in the demo should keep its name in the corner without the row");
        let anew = enter(&mut store, &spot("demo", DEMO_ANEW, "", ""), day(TODAY)).unwrap();
        assert!(text_of(&anew, "notice").starts_with("Demo data"), "making it anew should answer as the switch does");
        let left = enter(&mut store, &spot("demo", DEMO_OFF, "", ""), day(TODAY)).unwrap();
        assert_eq!((text_of(&left, "notice"), store.items.len()), ("Back to your own data", own_items), "↩ on the way back should return your own items");
        assert!(!uids(&left).contains(&"put:demo".to_string()) && !text_of(&left, "status").contains("Demo"), "your own list should not speak of the demo");
    }

    #[test]
    fn the_tick_refreshes_only_the_clock_line() {
        let store = clocked("tick", &[("14:20", item("tap"))]);
        let action = tick(&store, "", "", "", "");
        assert_eq!(action["update"], json!({ "ids": { "o_clock": { "text": "▶ task tap · 0:40 since 14:20  ·  0:40 logged today" } } }), "the tick should touch nothing but the clock line");
    }

    #[test]
    fn exports_end_with_time_this_week() {
        let mut store = day_of_work("exporttime");
        enter(&mut store, &spot("", "md", "all", "#home"), day(TODAY)).unwrap();
        let written = std::fs::read_to_string(store.dir.join("export").join("Open-home-2026-11-29.md")).unwrap();
        assert!(written.ends_with("\n## Time this week\n\n- #home 1:00\n"), "an export should end with the week's time for what it lists:\n{written}");
    }

    fn with_project(name: &str) -> Store {
        let mut store = store(name);
        let mut shed = task("shed", &["home", "garden"], "2026-11-01");
        shed.text = "Rebuild shed".into();
        shed.kind = Kind::Project;
        let mut roof = task("roof", &["home"], "2026-11-06");
        roof.project = Some("shed".into());
        roof.toggle_done(day("2026-11-20"));
        store.items.push(shed);
        store.items.push(roof);
        store.items[4].project = Some("shed".into());
        store
    }

    #[test]
    fn a_marker_puts_a_new_task_in_a_project_and_gives_it_the_projects_areas() {
        let mut store = with_project("capture-project");
        let preview = typed(&store, &spot("Buy timber ^shed", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&preview, CAPTURE)["meta.text"], "new task  ·  in ^Rebuild shed", "the capture row should name the project");
        enter(&mut store, &spot("Buy timber ^shed", CAPTURE, "", ""), day(TODAY)).unwrap();
        let added = store.items.last().unwrap();
        let areas: Vec<&str> = added.areas.iter().map(String::as_str).collect();
        assert_eq!((added.project.as_deref(), areas), (Some("shed"), vec!["garden", "home"]), "the new task should be linked and inherit the project's areas");
        let unknown = typed(&store, &spot("Buy sail ^yacht", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&unknown, NOTHING)["meta.text"], "No project matches ^yacht: make one first with !project", "an unknown project should be refused before capture");
    }

    #[test]
    fn a_bare_hash_lists_every_area_then_every_tagged_item() {
        let mut store = store("hash");
        let all = typed(&store, &spot("#", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&all), ["put:#admin", "put:#home", "put:#work", "overdue", "picked", "tap", "idea"], "# should list the areas, then every open item");
        assert_eq!(row(&all, "put:#work")["meta.text"], "1 open  ·  1 today", "an area row should count its open items and today's picks");
        let some = typed(&store, &spot("task #h", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&some)[..3], ["put:#home", "tap", "idea"], "#h should list the areas starting with h, then their items");
        let exact = typed(&store, &spot("#home", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&exact), ["tap", "idea"], "an area typed whole should not be offered again");
        let put = enter(&mut store, &spot("task #h", "put:#home", "", ""), day(TODAY)).unwrap();
        assert_eq!(text_of(&put, "query"), "task #home ", "↩ on an area row should complete it in the line and keep the rest");
    }

    fn with_meetings(name: &str) -> Store {
        let mut store = clocked(name, &[("09:00", line("standup #meeting")), ("10:00", Target::Stop)]);
        store.items[3].areas = ["archive".to_string()].into();
        store
    }

    #[test]
    fn tab_extends_the_line_to_the_selected_row_or_the_first_one_that_can_be_taken() {
        let store = with_meetings("tab");
        let cases = [
            ("#w", "", "#work ", "⇥ should extend a begun area to the first one found"),
            ("#", "", "#admin ", "⇥ on a bare symbol should take the first choice"),
            ("#", "put:#home", "#home ", "⇥ should take the selected choice over the first one"),
            ("#h", "put:#work", "#home ", "⇥ should ignore a selection that is not listed"),
            ("task #h", "put:#home", "task #home ", "⇥ should keep the rest of the line"),
            ("#w\t", "", "#work ", "a tab the field let into the line should extend it too"),
            ("#mee", "", "#meeting ", "⇥ should extend to an area used only on the clock"),
            ("#arc", "", "#archive ", "⇥ should extend to an area that only finished items have"),
            ("!i", "", "!idea ", "⇥ should extend a kind"),
            ("+d", "", "+done ", "⇥ should extend a list"),
            ("remi", "", "reminders ", "⇥ should extend a begun word that has a choice"),
            ("tap", "", "task tap", "⇥ should extend plain words to the first item found"),
            ("task", "idea", "task idea", "⇥ should extend to the selected item"),
            ("#h", "tap", "task tap", "⇥ should take a selected item over the first choice"),
            ("tap -10m", "", "task tap -10m", "⇥ should keep a time at the end of the line"),
            ("stand", "", "standup #meeting", "⇥ should extend to a line logged before"),
            ("", "", "task picked", "⇥ on an empty line should take the first item listed"),
        ];
        for (line, selected, expected, why) in cases {
            let extended = tab(&store, &spot(line, selected, "", ""), day(TODAY)).unwrap();
            assert_eq!(text_of(&extended, "query"), expected, "{why}");
        }
        let listed = tab(&store, &spot("#h", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&listed), ["tap", "idea"], "⇥ should list what the extended line finds");
    }

    #[test]
    fn areas_without_open_items_are_offered_after_the_open_ones() {
        let store = with_meetings("quiet-areas");
        let all = typed(&store, &spot("#", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&all)[..5], ["put:#admin", "put:#home", "put:#work", "put:#archive", "put:#meeting"], "# should list the areas in use, then the others it knows");
        assert_eq!(row(&all, "put:#meeting")["meta.text"], "nothing open", "an area with no open item should say so");
    }

    #[test]
    fn tab_says_when_there_is_nothing_to_extend_to() {
        let store = store("tab-nothing");
        let cases = [("#zzz", "an area nothing starts with should be answered"), ("zzz", "words nothing holds should be answered")];
        for (line, why) in cases {
            let answer = tab(&store, &spot(line, "", "", ""), day(TODAY)).unwrap();
            assert_eq!(text_of(&answer, "notice"), format!("Nothing to extend “{line}” to"), "{why}");
            assert!(answer["update"]["ids"]["query"].is_null(), "the line should stay as typed");
        }
        assert_eq!(tab(&store, &spot("#w", "", EDIT_ALL_VIEW, ""), day(TODAY)).unwrap(), json!({}), "⇥ should extend only in the list");
    }

    #[test]
    fn a_tab_in_the_line_never_stays_there() {
        let store = store("tab-typed");
        let cases = [
            ("#w\t", "", "#work ", "a typed tab should extend the line in the list"),
            ("zzz\t", "", "zzz", "a tab with nothing to extend should be taken out of the line"),
            ("#w\t", EDIT_ALL_VIEW, "#w", "a tab outside the list should be taken out of the line"),
        ];
        for (line, view, expected, why) in cases {
            let answer = typed(&store, &spot(line, "", view, ""), day(TODAY)).unwrap();
            assert_eq!(text_of(&answer, "query"), expected, "{why}");
        }
    }

    #[test]
    fn a_bare_caret_lists_every_project_then_what_is_in_them() {
        let mut store = with_project("caret");
        let only = typed(&store, &spot("^", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&only), ["shed", "tap"], "with a single project, ^ should list it as an item with what is in it");
        let mut rack = task("rack", &["home"], "2026-11-07");
        rack.text = "Bike rack".into();
        rack.kind = Kind::Project;
        store.items.push(rack);
        let all = typed(&store, &spot("^", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&all), ["put:^rebuild-shed", "put:^bike-rack", "tap"], "^ should list the projects, then the open items inside projects");
        assert_eq!(row(&all, "put:^rebuild-shed")["meta.text"], "Rebuild shed  ·  1 of 2 done", "a project row should name it and show its progress");
        let put = enter(&mut store, &spot("^", "put:^rebuild-shed", "", ""), day(TODAY)).unwrap();
        assert_eq!((text_of(&put, "query"), uids(&put)[..3].to_vec()), ("^rebuild-shed ", vec!["shed".to_string(), "add-task:shed".to_string(), "tap".to_string()]), "↩ on it should narrow to that project, which is then listed as an item, with a row to add a task");
    }

    #[test]
    fn bare_kind_and_flag_symbols_list_their_choices() {
        let store = store("symbols");
        let kinds = typed(&store, &spot("!", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&kinds)[..3], ["put:!task", "put:!idea", "put:!project"], "! should list the kinds first");
        assert_eq!(row(&kinds, "put:!idea")["meta.text"], "1 open", "a kind row should count its open items");
        let flags = typed(&store, &spot("+", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&flags)[..4], ["put:+today", "put:+all", "put:+sug", "put:+done"], "+ should list the lists first");
        let partial = typed(&store, &spot("+d", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&partial)[0], "put:+done", "a partial flag should offer what it could become");
        let whole = typed(&store, &spot("+done", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&whole), ["finished"], "a flag typed whole should just apply");
    }

    #[test]
    fn opening_an_items_menu_shows_its_own_time_in_the_side_pane() {
        let mut store = clocked("item-pane", &[("09:00", item("tap")), ("10:30", line("mail")), ("11:00", Target::Stop)]);
        let menu = enter(&mut store, &spot("", "tap", "stats", ""), day(TODAY)).unwrap();
        let shown = side(&menu);
        assert_eq!(&shown[..4], [pair("TIME ON IT", ""), pair("today", "1:30"), pair("this week", "1:30"), pair("in all", "1:30")], "the side pane should show the item's own time");
        assert_eq!((shown[4].clone(), shown.last().cloned()), (pair("LAST 7 DAYS", ""), Some(pair("Sun 29", "1:30"))), "and its last seven days, today last");
        let untimed = enter(&mut store, &spot("", "idea", "", ""), day(TODAY)).unwrap();
        assert_eq!(side(&untimed)[0], pair("NO TIME LOGGED ON IT YET", ""), "an item without time should say so");
    }

    #[test]
    fn a_marker_in_the_search_lists_the_project_and_its_tasks() {
        let store = with_project("search-project");
        let found = typed(&store, &spot("^shed", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&found), ["shed", "tap"], "^shed should list the project and its open tasks, and offer no capture");
        assert_eq!(row(&found, "shed")["meta.text"], "#garden #home  ·  1 of 2 done", "a project row should show its progress");
        assert_eq!(row(&found, "tap")["meta.text"], "#home  ·  ^Rebuild shed", "a task row should name its project");
        let done = typed(&store, &spot("^shed +done", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&done), ["roof"], "flags should combine with a project");
        let kinds = typed(&store, &spot("!project", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&kinds)[0], "shed", "!project should still list the projects themselves");
    }

    #[test]
    fn a_projects_menu_leads_to_its_tasks() {
        let mut store = with_project("its-tasks");
        let menu = enter(&mut store, &spot("", "shed", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&menu, "tasks")["meta.text"], "1 of 2 done", "a project's menu should offer its tasks with progress");
        let listed = enter(&mut store, &spot("", "tasks", "one:shed", ""), day(TODAY)).unwrap();
        assert_eq!((text_of(&listed, "query"), uids(&listed)[..3].to_vec()), ("^rebuild-shed", vec!["shed".to_string(), "add-task:shed".to_string(), "tap".to_string()]), "Its tasks… should search for the project's marker");
    }

    #[test]
    fn a_projects_menu_opens_the_views_of_its_tasks() {
        let mut store = with_project("its-views");
        let menu = enter(&mut store, &spot("", "shed", "", ""), day(TODAY)).unwrap();
        for (view, title) in [("stats", "Stats of its tasks"), ("board", "Board of its tasks"), ("timeline", "Timeline of its tasks"), ("glance", "Glance of its tasks"), ("time", "Time of its tasks")] {
            let uid = format!("view:{view} ^rebuild-shed");
            assert_eq!(row(&menu, &uid)["title.text"], title, "a project's menu should offer the {view} of its tasks");
            let opened = enter(&mut store, &spot("", &uid, "one:shed", "task"), day(TODAY)).unwrap();
            assert_eq!((opened["variables"]["view"].as_str(), text_of(&opened, "query")), (Some(view), "^rebuild-shed"), "↩ on it should open the {view} filtered to the project");
        }
        let plain = enter(&mut store, &spot("", "tap", "", ""), day(TODAY)).unwrap();
        assert!(!uids(&plain).iter().any(|uid| uid.starts_with("view:")), "an item that is no project should not offer them");
    }

    #[test]
    fn a_view_of_a_projects_tasks_leads_back_to_its_menu() {
        let mut store = with_project("views-back");
        for view in ["stats", "board", "timeline", "glance", "time"] {
            let opened = enter(&mut store, &spot("", &format!("view:{view} ^rebuild-shed"), "one:shed", "task"), day(TODAY)).unwrap();
            assert_eq!(opened["variables"]["back"], "menu:shed task", "the {view} of its tasks should remember the project's menu");
            let back = leave(&store, &spot("^rebuild-shed", "", view, "menu:shed task"), day(TODAY));
            assert_eq!(back["variables"], json!({ "view": "one:shed", "back": "task" }), "one step back from the {view} should be the project's menu, not the list");
        }
        let from_the_list = enter(&mut store, &spot("board #home", "view:board #home", "", ""), day(TODAY)).unwrap();
        assert_eq!(from_the_list["variables"]["back"], "", "a view opened from the list should lead back to the list");
        let gone = leave(&store, &spot("^rebuild-shed", "", "board", "menu:gone task"), day(TODAY));
        assert_eq!((gone["variables"].clone(), text_of(&gone, "query")), (json!({ "view": "", "back": "" }), "^rebuild-shed"), "a menu whose item is gone should fall back to the list");
    }

    #[test]
    fn its_tasks_lead_back_to_the_projects_menu() {
        let mut store = with_project("tasks-back");
        let listed = enter(&mut store, &spot("", "tasks", "one:shed", "task"), day(TODAY)).unwrap();
        assert_eq!(listed["variables"], json!({ "view": "", "back": "tasks:shed task" }), "Its tasks… should remember the menu it came from");
        let back = leave(&store, &spot("^rebuild-shed", "", "", "tasks:shed task"), day(TODAY));
        assert_eq!((back["variables"].clone(), uids(&back).contains(&"tasks".to_string())), (json!({ "view": "one:shed", "back": "task" }), true), "⌃[ in its tasks should return to the project's menu");
        let cases = [("roof", "tasks:shed task", "a line typed over should close the panel"), ("^rebuild-shed", "tasks:gone task", "a project that is gone should close the panel")];
        for (line, way_back, why) in cases {
            assert_eq!(leave(&store, &spot(line, "", "", way_back), day(TODAY)), json!({ "finish": {} }), "{why}");
        }
    }

    #[test]
    fn a_projects_menu_adds_a_task_to_it() {
        let mut store = with_project("add-task");
        let menu = enter(&mut store, &spot("", "shed", "", ""), day(TODAY)).unwrap();
        assert_eq!(row(&menu, "add")["title.text"], "Add a task…", "a project's menu should offer to add a task");
        assert!(!uids(&enter(&mut store, &spot("", "tap", "", ""), day(TODAY)).unwrap()).contains(&"add".to_string()), "an item that is no project should not offer it");
        let adding = enter(&mut store, &spot("", "add", "one:shed", "shed"), day(TODAY)).unwrap();
        assert_eq!(adding["variables"], json!({ "view": "add:shed", "back": "shed" }), "Add a task… should open a line for the task");
        assert_eq!((text_of(&adding, "query"), text_of(&adding, "status"), uids(&adding)), ("", "Adding a task to: Rebuild shed", vec![NOTHING.to_string()]), "the line should start empty and wait for text");
        let drafted = typed(&store, &spot("buy paint #home due:+2", "", "add:shed", "shed"), day(TODAY)).unwrap();
        assert_eq!((uids(&drafted), row(&drafted, SAVE)["title.text"].as_str()), (vec![SAVE.to_string()], Some("Add to Rebuild shed: buy paint")), "typing should show the task that will be added");
        let added = enter(&mut store, &spot("buy paint #home due:+2", SAVE, "add:shed", "shed"), day(TODAY)).unwrap();
        let task = store.items.last().unwrap();
        assert_eq!((task.text.as_str(), task.project.as_deref(), task.areas.iter().cloned().collect::<Vec<_>>()), ("buy paint", Some("shed"), vec!["home".to_string()]), "↩ should capture the task inside the project");
        assert_eq!((text_of(&added, "query"), uids(&added).contains(&task.id)), ("^rebuild-shed", true), "the project's tasks should follow, with the new one");
        assert!(text_of(&added, "notice").contains("buy paint"), "the notice should name the new task");
    }

    #[test]
    fn adding_a_task_leads_an_open_projects_menu() {
        let mut store = with_project("add-first");
        let menu = enter(&mut store, &spot("", "shed", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&menu)[..2], ["add", "start"], "Add a task… should come before Start the clock: a task is the better thing to clock");
        start_item(&mut store, "shed", None, day(TODAY)).unwrap();
        let running = enter(&mut store, &spot("", "shed", "", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&running)[..2], ["stop", "add"], "while the project's clock runs, Stop should stay first");
        let mut store = with_project("add-finished");
        store.find_mut("shed").unwrap().toggle_done(day(TODAY));
        let finished = enter(&mut store, &spot("+done", "shed", "", ""), day(TODAY)).unwrap();
        assert_eq!((uids(&finished)[0].as_str(), uids(&finished).contains(&"add".to_string())), ("done", true), "a finished project should lead with Reopen and still take tasks");
    }

    #[test]
    fn the_list_of_a_projects_tasks_offers_to_add_one() {
        let mut store = with_project("add-in-list");
        let listed = enter(&mut store, &spot("", "tasks", "one:shed", ""), day(TODAY)).unwrap();
        assert_eq!(&uids(&listed)[..3], ["shed", "add-task:shed", "tap"], "Its tasks… should offer to add a task right under the project");
        assert_eq!(row(&listed, "add-task:shed")["title.text"], "Add a task to Rebuild shed…", "the row should name the project");
        let adding = enter(&mut store, &spot("^rebuild-shed", "add-task:shed", "", ""), day(TODAY)).unwrap();
        assert_eq!(adding["variables"], json!({ "view": "add:shed", "back": "^rebuild-shed" }), "↩ on the row should open the line for the task and remember the list");
        for line in ["^rebuild", "^rebuild-shed paint", "^rebuild-shed +done", "shed", ""] {
            let rows = typed(&store, &spot(line, "", "", ""), day(TODAY)).unwrap();
            assert!(!uids(&rows).iter().any(|uid| uid.starts_with(ADD_TASK)), "{line:?} is not a project's marker alone and should offer no such row");
        }
    }

    #[test]
    fn adding_a_task_refuses_an_empty_line_and_leaves_without_adding() {
        let mut store = with_project("add-nothing");
        let count = store.items.len();
        let refused = enter(&mut store, &spot("  ", NOTHING, "add:shed", "shed"), day(TODAY)).unwrap();
        assert_eq!((refused, store.items.len()), (settled(), count), "↩ on an empty line should add nothing");
        let left = leave(&store, &spot("buy paint", "", "add:shed", "shed"), day(TODAY));
        assert_eq!((text_of(&left, "query"), store.items.len()), ("shed", count), "⌃[ should return to the list without adding");
    }

    #[test]
    fn edit_all_moves_items_into_a_project_or_out_of_it() {
        let mut store = with_project("edit-project");
        enter(&mut store, &spot("^shed", SAVE, "editall", "!idea"), day(TODAY)).unwrap();
        assert_eq!(store.items[2].project.as_deref(), Some("shed"), "Edit all… with a marker should move every listed item into the project");
        enter(&mut store, &spot("^none", SAVE, "editall", "!idea"), day(TODAY)).unwrap();
        assert_eq!(store.items[2].project, None, "^none should take them out again");
    }

    #[test]
    fn a_project_shows_the_time_logged_on_its_tasks() {
        let mut store = with_project("project-time");
        let at = |hour: u32| day(TODAY).and_hms_opt(hour, 0, 0).unwrap();
        store.journal.record(at(9), item("tap"), at(9));
        store.journal.record(at(11), Target::Stop, at(11));
        let found = typed(&store, &spot("^shed", "", "", ""), day(TODAY)).unwrap();
        assert!(row(&found, "shed")["d_meta"].as_str().unwrap().ends_with("2:00 on its tasks"), "a project's details should total the time of its tasks");
    }

    #[test]
    fn refuses_to_act_without_a_selection() {
        let mut store = store("nothing");
        let error = enter(&mut store, &spot("zzz +all", "", "", ""), day(TODAY)).err();
        assert_eq!(error.as_deref(), Some(NOTHING_SELECTED), "↩ with nothing selected should say so");
        let gone = enter(&mut store, &spot("", "today", "one:missing", ""), day(TODAY));
        assert!(gone.is_err(), "acting on a vanished item should fail cleanly");
    }

    fn heading(action: &Value) -> (&str, &str, &str) {
        (action["variables"]["view"].as_str().unwrap_or_default(), action["variables"]["back"].as_str().unwrap_or_default(), text_of(action, "status"))
    }

    #[test]
    fn shift_enter_acts_on_what_the_hotkey_filter_lists() {
        let mut store = store("scopedall");
        store.scope = "#home".into();
        let menu = all(&store, &spot("", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(heading(&menu), ("all", "#home", "Actions for all 2 listed  ·  Open · #home"), "⌘⇧↩ should act on the items the filter lists");
        let done = enter(&mut store, &spot("", "all-done", "all", "#home"), day(TODAY)).unwrap();
        assert_eq!((text_of(&done, "notice"), text_of(&done, "query")), ("Marked done: 2 items", ""), "the batch should stay inside the filter and leave the line as it was typed");
        assert!(store.items[0].is_open() && store.items[1].is_open(), "items outside the filter should stay open");
    }

    #[test]
    fn shift_enter_leaves_a_time_at_the_end_out_of_the_search() {
        let store = store("timedall");
        let menu = all(&store, &spot("task 14:30", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(heading(&menu), ("all", "task", "Actions for all 4 listed  ·  Open · task"), "⌘⇧↩ should list what the line lists, without its time");
    }

    #[test]
    fn shift_enter_in_a_view_acts_on_the_items_the_view_shows() {
        let store = store("viewall");
        for (view, filter, back, told) in [
            ("board", "", "+all", "Actions for all 4 listed  ·  Open"),
            (STATS_VIEW, "", "+all", "Actions for all 4 listed  ·  Open"),
            ("timeline", "#home", "#home +all", "Actions for all 2 listed  ·  Open · #home"),
            ("board", "+done", "+done", "Actions for all 1 listed  ·  Done"),
        ] {
            let menu = all(&store, &spot(filter, "", view, ""), day(TODAY)).unwrap();
            assert_eq!(heading(&menu), ("all", back, told), "⌘⇧↩ in {view} with {filter:?} should act on what the view shows");
        }
    }

    #[test]
    fn shift_enter_on_a_line_that_lists_no_items_says_so() {
        let store = store("commandall");
        for line in ["budget", "budget week #lexer 10h", "undo", "nudges", "bar", "demo", "+15m tea", "lunch 30, mail"] {
            let pressed = all(&store, &spot(line, "", "", ""), day(TODAY)).unwrap();
            assert!(pressed.get("variables").is_none(), "⌘⇧↩ on {line:?} should not open the menu for items");
            assert_eq!(text_of(&pressed, "notice"), keys::spell(NOT_A_LIST), "⌘⇧↩ on {line:?} should say that no items are listed");
        }
    }

    #[test]
    fn command_shift_enter_does_nothing_where_shift_enter_does_nothing() {
        let store = store("inertall");
        for (view, back) in [(HELP_VIEW, ""), (EDIT_ALL_VIEW, "task"), ("block:2026-11-29T09:00", "yesterday"), (RETAG_VIEW, "yesterday"), ("remedit:r1", "reminders")] {
            assert_eq!(all(&store, &spot("task tap", "", view, back), day(TODAY)).unwrap(), json!({}), "⌘⇧↩ in {view:?} should do nothing");
        }
    }

    #[test]
    fn shift_enter_in_the_glance_retags_its_blocks_and_the_way_back_is_kept() {
        let mut store = day_of_work("glanceretag");
        let opened = all(&store, &spot("today #work", "", GLANCE_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(heading(&opened), ("retag", "from:glance today #work", "Retagging 2 blocks  ·  today"), "⌘⇧↩ in the glance should retag the blocks it draws");
        let done = enter(&mut store, &spot("#deep", SAVE, RETAG_VIEW, "from:glance today #work"), day(TODAY)).unwrap();
        assert_eq!((heading(&done).0, heading(&done).1, text_of(&done, "query")), ("time", FROM_GLANCE, "today #work"), "retagging should show the blocks, one step from the glance");
    }

    #[test]
    fn a_block_edit_opened_through_the_glance_still_leads_back_to_it() {
        let mut store = day_of_work("glanceblock");
        let listed = enter(&mut store, &spot("today", "", GLANCE_VIEW, ""), day(TODAY)).unwrap();
        let block = uids(&listed)[0].clone();
        let editing = enter(&mut store, &spot("today", &block, TIME_VIEW, FROM_GLANCE), day(TODAY)).unwrap();
        assert_eq!(editing["variables"]["back"], "from:glance today", "a block's edit should remember that the glance listed it");
        for back in [leave(&store, &spot("", "", &block, "from:glance today"), day(TODAY)), enter(&mut store, &spot("delete", SAVE, &block, "from:glance today"), day(TODAY)).unwrap()] {
            assert_eq!((heading(&back).0, heading(&back).1, text_of(&back, "query")), ("time", FROM_GLANCE, "today"), "leaving or saving the edit should return to the blocks, one step from the glance");
        }
        let plain = enter(&mut store, &spot("today", "block:2026-11-29T09:00", TIME_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(plain["variables"]["back"], "today", "a block opened from the time view should only remember its filter");
    }

    #[test]
    fn stats_keeps_its_place_through_an_item_menu_and_the_item_keys() {
        let mut store = store("statsplace");
        let menu = enter(&mut store, &spot("#home", "tap", STATS_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(heading(&menu), ("one:tap", "from:stats #home", "Actions for: task tap"), "↩ in stats should remember stats and its filter");
        let returns = [
            ("leaving the menu", leave(&store, &spot("", "", "one:tap", "from:stats #home"), day(TODAY))),
            ("an entry", enter(&mut store, &spot("", "today", "one:tap", "from:stats #home"), day(TODAY)).unwrap()),
            ("⌘T", shortcut(&mut store, "today", &spot("#home", "tap", STATS_VIEW, ""), day(TODAY)).unwrap()),
            ("saving an edit", draft::saved(&mut store, "tap", "task tap #home", "from:stats #home", day(TODAY))),
        ];
        for (what, back) in returns {
            assert_eq!((heading(&back).0, text_of(&back, "query"), uids(&back)), (STATS_VIEW, "#home", vec!["tap".to_string(), "idea".to_string()]), "{what} should return to stats with its filter");
        }
        let every = enter(&mut store, &spot("", "every", "one:tap", "from:stats #home"), day(TODAY)).unwrap();
        assert_eq!(heading(&every), ("all", "#home +all", "Actions for all 2 listed  ·  Open · #home"), "Everything listed… should take what stats lists");
    }

    #[test]
    fn command_k_drops_the_selected_item_without_its_menu() {
        let mut store = store("dropkey");
        assert!(is_key("drop"), "drop should be one of the item keys");
        let dropped = shortcut(&mut store, "drop", &spot("task", "tap", "", ""), day(TODAY)).unwrap();
        assert_eq!((text_of(&dropped, "notice"), text_of(&dropped, "query"), uids(&dropped).contains(&"tap".to_string())), ("Dropped: task tap  ·  +dropped lists it", "task", false), "⌘K should drop the item and keep the line");
        let again = shortcut(&mut store, "drop", &spot("+dropped", "tap", "", ""), day(TODAY));
        assert_eq!(again, Err("Not for a dropped item: task tap".to_string()), "⌘K on a dropped item should be refused");
        let in_stats = shortcut(&mut store, "drop", &spot("#admin", "overdue", STATS_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!((heading(&in_stats).0, text_of(&in_stats, "notice")), (STATS_VIEW, "Dropped: task overdue  ·  +dropped lists it"), "⌘K should work in stats and return there");
    }

    #[test]
    fn keys_that_do_nothing_clear_the_working_notice() {
        let mut store = store("settled");
        let quiet = json!({ "update": { "ids": { "notice": { "text": "", "colour": QUIET } } } });
        let pressed = [
            ("↩ on a row that only explains", enter(&mut store, &spot("", "none:gap", "", ""), day(TODAY)).unwrap()),
            ("↩ in the board", enter(&mut store, &spot("", "", "board", ""), day(TODAY)).unwrap()),
            ("↩ in a menu narrowed to nothing", enter(&mut store, &spot("zzz", "", "one:tap", ""), day(TODAY)).unwrap()),
            ("⌘D in the time view", shortcut(&mut store, "done", &spot("", "tap", TIME_VIEW, ""), day(TODAY)).unwrap()),
            ("⌥↩ in a menu", shortcut(&mut store, START_LINE, &spot("x", "", "one:tap", ""), day(TODAY)).unwrap()),
        ];
        for (what, action) in pressed {
            assert_eq!(action, quiet, "{what} should clear the notice and change nothing else");
        }
    }

    #[test]
    fn the_clock_does_not_start_on_an_item_that_is_not_open() {
        let mut store = store("startdone");
        let refused = enter(&mut store, &spot("", "start", "one:finished", "+done"), day(TODAY));
        assert_eq!(refused, Err("Not for a done item: task finished".to_string()), "starting should refuse a finished item");
        assert_eq!(store.journal.running(store.now), None, "the clock should stay stopped");
    }

    #[test]
    fn rows_name_the_keys_that_work_where_they_are() {
        let store = store("rowkeys");
        let keys = |action: &Value, uid: &str| row(action, uid)["d_keys"].as_str().unwrap().to_string();
        assert_eq!(keys(&start(&store, "glance", day(TODAY)), "view:glance"), VIEW_ROW_KEYS, "a view's row in the list should not offer a way back to the list");
        assert_eq!(keys(&start(&store, "glance week", day(TODAY)), "view:glance week"), VIEW_ROW_KEYS, "a filtered view's row should say the same");
        assert_eq!(keys(&start(&store, "task 23:00", day(TODAY)), NOTHING), "", "a row that only explains should offer no key");
        assert_eq!(keys(&open_view(&store, STATS_VIEW, "", day(TODAY)).unwrap(), "tap"), keys::spell(STATS_KEYS), "an item in stats should not offer ⇥");
        assert_eq!(keys(&start(&store, "task", day(TODAY)), "tap"), keys::spell(SEARCH_KEYS), "an item in the list should name its keys as they are set");
        assert!(!STATS_KEYS.contains('⇥') && SEARCH_KEYS.contains('⇥'), "⇥ should be offered in the list only");
        for (keys, place) in [(SEARCH_KEYS, "the list"), (STATS_KEYS, "stats")] {
            assert!(keys.contains("{drop} drop") && keys.lines().count() == 3, "an item in {place} should name the drop key within the three lines the pane has");
        }
    }

    const ASKED: &str = "? how do I add an idea";

    fn with_a_model(name: &str) -> Store {
        let mut store = store(name);
        store.chat = ask::chat("http://localhost:8080", "oracle", "", store.dir.join("cache"));
        store
    }

    fn model_says(store: &Store, question: &str, reply: Result<&str, &str>) {
        let chat = store.chat.as_ref().unwrap();
        let said = reply.map(|content| json!({ "choices": [{ "message": { "content": content } }] })).map_err(str::to_string);
        ask::asked_with(chat, &help_lines(), &ask::normal(question), seconds(store), move |_, _| said.clone());
    }

    fn naming(titles: &[&str]) -> String {
        let keys: Vec<String> = titles.iter().map(|title| format!("article:{}", topic_number(title))).collect();
        json!({ "lines": keys }).to_string()
    }

    #[test]
    fn the_model_is_shown_each_help_line_with_what_to_type() {
        let lines = help_lines();
        let undo = lines.iter().find(|line| line.key == format!("article:{}", topic_number("undo"))).unwrap();
        let (topic, entries) = (&guide::TOPICS[topic_number("undo")], help_entries());
        assert!(undo.text.starts_with(&format!("{}. {}", keys::spell(topic.title), keys::spell(topic.note))), "a line should be shown as the help lists it");
        assert!(undo.text.contains(&format!("{}: {}", keys::spell(topic.examples[0].0), keys::spell(topic.examples[0].1))), "and with its examples of what to type");
        assert_eq!(lines.len(), entries.len(), "every row of the help should be there to pick, the views too");
        assert!(lines.iter().any(|line| line.text.starts_with("Board. ")), "a view is shown by its title and note");
    }

    #[test]
    fn a_question_without_a_chat_model_lists_no_help() {
        let store = store("ask-none");
        assert_eq!(uids(&typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap()), [CAPTURE, START_LINE], "a setup without a chat model should answer as it did");
    }

    #[test]
    fn a_question_no_line_holds_waits_for_the_model() {
        let store = with_a_model("ask-wait");
        let action = typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action)[0], ASKING, "the first row should say that the model is being asked");
        assert_eq!((row(&action, ASKING)["title.text"].as_str(), row(&action, ASKING)["d_keys"].as_str()), (Some(ASKING_TITLE), Some("")), "and offer no key");
    }

    #[test]
    fn the_models_answer_is_help_lines_in_its_order() {
        let store = with_a_model("ask-answer");
        typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap();
        model_says(&store, "how do I add an idea", Ok(&naming(&["A line of plain words", "!idea"])));
        let action = typed(&store, &spot("?  How do I add an idea?", "", "", ""), day(TODAY)).unwrap();
        let expected = [format!("article:{}", topic_number("A line of plain words")), format!("article:{}", topic_number("!idea"))];
        assert_eq!(&uids(&action)[..2], expected, "the lines the model named should lead the list, the best first");
        assert_eq!(row(&action, &expected[0])["d_keys"], HELP_KEYS, "and be help lines like any other: ↩ opens the article");
    }

    #[test]
    fn words_that_a_line_holds_do_not_reach_the_model() {
        let store = with_a_model("ask-words");
        let action = typed(&store, &spot("? undo", "", "", ""), day(TODAY)).unwrap();
        assert_eq!(uids(&action)[0], format!("article:{}", topic_number("undo")), "plain words should be answered at once");
        assert!(!store.dir.join("cache").exists(), "and nothing should be asked");
    }

    #[test]
    fn a_task_that_begins_with_help_never_reaches_the_model() {
        let store = with_a_model("ask-task");
        assert_eq!(uids(&typed(&store, &spot("help sara with jokes", "", "", ""), day(TODAY)).unwrap()), [CAPTURE, START_LINE], "only ? asks the model: help can begin a task");
        assert!(!store.dir.join("cache").exists(), "a task's text should stay on this machine's disk");
    }

    #[test]
    fn a_model_that_names_nothing_leaves_the_list_as_it_was() {
        let store = with_a_model("ask-nothing");
        typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap();
        model_says(&store, "how do I add an idea", Ok(r#"{"lines": []}"#));
        assert_eq!(uids(&typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap()), [CAPTURE, START_LINE], "no help found should list no help");
    }

    #[test]
    fn a_model_that_fails_says_why() {
        let store = with_a_model("ask-failed");
        typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap();
        model_says(&store, "how do I add an idea", Err("(7) Failed to connect to localhost port 8080"));
        let action = typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap();
        assert_eq!((uids(&action)[0].as_str(), row(&action, UNANSWERED)["title.text"].as_str()), (UNANSWERED, Some(UNANSWERED_TITLE)), "the first row should say that no answer came");
        assert_eq!(row(&action, UNANSWERED)["meta.text"], "(7) Failed to connect to localhost port 8080", "with the reason under it");
    }

    #[test]
    fn the_help_asks_the_model_when_no_line_holds_the_words() {
        let store = with_a_model("ask-help");
        let waiting = typed(&store, &spot("how do I add an idea", "", HELP_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(uids(&waiting), [ASKING], "the help should wait for the model instead of saying No help on that");
        model_says(&store, "how do I add an idea", Ok(&naming(&["!idea"])));
        let answered = typed(&store, &spot("how do I add an idea", "", HELP_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(uids(&answered), [format!("article:{}", topic_number("!idea"))], "and then list what it named");
        model_says(&store, "zzz", Ok(r#"{"lines": []}"#));
        typed(&store, &spot("zzz", "", HELP_VIEW, ""), day(TODAY)).unwrap();
        model_says(&store, "zzz", Ok(r#"{"lines": []}"#));
        let nothing = typed(&store, &spot("zzz", "", HELP_VIEW, ""), day(TODAY)).unwrap();
        assert_eq!(nothing["update"]["ids"]["items"]["placeholder"], NO_HELP, "a model that names nothing should leave No help on that");
    }

    #[test]
    fn return_on_the_waiting_row_does_nothing() {
        let mut store = with_a_model("ask-enter");
        let pressed = enter(&mut store, &spot(ASKED, ASKING, "", ""), day(TODAY)).unwrap();
        assert_eq!(pressed, json!({ "update": { "ids": { "notice": { "text": "", "colour": QUIET } } } }), "there is nothing to open yet");
    }

    #[test]
    fn a_waiting_list_quickens_the_pulse_and_remembers_the_question() {
        let store = with_a_model("ask-pulse");
        let waiting = with_pulse(typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap(), Some(ASKED));
        assert_eq!((&waiting["pulse"], &waiting["variables"]["asked"]), (&json!({ "interval": ASKING_BEAT }), &json!(ASKED)), "the panel should look again every second, for this line");
        let other = with_pulse(typed(&store, &spot("tap", "", "", ""), day(TODAY)).unwrap(), Some("tap"));
        assert_eq!((&other["pulse"], &other["variables"]["asked"]), (&Value::Null, &json!("")), "another line should forget the question and leave the pulse alone");
        let told = json!({ "update": { "ids": { "notice": { "text": "Done" } } } });
        assert_eq!(with_pulse(told.clone(), Some("tap")), told, "an answer that lists nothing should pass as it is");
    }

    #[test]
    fn a_tick_brings_the_answer_and_slows_the_pulse_again() {
        let store = with_a_model("ask-tick");
        typed(&store, &spot(ASKED, "", "", ""), day(TODAY)).unwrap();
        let waiting = tick(&store, "", "", "", ASKED);
        assert_eq!((uids_or_none(&waiting), &waiting["pulse"]), (None, &json!({ "interval": ASKING_BEAT })), "a tick before the answer should only keep looking");
        model_says(&store, "how do I add an idea", Ok(&naming(&["!idea"])));
        let arrived = tick(&store, "", "", "", ASKED);
        assert_eq!(uids(&arrived)[0], format!("article:{}", topic_number("!idea")), "the tick after the answer should list it");
        assert_eq!((&arrived["pulse"], &arrived["variables"]["asked"]), (&json!({ "interval": BEAT }), &json!("")), "and stop looking");
        assert!(arrived["update"]["ids"]["o_clock"]["text"].is_string(), "the clock line should still be refreshed");
    }

    #[test]
    fn a_tick_with_nothing_asked_keeps_the_slow_pulse() {
        let store = with_a_model("ask-quiet");
        for (view, asked) in [("", ""), (GLANCE_VIEW, ASKED), ("one:tap", ASKED)] {
            let quiet = tick(&store, view, "", "", asked);
            assert_eq!((uids_or_none(&quiet), &quiet["pulse"]), (None, &json!({ "interval": BEAT })), "{view:?} with {asked:?} should redraw no list");
        }
    }
}
