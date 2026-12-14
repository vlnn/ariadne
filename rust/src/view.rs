use crate::capture::{area_name, due_day, is_due_marker, kind_name, project_name, PICK};
use crate::item::{format_day, Item, Kind};
use chrono::NaiveDate;
use std::collections::BTreeSet;

const DUE_SOON_DAYS: i64 = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum Scope {
    Today,
    Suggested,
    All,
}

#[derive(Debug, Default, PartialEq)]
pub struct Query {
    pub areas: BTreeSet<String>,
    pub kinds: Vec<Kind>,
    pub words: Vec<String>,
    pub projects: Vec<String>,
    pub project_ids: BTreeSet<String>,
    pub due: Vec<String>,
    pub picked: bool,
}

impl Query {
    pub fn parse(text: &str) -> Query {
        let mut query = Query::default();
        for word in text.split_whitespace() {
            if word == "#" {
                query.areas.insert(String::new());
            } else if word == "^" {
                query.projects.push(String::new());
            } else if word == "!" || word == "+" {
                continue;
            } else if let Some(area) = area_name(word) {
                query.areas.insert(area);
            } else if let Some(kind) = kind_name(word) {
                query.kinds.push(kind);
            } else if word == PICK {
                query.picked = true;
            } else if is_due_marker(word) {
                query.due.push(word.to_string());
            } else if let Some(project) = project_name(word) {
                query.projects.push(project);
            } else {
                query.words.push(word.to_lowercase());
            }
        }
        query
    }

    pub fn is_empty(&self) -> bool {
        self.areas.is_empty() && self.kinds.is_empty() && self.words.is_empty() && self.projects.is_empty() && !self.asks_for_a_day()
    }

    pub fn asks_for_a_day(&self) -> bool {
        self.picked || !self.due.is_empty()
    }

    pub fn matches(&self, item: &Item, today: NaiveDate) -> bool {
        self.matches_area(item) && self.matches_kind(item) && self.matches_words(item) && self.matches_project(item) && self.matches_day(item, today)
    }

    // a day in the line asks for what is due by it, and !today for what is picked for today
    fn matches_day(&self, item: &Item, today: NaiveDate) -> bool {
        let is_due_by = |marker: &String| due_day(marker, today).zip(item.due).is_some_and(|(by, due)| due <= by);
        self.due.iter().all(is_due_by) && (!self.picked || item.is_picked_for(today))
    }

    pub fn within(mut self, items: &[Item]) -> Query {
        self.project_ids = crate::project::matching(items, &self.projects);
        self
    }

    fn matches_project(&self, item: &Item) -> bool {
        let linked = item.project.as_ref().is_some_and(|id| self.project_ids.contains(id));
        self.projects.is_empty() || linked || self.project_ids.contains(&item.id)
    }

    pub fn wants_area(&self, area: &str) -> bool {
        self.areas.is_empty() || self.areas.iter().any(|prefix| area.starts_with(prefix.as_str()))
    }

    fn matches_area(&self, item: &Item) -> bool {
        item.areas.iter().any(|area| self.wants_area(area))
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
    };
    rows.retain(|row| query.matches(row.item, today));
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
    fn query_separates_areas_kinds_and_words() {
        let query = Query::parse("#Home !idea Fix TAP #work");
        let expected = Query {
            areas: ["home", "work"].map(String::from).into(),
            kinds: vec![Kind::Idea],
            words: vec!["fix".into(), "tap".into()],
            ..Query::default()
        };
        assert_eq!(query, expected, "Query::parse should split markers from lowercase words");
    }

