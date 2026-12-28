use crate::capture::{self, area_name, due_day, kind_name, project_name, start_day};
use crate::project;
use crate::item::{format_day, Item, Kind, INBOX};
use chrono::NaiveDate;
use std::collections::BTreeSet;

pub fn line_of(item: &Item, items: &[Item], today: NaiveDate) -> String {
    let areas = item.areas.iter().map(|area| format!("#{area}")).chain(project::of(items, item).map(project::marker));
    let kind = (item.kind != Kind::Task).then(|| format!("!{}", item.kind.name()));
    let start = item.start.map(|start| format!("{}{}", capture::START, format_day(start)));
    let due = item.due.map(|due| format!("due:{}", format_day(due)));
    let picked = item.is_picked_for(today).then(|| "!today".to_string());
    let markers = areas.chain([kind, start, due, picked].into_iter().flatten());
    std::iter::once(item.text.clone()).chain(markers).collect::<Vec<_>>().join(" ")
}

fn picked_day(item: &Item, wanted: bool, today: NaiveDate) -> Option<NaiveDate> {
    match (wanted, item.today) {
        (true, _) => Some(today),
        (false, Some(day)) if day == today => None,
        (false, kept) => kept,
    }
}

fn or_inbox(areas: BTreeSet<String>) -> BTreeSet<String> {
    if areas.is_empty() {
        BTreeSet::from([INBOX.to_string()])
    } else {
        areas
    }
}

pub fn rewrite(item: &mut Item, line: &str, link: Option<String>, today: NaiveDate) -> Result<(), String> {
    let draft = capture::parse(line, today);
    if draft.text.is_empty() {
        return Err("The text is empty: nothing saved".into());
    }
    item.today = picked_day(item, draft.today, today);
    item.text = draft.text;
    item.kind = draft.kind;
    item.areas = or_inbox(draft.areas);
    item.due = draft.due;
    item.start = draft.start;
    item.project = link.filter(|id| item.kind != Kind::Project && *id != item.id);
    Ok(())
}

#[derive(Debug, Default, PartialEq)]
pub struct Patch {
    pub add: BTreeSet<String>,
    pub remove: BTreeSet<String>,
    pub kind: Option<Kind>,
    pub due: Option<Option<NaiveDate>>,
    pub start: Option<Option<NaiveDate>>,
    pub today: bool,
    pub project: Option<Option<String>>,
    pub ignored: Vec<String>,
}

fn removed_area(word: &str) -> Option<String> {
    word.strip_prefix('-').and_then(area_name)
}

pub fn parse_patch(line: &str, today: NaiveDate) -> Patch {
    let mut patch = Patch::default();
    for word in line.split_whitespace() {
        if let Some(area) = removed_area(word) {
            patch.remove.insert(area);
        } else if let Some(area) = area_name(word) {
            patch.add.insert(area);
        } else if let Some(kind) = kind_name(word) {
            patch.kind = Some(kind);
        } else if word == "due:none" || word == "!none" {
            patch.due = Some(None);
        } else if word == "start:none" {
            patch.start = Some(None);
        } else if let Some(day) = start_day(word, today) {
            patch.start = Some(Some(day));
        } else if let Some(day) = due_day(word, today) {
            patch.due = Some(Some(day));
        } else if word == capture::PICK {
            patch.today = true;
        } else if let Some(name) = project_name(word) {
            patch.project = Some(Some(name).filter(|name| name != project::NONE));
        } else {
            patch.ignored.push(word.to_string());
        }
    }
    patch
}

fn tagged(sign: &str, areas: &BTreeSet<String>) -> Option<String> {
    let listed = areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ");
    (!areas.is_empty()).then(|| format!("{sign} {listed}"))
}

impl Patch {
    pub fn is_empty(&self) -> bool {
        self.add.is_empty() && self.remove.is_empty() && self.kind.is_none() && self.due.is_none() && self.start.is_none() && !self.today && self.project.is_none()
    }

    pub fn describe(&self) -> String {
        let kind = self.kind.map(|kind| format!("make {}", kind.name()));
        let due = self.due.map(|due| due.map_or("clear the due date".to_string(), |day| format!("due {}", format_day(day))));
        let start = self.start.map(|start| start.map_or("start when it was written down".to_string(), |day| format!("start {}", format_day(day))));
        let today = self.today.then(|| "put on today's list".to_string());
        let project = self.project.as_ref().map(|project| project.as_ref().map_or("take out of its project".to_string(), |name| format!("into project ^{name}")));
        let ignored = (!self.ignored.is_empty()).then(|| format!("ignored: {}", self.ignored.join(" ")));
        let parts = [tagged("add", &self.add), tagged("remove", &self.remove), kind, start, due, today, project, ignored];
        parts.into_iter().flatten().collect::<Vec<_>>().join("  ·  ")
    }

