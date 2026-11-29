use crate::capture::area_name;
use crate::days::Window;
use crate::item::Item;
use crate::journal::{spent, tidy, Block, Journal, Target, Transition};
use chrono::{Duration, NaiveDateTime};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

pub const UNTAGGED: &str = "untagged";
const GONE: &str = "an item that is gone";
const DUMP: &str = "select at, line, logged_at from transitions order by at, id";

pub fn hm(span: Duration) -> String {
    let minutes = span.num_minutes().max(0);
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

pub fn clock_time(moment: NaiveDateTime) -> String {
    moment.format("%H:%M").to_string()
}

fn item_of<'a>(items: &'a [Item], id: &str) -> Option<&'a Item> {
    items.iter().find(|item| item.id == id)
}

pub fn line_text(line: &str) -> String {
    line.split_whitespace().filter(|word| area_name(word).is_none()).collect::<Vec<_>>().join(" ")
}

pub fn name(target: &Target, items: &[Item]) -> String {
    match target {
        Target::Stop => String::new(),
        Target::Line(line) => line.clone(),
        Target::Item(id) => item_of(items, id).map_or(GONE.to_string(), |item| item.text.clone()),
    }
}

pub fn areas_of(target: &Target, items: &[Item]) -> BTreeSet<String> {
    match target {
        Target::Stop => BTreeSet::new(),
        Target::Line(line) => line.split_whitespace().filter_map(area_name).collect(),
        Target::Item(id) => item_of(items, id).map(|item| item.areas.clone()).unwrap_or_default(),
    }
}

fn ending(journal: &Journal, target: &Target, at: NaiveDateTime, items: &[Item]) -> Option<String> {
    let running = journal.running(at).filter(|block| !block.target.same(target))?;
    Some(format!("ends {} at {}", name(&running.target, items), clock_time(at)))
}

pub fn effect(journal: &Journal, target: &Target, at: Option<NaiveDateTime>, now: NaiveDateTime, items: &[Item]) -> String {
    let from = at.map_or("from now".to_string(), |at| format!("from {}", clock_time(at)));
    let ends = ending(journal, target, at.unwrap_or(now), items);
    [Some(from), ends].into_iter().flatten().collect::<Vec<_>>().join("  ·  ")
}

pub fn start(journal: &mut Journal, target: Target, at: Option<NaiveDateTime>, now: NaiveDateTime, items: &[Item]) -> Result<String, String> {
    let at = at.unwrap_or(now);
    if at > now {
        return Err(format!("{} has not happened yet", clock_time(at)));
    }
    let message = format!("{} from {}", name(&target, items), clock_time(at));
    journal.record(at, target, now);
    journal.save().map(|_| message)
}

pub fn stop(journal: &mut Journal, now: NaiveDateTime, items: &[Item]) -> Result<String, String> {
    let running = journal.running(now).ok_or("Nothing is running")?;
    let message = format!("Stopped {} · {}", name(&running.target, items), hm(running.length(now)));
    journal.record(now, Target::Stop, now);
    journal.save().map(|_| message)
}

pub fn spent_on(journal: &Journal, target: &Target, window: Option<Window>, now: NaiveDateTime) -> Duration {
    let blocks = match window {
        Some(window) => journal.blocks_within(window.since, window.until, now),
        None => journal.blocks(),
    };
    let own: Vec<Block> = blocks.into_iter().filter(|block| block.target.same(target)).collect();
    spent(&own, now)
}

pub fn logged(journal: &Journal, window: Window, now: NaiveDateTime) -> Duration {
    spent(&journal.blocks_within(window.since, window.until, now), now)
}

pub fn by_area(journal: &Journal, items: &[Item], window: Window, now: NaiveDateTime, wanted: &dyn Fn(&Target) -> bool) -> BTreeMap<String, Duration> {
    let mut totals: BTreeMap<String, Duration> = BTreeMap::new();
    for block in journal.blocks_within(window.since, window.until, now).iter().filter(|block| wanted(&block.target)) {
        let areas = areas_of(&block.target, items);
        let named = if areas.is_empty() { BTreeSet::from([UNTAGGED.to_string()]) } else { areas };
        for area in named {
            *totals.entry(area).or_insert_with(Duration::zero) += block.length(now);
        }
    }
    totals
}

