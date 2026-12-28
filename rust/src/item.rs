use crate::edn::{keyword, string, Edn};
use chrono::NaiveDate;
use std::collections::BTreeSet;

pub const INBOX: &str = "inbox";
const DAY_FORMAT: &str = "%Y-%m-%d";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Project,
    Task,
    Idea,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Project => "project",
            Kind::Task => "task",
            Kind::Idea => "idea",
        }
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        [Kind::Project, Kind::Task, Kind::Idea].into_iter().find(|kind| kind.name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    Done,
    Dropped,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Done => "done",
            Status::Dropped => "dropped",
        }
    }

    fn from_name(name: &str) -> Option<Status> {
        [Status::Open, Status::Done, Status::Dropped].into_iter().find(|status| status.name() == name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: String,
    pub kind: Kind,
    pub text: String,
    pub areas: BTreeSet<String>,
    pub status: Status,
    pub created: NaiveDate,
    pub start: Option<NaiveDate>,
    pub due: Option<NaiveDate>,
    pub today: Option<NaiveDate>,
    pub done: Option<NaiveDate>,
    pub project: Option<String>,
    pub rank: Option<i64>,
    pub extra: Vec<(Edn, Edn)>,
}

impl Item {
    pub fn begins(&self) -> NaiveDate {
        self.start.unwrap_or(self.created)
    }

    pub fn is_open(&self) -> bool {
        self.status == Status::Open
    }

    pub fn is_picked_for(&self, day: NaiveDate) -> bool {
        self.today == Some(day) && self.status != Status::Dropped
    }

    pub fn toggle_today(&mut self, day: NaiveDate) {
        self.today = if self.today == Some(day) { None } else { Some(day) };
    }

    pub fn toggle_done(&mut self, day: NaiveDate) {
        (self.status, self.done) = match self.status {
            Status::Done => (Status::Open, None),
            _ => (Status::Done, Some(day)),
        };
    }

    pub fn drop_it(&mut self) {
        self.status = Status::Dropped;
    }

    pub fn restore(&mut self) {
        (self.status, self.done) = (Status::Open, None);
    }

    pub fn from_edn(form: &Edn) -> Result<Item, String> {
        let Edn::Map(entries) = form else {
            return Err(format!("expected an item map, found {form}"));
        };
        let mut item = blank_item();
        for (key, value) in entries {
            item.absorb(key, value)?;
        }
        if item.id.is_empty() {
            return Err(format!("item without :id: {form}"));
        }
        Ok(item)
    }

    fn absorb(&mut self, key: &Edn, value: &Edn) -> Result<(), String> {
        let Edn::Keyword(name) = key else {
            self.extra.push((key.clone(), value.clone()));
            return Ok(());
        };
        match name.as_str() {
            "id" => self.id = text_of(value)?,
            "text" => self.text = text_of(value)?,
            "kind" => self.kind = named(value, Kind::from_name)?,
            "status" => self.status = named(value, Status::from_name)?,
            "areas" => self.areas = areas_of(value)?,
            "created" => self.created = day_of(value)?,
            "start" => self.start = Some(day_of(value)?),
            "due" => self.due = Some(day_of(value)?),
            "today" => self.today = Some(day_of(value)?),
            "done" => self.done = Some(day_of(value)?),
            "project" => self.project = Some(text_of(value)?),
            "rank" => self.rank = Some(whole_of(value)?),
            _ => self.extra.push((key.clone(), value.clone())),
        }
        Ok(())
    }

    pub fn to_edn(&self) -> Edn {
        let mut entries = vec![
            (keyword("id"), string(&self.id)),
            (keyword("kind"), keyword(self.kind.name())),
            (keyword("status"), keyword(self.status.name())),
            (keyword("text"), string(&self.text)),
            (keyword("areas"), Edn::Set(self.areas.iter().map(|area| keyword(area)).collect())),
            (keyword("created"), day_form(self.created)),
        ];
        let optional = [("start", self.start), ("due", self.due), ("today", self.today), ("done", self.done)];
        entries.extend(optional.into_iter().filter_map(|(name, day)| day.map(|day| (keyword(name), day_form(day)))));
        entries.extend(self.project.iter().map(|id| (keyword("project"), string(id))));
        entries.extend(self.rank.map(|rank| (keyword("rank"), Edn::Int(rank))));
        entries.extend(self.extra.iter().cloned());
        Edn::Map(entries)
    }
}

fn blank_item() -> Item {
    Item {
        id: String::new(),
        kind: Kind::Task,
        text: String::new(),
        areas: BTreeSet::new(),
        status: Status::Open,
        created: NaiveDate::MIN,
        start: None,
        due: None,
        today: None,
        done: None,
        project: None,
        rank: None,
        extra: Vec::new(),
    }
}

fn text_of(value: &Edn) -> Result<String, String> {
    match value {
        Edn::Str(text) => Ok(text.clone()),
        other => Err(format!("expected a string, found {other}")),
    }
}

fn whole_of(value: &Edn) -> Result<i64, String> {
    match value {
        Edn::Int(number) => Ok(*number),
        other => Err(format!("expected a whole number, found {other}")),
    }
}

fn named<T>(value: &Edn, lookup: fn(&str) -> Option<T>) -> Result<T, String> {
    match value {
        Edn::Keyword(name) => lookup(name).ok_or_else(|| format!("unknown keyword :{name}")),
        other => Err(format!("expected a keyword, found {other}")),
    }
}

fn areas_of(value: &Edn) -> Result<BTreeSet<String>, String> {
    match value {
        Edn::Set(values) | Edn::Vector(values) => values.iter().map(area_of).collect(),
        other => Err(format!("expected a set of areas, found {other}")),
    }
}

fn area_of(value: &Edn) -> Result<String, String> {
    match value {
        Edn::Keyword(name) | Edn::Str(name) => Ok(name.clone()),
        other => Err(format!("expected an area keyword, found {other}")),
    }
}

fn day_of(value: &Edn) -> Result<NaiveDate, String> {
    let text = text_of(value)?;
    parse_day(&text).ok_or_else(|| format!("expected a YYYY-MM-DD date, found {text:?}"))
}

fn day_form(day: NaiveDate) -> Edn {
    Edn::Str(format_day(day))
}

pub fn parse_day(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text, DAY_FORMAT).ok()
}

