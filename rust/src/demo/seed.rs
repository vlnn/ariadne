use crate::amend::{self, Amend};
use crate::capture;
use crate::edn::{keyword, string};
use crate::journal::{tidied, Target, Transition};
use crate::store::Store;
use crate::{budget, project, remind, resume, undo};
use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime, Weekday};

enum Fate {
    Open,
    Picked(u64),
    Done(u64),
    Dropped,
}

use Fate::{Done, Dropped, Open, Picked};

// days since it was captured, the line as it would be captured that day, and what became of it, in days ago
const ITEMS: &[(u64, &str, Fate)] = &[
    (40, "Rebuild shed !project #home", Open),
    (36, "Parser rewrite !project #work", Open),
    (12, "Pour the footing ^shed", Picked(0)),
    (20, "Buy timber ^shed", Done(7)),
    (25, "Draw the plan ^shed", Done(14)),
    (30, "Clear the site ^shed", Done(21)),
    (38, "Measure the garden corner ^shed", Done(28)),
    (4, "Order roof felt ^shed due:+7", Open),
    (15, "Green roof on the shed !idea ^shed", Open),
    (10, "Fix the parser error messages ^parser", Picked(0)),
    (16, "Review pr 212 ^parser", Done(7)),
    (23, "Parser: operator precedence ^parser", Done(14)),
    (30, "Parser: recover after an error ^parser", Done(21)),
    (35, "Sketch the grammar ^parser", Done(28)),
    (8, "Lexer: numbers with underscores #lexer #work ^parser", Picked(0)),
    (15, "Lexer: string escapes #lexer #work ^parser", Done(7)),
    (22, "Lexer: keywords table #lexer #work ^parser", Done(14)),
    (29, "Lexer: comments #lexer #work ^parser", Done(21)),
    (35, "Lexer: first tokens #lexer #work ^parser", Done(28)),
    (3, "Benchmark the lexer #lexer #work ^parser", Open),
    (9, "Renew passport #admin due:+14", Open),
    (10, "Call the bank #admin due:+7", Open),
    (6, "File the expenses #work due:+7", Open),
    (14, "Fix the tap #home", Picked(1)),
    (5, "Water the fern #home", Picked(0)),
    (2, "Book the dentist #admin", Open),
    (21, "Paint the hallway !idea #home", Open),
    (33, "Write a talk about EDN !idea #work", Open),
    (45, "Learn to sharpen chisels !idea #someday", Open),
    (70, "Sort the photo archive #someday", Open),
    (1, "Look into that noise in the car", Open),
    (0, "Gift for Ada", Open),
    (11, "Send the invoice #work", Done(2)),
    (12, "Clean the gutters #home", Done(5)),
    (18, "Renew the domain #admin", Done(9)),
    (26, "Hang the mirror #home", Done(17)),
    (32, "Set up the new laptop #work", Done(24)),
    (40, "Insure the bike #admin", Done(31)),
    (28, "Migrate the wiki #work", Dropped),
    (19, "Repot the cactus #home", Dropped),
];

const HOME_ORDER: [&str; 3] = ["Rebuild shed", "Water the fern", "Fix the tap"];
const NOTED: (&str, &str) = ("Renew passport", "ask about the express fee");

enum On {
    Line(&'static str),
    Rota(&'static [&'static str]),
    Nothing,
}

use On::{Line, Nothing, Rota};

// a rota names the item the clock was on this week, a week ago, two weeks ago and so on
const LEXER: &[&str] = &["Lexer: numbers with underscores", "Lexer: string escapes", "Lexer: keywords table", "Lexer: comments", "Lexer: first tokens"];
const PARSER: &[&str] = &["Fix the parser error messages", "Review pr 212", "Parser: operator precedence", "Parser: recover after an error", "Sketch the grammar"];
const SHED: &[&str] = &["Pour the footing", "Buy timber", "Draw the plan", "Clear the site", "Measure the garden corner"];

type Plan = &'static [(&'static str, On)];

