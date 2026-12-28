use crate::item::{Item, Kind};
use crate::project;
use crate::render::Overview;
use crate::view::{rows, Query, Scope};
use chrono::NaiveDate;

pub const STAMP: &str = "ariadne-drop";
const ITEM_GONE: &str = "That item is not in the file any more";
const PROJECT_GONE: &str = "That project is not in the file any more";
const NO_NESTING: &str = "A project cannot go inside a project";

pub struct Card<'a> {
    pub item: &'a Item,
    pub tasks: Vec<&'a Item>,
}

pub struct Column<'a> {
    pub area: &'a str,
    pub count: usize,
    pub cards: Vec<Card<'a>>,
}

// the stable sort keeps the list's own order among items nobody has placed by hand
fn ranked<'a>(items: &[&'a Item]) -> Vec<&'a Item> {
    let mut ordered = items.to_vec();
    ordered.sort_by_key(|item| (item.rank.is_none(), item.rank));
    ordered
}

fn holder<'a>(shown: &[&'a Item], item: &Item) -> Option<&'a Item> {
    let id = item.project.as_ref().filter(|_| item.kind != Kind::Project)?;
    shown.iter().copied().find(|other| other.kind == Kind::Project && other.id == *id)
}

fn held_by<'a>(shown: &[&'a Item], project: &Item) -> Vec<&'a Item> {
    shown.iter().copied().filter(|item| holder(shown, item).is_some_and(|holder| holder.id == project.id)).collect()
}

