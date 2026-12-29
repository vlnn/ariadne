use ariadne::clock;
use ariadne::edn::Edn;
use ariadne::item;
use ariadne::journal::Target;
use ariadne::store::Store;
use ariadne::view::Query;
use chrono::{NaiveDate, NaiveDateTime};
use std::collections::{BTreeMap, HashMap};

pub const INBOX: &str = "inbox";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Task,
    Idea,
    Project,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    Open,
    Done,
    Dropped,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: String,
    pub text: String,
    pub kind: Kind,
    pub status: Status,
    pub areas: Vec<String>,
    pub created: Option<NaiveDate>,
    pub due: Option<NaiveDate>,
    pub done: Option<NaiveDate>,
    pub picked: Option<NaiveDate>,
    pub project: Option<String>,
    pub note: Option<String>,
    pub minutes: u32,
    pub first_worked: Option<NaiveDate>,
    pub days: BTreeMap<NaiveDate, u32>,
}

impl Item {
    pub fn lanes(&self) -> Vec<String> {
        if self.areas.is_empty() {
            vec![INBOX.to_string()]
        } else {
            self.areas.clone()
        }
    }
}

pub type Worked = BTreeMap<String, BTreeMap<NaiveDate, u32>>;

#[derive(Debug, Clone, PartialEq)]
pub enum What {
    Item(usize),
    Line(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub what: What,
    pub areas: Vec<String>,
}

impl Block {
    pub fn minutes(&self) -> u32 {
        (self.end - self.start).num_minutes().max(0) as u32
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reminder {
    pub at: NaiveDateTime,
    pub text: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Data {
    pub items: Vec<Item>,
    pub blocks: Vec<Block>,
    pub item_blocks: Vec<Vec<usize>>,
    pub worked: Worked,
    pub running: Option<String>,
    pub reminders: Vec<Reminder>,
}

fn kind(kind: item::Kind) -> Kind {
    match kind {
        item::Kind::Idea => Kind::Idea,
        item::Kind::Project => Kind::Project,
        item::Kind::Task => Kind::Task,
    }
}

fn status(status: item::Status) -> Status {
    match status {
        item::Status::Done => Status::Done,
        item::Status::Dropped => Status::Dropped,
        item::Status::Open => Status::Open,
    }
}

fn note(read: &item::Item) -> Option<String> {
    read.extra.iter().find_map(|(key, value)| match (key, value) {
        (Edn::Keyword(name), Edn::Str(text)) if name == "note" => Some(text.clone()),
        _ => None,
    })
}

fn drawn(read: &item::Item) -> Item {
    Item {
        id: read.id.clone(),
        text: read.text.clone(),
        kind: kind(read.kind),
        status: status(read.status),
        areas: read.areas.iter().cloned().collect(),
        created: Some(read.begins()),
        due: read.due,
        done: read.done,
        picked: read.today,
        project: read.project.clone(),
        note: note(read),
        minutes: 0,
        first_worked: None,
        days: BTreeMap::new(),
    }
}

fn lanes_of(areas: Vec<String>) -> Vec<String> {
    if areas.is_empty() {
        vec![INBOX.to_string()]
    } else {
        areas
    }
}

struct Stretch {
    start: NaiveDateTime,
    end: NaiveDateTime,
    what: What,
    areas: Vec<String>,
}

fn stretch(block: &ariadne::journal::Block, store: &Store, index: &HashMap<&str, usize>) -> Option<Stretch> {
    let what = match &block.target {
        Target::Stop => return None,
        Target::Line(line) => What::Line(Some(clock::line_text(line)).filter(|text| !text.is_empty()).unwrap_or_else(|| line.clone())),
        Target::Item(id) => index.get(id.as_str()).map_or_else(|| What::Line(format!("item {id}")), |at| What::Item(*at)),
    };
    let areas = lanes_of(clock::areas_of(&block.target, &store.items).into_iter().collect());
    Some(Stretch { start: block.start, end: block.end.unwrap_or(store.now).max(block.start), what, areas }).filter(|stretch| stretch.end > stretch.start)
}

fn counted(data: &mut Data, stretch: Stretch) {
    let block = Block { start: stretch.start, end: stretch.end, what: stretch.what, areas: stretch.areas };
    let day = block.start.date();
    if let What::Item(at) = block.what {
        let item = &mut data.items[at];
        item.minutes += block.minutes();
        item.first_worked = Some(item.first_worked.map_or(day, |first| first.min(day)));
        *item.days.entry(day).or_default() += block.minutes();
        data.item_blocks[at].push(data.blocks.len());
    }
    for area in &block.areas {
        *data.worked.entry(area.clone()).or_default().entry(day).or_default() += block.minutes();
    }
    data.blocks.push(block);
}

fn running(store: &Store) -> Option<String> {
    match store.journal.running(store.now)?.target {
        Target::Item(id) => Some(id),
        _ => None,
    }
}

fn asked_for(read: &item::Item, query: &Query, today: NaiveDate) -> bool {
    let placed = || item::Item { areas: [INBOX.to_string()].into(), ..read.clone() };
    query.is_empty() || query.matches(read, today) || (read.areas.is_empty() && query.matches(&placed(), today))
}

// a line the clock ran on has only areas to be asked by
fn line_asked_for(stretch: &Stretch, query: &Query) -> bool {
    let by_area_alone = query.words.is_empty() && query.kinds.is_empty() && query.projects.is_empty() && !query.asks_for_a_day();
    !matches!(stretch.what, What::Line(_)) || (by_area_alone && stretch.areas.iter().any(|area| query.wants_area(area)))
}

// what the window draws, read through the same store the panel uses
pub fn of(store: &Store, query: &Query) -> Data {
    let asked: Vec<&item::Item> = store.items.iter().filter(|item| asked_for(item, query, store.today())).collect();
    let items: Vec<Item> = asked.iter().map(|item| drawn(item)).collect();
    let index: HashMap<&str, usize> = asked.iter().enumerate().map(|(at, item)| (item.id.as_str(), at)).collect();
    let known: std::collections::HashSet<&str> = store.items.iter().map(|item| item.id.as_str()).collect();
    let reminders = store.reminders.pending.iter().map(|reminder| Reminder { at: reminder.at, text: reminder.text.clone() }).collect();
    let mut data = Data { item_blocks: vec![Vec::new(); items.len()], items, running: running(store), reminders, ..Data::default() };
    let hidden = |block: &ariadne::journal::Block| matches!(&block.target, Target::Item(id) if known.contains(id.as_str()) && !index.contains_key(id.as_str()));
    for stretch in store.journal.blocks().iter().filter(|block| !hidden(block)).filter_map(|block| stretch(block, store, &index)).filter(|stretch| line_asked_for(stretch, query)) {
        counted(&mut data, stretch);
    }
    data
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::fs;

    pub fn day(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M").unwrap()
    }

    pub fn item(id: &str, areas: &[&str], created: &str) -> item::Item {
        let areas = areas.iter().map(|area| format!(":{area}")).collect::<Vec<_>>().join(" ");
        let form = ariadne::edn::parse(&format!(r#"{{:id "{id}" :kind :task :status :open :text "task {id}" :areas #{{{areas}}} :created "{created}"}}"#)).unwrap();
        item::Item::from_edn(&form).unwrap()
    }

    const ITEMS: &str = r#"[{:id "a" :kind :idea :status :open :text "Tap" :areas #{:home :work} :created "2026-12-01" :start "2026-12-05" :due "2026-12-20" :today "2026-12-17" :note "felt"}
 {:id "b" :kind :task :status :open :text "Mail" :areas #{} :created "2026-12-02"}
 {:id "c" :kind :task :status :done :text "Roof" :areas #{:home} :created "2026-12-03" :done "2026-12-18"}]"#;
    const JOURNAL: &str = r#"[{:at "2026-12-27T09:00" :item "a"} {:at "2026-12-27T10:00" :stop true} {:at "2026-12-28T09:00" :item "a"} {:at "2026-12-28T09:30" :line "standup #work #team"} {:at "2026-12-28T09:45" :item "gone"} {:at "2026-12-28T10:00" :item "b"}]"#;

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-window-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("items.edn"), ITEMS).unwrap();
        fs::write(dir.join("journal.edn"), JOURNAL).unwrap();
        Store::open(dir, at("2026-12-28T10:20"), chrono::Duration::zero()).unwrap()
    }

    fn read(name: &str, line: &str) -> Data {
        let store = store(name);
        of(&store, &Query::parse(line).within(&store.items))
    }

    #[test]
    fn an_item_is_drawn_from_its_start_day_with_what_the_file_says_of_it() {
        let data = read("item", "");
        let tap = &data.items[0];
        assert_eq!((tap.kind, tap.status, tap.lanes()), (Kind::Idea, Status::Open, vec!["home".to_string(), "work".to_string()]), "kind, status and areas should come from the file");
        assert_eq!((tap.created, tap.due, tap.picked, tap.note.as_deref()), (Some(day("2026-12-05")), Some(day("2026-12-20")), Some(day("2026-12-17")), Some("felt")), "the bar should begin on the start day, and the due day, the pick and the note should be kept");
        assert_eq!((data.items[1].created, data.items[1].lanes()), (Some(day("2026-12-02")), vec![INBOX.to_string()]), "without a start day an item should begin when it was written down, and without an area sit in the inbox");
    }

    #[test]
    fn time_lands_on_items_areas_and_days() {
        let data = read("time", "");
        let tap = &data.items[0];
        assert_eq!((tap.minutes, tap.first_worked), (90, Some(day("2026-12-27"))), "an item should total its blocks and remember its first day");
        assert_eq!(tap.days.iter().map(|(day, minutes)| (day.to_string(), *minutes)).collect::<Vec<_>>(), [("2026-12-27".to_string(), 60), ("2026-12-28".to_string(), 30)], "an item should know its minutes day by day");
        assert_eq!(data.item_blocks, [vec![0, 1], vec![4], vec![]], "an item should know which blocks are its own");
        assert_eq!((data.worked["home"][&day("2026-12-27")], data.worked["work"][&day("2026-12-28")], data.worked["team"][&day("2026-12-28")]), (60, 45, 15), "time should count in every area of the item or the line it ran on");
        assert_eq!(data.worked[INBOX][&day("2026-12-28")], 35, "time on an unknown item or an item without an area should land in the inbox");
        assert_eq!(data.running.as_deref(), Some("b"), "the item of the last block should be the running one");
        let lines: Vec<&What> = data.blocks.iter().map(|block| &block.what).filter(|what| matches!(what, What::Line(_))).collect();
        assert_eq!(lines, [&What::Line("standup".into()), &What::Line("item gone".into())], "a line should lose its tags, and an item that is gone should be named by its id");
    }

    #[test]
    fn the_filter_keeps_the_items_it_asks_for_and_their_time() {
        let cases = [
            ("", vec!["a", "b", "c"], 5),
            ("#home", vec!["a", "c"], 2),
            ("#work", vec!["a"], 3),
            ("mail", vec!["b"], 1),
            ("!idea", vec!["a"], 2),
            ("#inbox", vec!["b"], 2),
        ];
        for (line, ids, blocks) in cases {
            let data = read(&format!("filter{}", line.len()), line);
            assert_eq!(data.items.iter().map(|item| item.id.as_str()).collect::<Vec<_>>(), ids, "{line:?} should keep those items");
            assert_eq!(data.blocks.len(), blocks, "{line:?} should keep the time of those items, and the free lines only when it asks by area");
        }
    }
}
