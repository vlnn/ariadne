use crate::clock::{areas_of, clock_time, hm, name};
use crate::days::Window;
use crate::html::escaped;
use crate::item::Item;
use crate::journal::{spent, Block, Journal, Target};
use crate::project;
use crate::split::{self, Areas, Colours};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use std::collections::HashSet;

const FIRST_HOUR: i64 = 6;
const LAST_HOUR: i64 = 22;
const SLOTS: usize = 8;
const OTHER_SLOT: usize = 0;
const BACKFILLED_AFTER_MINUTES: i64 = 10;
const TASKS_SHOWN: usize = 10;
const LEVELS: i64 = 5;
const DARK_BELOW: f64 = 128.0;
const WEEK_DAYS: i64 = 7;

const STYLE: &str = "
:root { color-scheme: light dark;
  --surface: #fcfcfb; --ink: #0b0b0b; --ink2: #52514e; --muted: #898781; --grid: #e1e0d9; --track: #f0efec;
  --s0: #898781; --s1: #2a78d6; --s2: #eb6834; --s3: #1baf7a; --s4: #eda100; --s5: #e87ba4; --s6: #008300; --s7: #6250d6; --s8: #e34948;
  --q1: #cde2fb; --q2: #9ec5f4; --q3: #6da7ec; --q4: #3987e5; --q5: #1c5cab;
  --on-q1: #0b0b0b; --on-q2: #0b0b0b; --on-q3: #0b0b0b; --on-q4: #ffffff; --on-q5: #ffffff; }
@media (prefers-color-scheme: dark) { :root:not(.light) {
  --surface: #1a1a19; --ink: #f0efec; --ink2: #c3c2b7; --muted: #898781; --grid: #2c2c2a; --track: #2c2c2a;
  --s0: #898781; --s1: #3987e5; --s2: #d95926; --s3: #199e70; --s4: #c98500; --s5: #d55181; --s6: #0ca30c; --s7: #9085e9; --s8: #e66767;
  --q1: #0d366b; --q2: #184f95; --q3: #256abf; --q4: #3987e5; --q5: #86b6ef;
  --on-q1: #ffffff; --on-q2: #ffffff; --on-q3: #ffffff; --on-q4: #ffffff; --on-q5: #0b0b0b; } }
:root.dark {
  --surface: #1a1a19; --ink: #f0efec; --ink2: #c3c2b7; --muted: #898781; --grid: #2c2c2a; --track: #2c2c2a;
  --s0: #898781; --s1: #3987e5; --s2: #d95926; --s3: #199e70; --s4: #c98500; --s5: #d55181; --s6: #0ca30c; --s7: #9085e9; --s8: #e66767;
  --q1: #0d366b; --q2: #184f95; --q3: #256abf; --q4: #3987e5; --q5: #86b6ef;
  --on-q1: #ffffff; --on-q2: #ffffff; --on-q3: #ffffff; --on-q4: #ffffff; --on-q5: #0b0b0b; }
* { box-sizing: border-box; }
html, body { margin: 0; background: var(--surface); color: var(--ink); }
body { font: 13px/1.4 system-ui, -apple-system, sans-serif; padding: 14px 16px 22px; cursor: default; -webkit-user-select: none; user-select: none; }
h2 { font-size: 11px; font-weight: 600; letter-spacing: .04em; text-transform: uppercase; color: var(--muted); margin: 22px 0 9px; }
.head { display: flex; align-items: flex-end; gap: 26px; }
.hero { font-size: 44px; font-weight: 600; line-height: 1; letter-spacing: -.02em; font-variant-numeric: tabular-nums; }
.hero small { display: block; font-size: 13px; font-weight: 400; letter-spacing: 0; color: var(--ink2); margin-top: 8px; white-space: nowrap; }
.tile { padding-bottom: 1px; min-width: 0; }
.tile b { display: block; font-size: 18px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 11em; }
.tile span { color: var(--ink2); white-space: nowrap; }
.empty { color: var(--ink2); margin-top: 26px; }
.lane { display: grid; grid-template-columns: var(--lead, 0px) 1fr var(--trail, 0px); align-items: center; column-gap: 10px; margin-bottom: 6px; }
.lane .lead { color: var(--ink2); white-space: nowrap; }
.lane .lead.off { color: var(--muted); }
.lane .trail { text-align: right; font-variant-numeric: tabular-nums; }
.solo .lane { display: block; }
.solo .lead, .solo .trail { display: none; }
.week { --lead: 52px; --trail: 40px; }
.track { position: relative; height: 28px; background: var(--track); border-radius: 4px; }
.week .track { height: 20px; }
.seg { position: absolute; top: 0; bottom: 0; min-width: 2px; border-radius: 4px; box-shadow: 0 0 0 1px var(--surface); }
.back { background-image: repeating-linear-gradient(45deg, rgba(255,255,255,.4) 0 2px, transparent 2px 6px); }
.now { position: absolute; top: -4px; bottom: -4px; width: 2px; margin-left: -1px; background: var(--ink); border-radius: 1px; }
.scale { position: relative; height: 16px; color: var(--muted); font-size: 11px; font-variant-numeric: tabular-nums; }
.scale span { position: absolute; transform: translateX(-50%); }
.scale span:first-child { transform: none; }
.scale span:last-child { transform: translateX(-100%); }
.bars { display: grid; grid-template-columns: minmax(0, 14em) minmax(60px, 1fr) auto; column-gap: 12px; row-gap: 7px; align-items: center; }
.name { display: flex; align-items: center; gap: 8px; min-width: 0; }
.name span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.dot { flex: none; width: 10px; height: 10px; border-radius: 3px; }
.bar { height: 10px; }
.bar i { display: block; height: 100%; min-width: 2px; border-radius: 0 4px 4px 0; }
.val { text-align: right; font-variant-numeric: tabular-nums; }
.meter { height: 10px; background: var(--track); border-radius: 4px; overflow: hidden; }
.meter i { display: block; height: 100%; min-width: 2px; border-radius: 4px; }
.val small { color: var(--ink2); font-size: 13px; }
table { border-collapse: collapse; width: 100%; }
td { padding: 4px 0; border-top: 1px solid var(--grid); vertical-align: middle; }
tr:first-child td { border-top: 0; }
td.when, td.len { white-space: nowrap; font-variant-numeric: tabular-nums; width: 1%; }
td.when { color: var(--ink2); padding-right: 14px; }
td.len { text-align: right; padding-left: 14px; }
.cal { display: grid; grid-template-columns: repeat(7, 1fr) 48px; gap: 2px; }
.cal .dow { color: var(--muted); font-size: 11px; padding: 0 6px 4px; }
.cell { position: relative; height: 54px; border-radius: 4px; padding: 5px 7px; background: var(--surface); box-shadow: inset 0 0 0 1px var(--grid); }
.cell.out { box-shadow: none; }
.cell.ahead { color: var(--muted); }
.cell .n { font-size: 11px; opacity: .8; }
.cell .h { position: absolute; left: 7px; bottom: 5px; font-weight: 600; font-variant-numeric: tabular-nums; }
.cell.today { box-shadow: inset 0 0 0 2px var(--ink); }
.q1 { background: var(--q1); color: var(--on-q1); box-shadow: none; }
.q2 { background: var(--q2); color: var(--on-q2); box-shadow: none; }
.q3 { background: var(--q3); color: var(--on-q3); box-shadow: none; }
.q4 { background: var(--q4); color: var(--on-q4); box-shadow: none; }
.q5 { background: var(--q5); color: var(--on-q5); box-shadow: none; }
.sum { align-self: center; text-align: right; color: var(--ink2); font-variant-numeric: tabular-nums; }
.key { display: flex; align-items: center; gap: 4px; margin-top: 10px; color: var(--muted); font-size: 11px; }
.key i { width: 14px; height: 10px; border-radius: 2px; }
#tip { position: fixed; display: none; pointer-events: none; z-index: 9; max-width: 320px; padding: 6px 9px; border-radius: 6px; font-size: 12px; white-space: pre-line; background: var(--ink); color: var(--surface); box-shadow: 0 4px 14px rgba(0,0,0,.25); }
";

const SCRIPT: &str = "
(function () {
  var tip = document.getElementById('tip');
  function place(event) {
    var x = Math.min(event.clientX + 12, innerWidth - tip.offsetWidth - 8);
    var y = event.clientY + 16;
    if (y + tip.offsetHeight > innerHeight - 8) { y = event.clientY - tip.offsetHeight - 10; }
    tip.style.left = Math.max(8, x) + 'px';
    tip.style.top = Math.max(8, y) + 'px';
  }
  document.addEventListener('mousemove', function (event) {
    var marked = event.target.closest ? event.target.closest('[data-tip]') : null;
    if (!marked) { tip.style.display = 'none'; return; }
    tip.textContent = marked.getAttribute('data-tip');
    tip.style.display = 'block';
    place(event);
  });
  document.addEventListener('mouseleave', function () { tip.style.display = 'none'; });
  var kept = /^glance:(\\d+)$/.exec(window.name || '');
  if (kept) { scrollTo(0, +kept[1]); }
  addEventListener('scroll', function () { window.name = 'glance:' + Math.round(scrollY); });
})();
";

#[derive(Debug, Clone, PartialEq)]
pub struct Total {
    pub name: String,
    pub time: Duration,
}

pub struct Drawing<'a> {
    pub items: &'a [Item],
    pub now: NaiveDateTime,
    pub today: NaiveDate,
    pub ranked: Vec<String>,
    pub backfilled: HashSet<NaiveDateTime>,
    pub theme: String,
    pub meters: Vec<Meter>,
    pub work: Areas,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Meter {
    pub what: String,
    pub period: &'static str,
    pub spent: Duration,
    pub target: Duration,
}

pub fn group_of(target: &Target, items: &[Item]) -> String {
    let areas = areas_of(target, items);
    areas.iter().next().map_or_else(|| name(target, items), |area| format!("#{area}"))
}

fn project_of(target: &Target, items: &[Item]) -> Option<String> {
    let Target::Item(id) = target else {
        return None;
    };
    let item = items.iter().find(|item| item.id == *id)?;
    let project = if item.kind == crate::item::Kind::Project { Some(item) } else { project::of(items, item) };
    project.map(|project| project.text.clone())
}

pub fn totals(blocks: &[Block], now: NaiveDateTime, key: impl Fn(&Block) -> Option<String>) -> Vec<Total> {
    let mut summed: Vec<Total> = Vec::new();
    for (block, name) in blocks.iter().filter_map(|block| key(block).map(|name| (block, name))) {
        match summed.iter_mut().find(|total| total.name == name) {
            Some(total) => total.time += block.length(now),
            None => summed.push(Total { name, time: block.length(now) }),
        }
    }
    summed.sort_by(|one, other| other.time.cmp(&one.time).then(one.name.cmp(&other.name)));
    summed
}

pub fn ranked(journal: &Journal, now: NaiveDateTime, items: &[Item]) -> Vec<String> {
    let past: Vec<Block> = journal.blocks().into_iter().filter(|block| block.start <= now).collect();
    totals(&past, now, |block| Some(group_of(&block.target, items))).into_iter().take(SLOTS).map(|total| total.name).collect()
}

pub fn backfilled(journal: &Journal) -> HashSet<NaiveDateTime> {
    let late = |change: &&crate::journal::Transition| change.logged - change.at > Duration::minutes(BACKFILLED_AFTER_MINUTES);
    journal.transitions.iter().filter(late).map(|change| change.at).collect()
}

fn luminance(red: f64, green: f64, blue: f64) -> f64 {
    0.299 * red + 0.587 * green + 0.114 * blue
}

fn channels(background: &str) -> Option<[u8; 3]> {
    let inside = background.trim().strip_prefix("rgba(").or_else(|| background.trim().strip_prefix("rgb("))?;
    let mut parts = inside.split([',', ')']).map(|part| part.trim().parse::<f64>().ok().map(|value| value.clamp(0.0, 255.0) as u8));
    Some([parts.next()??, parts.next()??, parts.next()??])
}

pub fn theme(background: &str) -> String {
    let Some([red, green, blue]) = channels(background) else {
        return String::new();
    };
    let mode = if luminance(f64::from(red), f64::from(green), f64::from(blue)) < DARK_BELOW { "dark" } else { "light" };
    format!(" class=\"{mode}\" style=\"--surface:rgb({red},{green},{blue})\"")
}

fn slot_of(group: &str, drawing: &Drawing) -> usize {
    drawing.ranked.iter().position(|known| known == group).map_or(OTHER_SLOT, |rank| rank + 1)
}

fn slot_of_block(block: &Block, drawing: &Drawing) -> usize {
    slot_of(&group_of(&block.target, drawing.items), drawing)
}

fn hour_of(moment: NaiveDateTime, day: Window) -> i64 {
    (moment - day.since).num_minutes().div_euclid(60)
}

fn last_hour_of(moment: NaiveDateTime, day: Window) -> i64 {
    ((moment - day.since).num_minutes() + 59).div_euclid(60)
}

pub fn hours(day: Window, blocks: &[Block], now: NaiveDateTime) -> (i64, i64) {
    let first = blocks.iter().map(|block| hour_of(block.start, day)).min().unwrap_or(FIRST_HOUR).min(FIRST_HOUR);
    let last = blocks.iter().map(|block| last_hour_of(block.end.unwrap_or(now).min(day.until), day)).max().unwrap_or(LAST_HOUR).max(LAST_HOUR);
    (first.max(0), last.min(24))
}

fn common_hours(days: &[(Window, Vec<Block>)], now: NaiveDateTime) -> (i64, i64) {
    let spans: Vec<(i64, i64)> = days.iter().map(|(day, mine)| hours(*day, mine, now)).collect();
    (spans.iter().map(|span| span.0).min().unwrap_or(FIRST_HOUR), spans.iter().map(|span| span.1).max().unwrap_or(LAST_HOUR))
}

pub fn inside(blocks: &[Block], day: Window, now: NaiveDateTime) -> Vec<Block> {
    let overlapping = blocks.iter().filter(|block| block.end.unwrap_or(now) > day.since && block.start < day.until);
    overlapping.map(|block| Block { start: block.start.max(day.since), end: block.end.map(|end| end.min(day.until)).or_else(|| (now >= day.until).then_some(day.until)), ..block.clone() }).collect()
}

fn per_day(window: Window, blocks: &[Block], now: NaiveDateTime) -> Vec<(Window, Vec<Block>)> {
    window.each_day().into_iter().map(|day| (day, inside(blocks, day, now))).collect()
}

pub fn untracked(blocks: &[Block], now: NaiveDateTime) -> Duration {
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        return Duration::zero();
    };
    (last.end.unwrap_or(now).min(now) - first.start - spent(blocks, now)).max(Duration::zero())
}

pub fn share(moment: NaiveDateTime, day: Window, span: (i64, i64)) -> f64 {
    let minutes = (moment - day.since).num_seconds() as f64 / 60.0 - span.0 as f64 * 60.0;
    (minutes / ((span.1 - span.0) as f64 * 60.0) * 100.0).clamp(0.0, 100.0)
}

fn block_span(block: &Block) -> String {
    format!("{}–{}", clock_time(block.start), block.end.map_or("now".to_string(), clock_time))
}

fn tip_of(block: &Block, is_backfilled: bool, drawing: &Drawing) -> String {
    let later = if is_backfilled { "\nlogged afterwards" } else { "" };
    format!("{}\n{} · {}{later}", name(&block.target, drawing.items), block_span(block), hm(block.length(drawing.now)))
}

fn segment(block: &Block, day: Window, span: (i64, i64), drawing: &Drawing) -> String {
    let left = share(block.start, day, span);
    let width = share(block.end.unwrap_or(drawing.now), day, span) - left;
    let is_backfilled = drawing.backfilled.contains(&block.at);
    let class = if is_backfilled { "seg back" } else { "seg" };
    format!("<i class=\"{class}\" style=\"left:{left:.2}%;width:{width:.2}%;background-color:var(--s{})\" data-tip=\"{}\"></i>", slot_of_block(block, drawing), escaped(&tip_of(block, is_backfilled, drawing)))
}

fn now_mark(day: Window, span: (i64, i64), drawing: &Drawing) -> String {
    if drawing.now < day.since || drawing.now >= day.until {
        return String::new();
    }
    format!("<b class=\"now\" style=\"left:{:.2}%\"></b>", share(drawing.now, day, span))
}

fn track(day: Window, blocks: &[Block], span: (i64, i64), drawing: &Drawing) -> String {
    let segments: String = blocks.iter().map(|block| segment(block, day, span, drawing)).collect();
    format!("<div class=\"track\">{segments}{}</div>", now_mark(day, span, drawing))
}

fn scale_step(span: (i64, i64)) -> usize {
    if span.1 - span.0 > 12 {
        2
    } else {
        1
    }
}

fn scale(day: Window, span: (i64, i64)) -> String {
    let label = |hour: i64| format!("<span style=\"left:{:.2}%\">{}</span>", (hour - span.0) as f64 / (span.1 - span.0) as f64 * 100.0, (day.since + Duration::hours(hour)).format("%H"));
    let labels: String = (span.0..=span.1).step_by(scale_step(span)).map(label).collect();
    format!("<div class=\"scale\">{labels}</div>")
}

fn lane(lead: &str, lead_class: &str, body: &str, trail: &str) -> String {
    format!("<div class=\"lane\"><span class=\"{lead_class}\">{lead}</span>{body}<span class=\"trail\">{trail}</span></div>")
}

fn bar_row(total: &Total, most: Duration, slot: usize) -> String {
    let width = if most.is_zero() { 0.0 } else { total.time.num_seconds() as f64 / most.num_seconds() as f64 * 100.0 };
    format!(
        "<div class=\"name\"><i class=\"dot\" style=\"background:var(--s{slot})\"></i><span>{}</span></div><div class=\"bar\"><i style=\"width:{width:.1}%;background:var(--s{slot})\"></i></div><div class=\"val\">{}</div>",
        escaped(&total.name),
        hm(total.time)
    )
}

fn bars(title: &str, shown: &[(Total, usize)]) -> String {
    if shown.is_empty() {
        return String::new();
    }
    let most = shown.iter().map(|(total, _)| total.time).max().unwrap_or_else(Duration::zero);
    let rows: String = shown.iter().map(|(total, slot)| bar_row(total, most, *slot)).collect();
    format!("<h2>{title}</h2><div class=\"bars\">{rows}</div>")
}

fn slot_of_task(task: &str, blocks: &[Block], drawing: &Drawing) -> usize {
    blocks.iter().find(|block| name(&block.target, drawing.items) == task).map_or(OTHER_SLOT, |block| slot_of_block(block, drawing))
}

fn slot_of_project(text: &str, blocks: &[Block], drawing: &Drawing) -> usize {
    let belongs = |block: &&Block| project_of(&block.target, drawing.items).as_deref() == Some(text);
    blocks.iter().find(belongs).map_or(OTHER_SLOT, |block| slot_of_block(block, drawing))
}

fn folded(all: Vec<Total>, most: usize) -> Vec<Total> {
    if all.len() <= most {
        return all;
    }
    let rest = all[most - 1..].iter().fold(Duration::zero(), |sum, total| sum + total.time);
    let other = Total { name: format!("{} others", all.len() - (most - 1)), time: rest };
    all.into_iter().take(most - 1).chain([other]).collect()
}

fn coloured(all: Vec<Total>, slot: impl Fn(&str) -> usize) -> Vec<(Total, usize)> {
    all.into_iter().map(|total| (slot(&total.name), total)).map(|(slot, total)| (total, slot)).collect()
}

fn area_bars(blocks: &[Block], drawing: &Drawing) -> String {
    let groups = totals(blocks, drawing.now, |block| Some(group_of(&block.target, drawing.items)));
    bars("By area", &coloured(groups, |group| slot_of(group, drawing)))
}

fn task_bars(blocks: &[Block], drawing: &Drawing) -> String {
    let tasks = folded(totals(blocks, drawing.now, |block| Some(name(&block.target, drawing.items))), TASKS_SHOWN);
    bars("By task", &coloured(tasks, |task| slot_of_task(task, blocks, drawing)))
}

fn project_bars(blocks: &[Block], drawing: &Drawing) -> String {
    let projects = totals(blocks, drawing.now, |block| project_of(&block.target, drawing.items));
    bars("By project", &coloured(projects, |text| slot_of_project(text, blocks, drawing)))
}

fn all_bars(blocks: &[Block], drawing: &Drawing) -> String {
    [area_bars(blocks, drawing), project_bars(blocks, drawing), task_bars(blocks, drawing)].concat()
}

fn meter_row(meter: &Meter, drawing: &Drawing) -> String {
    let slot = slot_of(&meter.what.to_lowercase(), drawing);
    let width = (meter.spent.num_seconds() as f64 / meter.target.num_seconds().max(1) as f64 * 100.0).min(100.0);
    let met = if meter.spent >= meter.target { "✓ " } else { "" };
    let fill = if meter.spent.is_zero() { String::new() } else { format!("<i style=\"width:{width:.1}%;background:var(--s{slot})\"></i>") };
    format!(
        "<div class=\"name\"><i class=\"dot\" style=\"background:var(--s{slot})\"></i><span>{} · {}</span></div><div class=\"meter\">{fill}</div><div class=\"val\">{met}{} <small>of {}</small></div>",
        escaped(&meter.what),
        meter.period,
        hm(meter.spent),
        hm(meter.target)
    )
}

fn budget_meters(drawing: &Drawing) -> String {
    if drawing.meters.is_empty() {
        return String::new();
    }
    let rows: String = drawing.meters.iter().map(|meter| meter_row(meter, drawing)).collect();
    format!("<h2>Budgets</h2><div class=\"bars\">{rows}</div>")
}

fn tile(value: &str, note: &str) -> String {
    format!("<div class=\"tile\"><b>{}</b><span>{}</span></div>", escaped(value), escaped(note))
}

fn head(time: Duration, note: &str, tiles: &[String]) -> String {
    format!("<div class=\"head\"><div class=\"hero\">{}<small>{}</small></div>{}</div>", hm(time), escaped(note), tiles.concat())
}

fn work_colour(drawing: &Drawing) -> String {
    let slot = drawing.work.iter().map(|area| slot_of(&format!("#{area}"), drawing)).find(|slot| *slot != OTHER_SLOT);
    slot.map_or_else(|| "var(--ink)".to_string(), |slot| format!("var(--s{slot})"))
}

fn work_split(blocks: &[Block], drawing: &Drawing) -> String {
    let colours = Colours { work: &work_colour(drawing), other: "var(--s0)" };
    format!("<h2>Work and other</h2>{}", split::drawn(&split::of(blocks, drawing.now, drawing.items, &drawing.work), colours))
}

fn block_table(blocks: &[Block], drawing: &Drawing) -> String {
    let row = |block: &Block| {
        let slot = slot_of_block(block, drawing);
        format!("<tr><td class=\"when\">{}</td><td><div class=\"name\"><i class=\"dot\" style=\"background:var(--s{slot})\"></i><span>{}</span></div></td><td class=\"len\">{}</td></tr>", block_span(block), escaped(&name(&block.target, drawing.items)), hm(block.length(drawing.now)))
    };
    let rows: String = blocks.iter().map(row).collect();
    format!("<h2>Blocks</h2><table>{rows}</table>")
}

fn dated(window: Window) -> String {
    let last = window.until.date().pred_opt().unwrap_or(window.day);
    match window.days() {
        ..=1 => window.day.format("%a %-d %b").to_string(),
        _ if window.day.month() == last.month() => format!("{}–{}", window.day.format("%-d"), last.format("%-d %b")),
        _ => format!("{} – {}", window.day.format("%-d %b"), last.format("%-d %b")),
    }
}

fn logged_note(label: &str, window: Window) -> String {
    format!("logged {label} · {}", dated(window))
}

fn day_tiles(blocks: &[Block], drawing: &Drawing) -> Vec<String> {
    let gap = untracked(blocks, drawing.now);
    let between = (!gap.is_zero()).then(|| tile(&hm(gap), "untracked between blocks"));
    let running = blocks.last().filter(|block| block.end.is_none()).map(|block| tile(&name(&block.target, drawing.items), &format!("running · {}", hm(block.length(drawing.now)))));
    between.into_iter().chain(running).collect()
}

fn day_page(window: Window, label: &str, blocks: &[Block], drawing: &Drawing) -> String {
    let span = hours(window, blocks, drawing.now);
    let timeline = format!("<div class=\"solo\">{}{}</div>", lane("", "lead", &track(window, blocks, span, drawing), ""), lane("", "lead", &scale(window, span), ""));
    [head(spent(blocks, drawing.now), &logged_note(label, window), &day_tiles(blocks, drawing)), work_split(blocks, drawing), budget_meters(drawing), "<h2>Timeline</h2>".to_string(), timeline, all_bars(blocks, drawing), block_table(blocks, drawing)].concat()
}

fn logged_days(days: &[(Window, Vec<Block>)]) -> usize {
    days.iter().filter(|(_, mine)| !mine.is_empty()).count()
}

fn range_tiles(days: &[(Window, Vec<Block>)], total: Duration) -> Vec<String> {
    let worked = logged_days(days);
    let average = Duration::seconds(total.num_seconds() / worked.max(1) as i64);
    let counted = if worked == 1 { "day logged" } else { "days logged" };
    vec![tile(&hm(average), "a logged day, on average"), tile(&worked.to_string(), counted)]
}

fn day_lane(day: Window, mine: &[Block], span: (i64, i64), drawing: &Drawing) -> String {
    let lead_class = if day.day > drawing.today { "lead off" } else { "lead" };
    let total = if mine.is_empty() { String::new() } else { hm(spent(mine, drawing.now)) };
    lane(&day.day.format("%a %-d").to_string(), lead_class, &track(day, mine, span, drawing), &total)
}

fn week_page(window: Window, label: &str, blocks: &[Block], drawing: &Drawing) -> String {
    let days = per_day(window, blocks, drawing.now);
    let span = common_hours(&days, drawing.now);
    let lanes: String = days.iter().map(|(day, mine)| day_lane(*day, mine, span, drawing)).collect();
    let total = spent(blocks, drawing.now);
    let timeline = format!("<div class=\"week\">{lanes}{}</div>", lane("", "lead", &scale(window, span), ""));
    [head(total, &logged_note(label, window), &range_tiles(&days, total)), work_split(blocks, drawing), budget_meters(drawing), "<h2>Days</h2>".to_string(), timeline, all_bars(blocks, drawing)].concat()
}

pub fn level(time: Duration, most: Duration) -> i64 {
    if time.is_zero() || most.is_zero() {
        return 0;
    }
    ((time.num_seconds() * LEVELS + most.num_seconds() - 1) / most.num_seconds()).clamp(1, LEVELS)
}

fn cell_tip(day: Window, mine: &[Block], drawing: &Drawing) -> String {
    let groups = totals(mine, drawing.now, |block| Some(group_of(&block.target, drawing.items)));
    let lines: String = groups.iter().map(|total| format!("\n{} {}", total.name, hm(total.time))).collect();
    format!("{} · {}{lines}", day.day.format("%a %-d %b"), hm(spent(mine, drawing.now)))
}

fn day_cell(day: Window, mine: &[Block], most: Duration, drawing: &Drawing) -> String {
    let time = spent(mine, drawing.now);
    let shade = match level(time, most) {
        0 => String::new(),
        level => format!(" q{level}"),
    };
    let when = if day.day == drawing.today { " today" } else if day.day > drawing.today { " ahead" } else { "" };
    let hours = if time.is_zero() { String::new() } else { format!("<span class=\"h\">{}</span>", hm(time)) };
    format!("<div class=\"cell{shade}{when}\" data-tip=\"{}\"><span class=\"n\">{}</span>{hours}</div>", escaped(&cell_tip(day, mine, drawing)), day.day.day())
}

fn week_row(week: &[(Window, Vec<Block>)], lead: usize, most: Duration, drawing: &Drawing) -> String {
    let blank = "<div class=\"cell out\"></div>";
    let cells: String = week.iter().map(|(day, mine)| day_cell(*day, mine, most, drawing)).collect();
    let total = week.iter().fold(Duration::zero(), |sum, (_, mine)| sum + spent(mine, drawing.now));
    let sum = if total.is_zero() { String::new() } else { hm(total) };
    format!("{}{cells}{}<div class=\"sum\">{sum}</div>", blank.repeat(lead), blank.repeat(WEEK_DAYS as usize - lead - week.len()))
}

pub fn weeks(days: &[(Window, Vec<Block>)]) -> Vec<(usize, &[(Window, Vec<Block>)])> {
    let mut rows = Vec::new();
    let mut rest = days;
    while let Some((first, _)) = rest.first() {
        let lead = first.day.weekday().num_days_from_monday() as usize;
        let (week, after) = rest.split_at((WEEK_DAYS as usize - lead).min(rest.len()));
        rows.push((lead, week));
        rest = after;
    }
    rows
}

fn calendar(days: &[(Window, Vec<Block>)], drawing: &Drawing) -> String {
    let most = days.iter().map(|(_, mine)| spent(mine, drawing.now)).max().unwrap_or_else(Duration::zero);
    let names: String = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].iter().map(|day| format!("<div class=\"dow\">{day}</div>")).collect();
    let rows: String = weeks(days).into_iter().map(|(lead, week)| week_row(week, lead, most, drawing)).collect();
    let shades: String = (1..=LEVELS).map(|level| format!("<i class=\"q{level}\"></i>")).collect();
    format!("<div class=\"cal\">{names}<div class=\"dow\"></div>{rows}</div><div class=\"key\">less {shades} more · the fullest day is {}</div>", hm(most))
}

fn month_page(window: Window, label: &str, blocks: &[Block], drawing: &Drawing) -> String {
    let days = per_day(window, blocks, drawing.now);
    let total = spent(blocks, drawing.now);
    [head(total, &logged_note(label, window), &range_tiles(&days, total)), work_split(blocks, drawing), budget_meters(drawing), "<h2>Days</h2>".to_string(), calendar(&days, drawing), all_bars(blocks, drawing)].concat()
}

fn body(window: Window, label: &str, blocks: &[Block], drawing: &Drawing) -> String {
    match window.days() {
        _ if blocks.is_empty() => format!("{}{}<p class=\"empty\">Nothing was logged then.</p>", head(Duration::zero(), &logged_note(label, window), &[]), budget_meters(drawing)),
        ..=1 => day_page(window, label, blocks, drawing),
        ..=WEEK_DAYS => week_page(window, label, blocks, drawing),
        _ => month_page(window, label, blocks, drawing),
    }
}

pub fn drawn(window: Window, label: &str, blocks: &[Block], drawing: &Drawing) -> String {
    format!("<!DOCTYPE html><html{}><head><meta charset=\"utf-8\"><style>{STYLE}{}</style></head><body>{}<div id=\"tip\"></div><script>{SCRIPT}</script></body></html>", drawing.theme, split::STYLE, body(window, label, blocks, drawing))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days;
    use crate::item::fixtures::task;
    use crate::journal::fixtures::{at, item, journal, line};

    fn items() -> Vec<Item> {
        let mut shed = task("shed", &["home"], "2026-11-01");
        shed.kind = crate::item::Kind::Project;
        shed.text = "Rebuild shed".to_string();
        let mut roof = task("roof", &["home"], "2026-11-02");
        roof.project = Some("shed".to_string());
        vec![shed, roof, task("mail", &["work"], "2026-11-03")]
    }

    fn day_of_work() -> Journal {
        journal(&[("09:00", item("mail")), ("10:00", line("call mum")), ("10:30", Target::Stop), ("11:00", item("roof")), ("13:00", line("standup #work")), ("13:30", Target::Stop)])
    }

    fn drawing<'a>(journal: &Journal, items: &'a [Item], now: &str) -> Drawing<'a> {
        Drawing { items, now: at(now), today: at(now).date(), ranked: ranked(journal, at(now), items), backfilled: backfilled(journal), theme: String::new(), meters: Vec::new(), work: split::work_areas("#work", &Default::default()) }
    }

    fn today(now: &str) -> Window {
        days::today(at(now), Duration::zero())
    }

    fn named(totals: &[Total]) -> Vec<(&str, i64)> {
        totals.iter().map(|total| (total.name.as_str(), total.time.num_minutes())).collect()
    }

    #[test]
    fn sums_time_by_group_largest_first() {
        let (journal, items) = (day_of_work(), items());
        let blocks = journal.blocks();
        let groups = totals(&blocks, at("15:00"), |block| Some(group_of(&block.target, &items)));
        assert_eq!(named(&groups), [("#home", 120), ("#work", 90), ("call mum", 30)], "totals should sum by first area or name, largest first");
        let projects = totals(&blocks, at("15:00"), |block| project_of(&block.target, &items));
        assert_eq!(named(&projects), [("Rebuild shed", 120)], "time on a project's task should count for the project");
    }

    #[test]
    fn the_largest_groups_of_all_time_keep_their_colour_slot() {
        let (journal, items) = (day_of_work(), items());
        let drawing = drawing(&journal, &items, "15:00");
        assert_eq!(drawing.ranked, ["#home", "#work", "call mum"], "ranked should order groups by all their time");
        for (group, slot) in [("#home", 1), ("#work", 2), ("call mum", 3), ("#new", 0)] {
            assert_eq!(slot_of(group, &drawing), slot, "{group} should take slot {slot}");
        }
        let many: Vec<(String, Target)> = (0..10).map(|number| (format!("{:02}:00", number + 8), line(&format!("task {number}")))).collect();
        let entries: Vec<(&str, Target)> = many.iter().map(|(time, target)| (time.as_str(), target.clone())).collect();
        assert_eq!(ranked(&crate::journal::fixtures::journal(&entries), at("23:00"), &[]).len(), 8, "only eight groups should get a slot of their own");
    }

    #[test]
    fn places_moments_as_a_share_of_the_shown_hours() {
        let day = today("15:00");
        for (moment, expected) in [("06:00", 0.0), ("14:00", 50.0), ("22:00", 100.0), ("05:00", 0.0), ("10:00", 25.0)] {
            assert_eq!(share(at(moment), day, (6, 22)), expected, "{moment} should sit at {expected}% of 06–22");
        }
    }

    #[test]
    fn widens_the_hours_for_early_and_late_work() {
        let early = journal(&[("04:30", line("early")), ("05:00", Target::Stop), ("22:10", line("late")), ("23:20", Target::Stop)]);
        assert_eq!(hours(today("23:30"), &early.blocks(), at("23:30")), (4, 24), "hours should stretch to hold work before 06 and after 22");
        assert_eq!(hours(today("15:00"), &day_of_work().blocks(), at("15:00")), (6, 22), "an ordinary day should show 06 to 22");
    }

    #[test]
    fn untracked_time_is_what_lies_between_the_blocks() {
        assert_eq!(untracked(&day_of_work().blocks(), at("15:00")), Duration::minutes(30), "the half hour between the blocks should be untracked");
        assert_eq!(untracked(&[], at("15:00")), Duration::zero(), "no blocks should mean nothing untracked");
    }

    #[test]
    fn shades_a_day_by_its_share_of_the_busiest() {
        let hours = |number: i64| Duration::hours(number);
        for (time, expected) in [(0, 0), (1, 1), (2, 1), (3, 2), (5, 3), (9, 5), (10, 5)] {
            assert_eq!(level(hours(time), hours(10)), expected, "{time} of 10 hours should be level {expected}");
        }
        assert_eq!(level(hours(3), Duration::zero()), 0, "an empty month should shade nothing");
    }

    #[test]
    fn lays_a_month_out_in_weeks_from_monday() {
        let november = days::asked("month", at("15:00"), Duration::zero()).unwrap().0;
        let days = per_day(november, &[], at("15:00"));
        let shape: Vec<(usize, usize)> = weeks(&days).iter().map(|(lead, week)| (*lead, week.len())).collect();
        assert_eq!(shape, [(6, 1), (0, 7), (0, 7), (0, 7), (0, 7), (0, 1)], "November 2026 should start on a Sunday and end on a Monday");
    }

    #[test]
    fn reads_alfreds_theme_background() {
        assert_eq!(theme("rgba(30,30,32,0.95)"), " class=\"dark\" style=\"--surface:rgb(30,30,32)\"", "a dark background should make the page dark on that colour");
        assert_eq!(theme("rgba(250, 250, 250, 1.00)"), " class=\"light\" style=\"--surface:rgb(250,250,250)\"", "a light background should make the page light");
        assert_eq!(theme(""), "", "no theme should leave it to the system");
    }

    #[test]
    fn the_day_page_holds_the_total_the_timeline_the_bars_and_the_blocks() {
        let (journal, items) = (day_of_work(), items());
        let page = drawn(today("15:00"), "today", &journal.blocks(), &drawing(&journal, &items, "15:00"));
        assert!(page.contains("<div class=\"hero\">4:00<small>logged today · Sun 29 Nov</small></div>"), "the head should lead with the total: {page}");
        assert!(page.contains("<b>0:30</b><span>untracked between blocks</span>"), "a tile should give the untracked time");
        assert!(page.contains("left:18.75%;width:6.25%;background-color:var(--s2)\" data-tip=\"task mail\n09:00–10:00 · 1:00\""), "a block should be drawn at its minutes in its group's colour");
        assert!(page.contains("<b class=\"now\" style=\"left:56.25%\"></b>"), "the present should be marked");
        assert!(page.contains("<h2>By area</h2>") && page.contains("<h2>By project</h2>") && page.contains("<span>Rebuild shed</span>") && page.contains("<h2>By task</h2>") && page.contains("<h2>Blocks</h2>"), "the bars and the blocks should follow");
    }

    #[test]
    fn a_running_block_is_a_tile_and_a_backfilled_one_is_hatched() {
        let mut journal = journal(&[("09:00", line("deep work"))]);
        journal.record(at("08:00"), line("mail"), at("09:30"));
        let page = drawn(today("10:00"), "today", &journal.blocks(), &drawing(&journal, &[], "10:00"));
        assert!(page.contains("<b>deep work</b><span>running · 1:00</span>"), "what runs should be a tile: {page}");
        assert!(page.contains("class=\"seg back\"") && page.contains("logged afterwards"), "a block logged long after its start should be hatched and say so");
    }

    #[test]
    fn a_week_is_a_lane_per_day_and_a_month_a_calendar() {
        let (journal, items) = (day_of_work(), items());
        let drawing = drawing(&journal, &items, "15:00");
        let (week, label) = days::asked("week", at("15:00"), Duration::zero()).unwrap();
        let page = drawn(week, &label, &journal.blocks(), &drawing);
        assert!(page.contains("<small>logged this week · 23–29 Nov</small>") && page.matches("class=\"lane\"").count() == 8, "a week should have a lane per day and one for the scale");
        assert!(page.contains("<b>4:00</b><span>a logged day, on average</span>") && page.contains("<b>1</b><span>day logged</span>"), "the tiles should give the average and the days logged");
        let (month, label) = days::asked("month", at("15:00"), Duration::zero()).unwrap();
        let page = drawn(month, &label, &journal.blocks(), &drawing);
        assert!(page.contains("class=\"cell q5 today\" data-tip=\"Sun 29 Nov · 4:00\n#home 2:00\n#work 1:30\ncall mum 0:30\"><span class=\"n\">29</span><span class=\"h\">4:00</span>"), "today's cell should be the darkest and say what the day held: {page}");
        assert!(page.contains("class=\"cell ahead\"") && page.contains("<div class=\"sum\">4:00</div>"), "days ahead should be muted and weeks summed");
    }

    #[test]
    fn budgets_are_meters_above_the_timeline() {
        let (journal, items) = (day_of_work(), items());
        let meters = vec![Meter { what: "#Work".into(), period: "week", spent: Duration::minutes(90), target: Duration::hours(3) }, Meter { what: "reading".into(), period: "day", spent: Duration::hours(2), target: Duration::hours(1) }];
        let page = drawn(today("15:00"), "today", &journal.blocks(), &Drawing { meters, ..drawing(&journal, &items, "15:00") });
        assert!(page.contains("<span>#Work · week</span></div><div class=\"meter\"><i style=\"width:50.0%;background:var(--s2)\"></i></div><div class=\"val\">1:30 <small>of 3:00</small></div>"), "a budget should be a meter in its area's colour: {page}");
        assert!(page.contains("<i style=\"width:100.0%;background:var(--s0)\"></i></div><div class=\"val\">✓ 2:00 <small>of 1:00</small></div>"), "a budget that is met should be full and ticked");
        assert!(page.find("<h2>Budgets</h2>").unwrap() < page.find("<h2>Timeline</h2>").unwrap(), "the budgets should come before the timeline");
    }

    #[test]
    fn every_page_splits_work_from_the_rest_under_the_head() {
        let (journal, items) = (day_of_work(), items());
        let drawing = drawing(&journal, &items, "15:00");
        let split = "<h2>Work and other</h2><div class=\"split lone\"><div class=\"parts\"><i style=\"flex:5400 0 0;background:var(--s2)\"></i><i style=\"flex:9000 0 0;background:var(--s0)\"></i></div>";
        for (word, next) in [("today", "<h2>Timeline</h2>"), ("week", "<h2>Days</h2>"), ("month", "<h2>Days</h2>")] {
            let (window, label) = days::asked(word, at("15:00"), Duration::zero()).unwrap();
            let page = drawn(window, &label, &journal.blocks(), &drawing);
            assert!(page.contains(split), "the {word} page should split work, in its area's colour, from the rest: {page}");
            assert!(page.contains("Work <b>1:30</b> <small>38%</small>") && page.contains("Other <b>2:30</b> <small>62%</small>"), "the {word} page should give both times and shares: {page}");
            assert!(page.find("</div></div><h2>Work and other</h2>").unwrap() < page.find(next).unwrap(), "the split should sit between the head and the rest of the {word} page");
        }
    }

    #[test]
    fn work_that_has_no_colour_of_its_own_is_drawn_in_ink() {
        let journal = journal(&[("09:00", line("deep #focus")), ("10:00", Target::Stop)]);
        let drawing = Drawing { work: split::work_areas("#work", &Default::default()), ..drawing(&journal, &[], "15:00") };
        assert_eq!(work_colour(&drawing), "var(--ink)", "work without a ranked area should be drawn in ink");
    }

    #[test]
    fn an_empty_window_says_so() {
        let journal = day_of_work();
        let page = drawn(today("15:00"), "today", &[], &drawing(&journal, &[], "15:00"));
        assert!(page.contains("Nothing was logged then.") && page.contains("<div class=\"hero\">0:00"), "an empty window should say nothing was logged");
        assert!(!page.contains("Work and other"), "an empty window should not split anything");
    }
}
