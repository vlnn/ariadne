use crate::item::{format_day, Item, Kind, Status};
use crate::view::{Query, Row, Scope};
use chrono::NaiveDate;
use std::collections::BTreeSet;

pub struct Overview<'a> {
    pub title: String,
    pub sections: Vec<(String, Vec<&'a Item>)>,
}

pub fn title(scope: &Scope, query_text: &str, today: NaiveDate) -> String {
    let parts = [scope.title(), query_text.trim().to_string(), format_day(today)];
    parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn section_areas(rows: &[Row], scope: &Scope, query: &Query) -> BTreeSet<String> {
    match scope {
        _ if !query.areas.is_empty() => query.areas.clone(),
        Scope::Area(area) => BTreeSet::from([area.clone()]),
        _ => rows.iter().flat_map(|row| row.item.areas.iter().cloned()).collect(),
    }
}

fn section<'a>(area: String, rows: &[Row<'a>]) -> Option<(String, Vec<&'a Item>)> {
    let items: Vec<&Item> = rows.iter().map(|row| row.item).filter(|item| item.areas.contains(&area)).collect();
    (!items.is_empty()).then_some((area, items))
}

pub fn overview<'a>(rows: &[Row<'a>], scope: &Scope, query: &Query, title: String) -> Overview<'a> {
    let areas = section_areas(rows, scope, query);
    Overview { title, sections: areas.into_iter().filter_map(|area| section(area, rows)).collect() }
}

pub fn due_note(item: &Item) -> Option<String> {
    item.due.map(|due| format!("due {}", format_day(due)))
}

fn with_note(text: &str, item: &Item) -> String {
    due_note(item).map_or(text.to_string(), |note| format!("{text} ({note})"))
}

fn markdown_line(item: &Item) -> String {
    let text = with_note(&item.text, item);
    match (item.kind, item.status) {
        (Kind::Idea, _) => format!("- {text} _(idea)_"),
        (Kind::Project, Status::Open) => format!("- [ ] **{text}**"),
        (Kind::Project, _) => format!("- [x] **{text}**"),
        (Kind::Task, Status::Open) => format!("- [ ] {text}"),
        (Kind::Task, _) => format!("- [x] {text}"),
    }
}

pub fn markdown(overview: &Overview) -> String {
    let mut text = format!("# {}\n", overview.title);
    for (area, items) in &overview.sections {
        text.push_str(&format!("\n## {area}\n\n"));
        for item in items {
            text.push_str(&markdown_line(item));
            text.push('\n');
        }
    }
    text
}

fn org_keyword(item: &Item) -> &'static str {
    match (item.kind, item.status) {
        (Kind::Idea, _) => "",
        (_, Status::Open) => "TODO ",
        (_, Status::Done) => "DONE ",
        (_, Status::Dropped) => "DROPPED ",
    }
}

fn org_tag(item: &Item) -> &'static str {
    match item.kind {
        Kind::Task => "",
        Kind::Idea => " :idea:",
        Kind::Project => " :project:",
    }
}

fn org_entry(item: &Item) -> String {
    let heading = format!("** {}{}{}\n", org_keyword(item), item.text, org_tag(item));
    let deadline = item.due.map(|due| format!("   DEADLINE: <{}>\n", format_day(due)));
    heading + &deadline.unwrap_or_default()
}

pub fn org(overview: &Overview) -> String {
    let mut text = format!("#+TITLE: {}\n", overview.title);
    for (area, items) in &overview.sections {
        text.push_str(&format!("\n* {area}\n"));
        items.iter().for_each(|item| text.push_str(&org_entry(item)));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};

    fn sample() -> Vec<Item> {
        let mut bill = task("bill", &["admin", "home"], "2026-11-01");
        bill.text = "Pay bill".into();
        bill.due = Some(day("2026-12-01"));
        let mut shed = task("shed", &["home"], "2026-11-02");
        shed.text = "Rebuild shed".into();
        shed.kind = Kind::Project;
        let mut moss = task("moss", &["home"], "2026-11-03");
        moss.text = "Moss wall".into();
        moss.kind = Kind::Idea;
        let mut done = task("done", &["admin"], "2026-11-04");
        done.text = "File taxes".into();
        done.toggle_done(day("2026-11-29"));
        vec![bill, shed, moss, done]
    }

    fn overview_of<'a>(items: &'a [Item], scope: &Scope, query: &str) -> Overview<'a> {
        let rows: Vec<Row> = items.iter().map(|item| Row { item, reason: None }).collect();
        overview(&rows, scope, &Query::parse(query), title(scope, query, day("2026-11-29")))
    }

    #[test]
    fn groups_items_under_each_of_their_areas() {
        let items = sample();
        let overview = overview_of(&items, &Scope::All, "");
        let layout: Vec<(String, usize)> = overview.sections.iter().map(|(area, items)| (area.clone(), items.len())).collect();
        assert_eq!(layout, [("admin".to_string(), 2), ("home".to_string(), 3)], "overview should repeat multi-area items per area");
    }

    #[test]
    fn restricts_sections_to_the_selected_areas() {
        let items = sample();
        for (scope, query, expected) in [(Scope::Area("home".into()), "", "home"), (Scope::All, "#admin", "admin")] {
            let overview = overview_of(&items, &scope, query);
            let areas: Vec<&str> = overview.sections.iter().map(|(area, _)| area.as_str()).collect();
            assert_eq!(areas, [expected], "overview should only show {expected} for {scope:?} {query:?}");
        }
    }

    #[test]
    fn titles_join_scope_query_and_day() {
        let scope = Scope::Area("home".into());
        assert_eq!(title(&scope, " shed ", day("2026-11-29")), "#home · shed · 2026-11-29", "title should name scope, query and day");
        assert_eq!(title(&Scope::Today, "", day("2026-11-29")), "Today · 2026-11-29", "title should skip an empty query");
    }

    #[test]
    fn renders_markdown_checkboxes() {
        let items = sample();
        let expected = "# All open · 2026-11-29\n\n## admin\n\n- [ ] Pay bill (due 2026-12-01)\n- [x] File taxes\n\n## home\n\n- [ ] Pay bill (due 2026-12-01)\n- [ ] **Rebuild shed**\n- Moss wall _(idea)_\n";
        assert_eq!(markdown(&overview_of(&items, &Scope::All, "")), expected, "markdown should render areas as sections of checkboxes");
    }

    #[test]
    fn renders_org_headings_with_deadlines() {
        let items = sample();
        let expected = "#+TITLE: All open · 2026-11-29\n\n* admin\n** TODO Pay bill\n   DEADLINE: <2026-12-01>\n** DONE File taxes\n\n* home\n** TODO Pay bill\n   DEADLINE: <2026-12-01>\n** TODO Rebuild shed :project:\n** Moss wall :idea:\n";
        assert_eq!(org(&overview_of(&items, &Scope::All, "")), expected, "org should render TODO headings with deadlines and kind tags");
    }
}
