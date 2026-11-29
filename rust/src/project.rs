use crate::item::{Item, Kind, Status};
use std::collections::BTreeSet;

pub const NONE: &str = "none";

fn squeezed(text: &str) -> String {
    text.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

pub fn slug(text: &str) -> String {
    let lowered = text.to_lowercase();
    let words = lowered.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join("-")
}

pub fn marker(project: &Item) -> String {
    format!("^{}", slug(&project.text))
}

fn projects(items: &[Item]) -> impl Iterator<Item = &Item> {
    items.iter().filter(|item| item.kind == Kind::Project && item.status != Status::Dropped)
}

fn rank(project: &Item, wanted: &str) -> Option<(bool, bool)> {
    let name = squeezed(&project.text);
    name.contains(wanted).then_some((name != wanted, !project.is_open()))
}

pub fn find<'a>(items: &'a [Item], word: &str) -> Option<&'a Item> {
    let wanted = squeezed(word);
    let candidates = projects(items).filter_map(|project| rank(project, &wanted).map(|rank| (rank, project)));
    candidates.filter(|_| !wanted.is_empty()).min_by_key(|(rank, project)| (*rank, project.created)).map(|(_, project)| project)
}

pub fn resolve(items: &[Item], word: Option<&str>) -> Result<Option<String>, String> {
    match word {
        None | Some(NONE) => Ok(None),
        Some(word) => find(items, word).map(|project| Some(project.id.clone())).ok_or_else(|| format!("No project matches ^{word}: make one first with !project")),
    }
}

pub fn matching(items: &[Item], words: &[String]) -> BTreeSet<String> {
    let wanted: Vec<String> = words.iter().map(|word| squeezed(word)).collect();
    let fits = |project: &&Item| wanted.iter().any(|word| squeezed(&project.text).contains(word.as_str()));
    projects(items).filter(fits).map(|project| project.id.clone()).collect()
}

pub fn of<'a>(items: &'a [Item], item: &Item) -> Option<&'a Item> {
    let id = item.project.as_ref()?;
    items.iter().find(|project| project.id == *id)
}

pub fn tasks<'a>(items: &'a [Item], project: &Item) -> Vec<&'a Item> {
    items.iter().filter(|item| item.project.as_deref() == Some(project.id.as_str()) && item.status != Status::Dropped).collect()
}

pub fn progress(items: &[Item], project: &Item) -> Option<String> {
    let tasks = tasks(items, project);
    let done = tasks.iter().filter(|task| task.status == Status::Done).count();
    (!tasks.is_empty()).then(|| format!("{done} of {} done", tasks.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};

    fn project(id: &str, text: &str, created: &str) -> Item {
        let mut item = task(id, &["home"], created);
        item.text = text.to_string();
        item.kind = Kind::Project;
        item
    }

    fn sample() -> Vec<Item> {
        let mut timber = task("timber", &["home"], "2026-11-03");
        timber.project = Some("shed".to_string());
        let mut roof = task("roof", &["home"], "2026-11-04");
        roof.project = Some("shed".to_string());
        roof.toggle_done(day("2026-11-20"));
        let mut gone = task("gone", &["home"], "2026-11-05");
        gone.project = Some("shed".to_string());
        gone.drop_it();
        vec![project("shed", "Rebuild garden shed", "2026-11-01"), project("bike", "Bike shed & rack", "2026-11-02"), task("shedding", &["home"], "2026-11-02"), timber, roof, gone]
    }

    #[test]
    fn slugs_a_project_into_a_marker_that_finds_it_again() {
        let items = sample();
        assert_eq!(marker(&items[1]), "^bike-shed-rack", "marker should slug the project's text");
        for project in &items[..2] {
            assert_eq!(find(&items, &marker(project)[1..]).map(|found| found.id.as_str()), Some(project.id.as_str()), "a project's own marker should find it");
        }
    }

    #[test]
    fn finds_a_project_by_part_of_its_name() {
        let items = sample();
        for (word, expected) in [("garden", Some("shed")), ("BIKE", Some("bike")), ("shed", Some("shed")), ("rack", Some("bike")), ("yacht", None), ("", None), ("shedding", None)] {
            assert_eq!(find(&items, word).map(|found| found.id.as_str()), expected, "find({word:?}) should be {expected:?}");
        }
    }

    #[test]
    fn resolves_markers_or_says_what_is_missing() {
        let items = sample();
        assert_eq!(resolve(&items, Some("garden")), Ok(Some("shed".to_string())), "a marker should resolve to the project's id");
        assert_eq!((resolve(&items, None), resolve(&items, Some(NONE))), (Ok(None), Ok(None)), "no marker, or ^none, should mean no project");
        assert_eq!(resolve(&items, Some("yacht")), Err("No project matches ^yacht: make one first with !project".to_string()), "an unknown marker should be refused");
    }

    #[test]
    fn a_search_word_matches_every_project_containing_it() {
        let items = sample();
        let ids = |words: &[&str]| matching(&items, &words.iter().map(|word| word.to_string()).collect::<Vec<_>>()).into_iter().collect::<Vec<_>>();
        assert_eq!(ids(&["shed"]), ["bike", "shed"], "matching should take every project with the word");
        assert_eq!(ids(&["garden", "rack"]), ["bike", "shed"], "several words should mean any of them");
        assert_eq!(ids(&["yacht"]), Vec::<String>::new(), "an unknown word should match nothing");
    }

    #[test]
    fn counts_progress_over_tasks_that_were_not_dropped() {
        let items = sample();
        assert_eq!(progress(&items, &items[0]).as_deref(), Some("1 of 2 done"), "progress should count done over live tasks");
        assert_eq!(progress(&items, &items[1]), None, "a project without tasks has no progress");
        assert_eq!(of(&items, &items[3]).map(|project| project.text.as_str()), Some("Rebuild garden shed"), "of should give a task's project");
    }
}
