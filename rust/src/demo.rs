mod seed;

use crate::edn::{self, keyword, string, Edn};
use crate::journal::{format_moment, parse_moment};
use crate::store::Store;
use chrono::NaiveDateTime;
use std::fs;
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "demo";
const MARK: &str = "demo.edn";
const NOT_ON: &str = "This is not the demo: demo on switches to it";
const LEFT: &str = "Back to your own data";

pub fn is_on(dir: &Path) -> bool {
    dir.join(MARK).exists()
}

// the demo lives inside the data folder, and is the data for as long as it is there
pub fn chosen(own: PathBuf) -> PathBuf {
    let demo = own.join(FOLDER);
    if is_on(&demo) {
        demo
    } else {
        own
    }
}

pub fn own(dir: &Path) -> &Path {
    dir.parent().filter(|_| is_on(dir)).unwrap_or(dir)
}

fn mark(now: NaiveDateTime) -> String {
    Edn::Map(vec![(keyword("made"), string(&format_moment(now)))]).to_string()
}

pub fn made(dir: &Path) -> Option<NaiveDateTime> {
    let Edn::Map(entries) = edn::parse(&fs::read_to_string(dir.join(MARK)).ok()?).ok()? else {
        return None;
    };
    entries.iter().find_map(|(key, value)| match (key, value) {
        (Edn::Keyword(name), Edn::Str(moment)) if name == "made" => parse_moment(moment),
        _ => None,
    })
}

fn weeks_of_time(store: &Store) -> i64 {
    store.journal.transitions.first().map_or(0, |first| ((store.now - first.at).num_days() + 6) / 7)
}

pub fn state(store: &Store) -> String {
    if is_on(&store.dir) {
        format!("Demo data  ·  {} items and {} weeks of time, all made up  ·  demo leaves it", store.items.len(), weeks_of_time(store))
    } else {
        "Your own data  ·  demo switches to made-up data that shows every feature".to_string()
    }
}

fn written(folder: &Path, now: NaiveDateTime) -> Result<(), String> {
    fs::create_dir_all(folder).and_then(|_| fs::write(folder.join(MARK), mark(now))).map_err(|error| format!("{}: {error}", folder.display()))
}

fn seeded(store: &mut Store, folder: PathBuf) -> Result<(), String> {
    store.reopen(folder)?;
    seed::fill(store)
}

fn make(store: &mut Store, folder: PathBuf, back: PathBuf) -> Result<String, String> {
    written(&folder, store.now)?;
    if let Err(problem) = seeded(store, folder.clone()) {
        fs::remove_dir_all(&folder).ok();
        store.reopen(back)?;
        return Err(problem);
    }
    Ok(state(store))
}

pub fn enter(store: &mut Store) -> Result<String, String> {
    let (folder, back) = (store.dir.join(FOLDER), store.dir.clone());
    if is_on(&store.dir) {
        return Err("This is the demo already: demo off leaves it, demo anew makes it afresh".into());
    }
    if folder.exists() {
        return Err(format!("{} is in the way: move it, then switch again", folder.display()));
    }
    make(store, folder, back)
}

fn removed(store: &Store) -> Result<PathBuf, String> {
    if !is_on(&store.dir) {
        return Err(NOT_ON.into());
    }
    let back = own(&store.dir).to_path_buf();
    fs::remove_dir_all(&store.dir).map_err(|error| format!("{}: {error}", store.dir.display()))?;
    Ok(back)
}

pub fn leave(store: &mut Store) -> Result<String, String> {
    let back = removed(store)?;
    store.reopen(back).map(|_| LEFT.to_string())
}

