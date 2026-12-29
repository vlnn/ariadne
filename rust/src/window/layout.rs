use crate::model::{Data, Item, Status, What};
use std::collections::HashSet;
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Timelike};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum State {
    Open,
    Overdue,
    Undated,
    Done,
    Dropped,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Span {
    pub item: usize,
    pub lane: usize,
    pub row: usize,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub room_until: Option<NaiveDate>,
    pub state: State,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    pub name: String,
    pub rows: usize,
    pub minutes: u32,
    pub reminders: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Show {
    pub done: bool,
    pub undated: bool,
}

#[derive(Debug, Default, PartialEq)]
pub struct Timeline {
    pub lanes: Vec<Lane>,
    pub spans: Vec<Span>,
    pub block_lanes: Vec<Vec<usize>>,
    pub on_bar: Vec<bool>,
    pub hidden_done: usize,
    pub hidden_undated: usize,
}

const PACKING_DAYS: i64 = 4;

pub fn build(data: &Data, today: NaiveDate, show: Show) -> Timeline {
    let stretches: Vec<(usize, Stretch)> = data.items.iter().enumerate().map(|(at, item)| (at, stretch(item, today))).collect();
    let shown = |at: usize, state: State| match state {
        State::Done | State::Dropped => show.done,
        State::Undated => show.undated || data.items[at].minutes > 0,
        State::Open | State::Overdue => true,
    };
    let item_lanes: Vec<Vec<String>> = data.items.iter().map(Item::lanes).collect();
    let mut names: Vec<&str> = stretches.iter().filter(|(at, s)| shown(*at, s.state)).flat_map(|(at, _)| item_lanes[*at].iter().map(String::as_str)).chain(data.worked.keys().map(String::as_str)).collect();
    names.sort();
    names.dedup();
    let reminders = if data.reminders.is_empty() { None } else { Some(Lane { name: "reminders".into(), rows: 1, minutes: 0, reminders: true }) };
    let first = reminders.iter().len();
    let areas = names.iter().map(|name| Lane { name: name.to_string(), rows: 0, minutes: data.worked.get(*name).map_or(0, |days| days.values().sum()), reminders: false });
    let mut lanes: Vec<Lane> = reminders.into_iter().chain(areas).collect();
    let mut spans = Vec::new();
    let lane_of = |area: &str| first + names.binary_search(&area).unwrap_or(0);
    let block_lanes = data.blocks.iter().map(|block| block.areas.iter().map(|area| lane_of(area)).collect()).collect();
    let on_bar = data.blocks.iter().map(|block| matches!(block.what, What::Item(item) if shown(item, stretches[item].1.state))).collect();
    for (lane, name) in names.iter().enumerate().map(|(at, name)| (first + at, name)) {
        let mut mine: Vec<&(usize, Stretch)> = stretches.iter().filter(|(at, s)| shown(*at, s.state) && item_lanes[*at].iter().any(|lane| lane == name)).collect();
        mine.sort_by_key(|(at, s)| (s.from, s.to, *at));
        let packed = pack(&mine, lane);
        lanes[lane].rows = packed.iter().map(|span| span.row + 1).max().unwrap_or(0);
        spans.extend(packed);
    }
    Timeline {
        lanes,
        spans,
        block_lanes,
        on_bar,
        hidden_done: stretches.iter().filter(|(_, s)| matches!(s.state, State::Done | State::Dropped) && !show.done).count(),
        hidden_undated: stretches.iter().filter(|(at, s)| s.state == State::Undated && !shown(*at, s.state)).count(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Stretch {
    from: NaiveDate,
    to: NaiveDate,
    state: State,
}

fn stretch(item: &Item, today: NaiveDate) -> Stretch {
    let created = item.created.unwrap_or(today);
    match (item.status, item.due) {
        (Status::Open, Some(due)) if due < today => Stretch { from: created.min(due), to: today, state: State::Overdue },
        (Status::Open, Some(due)) => Stretch { from: created.min(due), to: due, state: State::Open },
        (Status::Open, None) => Stretch { from: created.min(today), to: today, state: State::Undated },
        (status, _) => {
            let end = item.done.unwrap_or(created);
            let start = item.first_worked.map_or(created, |worked| worked.min(created)).min(end);
            Stretch { from: start, to: end, state: if status == Status::Done { State::Done } else { State::Dropped } }
        }
    }
}

fn pack(sorted: &[&(usize, Stretch)], lane: usize) -> Vec<Span> {
    let mut row_ends: Vec<NaiveDate> = Vec::new();
    let mut last_in_row: Vec<usize> = Vec::new();
    let mut spans: Vec<Span> = Vec::with_capacity(sorted.len());
    for (item, stretch) in sorted.iter().map(|entry| (entry.0, entry.1)) {
        let reserved = stretch.to.max(stretch.from + Duration::days(PACKING_DAYS - 1));
        let row = row_ends.iter().position(|end| *end < stretch.from).unwrap_or(row_ends.len());
        if row == row_ends.len() {
            row_ends.push(reserved);
            last_in_row.push(spans.len());
        } else {
            row_ends[row] = reserved;
            spans[last_in_row[row]].room_until = Some(stretch.from);
            last_in_row[row] = spans.len();
        }
        spans.push(Span { item, lane, row, from: stretch.from, to: stretch.to, room_until: None, state: stretch.state });
    }
    spans
}

#[derive(Debug, Clone, PartialEq)]
pub struct LaneView {
    pub shown: bool,
    pub rows: Vec<Option<usize>>,
    pub height: usize,
}

pub fn midnight(day: NaiveDate) -> NaiveDateTime {
    day.and_hms_opt(0, 0, 0).unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq)]
pub struct InView {
    pub lanes: Vec<LaneView>,
    pub clocked: HashSet<usize>,
    pub whole_days: bool,
}

impl InView {
    pub fn draws(&self, span: &Span) -> bool {
        self.whole_days || self.clocked.contains(&span.item)
    }
}

pub fn in_window(timeline: &Timeline, data: &Data, from: NaiveDateTime, to: NaiveDateTime, whole_days: bool) -> InView {
    let mut used: Vec<Vec<bool>> = timeline.lanes.iter().map(|lane| vec![false; lane.rows]).collect();
    let mut active = vec![false; timeline.lanes.len()];
    let mut clocked = HashSet::new();
    let first = data.blocks.partition_point(|block| block.end <= from);
    for (index, block) in data.blocks.iter().enumerate().skip(first).take_while(|(_, block)| block.start < to) {
        for lane in &timeline.block_lanes[index] {
            active[*lane] = true;
        }
        if let What::Item(item) = block.what {
            clocked.insert(item);
        }
    }
    let covers = |span: &&Span| midnight(span.from) < to && midnight(span.to + Duration::days(1)) > from;
    for span in timeline.spans.iter().filter(|span| whole_days || clocked.contains(&span.item)).filter(covers) {
        used[span.lane][span.row] = true;
    }
    let reminded = data.reminders.iter().any(|reminder| reminder.at >= from && reminder.at < to);
    let lanes = timeline.lanes.iter().zip(used).zip(active).map(|((lane, used), active)| if lane.reminders { lane_view(&[reminded], false) } else { lane_view(&used, active) }).collect();
    InView { lanes, clocked, whole_days }
}

fn lane_view(used: &[bool], worked: bool) -> LaneView {
    let mut height = 0;
    let rows = used.iter().map(|taken| taken.then(|| { height += 1; height - 1 })).collect();
    LaneView { shown: worked || height > 0, rows, height }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl Scale {
    pub const ALL: [Scale; 5] = [Scale::Hour, Scale::Day, Scale::Week, Scale::Month, Scale::Year];

    pub fn name(self) -> &'static str {
        match self {
            Scale::Hour => "Hour",
            Scale::Day => "Day",
            Scale::Week => "Week",
            Scale::Month => "Month",
            Scale::Year => "Year",
        }
    }

    pub fn start(self, at: NaiveDateTime) -> NaiveDateTime {
        let day = at.date();
        match self {
            Scale::Hour => midnight(day) + Duration::hours(at.hour() as i64),
            Scale::Day => midnight(day),
            Scale::Week => midnight(day - Duration::days(day.weekday().num_days_from_monday() as i64)),
            Scale::Month => midnight(day.with_day(1).unwrap_or(day)),
            Scale::Year => midnight(NaiveDate::from_ymd_opt(day.year(), 1, 1).unwrap_or(day)),
        }
    }

    pub fn next(self, start: NaiveDateTime) -> NaiveDateTime {
        match self {
            Scale::Hour => start + Duration::hours(1),
            Scale::Day => start + Duration::days(1),
            Scale::Week => start + Duration::days(7),
            Scale::Month => self.start(midnight(start.date().with_day(28).unwrap_or(start.date()) + Duration::days(4))),
            Scale::Year => midnight(NaiveDate::from_ymd_opt(start.year() + 1, 1, 1).unwrap_or(start.date())),
        }
    }

    pub fn previous(self, start: NaiveDateTime) -> NaiveDateTime {
        self.start(start - Duration::minutes(1))
    }

    pub fn days(self, start: NaiveDateTime) -> f64 {
        (self.next(start) - start).num_minutes() as f64 / 1440.0
    }

    pub fn title(self, start: NaiveDateTime) -> String {
        match self {
            Scale::Hour => format!("{} · {}–{}", start.format("%A, %-d %B %Y"), start.format("%H:%M"), self.next(start).format("%H:%M")),
            Scale::Day => start.format("%A, %-d %B %Y").to_string(),
            Scale::Week => format!("{} – {}", start.format("%-d %b"), (start + Duration::days(6)).format("%-d %b %Y")),
            Scale::Month => start.format("%B %Y").to_string(),
            Scale::Year => start.format("%Y").to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Block, Kind, Reminder, What, Worked};

    fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M").unwrap()
    }

    fn block(area: &str, start: &str, end: &str) -> Block {
        Block { start: at(start), end: at(end), what: What::Line("line".into()), areas: vec![area.into()] }
    }

    fn item(id: &str, area: &str, status: Status, created: &str, due: Option<&str>, done: Option<&str>) -> Item {
        Item {
            id: id.into(),
            text: id.into(),
            kind: Kind::Task,
            status,
            areas: if area.is_empty() { Vec::new() } else { vec![area.into()] },
            created: Some(day(created)),
            due: due.map(day),
            done: done.map(day),
            picked: None,
            project: None,
            note: None,
            minutes: 0,
            first_worked: None,
            days: Default::default(),
        }
    }

    const TODAY: &str = "2026-12-28";
    const ALL: Show = Show { done: true, undated: true };

    #[test]
    fn an_item_stretches_over_the_days_its_dates_give() {
        let worked_early = Item { first_worked: Some(day("2026-12-03")), ..item("w", "", Status::Done, "2026-12-05", None, Some("2026-12-09")) };
        let cases = [
            ("open with a due date", item("a", "", Status::Open, "2026-12-20", Some("2026-12-31"), None), "2026-12-20", "2026-12-31", State::Open),
            ("due today", item("a", "", Status::Open, "2026-12-20", Some(TODAY), None), "2026-12-20", TODAY, State::Open),
            ("overdue", item("a", "", Status::Open, "2026-12-20", Some("2026-12-25"), None), "2026-12-20", TODAY, State::Overdue),
            ("due before it was created", item("a", "", Status::Open, "2026-12-27", Some("2026-12-25"), None), "2026-12-25", TODAY, State::Overdue),
            ("open without a due date", item("a", "", Status::Open, "2026-12-20", None, None), "2026-12-20", TODAY, State::Undated),
            ("done", item("a", "", Status::Done, "2026-12-01", Some("2026-12-31"), Some("2026-12-10")), "2026-12-01", "2026-12-10", State::Done),
            ("done, worked on before it was written down", worked_early, "2026-12-03", "2026-12-09", State::Done),
            ("dropped without a date", item("a", "", Status::Dropped, "2026-12-01", None, None), "2026-12-01", "2026-12-01", State::Dropped),
        ];
        for (name, item, from, to, state) in cases {
            assert_eq!(stretch(&item, day(TODAY)), Stretch { from: day(from), to: day(to), state }, "an item {name} should stretch from {from} to {to}");
        }
    }

    #[test]
    fn spans_that_overlap_take_separate_rows_and_free_rows_are_reused() {
        let data = Data {
            items: vec![
                item("first", "home", Status::Done, "2026-12-01", None, Some("2026-12-10")),
                item("overlaps", "home", Status::Done, "2026-12-05", None, Some("2026-12-12")),
                item("after", "home", Status::Done, "2026-12-11", None, Some("2026-12-15")),
                item("elsewhere", "work", Status::Done, "2026-12-01", None, Some("2026-12-02")),
            ],
            ..Data::default()
        };
        let timeline = build(&data, day(TODAY), ALL);
        let placed: Vec<(usize, usize, usize)> = timeline.spans.iter().map(|span| (span.item, span.lane, span.row)).collect();
        assert_eq!(placed, [(0, 0, 0), (1, 0, 1), (2, 0, 0), (3, 1, 0)], "an overlapping span should drop a row, and a later one should reuse the first free row");
        assert_eq!(timeline.spans[0].room_until, Some(day("2026-12-11")), "a span should know where the next one in its row starts");
        assert_eq!(timeline.lanes.iter().map(|lane| (lane.name.as_str(), lane.rows)).collect::<Vec<_>>(), [("home", 2), ("work", 1)], "a lane should be as tall as its rows");
    }

    #[test]
    fn a_short_span_keeps_room_for_its_label() {
        let data = Data {
            items: vec![item("one day", "home", Status::Done, "2026-12-01", None, Some("2026-12-01")), item("next day", "home", Status::Done, "2026-12-02", None, Some("2026-12-02"))],
            ..Data::default()
        };
        let rows: Vec<usize> = build(&data, day(TODAY), ALL).spans.iter().map(|span| span.row).collect();
        assert_eq!(rows, [0, 1], "a span right after a one-day span should take another row, so both labels fit");
    }

    #[test]
    fn an_item_with_several_areas_sits_in_each_of_their_lanes() {
        let both = Item { areas: vec!["lexer".into(), "work".into()], ..item("both", "", Status::Open, "2026-12-20", Some("2026-12-31"), None) };
        let data = Data { items: vec![both, item("alone", "work", Status::Open, "2026-12-20", Some("2026-12-31"), None)], blocks: vec![Block { what: What::Item(0), areas: vec!["lexer".into(), "work".into()], ..block("", "2026-12-21T09:00", "2026-12-21T10:00") }], ..Data::default() };
        let timeline = build(&data, day(TODAY), ALL);
        let placed: Vec<(usize, &str, usize)> = timeline.spans.iter().map(|span| (span.item, timeline.lanes[span.lane].name.as_str(), span.row)).collect();
        assert_eq!(placed, [(0, "lexer", 0), (0, "work", 0), (1, "work", 1)], "an item in two areas should have a bar in both lanes");
        assert_eq!((timeline.block_lanes.clone(), timeline.on_bar.clone()), (vec![vec![0, 1]], vec![true]), "its clock block should belong to both lanes and be drawn on its bar");
    }

    #[test]
    fn a_block_of_a_hidden_item_is_not_drawn_on_a_bar() {
        let data = Data { items: vec![item("finished", "home", Status::Done, "2026-12-20", None, Some("2026-12-22"))], blocks: vec![Block { what: What::Item(0), ..block("home", "2026-12-21T09:00", "2026-12-21T10:00") }], ..Data::default() };
        let timeline = build(&data, day(TODAY), Show { done: false, undated: false });
        assert_eq!(timeline.on_bar, [false], "time on an item whose bar is switched off should stay in the lane's own strip");
    }

    #[test]
    fn an_undated_item_shows_once_it_has_been_worked_on() {
        let started = Item { minutes: 30, ..item("started", "home", Status::Open, "2026-12-20", None, None) };
        let data = Data { items: vec![started, item("untouched", "home", Status::Open, "2026-12-20", None, None)], ..Data::default() };
        let timeline = build(&data, day(TODAY), Show { done: true, undated: false });
        assert_eq!((timeline.spans.iter().map(|span| span.item).collect::<Vec<_>>(), timeline.hidden_undated), (vec![0], 1), "only the undated item nobody has started should be hidden and counted");
    }

    #[test]
    fn hidden_kinds_are_counted_not_drawn() {
        let data = Data {
            items: vec![
                item("dated", "home", Status::Open, "2026-12-20", Some("2026-12-31"), None),
                item("undated", "home", Status::Open, "2026-12-20", None, None),
                item("done", "work", Status::Done, "2026-12-01", None, Some("2026-12-02")),
            ],
            ..Data::default()
        };
        let timeline = build(&data, day(TODAY), Show { done: false, undated: false });
        assert_eq!((timeline.spans.len(), timeline.hidden_done, timeline.hidden_undated), (1, 1, 1), "done and undated items should be counted as hidden when they are switched off");
        assert_eq!(timeline.lanes.len(), 1, "a lane with nothing to show should not be drawn");
    }

    #[test]
    fn an_area_with_only_logged_time_still_gets_a_lane() {
        let mut worked = Worked::new();
        worked.entry("break".into()).or_default().insert(day(TODAY), 30);
        let timeline = build(&Data { worked, ..Data::default() }, day(TODAY), ALL);
        assert_eq!(timeline.lanes, [Lane { name: "break".into(), rows: 0, minutes: 30, reminders: false }], "time logged on a free line should give its area a lane with the total");
    }

    fn busy_month() -> Data {
        let mut worked = Worked::new();
        worked.entry("break".into()).or_default().insert(day("2026-12-15"), 30);
        Data {
            items: vec![
                item("early", "home", Status::Done, "2026-12-01", None, Some("2026-12-10")),
                item("overlaps early", "home", Status::Done, "2026-12-05", None, Some("2026-12-08")),
                item("late", "home", Status::Done, "2026-12-20", None, Some("2026-12-22")),
                item("office", "work", Status::Done, "2026-12-01", None, Some("2026-12-02")),
            ],
            blocks: vec![block("break", "2026-12-15T10:00", "2026-12-15T10:30"), block("home", "2026-12-15T10:30", "2026-12-15T12:00"), Block { what: What::Item(2), ..block("home", "2026-12-21T09:00", "2026-12-21T10:00") }],
            worked,
            reminders: vec![Reminder { at: at("2026-12-15T11:45"), text: "tea".into() }],
            ..Data::default()
        }
    }

    fn shown(data: &Data, from: &str, to: &str, with_spans: bool) -> Vec<(String, usize)> {
        let timeline = build(data, day(TODAY), ALL);
        let views = in_window(&timeline, data, at(from), at(to), with_spans).lanes;
        timeline.lanes.iter().zip(views).filter(|(_, view)| view.shown).map(|(lane, view)| (lane.name.clone(), view.height)).collect()
    }

    fn lanes(expected: &[(&str, usize)]) -> Vec<(String, usize)> {
        expected.iter().map(|(name, height)| (name.to_string(), *height)).collect()
    }

    #[test]
    fn a_window_keeps_only_the_lanes_and_rows_with_something_in_it() {
        let cases = [
            ("a week with one overlapping pair", "2026-12-06T00:00", "2026-12-13T00:00", lanes(&[("home", 2)])),
            ("a week that only touches the upper row", "2026-12-09T00:00", "2026-12-13T00:00", lanes(&[("home", 1)])),
            ("a week with a reminder and logged time", "2026-12-14T00:00", "2026-12-17T00:00", lanes(&[("reminders", 1), ("break", 0), ("home", 0)])),
            ("an empty week", "2027-02-01T00:00", "2027-02-08T00:00", lanes(&[])),
            ("the whole month", "2026-12-01T00:00", "2027-01-01T00:00", lanes(&[("reminders", 1), ("break", 0), ("home", 2), ("work", 1)])),
        ];
        for (name, from, to, expected) in cases {
            assert_eq!(shown(&busy_month(), from, to, true), expected, "{name} should show exactly the lanes with something in it");
        }
        let data = busy_month();
        let timeline = build(&data, day(TODAY), ALL);
        let upper_only = in_window(&timeline, &data, at("2026-12-09T00:00"), at("2026-12-13T00:00"), true).lanes;
        assert_eq!(upper_only[2].rows, [Some(0), None], "a row with nothing in the window should close up, and the rows left should be numbered from the top");
    }

    #[test]
    fn a_window_shorter_than_a_day_follows_the_clock_not_the_calendar() {
        let cases = [
            ("the half hour of the break", "2026-12-15T10:00", "2026-12-15T10:30", lanes(&[("break", 0)])),
            ("the hour both blocks touch", "2026-12-15T10:00", "2026-12-15T11:00", lanes(&[("break", 0), ("home", 0)])),
            ("the quarter with the reminder", "2026-12-15T11:45", "2026-12-15T12:00", lanes(&[("reminders", 1), ("home", 0)])),
            ("an hour after work stopped", "2026-12-15T12:00", "2026-12-15T13:00", lanes(&[])),
            ("an hour of a day an item spans without being worked on", "2026-12-06T09:00", "2026-12-06T10:00", lanes(&[])),
            ("an hour the clock was on an item", "2026-12-21T09:30", "2026-12-21T10:30", lanes(&[("home", 1)])),
            ("the hour after it", "2026-12-21T10:00", "2026-12-21T11:00", lanes(&[])),
        ];
        for (name, from, to, expected) in cases {
            assert_eq!(shown(&busy_month(), from, to, false), expected, "{name} should show only what the clock recorded then");
        }
    }

    #[test]
    fn periods_start_and_step_on_calendar_boundaries() {
        let cases = [
            (Scale::Hour, "2026-12-28T15:40", "2026-12-28T15:00", "2026-12-28T16:00", "2026-12-28T14:00", 1.0 / 24.0, "Monday, 28 December 2026 · 15:00–16:00"),
            (Scale::Hour, "2026-12-28T00:10", "2026-12-28T00:00", "2026-12-28T01:00", "2026-12-27T23:00", 1.0 / 24.0, "Monday, 28 December 2026 · 00:00–01:00"),
            (Scale::Day, "2026-12-28T15:40", "2026-12-28T00:00", "2026-12-29T00:00", "2026-12-27T00:00", 1.0, "Monday, 28 December 2026"),
            (Scale::Week, "2026-12-31T08:00", "2026-12-28T00:00", "2027-01-04T00:00", "2026-12-21T00:00", 7.0, "28 Dec – 3 Jan 2027"),
            (Scale::Month, "2026-12-28T15:40", "2026-12-01T00:00", "2027-01-01T00:00", "2026-11-01T00:00", 31.0, "December 2026"),
            (Scale::Month, "2028-02-10T00:00", "2028-02-01T00:00", "2028-03-01T00:00", "2028-01-01T00:00", 29.0, "February 2028"),
            (Scale::Year, "2026-12-28T15:40", "2026-01-01T00:00", "2027-01-01T00:00", "2025-01-01T00:00", 365.0, "2026"),
        ];
        for (scale, inside, start, next, previous, days, title) in cases {
            let begins = scale.start(at(inside));
            assert_eq!(begins, at(start), "the {} holding {inside} should start at {start}", scale.name());
            assert_eq!((scale.next(begins), scale.previous(begins)), (at(next), at(previous)), "the {} after and before {start} should start at {next} and {previous}", scale.name());
            assert!((scale.days(begins) - days).abs() < 1e-9, "the {} from {start} should last {days} days", scale.name());
            assert_eq!(scale.title(begins), title, "the {} from {start} should be titled {title}", scale.name());
        }
    }
}