const LONG_DAY: Plan = &[
    ("09:00", Line("standup #work")),
    ("09:15", Rota(LEXER)),
    ("11:00", Line("coffee #break")),
    ("11:15", Line("mail #work")),
    ("12:00", Line("lunch #break")),
    ("12:45", Rota(PARSER)),
    ("15:00", Nothing),
    ("15:30", Line("deep work: design notes #work")),
    ("17:30", Nothing),
    ("20:00", Rota(SHED)),
    ("20:50", Nothing),
];
const SHORT_DAY: Plan = &[
    ("09:30", Line("standup #work")),
    ("09:45", Line("deep work: design notes #work")),
    ("11:45", Line("mail #work")),
    ("12:15", Line("lunch #break")),
    ("13:00", Rota(LEXER)),
    ("14:30", Line("call with Ada #work")),
    ("15:15", Rota(PARSER)),
    ("17:00", Nothing),
];
const WEEKEND: Plan = &[("10:00", Rota(SHED)), ("12:30", Line("lunch #break")), ("13:15", Nothing), ("14:00", Line("reading #leisure")), ("15:30", Rota(SHED)), ("16:45", Nothing)];
const ONCE: [(u64, &str, On); 2] = [(8, "16:00", Line("prod incident 4411 #work")), (8, "16:40", Nothing)];

const DAYS_OF_TIME: u64 = 34;
const BEFORE_MINUTES: i64 = 70;
const RUNNING_MINUTES: i64 = 25;
const BEFORE: &str = "mail #work";
const LUNCH: &str = "lunch #break";

const BUDGETS: [&str; 3] = ["budget week #lexer 10h", "budget day ^shed 45m", "budget month deep work 40h"];
const KEPT: [&str; 2] = ["coffee #break", "reading #leisure"];
const DROPPED: &str = "call with Ada #work";
const REMINDERS: [&str; 4] = ["daily 9:00 standup", "weekdays 17:30 write the day down", "every 45m drink water until 18:00", "+15m tea"];
const SKIPPED: &str = "write the day down";

fn ago(today: NaiveDate, days: u64) -> NaiveDate {
    today.checked_sub_days(Days::new(days)).unwrap_or(today)
}

fn settled(store: &mut Store, fate: &Fate, today: NaiveDate) {
    let Some(item) = store.items.last_mut() else {
        return;
    };
    match fate {
        Open => {}
        Picked(days) => item.today = Some(ago(today, *days)),
        Done(days) => item.toggle_done(ago(today, *days)),
        Dropped => item.drop_it(),
    }
}

fn add_items(store: &mut Store, today: NaiveDate) -> Result<(), String> {
    for (age, line, fate) in ITEMS {
        let created = ago(today, *age);
        let draft = capture::parse(line, created);
        let project = project::resolve(&store.items, draft.project.as_deref())?;
        store.add(draft, created, project.as_deref());
        settled(store, fate, today);
    }
    Ok(())
}

fn named<'a>(store: &'a mut Store, text: &str) -> Result<&'a mut crate::item::Item, String> {
    store.items.iter_mut().find(|item| item.text == text).ok_or_else(|| format!("the demo has no item {text:?}"))
}

fn order_the_home_column(store: &mut Store) -> Result<(), String> {
    for (place, text) in (1..).zip(HOME_ORDER) {
        named(store, text)?.rank = Some(place);
    }
    Ok(())
}

fn add_a_key_of_your_own(store: &mut Store) -> Result<(), String> {
    named(store, NOTED.0)?.extra.push((keyword("note"), string(NOTED.1)));
    Ok(())
}

fn plan_of(day: NaiveDate) -> Plan {
    match (day.weekday(), day.num_days_from_ce() % 2) {
        (Weekday::Sat | Weekday::Sun, _) => WEEKEND,
        (_, 0) => LONG_DAY,
        _ => SHORT_DAY,
    }
}

// so that no two days are drawn alike
fn drift(day: NaiveDate) -> Duration {
    Duration::minutes(i64::from(day.num_days_from_ce() % 3) * 5)
}

fn moment(day: NaiveDate, time: &str) -> Result<NaiveDateTime, String> {
    NaiveTime::parse_from_str(time, "%H:%M").map(|time| day.and_time(time)).map_err(|error| format!("{time}: {error}"))
}

