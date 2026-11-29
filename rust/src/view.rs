use crate::capture::{area_name, kind_name};
use crate::item::{format_day, Item, Kind};
use chrono::NaiveDate;
use std::collections::{BTreeMap, BTreeSet};

const DUE_SOON_DAYS: i64 = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum Scope {
    Today,
    Suggested,
    All,
    Area(String),
}

impl Scope {
    pub fn parse(text: &str) -> Scope {
        match text {
            "suggested" => Scope::Suggested,
            "all" => Scope::All,
            _ => text.strip_prefix("area:").map_or(Scope::Today, |area| Scope::Area(area.to_string())),
        }
    }

    pub fn uid(&self) -> String {
        match self {
            Scope::Today => "today".into(),
            Scope::Suggested => "suggested".into(),
            Scope::All => "all".into(),
            Scope::Area(area) => format!("area:{area}"),
        }
    }

    pub fn title(&self) -> String {
        match self {
            Scope::Today => "Today".into(),
            Scope::Suggested => "Suggested".into(),
            Scope::All => "All open".into(),
            Scope::Area(area) => format!("#{area}"),
        }
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Query {
    pub areas: BTreeSet<String>,
    pub kinds: Vec<Kind>,
    pub words: Vec<String>,
}

impl Query {
    pub fn parse(text: &str) -> Query {
        let mut query = Query::default();
        for word in text.split_whitespace() {
            if let Some(area) = area_name(word) {
                query.areas.insert(area);
            } else if let Some(kind) = kind_name(word) {
                query.kinds.push(kind);
            } else {
                query.words.push(word.to_lowercase());
            }
        }
        query
    }

    pub fn matches(&self, item: &Item) -> bool {
        self.matches_area(item) && self.matches_kind(item) && self.matches_words(item)
    }

    fn matches_area(&self, item: &Item) -> bool {
        self.areas.is_empty() || !self.areas.is_disjoint(&item.areas)
    }

    fn matches_kind(&self, item: &Item) -> bool {
        self.kinds.is_empty() || self.kinds.contains(&item.kind)
    }

    fn matches_words(&self, item: &Item) -> bool {
        let text = item.text.to_lowercase();
        self.words.iter().all(|word| text.contains(word))
    }
}

pub struct Row<'a> {
    pub item: &'a Item,
    pub reason: Option<String>,
}

fn plain(item: &Item) -> Row<'_> {
    Row { item, reason: None }
}

pub fn rows<'a>(items: &'a [Item], scope: &Scope, query: &Query, today: NaiveDate) -> Vec<Row<'a>> {
    let mut rows = match scope {
        Scope::Today => sorted(items.iter().filter(|item| item.is_picked_for(today))),
        Scope::Suggested => suggestions(items, today),
        Scope::All => sorted(items.iter().filter(|item| item.is_open())),
        Scope::Area(area) => sorted(items.iter().filter(|item| item.is_open() && item.areas.contains(area))),
    };
    rows.retain(|row| query.matches(row.item));
    rows
}

fn sorted<'a>(items: impl Iterator<Item = &'a Item>) -> Vec<Row<'a>> {
    let mut items: Vec<&Item> = items.collect();
    items.sort_by_key(|item| (!item.is_open(), item.kind, item.due.is_none(), item.due, item.created));
    items.into_iter().map(plain).collect()
}

fn is_candidate(item: &Item, today: NaiveDate) -> bool {
    item.is_open() && item.kind != Kind::Idea && !item.is_picked_for(today)
}

fn carried_reason(item: &Item, today: NaiveDate) -> Option<String> {
    let picked = item.today.filter(|picked| *picked < today)?;
    Some(format!("carried over from {}", format_day(picked)))
}

fn due_reason(item: &Item, today: NaiveDate) -> Option<String> {
    let due = item.due?;
    match (due - today).num_days() {
        days if days < 0 => Some(format!("overdue since {}", format_day(due))),
        0 => Some("due today".into()),
        days if days <= DUE_SOON_DAYS => Some(format!("due in {days} d")),
        _ => None,
    }
}

fn urgent<'a>(candidates: &[&'a Item], today: NaiveDate) -> Vec<Row<'a>> {
    let reasons: [fn(&Item, NaiveDate) -> Option<String>; 2] = [carried_reason, due_reason];
    let mut rows: Vec<Row> = Vec::new();
    for reason in reasons {
        for item in candidates {
            if !contains(&rows, item) {
                rows.extend(reason(item, today).map(|reason| Row { item, reason: Some(reason) }));
            }
        }
    }
    rows
}

fn contains(rows: &[Row], item: &Item) -> bool {
    rows.iter().any(|row| row.item.id == item.id)
}

fn covered_areas(items: &[Item], rows: &[Row], today: NaiveDate) -> BTreeSet<String> {
    let picked = items.iter().filter(|item| item.is_picked_for(today));
    picked.chain(rows.iter().map(|row| row.item)).flat_map(|item| item.areas.iter().cloned()).collect()
}

fn oldest_in<'a>(candidates: &[&'a Item], area: &str) -> Option<&'a Item> {
    candidates.iter().filter(|item| item.areas.contains(area)).min_by_key(|item| item.created).copied()
}

