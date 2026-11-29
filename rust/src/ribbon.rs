use crate::clock::{areas_of, clock_time, hm, name};
use crate::days::Window;
use crate::html::{escaped, page};
use crate::item::Item;
use crate::journal::{spent, Block, Target};
use chrono::{Duration, NaiveDateTime, Timelike};

const CELL_MINUTES: i64 = 15;
const FIRST_HOUR: i64 = 6;
const LAST_HOUR: i64 = 22;
const PALETTE: [&str; 8] = ["#0a84ff", "#ff9f0a", "#30d158", "#bf5af2", "#ff375f", "#64d2ff", "#ffd60a", "#ac8e68"];
const SPARE: &str = "#8e8e93";
const COMPACT_FROM_DAYS: usize = 15;
pub const STYLE: &str = "
.ribbon { display: grid; grid-template-columns: 4.5em 1fr 3.2em; gap: 3px 8px; align-items: center; margin-bottom: 12px; }
.strip { display: flex; height: 18px; border-radius: 4px; overflow: hidden; background: var(--card); }
.strip i { flex: 1; }
.strip i.untracked { background: repeating-linear-gradient(45deg, var(--line), var(--line) 2px, transparent 2px, transparent 4px); }
.strip i.now { background: var(--ink); }
.scale { display: flex; color: var(--soft); font-size: 10px; }
.scale span { flex: 1; }
.ribbon.compact { gap: 2px 8px; font-size: 11px; }
.ribbon.compact .strip { height: 11px; border-radius: 3px; }
.legend.inline { display: flex; flex-wrap: wrap; gap: 4px 14px; max-width: none; }
.legend.inline span { margin-left: -8px; }
.legend.inline span:last-of-type { margin-right: 0; }
.total { text-align: right; font-variant-numeric: tabular-nums; color: var(--soft); }
.legend { display: grid; grid-template-columns: 1em 1fr 3.5em; gap: 3px 8px; max-width: 22em; margin-bottom: 12px; }
.legend b { width: 1em; height: 1em; border-radius: 3px; }
.legend b.hatch { background: repeating-linear-gradient(45deg, var(--line), var(--line) 2px, transparent 2px, transparent 4px); }
.legend span:last-child, .blocks td:nth-child(2) { text-align: right; font-variant-numeric: tabular-nums; }
.blocks { width: auto; }
.blocks td { border: 0; padding: 1px 12px 1px 0; }
";

