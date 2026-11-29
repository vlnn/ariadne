use crate::item::{Item, Kind, Status};
use chrono::{Datelike, Days, Duration, NaiveDate};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const WEEKS_BACK: u64 = 6;
const OLDEST: usize = 5;

struct Bar {
    name: String,
    size: usize,
    shown: String,
}

fn bar(name: &str, size: usize) -> Bar {
    Bar { name: name.to_string(), size, shown: size.to_string() }
}

fn heading(key: &str, title: &str) -> Value {
    json!({
        "uid": format!("{key}:title"),
        "aname.text": title,
        "aname.colour": "tertiaryLabelColor",
        "abar.opacity": 0.0,
        "acount.text": "",
    })
}

fn bar_row(key: &str, number: usize, bar: &Bar, most: usize) -> Value {
    json!({
        "uid": format!("{key}:{number}"),
        "aname.text": bar.name,
        "abar.progress": bar.size as f64 / most.max(1) as f64,
        "acount.text": bar.shown,
    })
}

fn section(key: &str, title: &str, bars: Vec<Bar>) -> Vec<Value> {
    if bars.is_empty() {
        return Vec::new();
    }
    let most = bars.iter().map(|bar| bar.size).max().unwrap_or(0);
    let rows = bars.iter().enumerate().map(|(number, bar)| bar_row(key, number, bar, most));
    std::iter::once(heading(key, title)).chain(rows).collect()
}

fn open<'a>(items: &[&'a Item]) -> Vec<&'a Item> {
    items.iter().copied().filter(|item| item.is_open()).collect()
}

fn area_bar(area: &str, items: &[&Item], today: NaiveDate) -> Bar {
    let picked = items.iter().filter(|item| item.is_picked_for(today)).count();
    let shown = if picked > 0 { format!("{} · {picked}☀︎", items.len()) } else { items.len().to_string() };
    Bar { name: format!("#{area}"), size: items.len(), shown }
}

fn area_bars(items: &[&Item], today: NaiveDate) -> Vec<Bar> {
    let mut by_area: BTreeMap<&str, Vec<&Item>> = BTreeMap::new();
    for item in open(items) {
        for area in &item.areas {
            by_area.entry(area).or_default().push(item);
        }
    }
    by_area.iter().map(|(area, items)| area_bar(area, items, today)).collect()
}

fn kind_bars(items: &[&Item]) -> Vec<Bar> {
    let open = open(items);
    let of = |kind: Kind| open.iter().filter(|item| item.kind == kind).count();
    vec![bar("tasks", of(Kind::Task)), bar("projects", of(Kind::Project)), bar("ideas", of(Kind::Idea))]
}

fn due_bucket(item: &Item, today: NaiveDate) -> &'static str {
    match item.due.map(|due| (due - today).num_days()) {
        None => "no date",
        Some(days) if days < 0 => "overdue",
        Some(days) if days < 7 => "next 7 days",
        Some(days) if days < 14 => "the 7 after",
        Some(_) => "later",
    }
}

fn due_bars(items: &[&Item], today: NaiveDate) -> Vec<Bar> {
    let open = open(items);
    let of = |bucket: &str| open.iter().filter(|item| due_bucket(item, today) == bucket).count();
    ["overdue", "next 7 days", "the 7 after", "later", "no date"].into_iter().map(|bucket| bar(bucket, of(bucket))).collect()
}

pub fn week_start(day: NaiveDate) -> NaiveDate {
    day.checked_sub_days(Days::new(u64::from(day.weekday().num_days_from_monday()))).unwrap_or(day)
}

pub fn week_label(start: NaiveDate) -> String {
    start.format("%b %-d").to_string()
}

fn done_bars(items: &[&Item], today: NaiveDate) -> Vec<Bar> {
    let done_in = |start: NaiveDate| items.iter().filter(|item| item.status == Status::Done && item.done.map(week_start) == Some(start)).count();
    let starts = (0..WEEKS_BACK).rev().filter_map(|back| week_start(today).checked_sub_days(Days::new(7 * back)));
    starts.map(|start| bar(&week_label(start), done_in(start))).collect()
}

fn oldest_bars(items: &[&Item], today: NaiveDate) -> Vec<Bar> {
    let mut open = open(items);
    open.sort_by_key(|item| item.created);
    let age = |item: &Item| (today - item.created).num_days().max(0) as usize;
    open.iter().take(OLDEST).map(|item| Bar { name: item.text.clone(), size: age(item), shown: format!("{} d", age(item)) }).collect()
}

pub fn time_rows(key: &str, title: &str, totals: &BTreeMap<String, Duration>) -> Vec<Value> {
    let named = |area: &str| if area == crate::clock::UNTAGGED { area.to_string() } else { format!("#{area}") };
    let bars = totals.iter().map(|(area, span)| Bar { name: named(area), size: span.num_minutes().max(0) as usize, shown: crate::clock::hm(*span) });
    section(key, title, bars.filter(|bar| bar.size > 0).collect())
}

pub fn span_rows(key: &str, title: &str, spans: &[(String, Duration)]) -> Vec<Value> {
    let bars = spans.iter().map(|(name, span)| Bar { name: name.clone(), size: span.num_minutes().max(0) as usize, shown: crate::clock::hm(*span) });
    section(key, title, bars.collect())
}

pub fn area_rows(items: &[&Item], today: NaiveDate) -> Vec<Value> {
    section("area", "OPEN BY AREA", area_bars(items, today))
}

