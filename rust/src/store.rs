use crate::capture::Draft;
use crate::edn::{self, Edn};
use crate::days::{self, Window};
use crate::item::Item;
use crate::journal::Journal;
use chrono::{Duration, NaiveDate, NaiveDateTime};
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const FILE_NAME: &str = "items.edn";
const DEFAULT_DIR: &str = "~/areas";

pub struct Store {
    pub dir: PathBuf,
    pub items: Vec<Item>,
    pub journal: Journal,
    pub now: NaiveDateTime,
    pub starts: Duration,
}

pub fn data_dir() -> PathBuf {
    let configured = env::var("areas_dir").ok().filter(|dir| !dir.trim().is_empty());
    expand_home(configured.as_deref().unwrap_or(DEFAULT_DIR).trim())
}

pub fn expand_home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ => PathBuf::from(path),
    }
}

pub fn parse_items(source: &str) -> Result<Vec<Item>, String> {
    match edn::parse(source)? {
        Edn::Vector(forms) => forms.iter().map(Item::from_edn).collect(),
        other => Err(format!("{FILE_NAME} should hold one vector of items, found {other}")),
    }
}

pub fn write_items(items: &[Item]) -> String {
    let forms: Vec<Edn> = items.iter().map(Item::to_edn).collect();
    edn::write_lines(&forms)
}

fn to_base36(mut number: u128) -> String {
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut text = Vec::new();
    while number > 0 {
        text.push(digits[(number % 36) as usize]);
        number /= 36;
    }
    text.reverse();
    String::from_utf8(text).unwrap_or_default()
}

fn millis_now() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis())
}

impl Store {
    pub fn open(dir: PathBuf, now: NaiveDateTime, starts: Duration) -> Result<Store, String> {
        let path = dir.join(FILE_NAME);
        let items = match fs::read_to_string(&path) {
            Ok(source) => parse_items(&source).map_err(|error| format!("{}: {error}", path.display()))?,
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        let journal = Journal::open(&dir)?;
        Ok(Store { dir, items, journal, now, starts })
    }

    pub fn today(&self) -> NaiveDate {
        days::day_of(self.now, self.starts)
    }

    pub fn today_window(&self) -> Window {
        days::today(self.now, self.starts)
    }

    pub fn week_window(&self) -> Window {
        days::week(self.now, self.starts)
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(FILE_NAME)
    }

    pub fn save(&self) -> Result<(), String> {
        let scratch = self.dir.join(format!(".{FILE_NAME}.tmp"));
        fs::create_dir_all(&self.dir)
            .and_then(|_| fs::write(&scratch, write_items(&self.items)))
            .and_then(|_| fs::rename(&scratch, self.path()))
            .map_err(|error| format!("{}: {error}", self.path().display()))
    }

    pub fn add(&mut self, draft: Draft, today: NaiveDate) -> &Item {
        let id = self.fresh_id();
        self.items.push(draft.into_item(id, today));
        &self.items[self.items.len() - 1]
    }

    pub fn find_mut(&mut self, id: &str) -> Result<&mut Item, String> {
        self.items.iter_mut().find(|item| item.id == id).ok_or_else(|| format!("no item with id {id:?}"))
    }

    fn fresh_id(&self) -> String {
        let mut stamp = millis_now();
        while self.items.iter().any(|item| item.id == to_base36(stamp)) {
            stamp += 1;
        }
        to_base36(stamp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture;
    use crate::item::fixtures::day;

    fn open_at(dir: PathBuf) -> Result<Store, String> {
        Store::open(dir, day("2026-11-29").and_hms_opt(15, 0, 0).unwrap(), Duration::zero())
    }

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("areas-test-{name}-{}", millis_now()));
        fs::remove_dir_all(&dir).ok();
        dir
    }

    #[test]
    fn opens_a_missing_file_as_empty() {
        let store = open_at(scratch_dir("missing")).unwrap();
        assert!(store.items.is_empty(), "open should treat a missing file as an empty database");
    }

    #[test]
    fn saves_and_reloads_items_with_distinct_ids() {
        let mut store = open_at(scratch_dir("reload")).unwrap();
        for line in ["first #home", "second #work due:+1"] {
            store.add(capture::parse(line, day("2026-11-29")), day("2026-11-29"));
        }
        store.save().unwrap();
        let reloaded = open_at(store.dir.clone()).unwrap();
        assert_eq!(reloaded.items, store.items, "open should read back what save wrote");
        assert_ne!(store.items[0].id, store.items[1].id, "add should give every item its own id");
    }

    #[test]
    fn reports_the_file_when_it_is_broken() {
        let dir = scratch_dir("broken");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(FILE_NAME), "[{:id 1}]").unwrap();
        let error = open_at(dir).err().unwrap_or_default();
        assert!(error.contains(FILE_NAME), "open should name the broken file, got {error:?}");
    }

    #[test]
    fn the_day_follows_when_it_starts() {
        let mut store = open_at(scratch_dir("daystart")).unwrap();
        store.now = day("2026-11-29").and_hms_opt(1, 30, 0).unwrap();
        store.starts = Duration::hours(4);
        assert_eq!(store.today(), day("2026-11-28"), "today should be the evening before while the day has not started");
    }

    #[test]
    fn writes_one_item_per_line() {
        let source = "[{:id \"a\" :kind :task :status :open :text \"x\" :areas #{:home} :created \"2026-11-29\"}\n {:id \"b\" :kind :idea :status :open :text \"y\" :areas #{:work} :created \"2026-11-29\"}]\n";
        assert_eq!(write_items(&parse_items(source).unwrap()), source, "write_items should keep one item per line");
    }

    #[test]
    fn expands_the_home_prefix() {
        let home = env::var("HOME").unwrap();
        assert_eq!(expand_home("~/areas"), Path::new(&home).join("areas"), "expand_home should resolve ~/");
        assert_eq!(expand_home("/tmp/x"), PathBuf::from("/tmp/x"), "expand_home should leave absolute paths alone");
    }
}