fn stale<'a>(candidates: &[&'a Item], mut covered: BTreeSet<String>) -> Vec<Row<'a>> {
    let areas: BTreeSet<&String> = candidates.iter().flat_map(|item| &item.areas).collect();
    let mut rows = Vec::new();
    for area in areas {
        if covered.contains(area) {
            continue;
        }
        if let Some(item) = oldest_in(candidates, area) {
            covered.extend(item.areas.iter().cloned());
            rows.push(Row { item, reason: Some(format!("oldest in #{area}")) });
        }
    }
    rows
}

pub fn suggestions(items: &[Item], today: NaiveDate) -> Vec<Row<'_>> {
    let candidates: Vec<&Item> = items.iter().filter(|item| is_candidate(item, today)).collect();
    let mut rows = urgent(&candidates, today);
    let covered = covered_areas(items, &rows, today);
    rows.extend(stale(&candidates, covered));
    rows
}

pub fn area_counts(items: &[Item]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for area in items.iter().filter(|item| item.is_open()).flat_map(|item| &item.areas) {
        *counts.entry(area.clone()).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};

    const TODAY: &str = "2026-11-29";

    fn ids(rows: &[Row]) -> Vec<String> {
        rows.iter().map(|row| row.item.id.clone()).collect()
    }

    fn reasons(rows: &[Row]) -> Vec<String> {
        rows.iter().map(|row| row.reason.clone().unwrap_or_default()).collect()
    }

    fn sample() -> Vec<Item> {
        let mut carried = task("carried", &["home"], "2026-11-20");
        carried.today = Some(day("2026-11-28"));
        let mut overdue = task("overdue", &["admin"], "2026-11-10");
        overdue.due = Some(day("2026-11-25"));
        let mut soon = task("soon", &["admin"], "2026-11-11");
        soon.due = Some(day("2026-12-01"));
        let mut far = task("far", &["admin"], "2026-11-12");
        far.due = Some(day("2027-01-01"));
        let mut picked = task("picked", &["work"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let mut idea = task("idea", &["garden"], "2026-10-01");
        idea.kind = Kind::Idea;
        vec![
            carried,
            overdue,
            soon,
            far,
            picked,
            idea,
            task("work-old", &["work"], "2026-09-01"),
            task("study-new", &["study"], "2026-11-15"),
            task("study-old", &["study"], "2026-11-05"),
        ]
    }

    #[test]
    fn scope_uid_round_trips() {
        for uid in ["today", "suggested", "all", "area:home"] {
            assert_eq!(Scope::parse(uid).uid(), uid, "Scope::parse should invert uid for {uid}");
        }
        assert_eq!(Scope::parse(""), Scope::Today, "Scope::parse should fall back to Today");
    }

    #[test]
    fn query_separates_areas_kinds_and_words() {
        let query = Query::parse("#Home !idea Fix TAP #work");
        let expected = Query {
            areas: ["home", "work"].map(String::from).into(),
            kinds: vec![Kind::Idea],
            words: vec!["fix".into(), "tap".into()],
        };
        assert_eq!(query, expected, "Query::parse should split markers from lowercase words");
    }

    #[test]
    fn query_matches_any_area_and_all_words() {
        let item = task("x", &["home"], TODAY);
        for (text, expected) in [
            ("", true),
            ("#home #work", true),
            ("#work", false),
            ("TASK x", true),
            ("task missing", false),
            ("!task", true),
            ("!idea", false),
        ] {
            assert_eq!(Query::parse(text).matches(&item), expected, "query {text:?} should match: {expected}");
        }
    }

    #[test]
    fn suggests_carried_then_due_then_stalest_of_uncovered_areas() {
        let items = sample();
        let rows = suggestions(&items, day(TODAY));
        assert_eq!(ids(&rows), ["carried", "overdue", "soon", "study-old"], "suggestions should rank carried, due, then stale picks");
        let expected = ["carried over from 2026-11-28", "overdue since 2026-11-25", "due in 2 d", "oldest in #study"];
        assert_eq!(reasons(&rows), expected, "suggestions should explain each pick");
    }

    #[test]
    fn today_scope_lists_picked_items_only() {
        let items = sample();
        let rows = rows(&items, &Scope::Today, &Query::default(), day(TODAY));
        assert_eq!(ids(&rows), ["picked"], "Today should list items picked for today");
    }

    #[test]
    fn area_scope_sorts_by_due_then_age_and_applies_the_query() {
        let items = sample();
        let admin = rows(&items, &Scope::Area("admin".into()), &Query::default(), day(TODAY));
        assert_eq!(ids(&admin), ["overdue", "soon", "far"], "an area should list its open items by due date");
        let filtered = rows(&items, &Scope::All, &Query::parse("#study old"), day(TODAY));
        assert_eq!(ids(&filtered), ["study-old"], "the query should narrow the scope");
    }

    #[test]
    fn counts_open_items_per_area() {
        let mut items = sample();
        items[0].drop_it();
        let counts = area_counts(&items);
        let expected = [("admin", 3), ("garden", 1), ("study", 2), ("work", 2)];
        let expected: BTreeMap<String, usize> = expected.into_iter().map(|(area, count)| (area.to_string(), count)).collect();
        assert_eq!(counts, expected, "area_counts should count open items only");
    }
}