pub fn status(journal: &Journal, items: &[Item], today: Window, now: NaiveDateTime) -> String {
    let total = format!("{} logged today", hm(logged(journal, today, now)));
    match journal.running(now) {
        Some(block) => format!("▶ {} · {} since {}  ·  {total}", name(&block.target, items), hm(block.length(now)), clock_time(block.start)),
        None => format!("Nothing running  ·  {total}"),
    }
}

pub fn linked(line: &str, items: &[Item]) -> Target {
    let text = line_text(line).to_lowercase();
    let matching = items.iter().find(|item| item.text.to_lowercase() == text && !text.is_empty());
    matching.map_or_else(|| Target::Line(tidy(line)), |item| Target::Item(item.id.clone()))
}

fn imported(row: &Value, items: &[Item]) -> Result<Transition, String> {
    let text = |key: &str| row[key].as_str().ok_or_else(|| format!("tally row without {key}: {row}"));
    let moment = |key: &str| text(key).and_then(|stamp| NaiveDateTime::parse_from_str(&stamp.chars().take(16).collect::<String>(), "%Y-%m-%dT%H:%M").map_err(|error| format!("{stamp}: {error}")));
    let line = text("line")?;
    let target = if line.trim().is_empty() { Target::Stop } else { linked(line, items) };
    Ok(Transition { at: moment("at")?, target, logged: moment("logged_at")? })
}

pub fn read_tally(dump: &str, items: &[Item]) -> Result<Vec<Transition>, String> {
    if dump.trim().is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<Value> = serde_json::from_str(dump).map_err(|error| format!("unreadable tally dump: {error}"))?;
    rows.iter().map(|row| imported(row, items)).collect()
}