#[derive(Debug, PartialEq)]
pub struct Group {
    pub name: String,
    pub total: Duration,
    pub colour: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cell {
    Empty,
    Untracked,
    Now,
    Of(usize),
}

pub fn group_of(target: &Target, items: &[Item]) -> String {
    let areas = areas_of(target, items);
    areas.iter().next().map_or_else(|| name(target, items), |area| format!("#{area}"))
}

pub fn groups(blocks: &[Block], now: NaiveDateTime, items: &[Item]) -> Vec<Group> {
    let mut totals: Vec<(String, Duration)> = Vec::new();
    for block in blocks {
        let key = group_of(&block.target, items);
        match totals.iter_mut().find(|(known, _)| *known == key) {
            Some((_, total)) => *total += block.length(now),
            None => totals.push((key, block.length(now))),
        }
    }
    totals.sort_by(|one, other| other.1.cmp(&one.1).then(one.0.cmp(&other.0)));
    totals.into_iter().enumerate().map(|(rank, (name, total))| Group { name, total, colour: PALETTE.get(rank).copied().unwrap_or(SPARE) }).collect()
}

fn hour_of(moment: NaiveDateTime, window: Window) -> i64 {
    (moment - window.since).num_minutes() / 60
}

pub fn hours(window: Window, blocks: &[Block], now: NaiveDateTime) -> (i64, i64) {
    let first = blocks.iter().map(|block| hour_of(block.start, window)).min().unwrap_or(FIRST_HOUR).min(FIRST_HOUR);
    let ends = blocks.iter().map(|block| (block.end.unwrap_or(now).min(window.until) - window.since + Duration::minutes(59)).num_minutes() / 60);
    (first.max(0), ends.max().unwrap_or(LAST_HOUR).max(LAST_HOUR).min(24))
}

fn tracked_until(blocks: &[Block], now: NaiveDateTime) -> Option<NaiveDateTime> {
    blocks.last().map(|block| block.end.unwrap_or(now).min(now))
}

pub fn cell(moment: NaiveDateTime, blocks: &[Block], named: &[Group], now: NaiveDateTime, items: &[Item]) -> Cell {
    if moment <= now && now < moment + Duration::minutes(CELL_MINUTES) {
        return Cell::Now;
    }
    if let Some(block) = blocks.iter().find(|block| block.start <= moment && moment < block.end.unwrap_or(now)) {
        let key = group_of(&block.target, items);
        return named.iter().position(|group| group.name == key).map_or(Cell::Empty, Cell::Of);
    }
    let inside = blocks.first().is_some_and(|first| first.start <= moment) && tracked_until(blocks, now).is_some_and(|until| moment < until);
    if inside { Cell::Untracked } else { Cell::Empty }
}

pub fn cells(window: Window, span: (i64, i64), blocks: &[Block], named: &[Group], now: NaiveDateTime, items: &[Item]) -> Vec<Cell> {
    let count = (span.1 - span.0) * 60 / CELL_MINUTES;
    let first = window.since + Duration::hours(span.0);
    (0..count).map(|number| cell(first + Duration::minutes(number * CELL_MINUTES), blocks, named, now, items)).collect()
}

pub fn untracked(blocks: &[Block], now: NaiveDateTime) -> Duration {
    let (Some(first), Some(until)) = (blocks.first(), tracked_until(blocks, now)) else {
        return Duration::zero();
    };
    (until - first.start - spent(blocks, now)).max(Duration::zero())
}

fn strip(cells: &[Cell], named: &[Group]) -> String {
    let drawn: String = cells.iter().map(|cell| match cell {
        Cell::Empty => "<i></i>".to_string(),
        Cell::Untracked => "<i class=\"untracked\"></i>".to_string(),
        Cell::Now => "<i class=\"now\"></i>".to_string(),
        Cell::Of(index) => format!("<i style=\"background:{}\"></i>", named[*index].colour),
    }).collect();
    format!("<div class=\"strip\">{drawn}</div>")
}

fn scale(window: Window, span: (i64, i64)) -> String {
    let marks: String = (span.0..span.1).step_by(2).map(|hour| format!("<span>{:02}</span>", (window.since + Duration::hours(hour)).hour())).collect();
    format!("<div class=\"scale\">{marks}</div>")
}

fn inline_legend(named: &[Group], gap: Duration) -> String {
    legend(named, gap).replacen("class=\"legend\"", "class=\"legend inline\"", 1).replace("</span><span>", " ")
}

fn legend(named: &[Group], gap: Duration) -> String {
    let mut rows: String = named.iter().map(|group| format!("<b style=\"background:{}\"></b><span>{}</span><span>{}</span>", group.colour, escaped(&group.name), hm(group.total))).collect();
    if gap > Duration::zero() {
        rows.push_str(&format!("<b class=\"hatch\"></b><span>untracked</span><span>{}</span>", hm(gap)));
    }
    format!("<div class=\"legend\">{rows}</div>")
}

fn listing(blocks: &[Block], now: NaiveDateTime, items: &[Item]) -> String {
    let rows: String = blocks.iter().map(|block| {
        let end = block.end.map_or("now".to_string(), clock_time);
        format!("<tr><td>{}–{end}</td><td>{}</td><td>{}</td></tr>", clock_time(block.start), hm(block.length(now)), escaped(&name(&block.target, items)))
    }).collect();
    format!("<table class=\"blocks\">{rows}</table>")
}

fn heading(label: &str, window: Window, blocks: &[Block], now: NaiveDateTime) -> String {
    let last = window.until.date().pred_opt().unwrap_or(window.day);
    let dates = if window.days() > 1 { format!("{} – {}", window.day.format("%-d %b"), last.format("%-d %b")) } else { window.day.format("%a %-d %b").to_string() };
    format!("{label} · {dates} · {} logged", hm(spent(blocks, now)))
}

fn inside(blocks: &[Block], day: Window, now: NaiveDateTime) -> Vec<Block> {
    let overlapping = blocks.iter().filter(|block| block.end.unwrap_or(now) > day.since && block.start < day.until);
    overlapping.map(|block| Block { start: block.start.max(day.since), end: block.end.map(|end| end.min(day.until)).or_else(|| (now >= day.until).then_some(day.until)), ..block.clone() }).collect()
}

fn day_page(window: Window, label: &str, blocks: &[Block], now: NaiveDateTime, items: &[Item]) -> String {
    let named = groups(blocks, now, items);
    let span = hours(window, blocks, now);
    let drawn = strip(&cells(window, span, blocks, &named, now, items), &named);
    let body = format!("<div class=\"ribbon\"><span></span>{}<span></span><span></span>{drawn}<span></span></div>{}{}", scale(window, span), legend(&named, untracked(blocks, now)), listing(blocks, now, items));
    page(&heading(label, window, blocks, now), &body)
}

fn range_page(window: Window, label: &str, blocks: &[Block], now: NaiveDateTime, items: &[Item]) -> String {
    let named = groups(blocks, now, items);
    let days: Vec<(Window, Vec<Block>)> = window.each_day().into_iter().filter(|day| day.since <= now).map(|day| (day, inside(blocks, day, now))).collect();
    let spans: Vec<(i64, i64)> = days.iter().map(|(day, mine)| hours(*day, mine, now)).collect();
    let span = (spans.iter().map(|span| span.0).min().unwrap_or(FIRST_HOUR), spans.iter().map(|span| span.1).max().unwrap_or(LAST_HOUR));
    let lines: String = days.iter().map(|(day, mine)| {
        let total = if mine.is_empty() { String::new() } else { hm(spent(mine, now)) };
        format!("<span>{}</span>{}<span class=\"total\">{total}</span>", day.day.format("%a %-d"), strip(&cells(*day, span, mine, &named, now, items), &named))
    }).collect();
    let gap = days.iter().fold(Duration::zero(), |total, (_, mine)| total + untracked(mine, now));
    let class = if days.len() >= COMPACT_FROM_DAYS { "ribbon compact" } else { "ribbon" };
    let body = format!("<div class=\"{class}\"><span></span>{}<span></span>{lines}</div>{}", scale(window, span), inline_legend(&named, gap));
    page(&heading(label, window, blocks, now), &body)
}

pub fn drawn(window: Window, label: &str, blocks: &[Block], now: NaiveDateTime, items: &[Item]) -> String {
    if blocks.is_empty() {
        return page(&heading(label, window, blocks, now), "<p class=\"empty\">Nothing logged.</p>");
    }
    if window.days() > 1 {
        range_page(window, label, blocks, now, items)
    } else {
        day_page(window, label, blocks, now, items)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days;
    use crate::item::fixtures::task;
    use crate::journal::fixtures::{at, item, journal, line};

    fn items() -> Vec<Item> {
        vec![task("tap", &["home"], "2026-11-05")]
    }

    fn today() -> Window {
        days::today(at("12:00"), Duration::zero())
    }

    fn morning() -> Vec<Block> {
        let journal = journal(&[("09:00", line("mail #work")), ("10:00", item("tap")), ("10:30", Target::Stop), ("11:00", line("review #work")), ("11:30", line("coffee"))]);
        journal.blocks_within(today().since, today().until, at("12:07"))
    }

    #[test]
    fn groups_by_first_area_or_by_name_biggest_first() {
        let named = groups(&morning(), at("12:07"), &items());
        let shown: Vec<(&str, String, &str)> = named.iter().map(|group| (group.name.as_str(), hm(group.total), group.colour)).collect();
        assert_eq!(shown, [("#work", "1:30".to_string(), PALETTE[0]), ("coffee", "0:37".to_string(), PALETTE[1]), ("#home", "0:30".to_string(), PALETTE[2])], "groups should total by first area, or by name without one, and take colours in rank order");
    }

    #[test]
    fn the_strip_covers_six_to_ten_at_least_and_stretches_for_early_or_late_blocks() {
        assert_eq!(hours(today(), &morning(), at("12:07")), (6, 22), "an ordinary day should show 06–22");
        let night = journal(&[("05:10", line("run")), ("05:40", Target::Stop), ("22:30", line("read")), ("23:10", Target::Stop)]);
        let blocks = night.blocks_within(today().since, today().until, at("23:30"));
        assert_eq!(hours(today(), &blocks, at("23:30")), (5, 24), "early and late blocks should widen the strip");
    }

    #[test]
    fn cells_show_tasks_gaps_and_the_present_quarter() {
        let blocks = morning();
        let named = groups(&blocks, at("12:07"), &items());
        let quarter = |time: &str| cell(at(time), &blocks, &named, at("12:07"), &items());
        assert_eq!([quarter("08:45"), quarter("09:00"), quarter("10:15"), quarter("10:30"), quarter("11:45"), quarter("12:00"), quarter("12:15")], [Cell::Empty, Cell::Of(0), Cell::Of(2), Cell::Untracked, Cell::Of(1), Cell::Now, Cell::Empty], "each quarter hour should be empty, a group, untracked or now");
        assert_eq!(cells(today(), (6, 22), &blocks, &named, at("12:07"), &items()).len(), 64, "a 16-hour strip should have 64 quarter-hour cells");
        assert_eq!(hm(untracked(&blocks, at("12:07"))), "0:30", "untracked should be the gaps between the first block and now");
    }

    #[test]
    fn a_day_page_has_the_strip_the_legend_and_every_block() {
        let page = drawn(today(), "today", &morning(), at("12:07"), &items());
        assert!(page.contains("today · Sun 29 Nov · 2:37 logged"), "the heading should total the day");
        assert_eq!(page.matches("<i").count(), 64, "the strip should draw one cell per quarter hour");
        assert!(page.contains("<span>#work</span><span>1:30</span>") && page.contains("<span>untracked</span><span>0:30</span>"), "the legend should list groups and untracked time");
        assert!(page.contains("<td>11:30–now</td><td>0:37</td><td>coffee</td>"), "the listing should end with the running block");
    }

    #[test]
    fn a_range_page_has_a_strip_per_day_up_to_today() {
        let journal = journal(&[("09:00", line("mail #work")), ("10:00", Target::Stop)]);
        let week = days::week(at("12:00"), Duration::zero());
        let blocks = journal.blocks_within(week.since, week.until, at("12:00"));
        let page = drawn(week, "this week", &blocks, at("12:00"), &items());
        assert!(page.contains("this week · 23 Nov – 29 Nov · 1:00 logged"), "the heading should give the range and its total");
        assert_eq!(page.matches("class=\"strip\"").count(), 7, "a week ending today should have seven strips");
        assert!(page.contains("<span>Sun 29</span>") && page.contains("<span class=\"total\">1:00</span>"), "each day should carry its name and total");
    }

    #[test]
    fn a_month_is_drawn_compactly_with_its_legend_on_one_line() {
        let journal = journal(&[("09:00", line("mail #work")), ("10:00", Target::Stop)]);
        let (month, label) = days::asked("month", at("12:00"), Duration::zero()).unwrap();
        let blocks = journal.blocks_within(month.since, month.until, at("12:00"));
        let page = drawn(month, &label, &blocks, at("12:00"), &items());
        assert!(page.contains("class=\"ribbon compact\""), "a range of more than two weeks should use the compact rows");
        assert_eq!(page.matches("class=\"strip\"").count(), 29, "a month should have a strip for every day up to today");
        assert!(page.contains("class=\"legend inline\"") && page.contains("<span>#work 1:00</span>"), "a range should put its legend on one line");
        let week = days::week(at("12:00"), Duration::zero());
        let short = drawn(week, "this week", &journal.blocks_within(week.since, week.until, at("12:00")), at("12:00"), &items());
        assert!(!short.contains("ribbon compact"), "a week should keep the full-height rows");
    }

    #[test]
    fn an_empty_window_says_so() {
        assert!(drawn(today(), "today", &[], at("12:00"), &items()).contains("Nothing logged."), "an empty day should say nothing was logged");
    }
}