pub fn format_day(day: NaiveDate) -> String {
    day.format(DAY_FORMAT).to_string()
}

#[cfg(test)]
pub mod fixtures {
    use super::*;

    pub fn day(text: &str) -> NaiveDate {
        parse_day(text).unwrap()
    }

    pub fn task(id: &str, areas: &[&str], created: &str) -> Item {
        Item {
            id: id.to_string(),
            text: format!("task {id}"),
            areas: areas.iter().map(|area| area.to_string()).collect(),
            created: day(created),
            ..blank_item()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;
    use crate::edn::parse;

    const FULL: &str = r#"{:id "a1" :kind :idea :status :done :text "Learn org" :areas #{:study :tools} :created "2026-11-01" :due "2026-12-01" :today "2026-11-29" :done "2026-11-29" :project "p1" :rank 3 :note "kept"}"#;

    #[test]
    fn an_item_begins_on_its_start_day_or_the_day_it_was_written_down() {
        let plain = task("a", &["home"], "2026-11-01");
        let planned = Item { start: Some(day("2026-11-10")), ..plain.clone() };
        assert_eq!((plain.begins(), planned.begins()), (day("2026-11-01"), day("2026-11-10")), "an item without a start day should begin when it was created");
        let stored = planned.to_edn().to_string();
        assert!(stored.contains(r#":created "2026-11-01" :start "2026-11-10""#), "the start day should be stored after the creation day: {stored}");
        assert_eq!(Item::from_edn(&parse(&stored).unwrap()).unwrap(), planned, "a stored start day should be read back");
        assert!(!plain.to_edn().to_string().contains(":start"), "an item without a start day should store none");
    }

    #[test]
    fn round_trips_every_field_and_unknown_keys() {
        let item = Item::from_edn(&parse(FULL).unwrap()).unwrap();
        assert_eq!(item.to_edn().to_string(), FULL, "to_edn should reproduce the stored map, unknown keys included");
    }

    #[test]
    fn defaults_missing_fields() {
        let item = Item::from_edn(&parse(r#"{:id "a1" :text "x"}"#).unwrap()).unwrap();
        assert_eq!((item.kind, item.status), (Kind::Task, Status::Open), "from_edn should default to an open task");
    }

    #[test]
    fn rejects_broken_items() {
        for source in [r#"{:text "no id"}"#, r#"{:id "a" :kind :chore}"#, r#"{:id "a" :due "soon"}"#, r#"{:id "a" :rank "first"}"#, "[1]"] {
            assert!(Item::from_edn(&parse(source).unwrap()).is_err(), "from_edn should reject {source}");
        }
    }

    #[test]
    fn toggles_today_on_and_off() {
        let mut item = task("a", &["home"], "2026-11-01");
        item.toggle_today(day("2026-11-29"));
        assert!(item.is_picked_for(day("2026-11-29")), "toggle_today should pick an unpicked item");
        item.toggle_today(day("2026-11-29"));
        assert_eq!(item.today, None, "toggle_today should unpick a picked item");
    }

    #[test]
    fn toggles_done_and_records_the_day() {
        let mut item = task("a", &["home"], "2026-11-01");
        item.toggle_done(day("2026-11-29"));
        assert_eq!((item.status, item.done), (Status::Done, Some(day("2026-11-29"))), "toggle_done should close and stamp the item");
        item.toggle_done(day("2026-11-30"));
        assert_eq!((item.status, item.done), (Status::Open, None), "toggle_done should reopen a done item");
    }
}