pub fn renew(store: &mut Store) -> Result<String, String> {
    let (folder, back) = (store.dir.clone(), removed(store)?);
    make(store, folder, back)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::task;
    use crate::journal::Target;
    use chrono::Duration;

    const NOW: &str = "2026-11-26T15:00";

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ariadne-demo-unit-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        dir
    }

    fn own_store(name: &str) -> Store {
        let mut store = Store::open(scratch(name), parse_moment(NOW).unwrap(), Duration::zero()).unwrap();
        store.items.push(task("mine", &["home"], "2026-11-05"));
        store.save().unwrap();
        store
    }

    fn ids(store: &Store) -> Vec<&str> {
        store.items.iter().map(|item| item.id.as_str()).collect()
    }

    #[test]
    fn the_demo_is_the_data_only_while_its_mark_is_there() {
        let mut store = own_store("chosen");
        let own_dir = store.dir.clone();
        assert_eq!(chosen(own_dir.clone()), own_dir, "without a demo the data folder should be your own");
        fs::create_dir_all(own_dir.join(FOLDER)).unwrap();
        assert_eq!(chosen(own_dir.clone()), own_dir, "a folder named demo without the mark should not be taken for the demo");
        fs::remove_dir_all(own_dir.join(FOLDER)).unwrap();
        enter(&mut store).unwrap();
        assert_eq!((chosen(own_dir.clone()), own(&store.dir)), (own_dir.join(FOLDER), own_dir.as_path()), "once made, the demo should be the data, and know whose folder it is in");
    }

    #[test]
    fn entering_and_leaving_reloads_the_store_in_hand() {
        let mut store = own_store("reload");
        store.scope = "#w".into();
        let own_dir = store.dir.clone();
        let entered = enter(&mut store).unwrap();
        assert!(entered.starts_with("Demo data  ·  ") && !ids(&store).contains(&"mine"), "entering should hand over the demo's items, said {entered:?}");
        assert!(store.journal.running(store.now).is_some() && !store.budgets.is_empty() && !store.reminders.pending.is_empty(), "the clock, the budgets and the reminders should be the demo's too");
        assert_eq!((store.scope.as_str(), made(&store.dir)), ("#w", parse_moment(NOW)), "the settings should stay, and the mark should say when the demo was made");
        assert_eq!(leave(&mut store).unwrap(), LEFT, "leaving should say where you are");
        assert_eq!((ids(&store), store.dir.clone(), store.journal.transitions.len()), (vec!["mine"], own_dir.clone(), 0), "leaving should hand your own data back");
        assert!(!own_dir.join(FOLDER).exists(), "leaving should remove the demo's folder");
    }

    #[test]
    fn refuses_what_would_lose_or_confuse_data() {
        let mut store = own_store("refuse");
        for (name, turn) in [("leave", leave as fn(&mut Store) -> Result<String, String>), ("renew", renew)] {
            assert_eq!(turn(&mut store), Err(NOT_ON.to_string()), "{name} on your own data should be refused");
            assert_eq!(ids(&store), ["mine"], "{name} refused should leave your data in hand");
        }
        fs::create_dir_all(store.dir.join(FOLDER)).unwrap();
        fs::write(store.dir.join(FOLDER).join("notes.txt"), "mine").unwrap();
        assert!(enter(&mut store).is_err_and(|problem| problem.contains("in the way")), "a folder of yours named demo should stop the switch");
        assert!(store.dir.join(FOLDER).join("notes.txt").exists(), "and it should be left as it was");
        fs::remove_dir_all(store.dir.join(FOLDER)).unwrap();
        enter(&mut store).unwrap();
        assert!(enter(&mut store).is_err_and(|problem| problem.contains("already")), "entering the demo from inside it should be refused");
    }

    #[test]
    fn making_it_anew_throws_the_changes_away() {
        let mut store = own_store("anew");
        enter(&mut store).unwrap();
        let demo_dir = store.dir.clone();
        store.items.clear();
        store.save().unwrap();
        store.journal.record(store.now, Target::Stop, store.now);
        store.journal.save().unwrap();
        store.now += Duration::days(3);
        renew(&mut store).unwrap();
        assert_eq!((store.dir.clone(), made(&store.dir)), (demo_dir, Some(store.now)), "the demo made anew should be in the same folder, marked with the new moment");
        assert!(!store.items.is_empty() && store.journal.running(store.now).is_some(), "it should hold the made-up items and a running clock again");
    }
}