pub fn stats_rows(items: &[&Item], today: NaiveDate) -> Vec<Value> {
    let sections = [
        area_rows(items, today),
        section("kind", "OPEN BY KIND", kind_bars(items)),
        section("due", "OPEN BY DUE DATE", due_bars(items, today)),
        section("done", "DONE PER WEEK", done_bars(items, today)),
        section("old", "OLDEST OPEN", oldest_bars(items, today)),
    ];
    sections.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};

    const TODAY: &str = "2026-11-29";

    fn sample() -> Vec<Item> {
        let mut picked = task("picked", &["work", "home"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let mut overdue = task("overdue", &["admin"], "2026-10-30");
        overdue.due = Some(day("2026-11-20"));
        let mut soon = task("soon", &["home"], "2026-11-20");
        soon.due = Some(day("2026-12-03"));
        soon.kind = Kind::Project;
        let mut idea = task("idea", &["home"], "2026-11-04");
        idea.kind = Kind::Idea;
        let mut done_now = task("done-now", &["home"], "2026-11-02");
        done_now.toggle_done(day("2026-11-27"));
        let mut done_then = task("done-then", &["work"], "2026-11-02");
        done_then.toggle_done(day("2026-11-10"));
        vec![picked, overdue, soon, idea, done_now, done_then]
    }

    fn shown(rows: &[Value], key: &str) -> Vec<(String, String, f64)> {
        let wanted = rows.iter().filter(|row| row["uid"].as_str().unwrap().starts_with(key) && row.get("abar.progress").is_some());
        wanted.map(|row| (row["aname.text"].as_str().unwrap().to_string(), row["acount.text"].as_str().unwrap().to_string(), row["abar.progress"].as_f64().unwrap())).collect()
    }

    fn triple(name: &str, count: &str, ratio: f64) -> (String, String, f64) {
        (name.to_string(), count.to_string(), ratio)
    }

    fn rows() -> Vec<Value> {
        let items = sample();
        let refs: Vec<&Item> = items.iter().collect();
        stats_rows(&refs, day(TODAY))
    }

    #[test]
    fn sections_come_in_order_each_under_its_heading() {
        let headings: Vec<String> = rows().iter().filter(|row| row.get("abar.progress").is_none()).map(|row| row["aname.text"].as_str().unwrap().to_string()).collect();
        assert_eq!(headings, ["OPEN BY AREA", "OPEN BY KIND", "OPEN BY DUE DATE", "DONE PER WEEK", "OLDEST OPEN"], "stats_rows should list every section under its heading");
    }

    #[test]
    fn areas_count_open_items_and_mark_todays_picks() {
        let expected = [triple("#admin", "1", 1.0 / 3.0), triple("#home", "3 · 1☀︎", 1.0), triple("#work", "1 · 1☀︎", 1.0 / 3.0)];
        assert_eq!(shown(&rows(), "area"), expected, "the area section should scale to the busiest area and mark today's picks");
    }

    #[test]
    fn kinds_and_due_dates_are_bucketed() {
        let all = rows();
        assert_eq!(shown(&all, "kind"), [triple("tasks", "2", 1.0), triple("projects", "1", 0.5), triple("ideas", "1", 0.5)], "the kind section should count open items per kind");
        let due: Vec<(String, String)> = shown(&all, "due").into_iter().map(|(name, count, _)| (name, count)).collect();
        let expected = [("overdue", "1"), ("next 7 days", "1"), ("the 7 after", "0"), ("later", "0"), ("no date", "2")];
        assert_eq!(due, expected.map(|(name, count)| (name.to_string(), count.to_string())), "the due section should bucket open items by due date");
    }

    #[test]
    fn done_items_are_counted_by_the_monday_of_their_week() {
        let done: Vec<(String, String)> = shown(&rows(), "done").into_iter().map(|(name, count, _)| (name, count)).collect();
        let expected = [("Oct 19", "0"), ("Oct 26", "0"), ("Nov 2", "0"), ("Nov 9", "1"), ("Nov 16", "0"), ("Nov 23", "1")];
        assert_eq!(done, expected.map(|(name, count)| (name.to_string(), count.to_string())), "the done section should cover the last six weeks, oldest first");
    }

    #[test]
    fn oldest_open_items_show_their_age_in_days() {
        let oldest: Vec<(String, String)> = shown(&rows(), "old").into_iter().map(|(name, count, _)| (name, count)).collect();
        let expected = [("task overdue", "30 d"), ("task picked", "28 d"), ("task idea", "25 d"), ("task soon", "9 d")];
        assert_eq!(oldest, expected.map(|(name, count)| (name.to_string(), count.to_string())), "the oldest section should list open items by age");
    }

    #[test]
    fn time_sections_show_hours_and_skip_empty_areas() {
        let totals = BTreeMap::from([("home".to_string(), Duration::minutes(90)), ("work".to_string(), Duration::minutes(45)), ("idle".to_string(), Duration::zero())]);
        let rows = time_rows("time", "TIME TODAY", &totals);
        assert_eq!(shown(&rows, "time"), [triple("#home", "1:30", 1.0), triple("#work", "0:45", 0.5)], "time_rows should scale bars to the longest and show h:mm");
        assert!(time_rows("time", "TIME TODAY", &BTreeMap::new()).is_empty(), "time_rows should be empty when nothing was logged");
    }

    #[test]
    fn an_empty_collection_has_no_area_section() {
        assert!(area_rows(&[], day(TODAY)).is_empty(), "area_rows should be empty without open items");
    }
}