    #[test]
    fn a_bare_symbol_asks_for_everything_of_its_kind() {
        let tagged = task("x", &["home"], TODAY);
        assert!(Query::parse("#").matches(&tagged, day(TODAY)), "a bare # should match every tagged item");
        assert!(!Query::parse("#").is_empty(), "a bare # is a filter, not an empty search");
        assert!(Query::parse("! +").is_empty(), "a bare ! or + should filter nothing by itself");
        let mut shed = task("shed", &["home"], TODAY);
        shed.kind = Kind::Project;
        let mut inside = task("in", &["home"], TODAY);
        inside.project = Some("shed".into());
        let items = vec![shed, inside, tagged];
        let query = Query::parse("^").within(&items);
        let matched: Vec<&str> = items.iter().filter(|item| query.matches(item, day(TODAY))).map(|item| item.id.as_str()).collect();
        assert_eq!(matched, ["shed", "in"], "a bare ^ should match every project and everything in one");
    }

    #[test]
    fn query_matches_any_area_prefix_and_all_words() {
        let item = task("x", &["home"], TODAY);
        for (text, expected) in [
            ("", true),
            ("#home #work", true),
            ("#work", false),
            ("#h", true),
            ("#ho #w", true),
            ("#HOM", true),
            ("#homes", false),
            ("#ome", false),
            ("TASK x", true),
            ("task missing", false),
            ("!task", true),
            ("!idea", false),
            ("!t", true),
            ("!i", false),
            ("!p", false),
            ("!t #home", true),
        ] {
            assert_eq!(Query::parse(text).matches(&item, day(TODAY)), expected, "query {text:?} should match: {expected}");
        }
    }

    #[test]
    fn a_day_filters_to_what_is_due_by_it_and_today_to_the_picks() {
        let due_on = |due: &str| {
            let mut item = task("x", &["home"], "2026-11-01");
            item.due = Some(day(due));
            item
        };
        let mut picked = task("picked", &["home"], "2026-11-01");
        picked.today = Some(day(TODAY));
        let mut carried = task("carried", &["home"], "2026-11-01");
        carried.today = Some(day("2026-11-28"));
        for (text, item, expected, why) in [
            ("!wed", due_on("2026-12-02"), true, "an item due on the day should match"),
            ("!wed", due_on("2026-12-01"), true, "an item due before the day should match"),
            ("!wed", due_on("2026-11-20"), true, "an overdue item should match"),
            ("!wed", due_on("2026-12-03"), false, "an item due after the day should not match"),
            ("!wed", task("x", &["home"], "2026-11-01"), false, "an item with no due date should not match a day"),
            ("due:+3", due_on("2026-12-02"), true, "the long form should filter the same way"),
            ("!tomorrow !wed", due_on("2026-12-02"), false, "two days should both hold"),
            ("!2026-12-31 #home x", due_on("2026-12-02"), true, "a day should combine with areas and words"),
            ("!2026-12-31 #work", due_on("2026-12-02"), false, "a day should not widen the other filters"),
            ("!today", picked.clone(), true, "!today should match an item picked for today"),
            ("!today", carried, false, "!today should not match an item picked on an earlier day"),
            ("!today", due_on(TODAY), false, "!today is about the pick, not the due date"),
            ("!today !week", picked, false, "a picked item with no due date should not match a day as well"),
        ] {
            assert_eq!(Query::parse(text).matches(&item, day(TODAY)), expected, "{text:?}: {why}");
        }
        assert!(!Query::parse("!fri").is_empty() && !Query::parse("!today").is_empty(), "a day or !today alone is a filter");
        assert_eq!(Query::parse("report !fri !today").words, ["report"], "the markers should not be searched for as words");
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
    fn open_items_sort_by_due_then_age_and_follow_the_query() {
        let items = sample();
        let admin = rows(&items, &Scope::All, &Query::parse("#admin"), day(TODAY));
        assert_eq!(ids(&admin), ["overdue", "soon", "far"], "an area should list its open items by due date");
        let filtered = rows(&items, &Scope::All, &Query::parse("#study old"), day(TODAY));
        assert_eq!(ids(&filtered), ["study-old"], "the query should narrow the scope");
    }
}