    pub fn link(&self, items: &[Item]) -> Result<Option<Option<String>>, String> {
        match &self.project {
            None => Ok(None),
            Some(name) => project::resolve(items, name.as_deref()).map(Some),
        }
    }

    pub fn apply(&self, item: &mut Item, link: &Option<Option<String>>, today: NaiveDate) {
        let kept = item.areas.union(&self.add).filter(|area| !self.remove.contains(*area)).cloned().collect();
        item.areas = or_inbox(kept);
        item.kind = self.kind.unwrap_or(item.kind);
        item.due = self.due.unwrap_or(item.due);
        item.start = self.start.unwrap_or(item.start);
        if self.today {
            item.today = Some(today);
        }
        if let Some(link) = link {
            item.project = link.clone().filter(|id| item.kind != Kind::Project && *id != item.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};

    const TODAY: &str = "2026-11-29";

    fn full() -> Item {
        let mut item = task("a", &["home", "admin"], "2026-11-01");
        item.text = "Pay bill".into();
        item.kind = Kind::Project;
        item.due = Some(day("2026-12-01"));
        item.today = Some(day(TODAY));
        item
    }

    #[test]
    fn writes_an_item_as_a_capture_line() {
        assert_eq!(line_of(&full(), &[], day(TODAY)), "Pay bill #admin #home !project due:2026-12-01 !today", "line_of should spell every editable field");
        assert_eq!(line_of(&task("b", &["work"], TODAY), &[], day(TODAY)), "task b #work", "line_of should leave defaults out");
    }

    #[test]
    fn the_start_day_is_written_edited_and_patched_like_the_due_day() {
        let mut item = Item { start: Some(day("2026-11-20")), ..full() };
        let line = line_of(&item, &[], day(TODAY));
        assert!(line.contains("start:2026-11-20 due:2026-12-01"), "line_of should spell the start day before the due day: {line}");
        rewrite(&mut item, "Pay bill #home start:2026-11-25", None, day(TODAY)).unwrap();
        assert_eq!((item.start, item.due), (Some(day("2026-11-25")), None), "rewrite should take the start day from the line and clear a due day it no longer names");
        let patch = parse_patch("start:2026-12-02", day(TODAY));
        assert_eq!(patch.describe(), "start 2026-12-02", "a patch should say which start day it sets");
        patch.apply(&mut item, &None, day(TODAY));
        assert_eq!(item.start, Some(day("2026-12-02")), "a patch should set the start day");
        let cleared = parse_patch("start:none", day(TODAY));
        cleared.apply(&mut item, &None, day(TODAY));
        assert_eq!((item.start, cleared.describe().as_str()), (None, "start when it was written down"), "start:none should clear the start day and say so");
    }

    #[test]
    fn rewriting_with_its_own_line_changes_nothing() {
        let mut item = full();
        let line = line_of(&item, &[], day(TODAY));
        rewrite(&mut item, &line, None, day(TODAY)).unwrap();
        assert_eq!(item, full(), "rewrite should round-trip line_of");
    }

    #[test]
    fn rewrite_replaces_text_areas_kind_due_and_today() {
        let mut item = full();
        rewrite(&mut item, "Pay the bill !idea #money", None, day(TODAY)).unwrap();
        let areas: Vec<&str> = item.areas.iter().map(String::as_str).collect();
        assert_eq!((item.text.as_str(), areas, item.kind, item.due, item.today), ("Pay the bill", vec!["money"], Kind::Idea, None, None), "rewrite should take every field from the line");
        assert_eq!((item.id.as_str(), item.created), ("a", day("2026-11-01")), "rewrite should keep id and creation day");
    }

    #[test]
    fn rewrite_keeps_an_earlier_pick_and_refuses_empty_text() {
        let mut item = full();
        item.today = Some(day("2026-11-27"));
        rewrite(&mut item, "Pay bill #home", None, day(TODAY)).unwrap();
        assert_eq!(item.today, Some(day("2026-11-27")), "rewrite should not forget an item carried over from an earlier day");
        assert!(rewrite(&mut item, "#home !idea", None, day(TODAY)).is_err(), "rewrite should refuse a line without text");
        assert_eq!(item.text, "Pay bill", "a refused rewrite should leave the item alone");
    }

    #[test]
    fn parses_a_patch() {
        let patch = parse_patch("#Deep -#inbox !idea due:+2 !today stray", day(TODAY));
        let expected = Patch {
            add: BTreeSet::from(["deep".to_string()]),
            remove: BTreeSet::from(["inbox".to_string()]),
            kind: Some(Kind::Idea),
            due: Some(Some(day("2026-12-01"))),
            start: None,
            today: true,
            project: None,
            ignored: vec!["stray".to_string()],
        };
        assert_eq!(patch, expected, "parse_patch should read adds, removes, kind, due, today and note the rest");
        assert_eq!(parse_patch("due:none", day(TODAY)).due, Some(None), "due:none should clear the due date");
        assert!(parse_patch("just words", day(TODAY)).is_empty(), "plain words should change nothing");
        for (line, kind) in [("!i", Kind::Idea), ("!t", Kind::Task), ("!p #deep", Kind::Project)] {
            assert_eq!(parse_patch(line, day(TODAY)).kind, Some(kind), "{line:?} should make the items {kind:?}");
        }
    }

    #[test]
    fn a_patch_takes_the_short_due_date() {
        for (line, due, today, why) in [
            ("!+2", Some(Some(day("2026-12-01"))), false, "!+2 should set the due date"),
            ("!none", Some(None), false, "!none should clear the due date"),
            ("!today", None, true, "!today should pick for today and leave the due date alone"),
            ("!today !tomorrow", Some(Some(day("2026-11-30"))), true, "the pick and the due date should not get in each other's way"),
        ] {
            let patch = parse_patch(line, day(TODAY));
            assert_eq!((patch.due, patch.today, patch.ignored.is_empty()), (due, today, true), "{why}");
        }
    }

    #[test]
    fn describes_a_patch() {
        let patch = parse_patch("#deep #work -#inbox !idea due:none !today stray", day(TODAY));
        let expected = "add #deep #work  ·  remove #inbox  ·  make idea  ·  clear the due date  ·  put on today's list  ·  ignored: stray";
        assert_eq!(patch.describe(), expected, "describe should say what the patch does");
    }

    #[test]
    fn applies_a_patch_and_leaves_the_rest() {
        let mut item = full();
        parse_patch("#deep -#home -#admin due:none", day(TODAY)).apply(&mut item, &None, day(TODAY));
        let areas: Vec<&str> = item.areas.iter().map(String::as_str).collect();
        assert_eq!((areas, item.due, item.kind, item.text.as_str()), (vec!["deep"], None, Kind::Project, "Pay bill"), "apply should change only what the patch names");
        parse_patch("-#deep", day(TODAY)).apply(&mut item, &None, day(TODAY));
        assert_eq!(item.areas, BTreeSet::from([INBOX.to_string()]), "an item left without areas should go to the inbox");
    }

    fn shed() -> Item {
        let mut shed = task("shed", &["home"], "2026-11-01");
        shed.text = "Rebuild shed".into();
        shed.kind = Kind::Project;
        shed
    }

    #[test]
    fn a_task_in_a_project_round_trips_through_its_line() {
        let items = vec![shed()];
        let mut timber = task("timber", &["home"], "2026-11-02");
        timber.project = Some("shed".into());
        let line = line_of(&timber, &items, day(TODAY));
        assert_eq!(line, "task timber #home ^rebuild-shed", "line_of should spell the project as a marker");
        let link = project::resolve(&items, capture::parse(&line, day(TODAY)).project.as_deref()).unwrap();
        rewrite(&mut timber, &line, link, day(TODAY)).unwrap();
        assert_eq!(timber.project.as_deref(), Some("shed"), "saving the unchanged line should keep the project");
        rewrite(&mut timber, "task timber #home", None, day(TODAY)).unwrap();
        assert_eq!(timber.project, None, "deleting the marker should take the task out of the project");
    }

    #[test]
    fn a_patch_moves_items_into_or_out_of_a_project() {
        let items = vec![shed()];
        let into = parse_patch("^shed", day(TODAY));
        assert_eq!((into.describe(), into.link(&items)), ("into project ^shed".to_string(), Ok(Some(Some("shed".to_string())))), "a ^marker in a patch should resolve to the project");
        let mut timber = task("timber", &["home"], "2026-11-02");
        into.apply(&mut timber, &into.link(&items).unwrap(), day(TODAY));
        assert_eq!(timber.project.as_deref(), Some("shed"), "applying it should link the task");
        let mut project_itself = shed();
        into.apply(&mut project_itself, &into.link(&items).unwrap(), day(TODAY));
        assert_eq!(project_itself.project, None, "a project should never be put inside a project");
        let out = parse_patch("^none", day(TODAY));
        out.apply(&mut timber, &out.link(&items).unwrap(), day(TODAY));
        assert_eq!((out.describe(), timber.project), ("take out of its project".to_string(), None), "^none should unlink");
        assert!(parse_patch("^yacht", day(TODAY)).link(&items).is_err(), "an unknown project should be refused");
    }
}
