use crate::item::{parse_day, Item, Kind, Status, INBOX};
use crate::store::Store;
use chrono::{Datelike, Days, NaiveDate, Weekday};
use std::collections::BTreeSet;

#[derive(Debug, PartialEq)]
pub struct Draft {
    pub text: String,
    pub kind: Kind,
    pub areas: BTreeSet<String>,
    pub due: Option<NaiveDate>,
    pub start: Option<NaiveDate>,
    pub today: bool,
    pub project: Option<String>,
}

enum Token {
    Area(String),
    Kind(Kind),
    Due(NaiveDate),
    Start(NaiveDate),
    Today,
    Project(String),
    Word(String),
}

pub fn area_name(word: &str) -> Option<String> {
    let name = word.strip_prefix('#')?.to_lowercase();
    (!name.is_empty()).then_some(name)
}

pub fn project_name(word: &str) -> Option<String> {
    let name = word.strip_prefix('^')?;
    (!name.is_empty()).then(|| name.to_string())
}

fn kind_letter(name: &str) -> Option<Kind> {
    match name {
        "i" => Some(Kind::Idea),
        "t" => Some(Kind::Task),
        "p" => Some(Kind::Project),
        _ => None,
    }
}

pub fn kind_name(word: &str) -> Option<Kind> {
    let name = word.strip_prefix('!')?;
    Kind::from_name(name).or_else(|| kind_letter(name))
}

pub const PICK: &str = "!today";

// "!fri" is short for "due:fri"; "!today" is not a due date: it picks the item for today
fn due_spec(word: &str) -> Option<&str> {
    let short = word.strip_prefix('!').filter(|_| word != PICK);
    word.strip_prefix("due:").or(short)
}

pub const START: &str = "start:";

// "start:mon" says when the work is meant to begin; without one an item begins the day it was written down
pub fn start_day(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    due_day(&format!("due:{}", word.strip_prefix(START)?), today)
}

pub fn is_due_marker(word: &str) -> bool {
    due_day(word, NaiveDate::default()).is_some()
}

pub fn due_day(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    match due_spec(word)? {
        "today" => Some(today),
        "tomorrow" => today.checked_add_days(Days::new(1)),
        "week" => coming(Weekday::Sun, today),
        spec => relative_day(spec, today).or_else(|| named_day(spec, today)).or_else(|| parse_day(spec)),
    }
}

// the day of that name, today or within the six days after it
fn coming(weekday: Weekday, today: NaiveDate) -> Option<NaiveDate> {
    let ahead = (weekday.num_days_from_monday() + 7 - today.weekday().num_days_from_monday()) % 7;
    today.checked_add_days(Days::new(ahead.into()))
}

fn named_day(spec: &str, today: NaiveDate) -> Option<NaiveDate> {
    let is_a_name = spec.len() == 3 || spec.len() > 5;
    spec.parse::<Weekday>().ok().filter(|_| is_a_name).and_then(|weekday| coming(weekday, today))
}

fn relative_day(spec: &str, today: NaiveDate) -> Option<NaiveDate> {
    let days = spec.strip_prefix('+')?.parse().ok()?;
    today.checked_add_days(Days::new(days))
}

fn classify(word: &str, today: NaiveDate) -> Token {
    if word == PICK {
        return Token::Today;
    }
    area_name(word)
        .map(Token::Area)
        .or_else(|| kind_name(word).map(Token::Kind))
        .or_else(|| start_day(word, today).map(Token::Start))
        .or_else(|| due_day(word, today).map(Token::Due))
        .or_else(|| project_name(word).map(Token::Project))
        .unwrap_or_else(|| Token::Word(word.to_string()))
}

pub fn parse(line: &str, today: NaiveDate) -> Draft {
    let mut draft = Draft { text: String::new(), kind: Kind::Task, areas: BTreeSet::new(), due: None, start: None, today: false, project: None };
    let mut words = Vec::new();
    for word in line.split_whitespace() {
        match classify(word, today) {
            Token::Area(area) => drop(draft.areas.insert(area)),
            Token::Kind(kind) => draft.kind = kind,
            Token::Due(day) => draft.due = Some(day),
            Token::Start(day) => draft.start = Some(day),
            Token::Today => draft.today = true,
            Token::Project(name) => draft.project = Some(name),
            Token::Word(word) => words.push(word),
        }
    }
    draft.text = words.join(" ");
    draft
}

