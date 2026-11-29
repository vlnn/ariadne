use crate::item::{parse_day, Item, Kind, Status, INBOX};
use crate::store::Store;
use chrono::{Days, NaiveDate};
use std::collections::BTreeSet;

#[derive(Debug, PartialEq)]
pub struct Draft {
    pub text: String,
    pub kind: Kind,
    pub areas: BTreeSet<String>,
    pub due: Option<NaiveDate>,
    pub today: bool,
}

enum Token {
    Area(String),
    Kind(Kind),
    Due(NaiveDate),
    Today,
    Word(String),
}

pub fn area_name(word: &str) -> Option<String> {
    let name = word.strip_prefix('#')?.to_lowercase();
    (!name.is_empty()).then_some(name)
}

pub fn kind_name(word: &str) -> Option<Kind> {
    word.strip_prefix('!').and_then(Kind::from_name)
}

pub fn due_day(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    match word.strip_prefix("due:")? {
        "today" => Some(today),
        "tomorrow" => today.checked_add_days(Days::new(1)),
        spec => relative_day(spec, today).or_else(|| parse_day(spec)),
    }
}

fn relative_day(spec: &str, today: NaiveDate) -> Option<NaiveDate> {
    let days = spec.strip_prefix('+')?.parse().ok()?;
    today.checked_add_days(Days::new(days))
}

fn classify(word: &str, today: NaiveDate) -> Token {
    if word == "!today" {
        return Token::Today;
    }
    area_name(word)
        .map(Token::Area)
        .or_else(|| kind_name(word).map(Token::Kind))
        .or_else(|| due_day(word, today).map(Token::Due))
        .unwrap_or_else(|| Token::Word(word.to_string()))
}

pub fn parse(line: &str, today: NaiveDate) -> Draft {
    let mut draft = Draft { text: String::new(), kind: Kind::Task, areas: BTreeSet::new(), due: None, today: false };
    let mut words = Vec::new();
    for word in line.split_whitespace() {
        match classify(word, today) {
            Token::Area(area) => drop(draft.areas.insert(area)),
            Token::Kind(kind) => draft.kind = kind,
            Token::Due(day) => draft.due = Some(day),
            Token::Today => draft.today = true,
            Token::Word(word) => words.push(word),
        }
    }
    draft.text = words.join(" ");
    draft
}

impl Draft {
    pub fn into_item(self, id: String, today: NaiveDate) -> Item {
        Item {
            id,
            kind: self.kind,
            text: self.text,
            areas: or_inbox(self.areas),
            status: Status::Open,
            created: today,
            due: self.due,
            today: self.today.then_some(today),
            done: None,
            extra: Vec::new(),
        }
    }
}

pub fn record(store: &mut Store, line: &str, today: NaiveDate) -> Result<String, String> {
    let draft = parse(line, today);
    if draft.text.is_empty() {
        return Err("Type some text to capture".into());
    }
    let item = store.add(draft, today);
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
    fn splits_markers_from_text() {
        let draft = parse("Renew #Admin passport !project due:2026-12-15 #home !today", day("2026-11-29"));
        let expected = Draft {
            text: "Renew passport".into(),
            kind: Kind::Project,
            areas: areas(&["admin", "home"]),
            due: Some(day("2026-12-15")),
            today: true,
        };
        assert_eq!(draft, expected, "parse should pull areas, kind, due and today markers out of the text");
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
    fn files_untagged_items_in_the_inbox() {
        let item = parse("loose thought !idea", day("2026-11-29")).into_item("x1".into(), day("2026-11-29"));
        assert_eq!(item.areas, areas(&[INBOX]), "into_item should file an untagged draft under the inbox");
        assert_eq!((item.kind, item.created), (Kind::Idea, day("2026-11-29")), "into_item should keep kind and stamp today");
    }
}
