use crate::board::{Card, Column};
use crate::charts::{week_label, week_start};
use crate::guide::Topic;
use crate::item::{format_day, Item, Kind, Status};
use crate::render::Overview;
use crate::view::Query;
use chrono::{Datelike, Days, NaiveDate};
use std::collections::BTreeSet;

const WEEKS_BEFORE: u64 = 2;
const WEEKS: usize = 6;
const CELL_LIMIT: usize = 4;
const BOARD_SCRIPT: &str = include_str!("board.js");
const STYLE: &str = "
:root { color-scheme: light dark; --ink: #1d1d1f; --soft: #6e6e73; --line: #d2d2d7; --paper: #ffffff; --card: #f5f5f7; --late: #d70015; --done: #248a3d; --now: #fff4d6; }
@media (prefers-color-scheme: dark) { :root { --ink: #f5f5f7; --soft: #98989d; --line: #3a3a3c; --paper: #1c1c1e; --card: #2c2c2e; --late: #ff6961; --done: #30d158; --now: #3a3320; } }
* { box-sizing: border-box; }
body { margin: 0; padding: 12px; font: 12px -apple-system, sans-serif; color: var(--ink); background: var(--paper); }
h1 { font-size: 11px; font-weight: 600; color: var(--soft); margin: 0 0 10px; letter-spacing: .04em; text-transform: uppercase; }
.board { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 10px; align-items: start; }
.column { background: var(--card); border-radius: 8px; padding: 8px 10px; }
.column h2 { font-size: 13px; margin: 0 0 6px; display: flex; justify-content: space-between; }
.column h2 span { color: var(--soft); font-weight: 400; }
.item { padding: 3px 0; border-top: 1px solid var(--line); line-height: 1.3; }
.item .mark { color: var(--soft); display: inline-block; width: 1.2em; }
.item.picked .mark { color: #ff9f0a; }
.item small { color: var(--soft); margin-left: .4em; white-space: nowrap; }
.item.late small { color: var(--late); }
.item[draggable] { cursor: grab; -webkit-user-select: none; user-select: none; -webkit-user-drag: element; }
.item.project > .tasks { margin-left: 1.2em; min-height: 6px; }
.item.project > .head { font-weight: 600; }
.kinds { display: flex; gap: 6px; align-items: center; margin: 0 0 10px; color: var(--soft); font-size: 11px; }
.kinds span { margin-right: 4px; }
.kind { font-weight: 400; border: 1px dashed var(--line); border-radius: 6px; padding: 2px 8px; }
.dragging .kind { color: var(--ink); border-color: var(--soft); }
.kind.over { background: var(--now); border-style: solid; }
.slot { height: 2px; margin: 1px 0; border-radius: 1px; background: #2a78d6; }
table { border-collapse: collapse; width: 100%; table-layout: fixed; }
th, td { border: 1px solid var(--line); padding: 4px 5px; vertical-align: top; text-align: left; font-weight: 400; }
thead th { color: var(--soft); font-size: 11px; }
thead th.now { color: var(--ink); font-weight: 600; }
thead th small { display: block; color: var(--soft); font-weight: 400; }
tbody th { font-weight: 600; width: 84px; }
tbody th small { display: block; color: var(--soft); font-weight: 400; }
.now { background: var(--now); }
.chip { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow: hidden; font-size: 11px; line-height: 1.3; margin-bottom: 3px; }
.chip.done { color: var(--done); }
.chip.late { color: var(--late); }
.more { color: var(--soft); font-size: 10px; }
.empty { color: var(--soft); padding: 24px 0; }
.article { max-width: 640px; font-size: 13px; line-height: 1.5; }
.article h2 { font-size: 20px; font-weight: 600; margin: 0 0 4px; }
.article .lead { color: var(--soft); margin: 0 0 16px; }
.article p { margin: 0 0 10px; }
.article h3 { font-size: 11px; font-weight: 600; color: var(--soft); letter-spacing: .04em; text-transform: uppercase; margin: 18px 0 8px; }
.example { background: var(--card); border-radius: 8px; padding: 8px 10px; margin-bottom: 6px; }
.example code { display: block; background: none; padding: 0; font-size: 13px; }
.example span { display: block; color: var(--soft); margin-top: 2px; }
code { font: 12px ui-monospace, Menlo, monospace; background: var(--card); border-radius: 4px; padding: 1px 5px; }
.example span code { display: inline; background: var(--paper); padding: 1px 5px; font-size: 12px; }
";

pub fn escaped(text: &str) -> String {
    text.chars().fold(String::new(), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
        out
    })
}

pub fn page(title: &str, body: &str) -> String {
    format!("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>{STYLE}{}</style></head><body><h1>{}</h1>{body}</body></html>", crate::split::STYLE, escaped(title))
}

fn marked(text: &str) -> String {
    let dressed = |(number, part): (usize, &str)| if number % 2 == 1 { format!("<code>{}</code>", escaped(part)) } else { escaped(part) };
    text.split('`').enumerate().map(dressed).collect()
}

fn example(typed: &str, does: &str) -> String {
    format!("<div class=\"example\"><code>{}</code><span>{}</span></div>", escaped(typed), marked(does))
}

fn examples(topic: &Topic, spell: fn(&str) -> String) -> String {
    if topic.examples.is_empty() {
        return String::new();
    }
    format!("<h3>Examples</h3>{}", topic.examples.iter().map(|(typed, does)| example(&spell(typed), &spell(does))).collect::<String>())
}

// the topics name keys as {done} or {all}: `spell` puts in the keys that are set
pub fn article(topic: &Topic, spell: fn(&str) -> String) -> String {
    let paragraphs: String = topic.article.iter().map(|text| format!("<p>{}</p>", marked(&spell(text)))).collect();
    let body = format!("<div class=\"article\"><h2>{}</h2><p class=\"lead\">{}</p>{paragraphs}{}</div>", escaped(&spell(topic.title)), escaped(&spell(topic.note)), examples(topic, spell));
    page("Help", &body)
}

fn mark(item: &Item, today: NaiveDate) -> &'static str {
    match item.kind {
        Kind::Idea => "✦",
        Kind::Project => "▸",
        Kind::Task if item.is_picked_for(today) => "☀︎",
        Kind::Task => "○",
    }
}

fn is_late(item: &Item, today: NaiveDate) -> bool {
    item.is_open() && item.due.is_some_and(|due| due < today)
}

fn classes(item: &Item, today: NaiveDate) -> String {
    let picked = item.is_picked_for(today).then_some(" picked").unwrap_or_default();
    let late = is_late(item, today).then_some(" late").unwrap_or_default();
    format!("item{picked}{late}")
}

fn kind_mark(kind: Kind) -> &'static str {
    match kind {
        Kind::Idea => "✦",
        Kind::Project => "▸",
        Kind::Task => "○",
    }
}

fn card_line(item: &Item, today: NaiveDate) -> String {
    let due = item.due.map(|due| format!("<small>{}</small>", format_day(due))).unwrap_or_default();
    format!("<span class=\"mark\">{}</span>{}{due}", mark(item, today), escaped(&item.text))
}

fn card_open(item: &Item, today: NaiveDate, more: &str) -> String {
    format!("<div class=\"{}{more}\" draggable=\"true\" data-id=\"{}\" data-kind=\"{}\">", classes(item, today), escaped(&item.id), item.kind.name())
}

fn board_item(item: &Item, today: NaiveDate) -> String {
    format!("{}{}</div>", card_open(item, today, ""), card_line(item, today))
}

fn board_project(card: &Card, today: NaiveDate) -> String {
    let tasks: String = card.tasks.iter().map(|task| board_item(task, today)).collect();
    let open = card_open(card.item, today, " project");
    format!("{open}<div class=\"head\">{}</div><div class=\"cards tasks\" data-project=\"{}\">{tasks}</div></div>", card_line(card.item, today), escaped(&card.item.id))
}

fn board_card(card: &Card, today: NaiveDate) -> String {
    match card.item.kind {
        Kind::Project => board_project(card, today),
        _ => board_item(card.item, today),
    }
}

fn board_column(column: &Column, today: NaiveDate) -> String {
    let cards: String = column.cards.iter().map(|card| board_card(card, today)).collect();
    let area = escaped(column.area);
    format!("<section class=\"column\" data-area=\"{area}\"><h2>#{area}<span>{}</span></h2><div class=\"cards\">{cards}</div></section>", column.count)
}

fn kind_targets() -> String {
    let target = |kind: Kind| format!("<b class=\"kind\" data-kind=\"{0}\">{1} {0}</b>", kind.name(), kind_mark(kind));
    format!("<div class=\"kinds\"><span>Drag a card to move it · drop it here to make it</span>{}</div>", [Kind::Task, Kind::Idea, Kind::Project].map(target).concat())
}

// a redrawn page opens where the one before it was scrolled to
fn scrolled(to: u32) -> String {
    if to == 0 { String::new() } else { format!("<script>scrollTo(0, {to});</script>") }
}

pub fn board(overview: &Overview, lead: &str, today: NaiveDate, scroll: u32) -> String {
    if overview.sections.is_empty() {
        return page(&overview.title, &format!("{lead}<p class=\"empty\">No open items match.</p>"));
    }
    let columns: String = crate::board::columns(overview).iter().map(|column| board_column(column, today)).collect();
    page(&overview.title, &format!("{lead}{}<div class=\"board\">{columns}</div><script>{BOARD_SCRIPT}</script>{}", kind_targets(), scrolled(scroll)))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot {
    Earlier,
    Week(usize),
    Later,
    Undated,
}

pub fn first_week(today: NaiveDate) -> NaiveDate {
    week_start(today).checked_sub_days(Days::new(7 * WEEKS_BEFORE)).unwrap_or(today)
}

fn slot_of_day(day: NaiveDate, today: NaiveDate) -> Slot {
    match (day - first_week(today)).num_days() {
        days if days < 0 => Slot::Earlier,
        days if days < 7 * WEEKS as i64 => Slot::Week((days / 7) as usize),
        _ => Slot::Later,
    }
}

pub fn slot_of(item: &Item, today: NaiveDate) -> Option<Slot> {
    match (item.status, item.done, item.due) {
        (Status::Dropped, ..) => None,
        (Status::Done, Some(done), _) => Some(slot_of_day(done, today)).filter(|slot| matches!(slot, Slot::Week(_))),
        (Status::Done, None, _) => None,
        (Status::Open, _, Some(due)) => Some(slot_of_day(due, today)),
        (Status::Open, _, None) => Some(Slot::Undated),
    }
}

fn slots() -> Vec<Slot> {
    std::iter::once(Slot::Earlier).chain((0..WEEKS).map(Slot::Week)).chain([Slot::Later]).collect()
}

fn week_range(start: NaiveDate) -> String {
    let last = start + chrono::Duration::days(6);
    if last.month() == start.month() {
        format!("{}–{}", week_label(start), last.day())
    } else {
        format!("{} – {}", week_label(start), week_label(last))
    }
}

fn week_head(start: NaiveDate, today: NaiveDate) -> String {
    if start == week_start(today) {
        format!("<th class=\"now\">This week<small>{}</small></th>", week_range(start))
    } else {
        format!("<th>{}</th>", week_range(start))
    }
}

fn slot_head(slot: Slot, today: NaiveDate) -> String {
    match slot {
        Slot::Earlier => "<th>Earlier</th>".into(),
        Slot::Later => "<th>Later</th>".into(),
        Slot::Undated => "<th>No date</th>".into(),
        Slot::Week(number) => first_week(today).checked_add_days(Days::new(7 * number as u64)).map(|start| week_head(start, today)).unwrap_or_default(),
    }
}

fn chip(item: &Item, today: NaiveDate) -> String {
    let (class, sign) = match item.status {
        Status::Done => (" done", "✓ "),
        _ if is_late(item, today) => (" late", ""),
        _ => ("", ""),
    };
    format!("<div class=\"chip{class}\" title=\"{0}\">{sign}{0}</div>", escaped(&item.text))
}

fn cell(items: &[&Item], slot: Slot, today: NaiveDate) -> String {
    let here: Vec<&&Item> = items.iter().filter(|item| slot_of(item, today) == Some(slot)).collect();
    let chips: String = here.iter().take(CELL_LIMIT).map(|item| chip(item, today)).collect();
    let more = here.len().saturating_sub(CELL_LIMIT);
    let rest = if more > 0 { format!("<div class=\"more\">+{more} more</div>") } else { String::new() };
    let now = if slot == slot_of_day(today, today) { " class=\"now\"" } else { "" };
    format!("<td{now}>{chips}{rest}</td>")
}

fn area_row(area: &str, items: &[&Item], today: NaiveDate) -> String {
    let mine: Vec<&Item> = items.iter().copied().filter(|item| item.areas.contains(area)).collect();
    let undated = mine.iter().filter(|item| slot_of(item, today) == Some(Slot::Undated)).count();
    let note = if undated > 0 { format!("<small>{undated} undated</small>") } else { String::new() };
    let cells: String = slots().into_iter().map(|slot| cell(&mine, slot, today)).collect();
    format!("<tr><th>#{}{note}</th>{cells}</tr>", escaped(area))
}

fn areas_of(items: &[&Item], query: &Query, today: NaiveDate) -> BTreeSet<String> {
    let placed = items.iter().filter(|item| slot_of(item, today).is_some());
    placed.flat_map(|item| item.areas.iter()).filter(|area| query.wants_area(area)).cloned().collect()
}

pub fn timeline(items: &[&Item], query: &Query, title: &str, lead: &str, today: NaiveDate) -> String {
    let areas = areas_of(items, query, today);
    if areas.is_empty() {
        return page(title, &format!("{lead}<p class=\"empty\">Nothing done or due matches.</p>"));
    }
    let heads: String = slots().into_iter().map(|slot| slot_head(slot, today)).collect();
    let rows: String = areas.iter().map(|area| area_row(area, items, today)).collect();
    page(title, &format!("{lead}<table><thead><tr><th></th>{heads}</tr></thead><tbody>{rows}</tbody></table>"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::render;
    use crate::view::Row;

    const TODAY: &str = "2026-11-29";

    fn due(id: &str, area: &str, due: &str) -> Item {
        let mut item = task(id, &[area], "2026-11-01");
        item.due = Some(day(due));
        item
    }

    fn done(id: &str, area: &str, done: &str) -> Item {
        let mut item = task(id, &[area], "2026-11-01");
        item.toggle_done(day(done));
        item
    }

    #[test]
    fn escapes_markup_in_item_text() {
        assert_eq!(escaped("a <b> & \"c\""), "a &lt;b&gt; &amp; &quot;c&quot;", "escaped should neutralise HTML");
    }

    #[test]
    fn places_items_in_week_slots() {
        for (item, expected) in [
            (due("a", "home", "2026-11-01"), Some(Slot::Earlier)),
            (due("b", "home", "2026-11-09"), Some(Slot::Week(0))),
            (due("c", "home", "2026-11-29"), Some(Slot::Week(2))),
            (due("d", "home", "2026-11-30"), Some(Slot::Week(3))),
            (due("e", "home", "2026-12-20"), Some(Slot::Week(5))),
            (due("f", "home", "2026-12-21"), Some(Slot::Later)),
            (task("g", &["home"], "2026-11-01"), Some(Slot::Undated)),
            (done("h", "home", "2026-11-25"), Some(Slot::Week(2))),
            (done("i", "home", "2026-10-01"), None),
        ] {
            assert_eq!(slot_of(&item, day(TODAY)), expected, "slot_of should place item {} in {expected:?}", item.id);
        }
    }

    #[test]
    fn timeline_has_a_row_per_matching_area_and_marks_states() {
        let items = [due("late", "home", "2026-11-20"), done("fin", "home", "2026-11-25"), due("x <y>", "work", "2026-12-01"), task("loose", &["home"], "2026-11-01")];
        let refs: Vec<&Item> = items.iter().collect();
        let page = timeline(&refs, &Query::default(), "Timeline", "", day(TODAY));
        assert_eq!(page.matches("<tr><th>#").count(), 2, "timeline should have one row per area");
        assert!(page.contains("<th>Earlier</th><th>Nov 9–15</th><th>Nov 16–22</th><th class=\"now\">This week<small>Nov 23–29</small></th><th>Nov 30 – Dec 6</th><th>Dec 7–13</th><th>Dec 14–20</th><th>Later</th>"), "timeline should head each column with its whole week and name this one: {page}");
        assert!(page.contains("class=\"chip late\" title=\"task late\""), "an overdue item should be marked late");
        assert!(page.contains("class=\"chip done\" title=\"task fin\">✓ task fin"), "a finished item should be ticked");
        assert!(page.contains("<small>1 undated</small>"), "undated items should be counted beside the area");
        assert!(page.contains("task x &lt;y&gt;"), "item text should be escaped");
        let narrowed = timeline(&refs, &Query::parse("#w"), "Timeline", "", day(TODAY));
        assert_eq!(narrowed.matches("<tr><th>#").count(), 1, "timeline should keep only the areas the query asks for");
    }

    #[test]
    fn board_has_a_column_per_area_with_its_items() {
        let mut picked = task("picked", &["home", "work"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let items = [picked, due("late", "home", "2026-11-20")];
        let rows: Vec<Row> = items.iter().map(|item| Row { item, reason: None }).collect();
        let overview = render::overview(&rows, &Query::default(), "Board".into());
        let page = board(&overview, "", day(TODAY), 0);
        assert_eq!(page.matches("<section class=\"column\"").count(), 2, "board should have one column per area");
        assert!(page.contains("<section class=\"column\" data-area=\"home\"><h2>#home<span>2</span></h2>"), "a column should name its area for a drop and show its count");
        assert!(page.contains("class=\"item picked\" draggable=\"true\" data-id=\"picked\" data-kind=\"task\"><span class=\"mark\">☀︎</span>task picked"), "today's picks should be marked on the board, and every card should be one to drag");
        assert!(page.contains("class=\"item late\"") && page.contains("<small>2026-11-20</small>"), "overdue items should be marked and show their date");
    }

    #[test]
    fn the_board_nests_tasks_in_their_project_and_offers_the_kinds() {
        let shed = Item { kind: Kind::Project, ..task("shed", &["home"], "2026-11-01") };
        let timber = Item { project: Some("shed".into()), ..task("timber", &["home"], "2026-11-02") };
        let items = [shed, timber];
        let rows: Vec<Row> = items.iter().map(|item| Row { item, reason: None }).collect();
        let page = board(&render::overview(&rows, &Query::default(), "Board".into()), "", day(TODAY), 120);
        let nested = "data-id=\"shed\" data-kind=\"project\"><div class=\"head\"><span class=\"mark\">▸</span>task shed</div><div class=\"cards tasks\" data-project=\"shed\"><div class=\"item\" draggable=\"true\" data-id=\"timber\"";
        assert!(page.contains(nested), "a project should hold its tasks in a list a card can be dropped into: {page}");
        for kind in ["task", "idea", "project"] {
            assert!(page.contains(&format!("class=\"kind\" data-kind=\"{kind}\"")), "the board should offer {kind} to drop a card on");
        }
        assert!(page.contains("about:blank?ariadne-drop="), "the page should carry the script that reports a drop");
        assert!(page.ends_with("<script>scrollTo(0, 120);</script></body></html>"), "a redrawn board should scroll back to where it was");
        assert!(!board(&render::overview(&rows, &Query::default(), "Board".into()), "", day(TODAY), 0).contains("scrollTo"), "a board opened fresh should stay at the top");
    }

    #[test]
    fn an_article_shows_its_line_its_text_and_its_examples() {
        let topic = Topic { title: "a <b> c", note: "the line & more", article: &["First with `#area` in it.", "Second."], examples: &[("time <yesterday>", "lists `time` of then")] };
        let page = article(&topic, str::to_string);
        assert!(page.contains("<h2>a &lt;b&gt; c</h2><p class=\"lead\">the line &amp; more</p>"), "an article should head with the escaped title and its line: {page}");
        assert!(page.contains("<p>First with <code>#area</code> in it.</p><p>Second.</p>"), "an article should set what is typed apart in each paragraph: {page}");
        assert!(page.contains("<h3>Examples</h3><div class=\"example\"><code>time &lt;yesterday&gt;</code><span>lists <code>time</code> of then</span></div>"), "an example should show what to type and what it does: {page}");
        let bare = article(&Topic { examples: &[], ..topic }, str::to_string);
        assert!(!bare.contains("<h3>Examples</h3>"), "an article without examples should not head a list of them");
    }

    #[test]
    fn an_article_names_its_keys_as_they_are_set() {
        let topic = Topic { title: "{done}", note: "{done} marks it done", article: &["Press {done} once."], examples: &[("passport {done}", "`{done}` again reopens it")] };
        let page = article(&topic, |text| text.replace("{done}", "⌃<D"));
        for part in ["<h2>⌃&lt;D</h2>", "<p class=\"lead\">⌃&lt;D marks it done</p>", "<p>Press ⌃&lt;D once.</p>", "<code>passport ⌃&lt;D</code><span><code>⌃&lt;D</code> again reopens it</span>"] {
            assert!(page.contains(part), "the title, the line, the text and the examples should each spell the key and escape it: {part} in {page}");
        }
    }

    #[test]
    fn a_lead_sits_above_the_board_and_the_timeline_even_when_they_are_empty() {
        let items = [due("soon", "home", "2026-12-01")];
        let refs: Vec<&Item> = items.iter().collect();
        let rows: Vec<Row> = items.iter().map(|item| Row { item, reason: None }).collect();
        let empty = Overview { title: "Board".into(), sections: Vec::new(), time: Vec::new() };
        let pages = [
            ("the timeline", timeline(&refs, &Query::default(), "Timeline", "<p>lead</p>", day(TODAY)), "<table>"),
            ("the board", board(&render::overview(&rows, &Query::default(), "Board".into()), "<p>lead</p>", day(TODAY), 0), "<div class=\"kinds\">"),
            ("an empty timeline", timeline(&[], &Query::default(), "Timeline", "<p>lead</p>", day(TODAY)), "<p class=\"empty\">"),
            ("an empty board", board(&empty, "<p>lead</p>", day(TODAY), 0), "<p class=\"empty\">"),
        ];
        for (name, page, body) in pages {
            assert!(page.contains(&format!("</h1><p>lead</p>{body}")), "{name} should put the lead between its title and its body: {page}");
        }
    }

    #[test]
    fn empty_views_say_so() {
        let overview = Overview { title: "Board".into(), sections: Vec::new(), time: Vec::new() };
        assert!(board(&overview, "", day(TODAY), 0).contains("No open items match."), "an empty board should say so");
        assert!(timeline(&[], &Query::default(), "Timeline", "", day(TODAY)).contains("Nothing done or due matches."), "an empty timeline should say so");
    }
}