impl Draft {
    #[cfg(test)]
    pub fn into_item(self, id: String, today: NaiveDate) -> Item {
        self.into_item_of(id, today, None)
    }

    pub fn into_item_of(self, id: String, today: NaiveDate, project: Option<&Item>) -> Item {
        Item {
            id,
            kind: self.kind,
            text: self.text,
            areas: if self.areas.is_empty() { project.map_or_else(|| or_inbox(BTreeSet::new()), |project| project.areas.clone()) } else { self.areas },
            status: Status::Open,
            created: today,
            start: self.start,
            due: self.due,
            today: self.today.then_some(today),
            done: None,
            project: project.map(|project| project.id.clone()),
            rank: None,
            extra: Vec::new(),
        }
    }
}

pub fn record(store: &mut Store, line: &str, today: NaiveDate) -> Result<String, String> {
    let draft = parse(line, today);
    if draft.text.is_empty() {
        return Err("Type some text to capture".into());
    }
    let mut draft = draft;
    draft.areas = crate::aliases::areas(draft.areas, &store.aliases);
    let project = crate::project::resolve(&store.items, draft.project.as_deref())?;
    let item = store.add(draft, today, project.as_deref());
    let areas = item.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ");
    let message = format!("Captured {} “{}” in {areas}", item.kind.name(), item.text);
    store.save().map(|_| message)
}