fn target(store: &Store, on: &On, weeks_back: u64) -> Result<Target, String> {
    let of_the_week = |rota: &[&'static str]| rota[(weeks_back as usize).min(rota.len() - 1)];
    match on {
        Nothing => Ok(Target::Stop),
        Line(text) => Ok(Target::Line((*text).to_string())),
        Rota(rota) => {
            let text = of_the_week(rota);
            let item = store.items.iter().find(|item| item.text == text).ok_or_else(|| format!("the demo has no item {text:?}"))?;
            Ok(Target::Item(item.id.clone()))
        }
    }
}

fn switch(store: &Store, at: NaiveDateTime, on: &On, weeks_back: u64) -> Result<Transition, String> {
    Ok(Transition { at, target: target(store, on, weeks_back)?, logged: at })
}

fn day_of_time(store: &Store, today: NaiveDate, days: u64) -> Result<Vec<Transition>, String> {
    let day = ago(today, days);
    let planned = plan_of(day).iter().map(|(time, on)| Ok((moment(day, time)? + drift(day), on)));
    let once = ONCE.iter().filter(|(when, ..)| *when == days).map(|(_, time, on)| Ok((moment(day, time)?, on)));
    let switches: Result<Vec<(NaiveDateTime, &On)>, String> = planned.chain(once).collect();
    switches?.into_iter().map(|(at, on)| switch(store, at, on, days / 7)).collect()
}

// what the clock is on now, and what it was on before that: the first rows of the list
fn right_now(store: &Store) -> Result<Vec<Transition>, String> {
    let before = switch(store, store.now - Duration::minutes(BEFORE_MINUTES), &Line(BEFORE), 0)?;
    let running = switch(store, store.now - Duration::minutes(RUNNING_MINUTES), &Rota(PARSER), 0)?;
    Ok(vec![before, running])
}

fn log_time(store: &mut Store, today: NaiveDate) -> Result<(), String> {
    let mut switches = Vec::new();
    for days in (0..=DAYS_OF_TIME).rev() {
        switches.extend(day_of_time(store, today, days)?);
    }
    let recent = right_now(store)?;
    switches.retain(|switch| switch.at < recent[0].at);
    switches.extend(recent);
    store.journal.transitions = tidied(switches);
    Ok(())
}

fn set_budgets(store: &mut Store) -> Result<(), String> {
    for line in BUDGETS {
        budget::set(&mut store.budgets, &budget::parse(line)?)?;
    }
    Ok(())
}

fn mark_resume_lines(store: &mut Store) {
    for line in KEPT {
        store.resume.keep(line);
    }
    store.resume.drop(DROPPED, store.now);
}

fn set_reminders(store: &mut Store) -> Result<(), String> {
    for line in REMINDERS {
        let wanted = remind::wanted(line, store.now).ok_or_else(|| format!("{line:?} is no reminder"))?;
        remind::set(&mut store.reminders, &wanted, line, store.now)?;
    }
    let skipped = store.reminders.same_text(SKIPPED).pop().ok_or_else(|| format!("the demo has no reminder {SKIPPED:?}"))?;
    remind::skip_next(&mut store.reminders, &skipped, store.now).map(drop)
}

// one edit of a block, so that undo has something to take back
fn shorten_a_lunch(store: &mut Store) -> Result<(), String> {
    let is_lunch = |target: &Target| matches!(target, Target::Line(line) if line == LUNCH);
    let over = store.journal.blocks().into_iter().rev().find_map(|block| block.end.filter(|end| *end < store.now && is_lunch(&block.target)).map(|end| (block.at, end)));
    let (at, end) = over.ok_or("the demo has no lunch to edit")?;
    let plan = amend::plan(&store.journal, at, &Amend::End(end - Duration::minutes(10)), store.now, &store.items)?;
    undo::apply(&mut store.journal, &plan.said, plan.transitions)
}

fn save(store: &Store) -> Result<(), String> {
    store.save()?;
    store.journal.save()?;
    budget::save(&store.dir, &store.budgets)?;
    resume::save(&store.dir, &store.resume)
}

pub fn fill(store: &mut Store) -> Result<(), String> {
    let today = store.today();
    add_items(store, today)?;
    order_the_home_column(store)?;
    add_a_key_of_your_own(store)?;
    log_time(store, today)?;
    set_budgets(store)?;
    mark_resume_lines(store);
    save(store)?;
    set_reminders(store)?;
    shorten_a_lunch(store)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::{Item, Kind, Status, INBOX};
    use crate::journal::parse_moment;
    use crate::repeats::Rule;
    use std::collections::BTreeSet;

    const THURSDAY: &str = "2026-11-26T15:00";
    const ROTAS: [&[&str]; 3] = [LEXER, PARSER, SHED];

    fn filled(name: &str, now: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-seed-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let mut store = Store::open(dir, parse_moment(now).unwrap(), Duration::zero()).unwrap();
        fill(&mut store).unwrap();
        store
    }

    fn reopened(store: &Store) -> Store {
        Store::open(store.dir.clone(), store.now, store.starts).unwrap()
    }

    fn count(store: &Store, wanted: impl Fn(&Item) -> bool) -> usize {
        store.items.iter().filter(|item| wanted(item)).count()
    }

    fn days_until(store: &Store, item: &Item) -> Option<i64> {
        item.due.filter(|_| item.is_open()).map(|due| (due - store.today()).num_days())
    }

    #[test]
    fn the_items_show_every_kind_state_and_marker() {
        let store = reopened(&filled("items", THURSDAY));
        let today = store.today();
        let cases: [(&str, Box<dyn Fn(&Item) -> bool>); 14] = [
            ("open tasks", Box::new(|item| item.kind == Kind::Task && item.is_open())),
            ("open ideas", Box::new(|item| item.kind == Kind::Idea && item.is_open())),
            ("open projects", Box::new(|item| item.kind == Kind::Project && item.is_open())),
            ("items inside a project", Box::new(|item| item.project.is_some())),
            ("finished items", Box::new(|item| item.status == Status::Done && item.done.is_some())),
            ("dropped items", Box::new(|item| item.status == Status::Dropped)),
            ("items in the inbox", Box::new(|item| item.areas.contains(INBOX))),
            ("items in two areas", Box::new(|item| item.areas.len() == 2)),
            ("picks for today", Box::new(move |item| item.is_open() && item.is_picked_for(today))),
            ("picks carried over", Box::new(move |item| item.is_open() && item.today.is_some_and(|day| day < today))),
            ("overdue items", Box::new(|item| days_until(&store, item).is_some_and(|days| days < 0))),
            ("items due within three days", Box::new(|item| days_until(&store, item).is_some_and(|days| (0..=3).contains(&days)))),
            ("cards placed by hand", Box::new(|item| item.rank.is_some())),
            ("keys of your own", Box::new(|item| !item.extra.is_empty())),
        ];
        for (what, wanted) in &cases {
            assert!(count(&store, wanted) > 0, "the demo should have {what}");
        }
        let areas: BTreeSet<&str> = store.items.iter().flat_map(|item| item.areas.iter().map(String::as_str)).collect();
        assert!(areas.len() >= 5, "the demo should spread over several areas for the board, got {areas:?}");
    }

    #[test]
    fn something_was_finished_in_each_of_the_last_five_weeks() {
        let store = filled("doneweeks", THURSDAY);
        for week in 0..5 {
            let in_week = |item: &Item| item.done.is_some_and(|done| (store.today() - done).num_days() / 7 == week);
            assert!(count(&store, in_week) > 0, "something should be finished {week} weeks ago, for the stats and the timeline");
        }
    }

    #[test]
    fn the_clock_shows_what_runs_what_ran_before_and_weeks_of_days() {
        let store = reopened(&filled("clock", THURSDAY));
        let running = store.journal.running(store.now).expect("the demo's clock should be running");
        assert_eq!((crate::clock::name(&running.target, &store.items), running.length(store.now)), (PARSER[0].to_string(), Duration::minutes(RUNNING_MINUTES)), "the clock should run on the parser since a short while");
        let before = store.journal.previous_task(store.now).map(|previous| previous.target.clone());
        assert_eq!(before, Some(Target::Line(BEFORE.to_string())), "the task before it should be offered to switch back to");
        for days in 1..=DAYS_OF_TIME {
            let day = crate::days::day_holding(ago(store.today(), days), store.starts);
            let logged = crate::clock::logged(&store.journal, day, store.now);
            assert!(logged >= Duration::hours(3) && logged <= Duration::hours(10), "{days} days ago should hold a believable day of time, got {}", crate::clock::hm(logged));
        }
        let lines: BTreeSet<&str> = store.journal.transitions.iter().filter_map(|change| if let Target::Line(line) = &change.target { Some(line.as_str()) } else { None }).collect();
        assert!(lines.contains(ONCE[0].2.line()) && lines.len() >= 7, "free lines should be logged too, a one-off among them, got {lines:?}");
    }

    impl On {
        fn line(&self) -> &'static str {
            match self {
                Line(text) => text,
                _ => "",
            }
        }
    }

    #[test]
    fn no_item_is_clocked_before_it_was_captured_or_after_it_was_finished() {
        for now in [THURSDAY, "2026-11-30T00:10", "2026-11-29T23:50"] {
            let store = filled("order", now);
            for block in store.journal.blocks() {
                let Target::Item(id) = &block.target else { continue };
                let item = store.items.iter().find(|item| &item.id == id).expect("a block should point at an item of the demo");
                let day = block.start.date();
                assert!(item.created <= day && !item.done.is_some_and(|done| done < day), "at {now}, {:?} should not be clocked on {day}: captured {}, finished {:?}", item.text, item.created, item.done);
            }
        }
    }

    #[test]
    fn every_rota_ends_in_the_open_item_of_this_week() {
        let store = filled("rota", THURSDAY);
        for rota in ROTAS {
            let state = |text: &str| store.items.iter().find(|item| item.text == text).map(|item| item.status);
            assert_eq!(state(rota[0]), Some(Status::Open), "{:?} is clocked this week, so it should be open", rota[0]);
            assert!(rota[1..].iter().all(|text| state(text) == Some(Status::Done)), "the earlier items of {rota:?} should be finished");
            assert!(rota.len() as u64 > DAYS_OF_TIME / 7, "{rota:?} should name an item for every week of time");
        }
    }

    #[test]
    fn what_is_around_the_clock_is_there_too() {
        let store = reopened(&filled("around", THURSDAY));
        let periods: BTreeSet<&str> = store.budgets.iter().map(|budget| budget.period.name()).collect();
        assert_eq!(periods, BTreeSet::from(["day", "week", "month"]), "there should be a budget for each period");
        let (pending, now) = (&store.reminders.pending, store.now);
        let cases: [(&str, Box<dyn Fn(&remind::Reminder) -> bool>); 5] = [
            ("one-off", Box::new(|reminder| reminder.rule == Rule::Once)),
            ("repeating", Box::new(|reminder| reminder.rule.repeats())),
            ("ending", Box::new(|reminder| reminder.until.is_some())),
            ("skipped", Box::new(|reminder| reminder.skip)),
            ("coming", Box::new(move |reminder| reminder.at > now)),
        ];
        for (what, wanted) in &cases {
            assert!(pending.iter().any(|reminder| wanted(reminder)), "there should be a {what} reminder");
        }
        let offered: Vec<String> = resume::offered(&store.journal, &store.resume, store.now, store.starts).into_iter().map(|line| line.text).collect();
        assert!(KEPT.iter().all(|line| store.resume.is_kept(line)) && !offered.iter().any(|line| line == DROPPED), "some free lines should be kept and one dropped from the Resume rows, offered {offered:?}");
        assert!(offered.iter().any(|line| line == "standup #work") && !offered.iter().any(|line| line.starts_with("prod incident")), "a line that repeats should be offered and an old one-off not, offered {offered:?}");
        assert!(undo::last(&store.dir).is_some_and(|said| said.contains("lunch")), "one edit of a block should wait to be undone");
    }

    #[test]
    fn the_lines_of_the_manual_find_something() {
        let store = filled("manual", THURSDAY);
        for (typed, expected) in [("passport", "Renew passport"), ("#home !idea paint", "Paint the hallway"), ("^shed", "Rebuild shed"), ("tap", "Fix the tap"), ("+done #home", "Clean the gutters"), ("+dropped", "Migrate the wiki")] {
            let search = crate::search::parse(typed, &store.items);
            let found: Vec<&str> = crate::search::found(&store.items, &search, store.today()).iter().map(|row| row.item.text.as_str()).collect();
            assert!(found.contains(&expected), "{typed:?} should find {expected:?}, got {found:?}");
        }
    }
}
