use crate::capture::{self, Draft};
use crate::item::{Item, Status};
use crate::view::{rows, Query, Row, Scope};
use chrono::NaiveDate;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Flag {
    Today,
    All,
    Suggested,
    Done,
    Dropped,
}

#[derive(Debug, PartialEq)]
pub struct Search {
    pub flag: Option<Flag>,
    pub query: Query,
    pub words: String,
}

fn flag_of(word: &str) -> Option<Flag> {
    match word {
        "+today" => Some(Flag::Today),
        "+all" => Some(Flag::All),
        "+sug" | "+suggested" => Some(Flag::Suggested),
        "+done" => Some(Flag::Done),
        "+dropped" => Some(Flag::Dropped),
        _ => None,
    }
}

pub fn parse(text: &str, items: &[Item]) -> Search {
    let (flags, words): (Vec<&str>, Vec<&str>) = text.split_whitespace().partition(|word| flag_of(word).is_some());
    let words = words.join(" ");
    Search { flag: flags.last().copied().and_then(flag_of), query: Query::parse(&words).within(items), words }
}

fn plain(item: &Item) -> Row<'_> {
    Row { item, reason: None }
}

fn home(items: &[Item], today: NaiveDate) -> Vec<Row<'_>> {
    let mut picked = rows(items, &Scope::Today, &Query::default(), today);
    picked.retain(|row| row.item.is_open());
    picked
}

fn finished(items: &[Item]) -> Vec<Row<'_>> {
    let mut done: Vec<&Item> = items.iter().filter(|item| item.status == Status::Done).collect();
    done.sort_by_key(|item| std::cmp::Reverse(item.done));
    done.into_iter().map(plain).collect()
}

fn dropped(items: &[Item]) -> Vec<Row<'_>> {
    items.iter().rev().filter(|item| item.status == Status::Dropped).map(plain).collect()
}

fn scoped<'a>(items: &'a [Item], scope: Scope, search: &Search, today: NaiveDate) -> Vec<Row<'a>> {
    rows(items, &scope, &search.query, today)
}

pub fn found<'a>(items: &'a [Item], search: &Search, today: NaiveDate) -> Vec<Row<'a>> {
    match search.flag {
        None if lists_the_picks(search) => home(items, today),
        None | Some(Flag::All) => scoped(items, Scope::All, search, today),
        Some(Flag::Today) => scoped(items, Scope::Today, search, today),
        Some(Flag::Suggested) => scoped(items, Scope::Suggested, search, today),
        Some(Flag::Done) => finished(items).into_iter().filter(|row| search.query.matches(row.item, today)).collect(),
        Some(Flag::Dropped) => dropped(items).into_iter().filter(|row| search.query.matches(row.item, today)).collect(),
    }
}

pub fn lists_the_picks(search: &Search) -> bool {
    search.flag.is_none() && search.query.is_empty()
}

pub fn widened(search: Search) -> Search {
    Search { flag: search.flag.or(Some(Flag::All)), ..search }
}

pub fn draft(search: &Search, today: NaiveDate) -> Option<Draft> {
    let draft = capture::parse(&search.words, today);
    (search.flag.is_none() && draft.text.chars().any(char::is_alphanumeric)).then_some(draft)
}

pub fn describe(search: &Search) -> String {
    let flag = match search.flag {
        None if lists_the_picks(search) => "Today",
        None | Some(Flag::All) => "Open",
        Some(Flag::Today) => "Today",
        Some(Flag::Suggested) => "Suggested",
        Some(Flag::Done) => "Done",
        Some(Flag::Dropped) => "Dropped",
    };
    if search.words.is_empty() {
        flag.to_string()
    } else {
        format!("{flag} · {}", search.words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::item::Kind;

    const TODAY: &str = "2026-11-29";

    pub fn sample() -> Vec<Item> {
        let mut picked = task("picked", &["work"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let mut finished = task("finished", &["work"], "2026-11-02");
        finished.today = Some(day(TODAY));
        finished.toggle_done(day(TODAY));
        let mut earlier = task("earlier", &["home"], "2026-11-02");
        earlier.toggle_done(day("2026-11-25"));
        let mut overdue = task("overdue", &["admin"], "2026-11-03");
        overdue.due = Some(day("2026-11-20"));
        let mut idea = task("idea", &["home"], "2026-11-04");
        idea.kind = Kind::Idea;
        vec![picked, finished, earlier, overdue, idea, task("tap", &["home"], "2026-11-05")]
    }

    fn ids(text: &str) -> Vec<String> {
        let items = sample();
        found(&items, &parse(text, &sample()), day(TODAY)).iter().map(|row| row.item.id.clone()).collect()
    }

    #[test]
    fn splits_flags_from_the_query() {
        let search = parse("tap +all #home", &sample());
        assert_eq!((search.flag, search.words.as_str()), (Some(Flag::All), "tap #home"), "parse should lift +flags out of the words");
        assert_eq!(parse("a+b", &sample()).flag, None, "parse should leave a + inside a word alone");
    }

    #[test]
    fn finds_by_flag_and_words() {
        for (text, expected) in [
            ("", vec!["picked"]),
            ("  ", vec!["picked"]),
            ("task", vec!["overdue", "picked", "tap", "idea"]),
            ("#home", vec!["tap", "idea"]),
            ("#h", vec!["tap", "idea"]),
            ("#w #a", vec!["overdue", "picked"]),
            ("!week", vec!["overdue"]),
            ("task !tomorrow", vec!["overdue"]),
            ("!2026-11-19", vec![]),
            ("!today", vec!["picked"]),
            ("+all", vec!["overdue", "picked", "tap", "idea"]),
            ("+today", vec!["picked", "finished"]),
            ("+sug", vec!["overdue", "tap"]),
            ("+done", vec!["finished", "earlier"]),
            ("+done #home", vec!["earlier"]),
            ("zzz", vec![]),
        ] {
            assert_eq!(ids(text), expected, "found should list {expected:?} for {text:?}");
        }
    }

    #[test]
    fn a_widened_search_lists_every_open_item_instead_of_the_home_list() {
        let items = sample();
        let ids = |text: &str| found(&items, &widened(parse(text, &sample())), day(TODAY)).iter().map(|row| row.item.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(""), ["overdue", "picked", "tap", "idea"], "a widened empty search should list every open item");
        assert_eq!(ids("+done"), ["finished", "earlier"], "a widened search should keep an explicit flag");
    }

    #[test]
    fn offers_a_draft_only_for_plain_text() {
        for (text, expected) in [("Buy milk #home", true), ("", false), ("#home", false), ("+all milk", false), ("#", false)] {
            assert_eq!(draft(&parse(text, &sample()), day(TODAY)).is_some(), expected, "draft for {text:?} should exist: {expected}");
        }
    }

    #[test]
    fn describes_what_is_listed() {
        for (text, expected) in [("", "Today"), ("#home tap", "Open · #home tap"), ("+done", "Done"), ("+today x", "Today · x")] {
            assert_eq!(describe(&parse(text, &sample())), expected, "describe should name the list for {text:?}");
        }
    }
}