fn column<'a>(area: &'a str, items: &[&'a Item]) -> Column<'a> {
    let shown = ranked(items);
    let loose = shown.iter().copied().filter(|item| holder(&shown, item).is_none());
    Column { area, count: shown.len(), cards: loose.map(|item| Card { item, tasks: held_by(&shown, item) }).collect() }
}

pub fn columns<'a>(overview: &'a Overview<'a>) -> Vec<Column<'a>> {
    overview.sections.iter().map(|(area, items)| column(area, items)).collect()
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Place {
    pub item: String,
    pub from: String,
    pub under: String,
    pub to: String,
    pub into: String,
    pub before: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Drop {
    Place(Place),
    Kind { item: String, kind: Kind },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Wish {
    Drop(Drop),
    Edit(String),
}

#[derive(Debug, PartialEq)]
pub struct Asked {
    pub stamp: String,
    pub scroll: u32,
    pub wish: Wish,
}

fn hex(byte: u8) -> Option<u8> {
    (byte as char).to_digit(16).map(|digit| digit as u8)
}

fn unescaped(text: &str) -> String {
    let bytes = text.as_bytes();
    let (mut plain, mut at) = (Vec::with_capacity(bytes.len()), 0);
    while at < bytes.len() {
        let pair = bytes.get(at + 1).copied().and_then(hex).zip(bytes.get(at + 2).copied().and_then(hex));
        match (bytes[at], pair) {
            (b'%', Some((high, low))) => {
                plain.push(high * 16 + low);
                at += 3;
            }
            (byte, _) => {
                plain.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&plain).into_owned()
}

pub fn fields(url: &str) -> Vec<(String, String)> {
    let query = url.split_once('?').map_or("", |(_, query)| query);
    query.split('&').filter_map(|pair| pair.split_once('=')).map(|(key, value)| (key.to_string(), unescaped(value))).collect()
}

fn drop_of(field: &dyn Fn(&str) -> String) -> Option<Drop> {
    let item = Some(field("item")).filter(|id| !id.is_empty())?;
    match field("kind").as_str() {
        "" => Some(Drop::Place(Place { item, from: field("from"), under: field("under"), to: field("to"), into: field("into"), before: field("before") })).filter(|_| !field("to").is_empty()),
        name => Kind::from_name(name).map(|kind| Drop::Kind { item, kind }),
    }
}

fn wish_of(field: &dyn Fn(&str) -> String) -> Option<Wish> {
    match field("edit").is_empty() {
        true => drop_of(field).map(Wish::Drop),
        false => Some(field("item")).filter(|id| !id.is_empty()).map(Wish::Edit),
    }
}

// the board's page reports a drop or a double click by sending its web view to a URL that carries it
pub fn asked(url: &str) -> Option<Asked> {
    let fields = fields(url);
    let field = |name: &str| fields.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).unwrap_or_default();
    let stamp = Some(field(STAMP)).filter(|stamp| !stamp.is_empty())?;
    Some(Asked { stamp, scroll: field("at").parse().unwrap_or(0), wish: wish_of(&field)? })
}

fn found<'a>(items: &'a [Item], id: &str, gone: &str) -> Result<&'a Item, String> {
    items.iter().find(|item| item.id == id).ok_or_else(|| gone.to_string())
}

fn placeable(items: &[Item], place: &Place) -> Result<(), String> {
    let moved = found(items, &place.item, ITEM_GONE)?;
    if place.into.is_empty() {
        return Ok(());
    }
    let project = found(items, &place.into, PROJECT_GONE)?;
    match (project.kind, moved.kind) {
        (Kind::Project, Kind::Project) => Err(NO_NESTING.into()),
        (Kind::Project, _) => Ok(()),
        _ => Err(PROJECT_GONE.into()),
    }
}

// a project takes along the tasks drawn inside it: those that share the column it leaves
fn travellers(items: &[Item], place: &Place) -> Vec<String> {
    let rides = |item: &&Item| item.id == place.item || (item.project.as_deref() == Some(place.item.as_str()) && item.areas.contains(&place.from));
    items.iter().filter(rides).map(|item| item.id.clone()).collect()
}

fn change_area(item: &mut Item, from: &str, to: &str) {
    item.areas.remove(from);
    item.areas.insert(to.to_string());
}

fn link(item: &mut Item, place: &Place) {
    if !place.into.is_empty() {
        item.project = Some(place.into.clone());
    } else if !place.under.is_empty() {
        item.project = None;
    }
}

fn group<'a>(column: &'a Column<'a>, into: &str) -> Vec<&'a Item> {
    match column.cards.iter().find(|card| card.item.id == into) {
        Some(project) => project.tasks.clone(),
        None => column.cards.iter().map(|card| card.item).collect(),
    }
}

// everyone the moved card now sits among, in the order the board draws them, with the card where it was dropped
fn order(items: &[Item], place: &Place, today: NaiveDate) -> Vec<String> {
    let listed = rows(items, &Scope::All, &Query::default(), today);
    let shown: Vec<&Item> = listed.iter().map(|row| row.item).filter(|item| item.areas.contains(&place.to)).collect();
    let column = column(&place.to, &shown);
    let mut ids: Vec<String> = group(&column, &place.into).iter().map(|item| item.id.clone()).filter(|id| *id != place.item).collect();
    let spot = ids.iter().position(|id| *id == place.before).unwrap_or(ids.len());
    ids.insert(spot, place.item.clone());
    ids
}

fn rerank(items: &mut [Item], order: &[String]) {
    for item in items.iter_mut() {
        if let Some(spot) = order.iter().position(|id| *id == item.id) {
            item.rank = Some(spot as i64 + 1);
        }
    }
}

fn told(items: &[Item], place: &Place) -> String {
    let text = items.iter().find(|item| item.id == place.item).map_or("", |item| item.text.as_str());
    let project = items.iter().find(|item| item.id == place.into).map(project::marker);
    let area = (place.from != place.to).then(|| format!("to #{}", place.to));
    let left = (place.into.is_empty() && !place.under.is_empty()).then(|| "out of its project".to_string());
    let parts: Vec<String> = [area, project.map(|marker| format!("into {marker}")), left].into_iter().flatten().collect();
    match parts.is_empty() {
        true => format!("Reordered in #{}: {text}", place.to),
        false => format!("Moved {}: {text}", parts.join(", ")),
    }
}

fn place(items: &mut [Item], place: &Place, today: NaiveDate) -> Result<String, String> {
    placeable(items, place)?;
    let riding = travellers(items, place);
    for item in items.iter_mut().filter(|item| riding.contains(&item.id)) {
        change_area(item, &place.from, &place.to);
    }
    if let Some(moved) = items.iter_mut().find(|item| item.id == place.item) {
        link(moved, place);
    }
    let order = order(items, place, today);
    rerank(items, &order);
    Ok(told(items, place))
}

fn named(kind: Kind) -> &'static str {
    match kind {
        Kind::Idea => "an idea",
        Kind::Task => "a task",
        Kind::Project => "a project",
    }
}

fn retype(items: &mut [Item], id: &str, kind: Kind) -> Result<String, String> {
    let item = items.iter_mut().find(|item| item.id == id).ok_or(ITEM_GONE)?;
    if item.kind == kind {
        return Ok(format!("Already {}: {}", named(kind), item.text));
    }
    item.kind = kind;
    if kind == Kind::Project {
        item.project = None;
    }
    Ok(format!("Now {}: {}", named(kind), item.text))
}

pub fn apply(items: &mut [Item], drop: &Drop, today: NaiveDate) -> Result<String, String> {
    match drop {
        Drop::Place(wanted) => place(items, wanted, today),
        Drop::Kind { item, kind } => retype(items, item, *kind),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::render;
    use crate::view::Row;

    const TODAY: &str = "2026-11-29";

    fn project(id: &str, area: &str) -> Item {
        Item { kind: Kind::Project, ..task(id, &[area], "2026-11-01") }
    }

    fn inside(id: &str, area: &str, project: &str) -> Item {
        Item { project: Some(project.into()), ..task(id, &[area], "2026-11-02") }
    }

    fn shed() -> Vec<Item> {
        vec![project("shed", "home"), inside("timber", "home", "shed"), inside("permit", "admin", "shed"), task("tap", &["home"], "2026-11-03"), task("lamp", &["home"], "2026-11-04"), task("mail", &["work"], "2026-11-05")]
    }

    fn drawn(items: &[Item]) -> Vec<String> {
        let listed = rows(items, &Scope::All, &Query::default(), day(TODAY));
        let overview = render::overview(&listed, &Query::default(), "Board".into());
        let card = |card: &Card| match card.tasks.is_empty() {
            true => card.item.id.clone(),
            false => format!("{}[{}]", card.item.id, card.tasks.iter().map(|task| task.id.as_str()).collect::<Vec<_>>().join(" ")),
        };
        columns(&overview).iter().map(|column| format!("{}: {}", column.area, column.cards.iter().map(card).collect::<Vec<_>>().join(" "))).collect()
    }

    fn placed(item: &str, from: &str, under: &str, to: &str, into: &str, before: &str) -> Drop {
        let owned = |text: &str| text.to_string();
        Drop::Place(Place { item: owned(item), from: owned(from), under: owned(under), to: owned(to), into: owned(into), before: owned(before) })
    }

    #[test]
    fn a_project_holds_its_tasks_of_the_same_column() {
        assert_eq!(drawn(&shed()), ["admin: permit", "home: shed[timber] tap lamp", "work: mail"], "a task should sit inside its project where both share a column, and alone elsewhere");
    }

    #[test]
    fn a_column_counts_the_nested_tasks_too() {
        let items = shed();
        let listed: Vec<Row> = items.iter().map(|item| Row { item, reason: None }).collect();
        let overview = render::overview(&listed, &Query::default(), "Board".into());
        let counts: Vec<usize> = columns(&overview).iter().map(|column| column.count).collect();
        assert_eq!(counts, [1, 4, 1], "a column should count every item in its area");
    }

    #[test]
    fn ranked_items_lead_in_their_order() {
        let mut items = shed();
        for (id, rank) in [("lamp", 1), ("tap", 2)] {
            items.iter_mut().find(|item| item.id == id).unwrap().rank = Some(rank);
        }
        assert_eq!(drawn(&items)[1], "home: lamp tap shed[timber]", "items placed by hand should come first, in their order");
    }

    #[test]
    fn reads_a_drop_from_the_url_the_page_goes_to() {
        let cases = [
            ("about:blank?ariadne-drop=17&at=240&item=tap&from=home&under=&to=work&into=&before=mail", Some(Asked { stamp: "17".into(), scroll: 240, wish: Wish::Drop(placed("tap", "home", "", "work", "", "mail")) })),
            ("about:blank?ariadne-drop=18&item=tap&from=home&under=shed&to=d%C3%A9p%C3%B4t%20a&into=p1&before=", Some(Asked { stamp: "18".into(), scroll: 0, wish: Wish::Drop(placed("tap", "home", "shed", "dépôt a", "p1", "")) })),
            ("about:blank?ariadne-drop=19&at=3&item=tap&kind=idea", Some(Asked { stamp: "19".into(), scroll: 3, wish: Wish::Drop(Drop::Kind { item: "tap".into(), kind: Kind::Idea }) })),
            ("about:blank?ariadne-drop=23&at=40&item=tap&edit=1", Some(Asked { stamp: "23".into(), scroll: 40, wish: Wish::Edit("tap".into()) })),
            ("about:blank?ariadne-drop=24&edit=1", None),
            ("about:blank?ariadne-drop=20&item=tap&kind=chore", None),
            ("about:blank?ariadne-drop=21&item=tap&from=home", None),
            ("about:blank?ariadne-drop=22&to=work", None),
            ("about:blank?item=tap&to=work", None),
            ("about:blank", None),
            ("", None),
        ];
        for (url, expected) in cases {
            assert_eq!(asked(url), expected, "asked({url:?}) should be {expected:?}");
        }
    }

    #[test]
    fn a_drop_moves_links_and_orders() {
        let cases = [
            ("to another area", placed("tap", "home", "", "work", "", ""), "Moved to #work: task tap", ["admin: permit", "home: shed[timber] lamp", "work: mail tap"]),
            ("before a card of another area", placed("tap", "home", "", "work", "", "mail"), "Moved to #work: task tap", ["admin: permit", "home: shed[timber] lamp", "work: tap mail"]),
            ("up in its own column", placed("lamp", "home", "", "home", "", "shed"), "Reordered in #home: task lamp", ["admin: permit", "home: lamp shed[timber] tap", "work: mail"]),
            ("into a project", placed("tap", "home", "", "home", "shed", "timber"), "Moved into ^task-shed: task tap", ["admin: permit", "home: shed[tap timber] lamp", "work: mail"]),
            ("into a project of another area", placed("mail", "work", "", "home", "shed", ""), "Moved to #home, into ^task-shed: task mail", ["admin: permit", "home: shed[timber mail] tap lamp", ""]),
            ("out of its project", placed("timber", "home", "shed", "home", "", "lamp"), "Moved out of its project: task timber", ["admin: permit", "home: shed tap timber lamp", "work: mail"]),
            ("out of its project, to another area", placed("timber", "home", "shed", "work", "", ""), "Moved to #work, out of its project: task timber", ["admin: permit", "home: shed tap lamp", "work: mail timber"]),
            ("a project with the tasks drawn in it", placed("shed", "home", "", "work", "", "mail"), "Moved to #work: task shed", ["admin: permit", "home: tap lamp", "work: shed[timber] mail"]),
        ];
        for (name, drop, said, expected) in cases {
            let mut items = shed();
            let message = apply(&mut items, &drop, day(TODAY));
            let mut board = drawn(&items);
            board.resize(3, String::new());
            assert_eq!((message, board), (Ok(said.to_string()), expected.map(String::from).to_vec()), "a drop {name} should say so and redraw the board");
        }
    }

    #[test]
    fn a_task_whose_project_is_elsewhere_keeps_it_when_it_moves() {
        let mut items = shed();
        apply(&mut items, &placed("permit", "admin", "", "work", "", ""), day(TODAY)).unwrap();
        let permit = items.iter().find(|item| item.id == "permit").unwrap();
        assert_eq!((permit.project.as_deref(), permit.areas.iter().map(String::as_str).collect::<Vec<_>>()), (Some("shed"), vec!["work"]), "only a card dragged out of a project should leave it");
    }

    #[test]
    fn a_drop_keeps_the_other_areas_of_an_item() {
        let mut items = vec![task("both", &["home", "urgent"], "2026-11-01"), task("mail", &["work"], "2026-11-02")];
        apply(&mut items, &placed("both", "home", "", "work", "", ""), day(TODAY)).unwrap();
        assert_eq!(items[0].areas.iter().map(String::as_str).collect::<Vec<_>>(), ["urgent", "work"], "a move should swap only the area the card was dragged from");
    }

    #[test]
    fn the_same_drop_twice_changes_nothing_more() {
        let mut items = shed();
        let drop = placed("timber", "home", "shed", "work", "", "mail");
        apply(&mut items, &drop, day(TODAY)).unwrap();
        let once = items.clone();
        apply(&mut items, &drop, day(TODAY)).unwrap();
        assert_eq!(items, once, "a drop that arrives twice should leave the items as the first one did");
    }

    #[test]
    fn a_drop_that_cannot_be_done_says_why_and_changes_nothing() {
        let cases = [
            ("an item that is gone", placed("ghost", "home", "", "work", "", ""), ITEM_GONE),
            ("a project that is gone", placed("tap", "home", "", "home", "ghost", ""), PROJECT_GONE),
            ("a task taken for a project", placed("tap", "home", "", "home", "lamp", ""), PROJECT_GONE),
            ("a project into a project", placed("shed", "home", "", "home", "shed2", ""), NO_NESTING),
            ("a kind for an item that is gone", Drop::Kind { item: "ghost".into(), kind: Kind::Idea }, ITEM_GONE),
        ];
        for (name, drop, problem) in cases {
            let mut items = shed();
            items.push(project("shed2", "home"));
            let before = items.clone();
            assert_eq!((apply(&mut items, &drop, day(TODAY)), items == before), (Err(problem.to_string()), true), "{name} should be refused and leave the items alone");
        }
    }

    #[test]
    fn a_drop_on_a_kind_changes_it() {
        let cases = [
            ("tap", Kind::Idea, "Now an idea: task tap", Kind::Idea, None),
            ("tap", Kind::Task, "Already a task: task tap", Kind::Task, None),
            ("timber", Kind::Idea, "Now an idea: task timber", Kind::Idea, Some("shed")),
            ("timber", Kind::Project, "Now a project: task timber", Kind::Project, None),
            ("shed", Kind::Task, "Now a task: task shed", Kind::Task, None),
        ];
        for (id, kind, said, expected, project) in cases {
            let mut items = shed();
            let message = apply(&mut items, &Drop::Kind { item: id.into(), kind }, day(TODAY));
            let item = items.iter().find(|item| item.id == id).unwrap();
            assert_eq!((message, item.kind, item.project.as_deref()), (Ok(said.to_string()), expected, project), "{id} dropped on {kind:?} should change its kind, and a new project should leave the one it was in");
        }
    }
}