fn dump_tally(database: &Path) -> Result<String, String> {
    if !database.is_file() {
        return Err(format!("{}: no such file", database.display()));
    }
    let output = Command::new("sqlite3").arg("-json").arg("-readonly").arg(database).arg(DUMP).output().map_err(|error| format!("sqlite3: {error}"))?;
    if !output.status.success() {
        return Err(format!("sqlite3: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn import_tally(journal: &mut Journal, database: &Path, items: &[Item], aliases: &crate::aliases::Aliases) -> Result<String, String> {
    let mut incoming = read_tally(&dump_tally(database)?, items)?;
    for change in &mut incoming {
        if let Target::Line(line) = &change.target {
            change.target = Target::Line(crate::aliases::line(line, aliases));
        }
    }
    let linked = incoming.iter().filter(|change| matches!(change.target, Target::Item(_))).count();
    let before = journal.transitions.len();
    let mut merged = std::mem::take(&mut journal.transitions);
    merged.extend(incoming.iter().cloned());
    journal.transitions = crate::journal::tidied(merged);
    journal.save()?;
    Ok(format!("Read {} transitions from tally, {linked} linked to items; the journal went from {before} to {}", incoming.len(), journal.transitions.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days;
    use crate::item::fixtures::task;
    use crate::journal::fixtures::{at, item, journal, line};

    fn items() -> Vec<Item> {
        let mut tap = task("tap", &["home", "repairs"], "2026-11-05");
        tap.text = "Fix tap".into();
        vec![tap]
    }

    fn whole_day() -> Window {
        days::today(at("12:00"), Duration::zero())
    }

    #[test]
    fn formats_spans_as_hours_and_minutes() {
        for (minutes, expected) in [(0, "0:00"), (5, "0:05"), (65, "1:05"), (600, "10:00"), (-5, "0:00")] {
            assert_eq!(hm(Duration::minutes(minutes)), expected, "hm({minutes} min) should be {expected}");
        }
    }

    #[test]
    fn names_targets_and_reads_their_areas() {
        let items = items();
        let areas = |target: &Target| areas_of(target, &items).into_iter().collect::<Vec<_>>();
        assert_eq!((name(&item("tap"), &items), areas(&item("tap"))), ("Fix tap".to_string(), vec!["home".to_string(), "repairs".to_string()]), "an item's time should carry its text and areas");
        assert_eq!((name(&line("mail #Work"), &items), areas(&line("mail #Work"))), ("mail #Work".to_string(), vec!["work".to_string()]), "a line's tags should be its areas");
        assert_eq!(name(&item("missing"), &items), GONE, "a deleted item should still have a name");
    }

    #[test]
    fn describes_what_starting_will_do() {
        let items = items();
        let journal = journal(&[("09:00", line("mail"))]);
        assert_eq!(effect(&journal, &item("tap"), None, at("10:00"), &items), "from now  ·  ends mail at 10:00", "starting should say what it ends");
        assert_eq!(effect(&journal, &item("tap"), Some(at("09:30")), at("10:00"), &items), "from 09:30  ·  ends mail at 09:30", "a backfill should say when");
        assert_eq!(effect(&journal, &line("Mail"), None, at("10:00"), &items), "from now", "resuming the running task should end nothing");
    }

    #[test]
    fn refuses_to_start_in_the_future_and_to_stop_nothing() {
        let items = items();
        let mut journal = journal(&[]);
        let future = start(&mut journal, item("tap"), Some(at("11:00")), at("10:00"), &items);
        assert_eq!(future, Err("11:00 has not happened yet".to_string()), "a start in the future should be refused");
        assert_eq!(stop(&mut journal, at("10:00"), &items), Err("Nothing is running".to_string()), "stop with nothing running should say so");
    }

    #[test]
    fn totals_time_by_area_counting_every_area_of_a_block() {
        let items = items();
        let journal = journal(&[("09:00", item("tap")), ("10:00", line("mail #work")), ("10:30", line("coffee")), ("10:45", Target::Stop)]);
        let totals = by_area(&journal, &items, whole_day(), at("12:00"), &|_| true);
        let shown: Vec<(&str, String)> = totals.iter().map(|(area, span)| (area.as_str(), hm(*span))).collect();
        let expected = [("home", "1:00"), ("repairs", "1:00"), (UNTAGGED, "0:15"), ("work", "0:30")];
        assert_eq!(shown, expected.map(|(area, span)| (area, span.to_string())), "by_area should count a block under each of its areas");
        assert_eq!(hm(logged(&journal, whole_day(), at("12:00"))), "1:45", "logged should add every block once");
        assert_eq!(hm(spent_on(&journal, &item("tap"), None, at("12:00"))), "1:00", "spent_on should total one target");
    }

    #[test]
    fn status_says_what_runs_and_how_much_is_logged() {
        let items = items();
        let running = journal(&[("09:00", line("mail")), ("09:30", item("tap"))]);
        assert_eq!(status(&running, &items, whole_day(), at("10:10")), "▶ Fix tap · 0:40 since 09:30  ·  1:10 logged today", "status should name the running task");
        let stopped = journal(&[("09:00", line("mail")), ("09:30", Target::Stop)]);
        assert_eq!(status(&stopped, &items, whole_day(), at("10:10")), "Nothing running  ·  0:30 logged today", "status should say when nothing runs");
    }

    #[test]
    fn reads_a_tally_dump_and_links_lines_to_items() {
        let dump = r#"[{"at":"2026-11-28T09:00","line":"fix TAP #home","logged_at":"2026-11-28T09:00"},
            {"at":"2026-11-28T10:00","line":"mail  #w","logged_at":"2026-11-28T10:00:31"},
            {"at":"2026-11-28T10:30","line":"","logged_at":"2026-11-28T10:30"}]"#;
        let read = read_tally(dump, &items()).unwrap();
        let targets: Vec<Target> = read.iter().map(|change| change.target.clone()).collect();
        assert_eq!(targets, [item("tap"), line("mail #w"), Target::Stop], "a line matching an item's text should be linked, the rest kept, an empty line read as a stop");
        assert_eq!(read_tally("", &items()).unwrap(), Vec::new(), "an empty tally database should import nothing");
        assert!(read_tally("[{\"at\":\"x\"}]", &items()).is_err(), "a broken dump should be refused");
    }
}