fn or_inbox(areas: BTreeSet<String>) -> BTreeSet<String> {
    if areas.is_empty() {
        BTreeSet::from([INBOX.to_string()])
    } else {
        areas
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::day;

    fn areas(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn reads_a_kind_by_its_name_or_its_first_letter() {
        for (word, expected) in [
            ("!idea", Some(Kind::Idea)),
            ("!i", Some(Kind::Idea)),
            ("!task", Some(Kind::Task)),
            ("!t", Some(Kind::Task)),
            ("!project", Some(Kind::Project)),
            ("!p", Some(Kind::Project)),
            ("!today", None),
            ("!x", None),
            ("!", None),
            ("!id", None),
            ("i", None),
            ("!I", None),
        ] {
            assert_eq!(kind_name(word), expected, "{word:?} should be read as {expected:?}");
        }
    }

    #[test]
    fn a_short_kind_marker_sets_the_kind_of_a_new_item() {
        for (line, kind, text) in [("loose thought !i", Kind::Idea, "loose thought"), ("!p Rebuild shed #home", Kind::Project, "Rebuild shed"), ("Buy !t timber", Kind::Task, "Buy timber"), ("plan !t !today", Kind::Task, "plan")] {
            let draft = parse(line, day("2026-11-29"));
            assert_eq!((draft.kind, draft.text.as_str()), (kind, text), "{line:?} should capture a {kind:?} called {text:?}");
        }
        assert!(parse("plan !t !today", day("2026-11-29")).today, "!today should still put the item on today's list beside !t");
    }

    #[test]
    fn a_start_marker_sets_the_day_the_work_begins() {
        let today = day("2026-11-29");
        for (line, start, due, text) in [
            ("Pour the footing start:+2 due:+5", Some("2026-12-01"), Some("2026-12-04"), "Pour the footing"),
            ("Pour the footing start:mon", Some("2026-11-30"), None, "Pour the footing"),
            ("start:2026-12-24 Wrap gifts", Some("2026-12-24"), None, "Wrap gifts"),
            ("start: the engine", None, None, "start: the engine"),
            ("start:soon", None, None, "start:soon"),
        ] {
            let draft = parse(line, today);
            assert_eq!((draft.start, draft.due, draft.text.as_str()), (start.map(day), due.map(day), text), "{line:?} should give that start, due day and text");
        }
    }

    #[test]
    fn splits_markers_from_text() {
        let draft = parse("Renew #Admin passport !project due:2026-12-15 #home !today", day("2026-11-29"));
        let expected = Draft {
            text: "Renew passport".into(),
            kind: Kind::Project,
            areas: areas(&["admin", "home"]),
            due: Some(day("2026-12-15")),
            start: None,
            today: true,
            project: None,
        };
        assert_eq!(draft, expected, "parse should pull areas, kind, due and today markers out of the text");
    }

    #[test]
    fn the_short_due_date_and_the_pick_for_today_stand_side_by_side() {
        let draft = parse("Send the report !fri !today #work", day("2026-12-02"));
        assert_eq!((draft.text.as_str(), draft.due, draft.today), ("Send the report", Some(day("2026-12-04")), true), "!fri should set the due date and !today the pick, and neither should stay in the text");
    }

    #[test]
    fn a_due_date_can_name_a_day_of_the_week_or_the_week_itself() {
        for (today, word, expected, why) in [
            ("2026-12-02", "due:fri", Some("2026-12-04"), "a day later this week should be that day"),
            ("2026-12-02", "due:wed", Some("2026-12-02"), "today's own name should be today"),
            ("2026-12-02", "due:tue", Some("2026-12-08"), "a day already past should be next week's"),
            ("2026-12-02", "due:Friday", Some("2026-12-04"), "a full name in any case should count"),
            ("2026-12-02", "due:week", Some("2026-12-06"), "the week should end on its Sunday"),
            ("2026-11-29", "due:week", Some("2026-11-29"), "on a Sunday the week ends today"),
            ("2026-11-29", "due:mon", Some("2026-11-30"), "Monday after a Sunday should be tomorrow"),
            ("2026-12-02", "due:fr", None, "two letters should not name a day"),
            ("2026-12-02", "due:fridge", None, "a word that only starts like a day should not name one"),
            ("2026-12-02", "!fri", Some("2026-12-04"), "an exclamation mark should be short for due:"),
            ("2026-12-02", "!week", Some("2026-12-06"), "the short form should take the week"),
            ("2026-12-02", "!tomorrow", Some("2026-12-03"), "the short form should take tomorrow"),
            ("2026-12-02", "!+3", Some("2026-12-05"), "the short form should take a number of days"),
            ("2026-12-02", "!2026-12-24", Some("2026-12-24"), "the short form should take a date"),
            ("2026-12-02", "!today", None, "!today picks for today and sets no due date"),
            ("2026-12-02", "!task", None, "a kind should not be read as a day"),
            ("2026-12-02", "!urgent", None, "a word after ! that is no day should set nothing"),
        ] {
            assert_eq!(due_day(word, day(today)), expected.map(day), "{word} on {today}: {why}");
        }
    }

    #[test]
    fn resolves_relative_due_days() {
        for (word, expected) in [("due:today", "2026-11-29"), ("due:tomorrow", "2026-11-30"), ("due:+3", "2026-12-02")] {
            let draft = parse(&format!("x {word}"), day("2026-11-29"));
            assert_eq!(draft.due, Some(day(expected)), "parse should resolve {word} to {expected}");
        }
    }

    #[test]
    fn keeps_unparsable_markers_as_text() {
        for line in ["due:someday", "!urgent", "#", "C# rocks"] {
            let draft = parse(line, day("2026-11-29"));
            assert_eq!(draft.text, line, "parse should keep {line:?} as plain text");
        }
    }

    #[test]
    fn reads_a_project_marker_and_inherits_the_projects_areas() {
        let draft = parse("Buy timber ^shed", day("2026-11-29"));
        assert_eq!((draft.text.as_str(), draft.project.as_deref()), ("Buy timber", Some("shed")), "parse should lift ^project out of the text");
        let mut shed = crate::item::fixtures::task("p1", &["home", "garden"], "2026-11-01");
        shed.kind = Kind::Project;
        let item = draft.into_item_of("t1".into(), day("2026-11-29"), Some(&shed));
        assert_eq!((item.project.as_deref(), item.areas.clone()), (Some("p1"), shed.areas.clone()), "a task without areas should take its project's");
        assert_eq!(parse("2^10 is 1024", day("2026-11-29")).project, None, "a ^ inside a word should stay text");
    }

    #[test]
    fn files_untagged_items_in_the_inbox() {
        let item = parse("loose thought !idea", day("2026-11-29")).into_item("x1".into(), day("2026-11-29"));
        assert_eq!(item.areas, areas(&[INBOX]), "into_item should file an untagged draft under the inbox");
        assert_eq!((item.kind, item.created), (Kind::Idea, day("2026-11-29")), "into_item should keep kind and stamp today");
    }
}
