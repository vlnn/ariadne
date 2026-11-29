use crate::clock::{clock_time, linked, name};
use crate::item::Item;
use crate::journal::{tidied, Journal, Target, Transition};
use crate::timewords::clock;
use chrono::{Duration, NaiveDateTime};

pub const HINTS: [(&str, &str); 4] = [
    ("start 11:30", "move where this block starts; earlier takes from what was before, later leaves the time untracked"),
    ("end 13:30", "move where it ends; earlier leaves the time untracked, later takes from what follows"),
    ("delete", "this block becomes untracked time"),
    ("any other text", "renames a free line; an item is renamed by editing the item"),
];

#[derive(Debug, PartialEq)]
pub enum Amend {
    Start(NaiveDateTime),
    End(NaiveDateTime),
    Delete,
    Rename(String),
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub said: String,
    pub transitions: Vec<Transition>,
}

struct Around<'a> {
    index: usize,
    this: &'a Transition,
    before: Option<&'a Transition>,
    next: Option<&'a Transition>,
    after_next: Option<&'a Transition>,
}

fn around(journal: &Journal, at: NaiveDateTime) -> Result<Around<'_>, String> {
    let all = &journal.transitions;
    let index = all.iter().position(|change| change.at == at && !change.target.is_stop()).ok_or("That block is not in the journal any more")?;
    let before = index.checked_sub(1).and_then(|before| all.get(before));
    Ok(Around { index, this: &all[index], before, next: all.get(index + 1), after_next: all.get(index + 2) })
}

fn on_the_day(word: &str, from: NaiveDateTime) -> Option<NaiveDateTime> {
    let same_day = clock(word, from)?;
    Some(if same_day < from { same_day + Duration::days(1) } else { same_day })
}

pub fn parse(text: &str, block_start: NaiveDateTime) -> Option<Amend> {
    let words: Vec<&str> = text.split_whitespace().collect();
    match words.as_slice() {
        [] => None,
        ["delete"] => Some(Amend::Delete),
        ["start", time] => clock(time, block_start).map(Amend::Start),
        ["end", time] => on_the_day(time, block_start).map(Amend::End),
        ["start" | "end"] => None,
        _ => Some(Amend::Rename(words.join(" "))),
    }
}

fn not_yet(moment: NaiveDateTime, now: NaiveDateTime) -> Result<(), String> {
    if moment > now {
        return Err(format!("{} has not happened yet", clock_time(moment)));
    }
    Ok(())
}

fn stop_at(at: NaiveDateTime, now: NaiveDateTime) -> Transition {
    Transition { at, target: Target::Stop, logged: now }
}

fn moved_start(spot: &Around, new: NaiveDateTime, now: NaiveDateTime, all: &mut Vec<Transition>, items: &[Item]) -> Result<(), String> {
    let (old, end) = (spot.this.at, spot.next.map_or(now, |next| next.at));
    not_yet(new, now)?;
    if new == old {
        return Err(format!("It already starts at {}", clock_time(old)));
    }
    if new >= end {
        return Err(format!("It ends at {}; the start has to be before that", clock_time(end)));
    }
    if let Some(before) = spot.before.filter(|before| new <= before.at) {
        let what = if before.target.is_stop() { "The gap before it".to_string() } else { name(&before.target, items) };
        return Err(format!("{what} starts at {}; this block cannot start before that", clock_time(before.at)));
    }
    all[spot.index].at = new;
    if new > old && spot.before.is_some_and(|before| !before.target.is_stop()) {
        all.push(stop_at(old, now));
    }
    Ok(())
}

fn moved_end(spot: &Around, new: NaiveDateTime, now: NaiveDateTime, all: &mut Vec<Transition>, items: &[Item]) -> Result<(), String> {
    not_yet(new, now)?;
    if new <= spot.this.at {
        return Err(format!("It starts at {}; the end has to be after that", clock_time(spot.this.at)));
    }
    let Some(next) = spot.next else {
        all.push(stop_at(new, now));
        return Ok(());
    };
    if new == next.at {
        return Err(format!("It already ends at {}", clock_time(next.at)));
    }
    if let Some(after) = spot.after_next.filter(|after| new >= after.at) {
        let what = if next.target.is_stop() { "The gap after it".to_string() } else { name(&next.target, items) };
        return Err(format!("{what} ends at {}; this block cannot end after that", clock_time(after.at)));
    }
    if new < next.at && !next.target.is_stop() {
        all.push(stop_at(new, now));
    } else {
        all[spot.index + 1].at = new;
    }
    Ok(())
}

fn renamed(spot: &Around, text: &str, all: &mut [Transition], items: &[Item]) -> Result<(), String> {
    if matches!(spot.this.target, Target::Item(_)) {
        return Err("This time is on an item: rename the item with Edit… in its menu".into());
    }
    all[spot.index].target = linked(text, items);
    Ok(())
}

fn said(spot: &Around, amend: &Amend, items: &[Item]) -> String {
    let what = name(&spot.this.target, items);
    let end = spot.next.map_or("now".to_string(), |next| clock_time(next.at));
    match amend {
        Amend::Start(new) => format!("Start {what} at {} instead of {}", clock_time(*new), clock_time(spot.this.at)),
        Amend::End(new) if spot.next.is_none() => format!("End {what} at {}", clock_time(*new)),
        Amend::End(new) => format!("End {what} at {} instead of {end}", clock_time(*new)),
        Amend::Delete => format!("Delete {what} · {}–{end} becomes untracked", clock_time(spot.this.at)),
        Amend::Rename(text) => format!("Rename {what} to {}", name(&linked(text, items), items)),
    }
}

pub fn plan(journal: &Journal, block_at: NaiveDateTime, amend: &Amend, now: NaiveDateTime, items: &[Item]) -> Result<Plan, String> {
    let spot = around(journal, block_at)?;
    let mut all = journal.transitions.clone();
    match amend {
        Amend::Start(new) => moved_start(&spot, *new, now, &mut all, items)?,
        Amend::End(new) => moved_end(&spot, *new, now, &mut all, items)?,
        Amend::Delete => all[spot.index].target = Target::Stop,
        Amend::Rename(text) => renamed(&spot, text, &mut all, items)?,
    }
    Ok(Plan { said: said(&spot, amend, items), transitions: tidied(all) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::fixtures::{at, item, journal, line};

    const NOW: &str = "15:00";

    fn day() -> Journal {
        journal(&[("09:00", line("mail")), ("10:00", line("call")), ("11:00", Target::Stop), ("12:00", line("review")), ("13:00", line("lunch"))])
    }

    fn shown(transitions: &[Transition]) -> Vec<(String, String)> {
        transitions.iter().map(|change| (change.at.format("%H:%M").to_string(), name(&change.target, &[]))).collect()
    }

    fn planned(block: &str, text: &str) -> Result<Plan, String> {
        let journal = day();
        let amend = parse(text, at(block)).expect("the text should be an amendment");
        plan(&journal, at(block), &amend, at(NOW), &[])
    }

    fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
        entries.iter().map(|(time, what)| (time.to_string(), what.to_string())).collect()
    }

    #[test]
    fn reads_what_was_typed() {
        for (text, expected) in [
            ("start 11:30", Some(Amend::Start(at("11:30")))),
            ("end 13:30", Some(Amend::End(at("13:30")))),
            ("delete", Some(Amend::Delete)),
            ("lexing #code", Some(Amend::Rename("lexing #code".into()))),
            ("start 11:3", None),
            ("end", None),
            ("start the day right", Some(Amend::Rename("start the day right".into()))),
            ("  ", None),
        ] {
            assert_eq!(parse(text, at("11:05")), expected, "parse({text:?}) should be {expected:?}");
        }
        assert_eq!(parse("end 00:30", at("23:00")), Some(Amend::End(at("00:30") + Duration::days(1))), "an end before the start should fall on the next day");
    }

    #[test]
    fn an_earlier_start_takes_from_the_block_before() {
        let plan = planned("10:00", "start 09:30").unwrap();
        assert_eq!(plan.said, "Start call at 09:30 instead of 10:00", "the plan should say what moves");
        assert_eq!(&shown(&plan.transitions)[..2], pairs(&[("09:00", "mail"), ("09:30", "call")]), "the block before should end where this one now starts");
    }

    #[test]
    fn a_later_start_leaves_the_time_untracked() {
        let plan = planned("10:00", "start 10:20").unwrap();
        assert_eq!(&shown(&plan.transitions)[..3], pairs(&[("09:00", "mail"), ("10:00", ""), ("10:20", "call")]), "the old start should become a stop, so the block before does not grow");
        let after_gap = planned("12:00", "start 11:30").unwrap();
        assert_eq!(&shown(&after_gap.transitions)[2..4], pairs(&[("11:00", ""), ("11:30", "review")]), "a start moved into a gap should just take from it");
    }

    #[test]
    fn an_earlier_end_leaves_a_gap_and_a_later_end_takes_from_what_follows() {
        let earlier = planned("12:00", "end 12:40").unwrap();
        assert_eq!(earlier.said, "End review at 12:40 instead of 13:00", "the plan should name both times");
        assert_eq!(&shown(&earlier.transitions)[3..], pairs(&[("12:00", "review"), ("12:40", ""), ("13:00", "lunch")]), "an earlier end should leave untracked time");
        let later = planned("12:00", "end 13:20").unwrap();
        assert_eq!(&shown(&later.transitions)[3..], pairs(&[("12:00", "review"), ("13:20", "lunch")]), "a later end should move the next start");
        let into_gap = planned("10:00", "end 11:30").unwrap();
        assert_eq!(&shown(&into_gap.transitions)[1..3], pairs(&[("10:00", "call"), ("11:30", "")]), "an end moved into a gap should move the stop");
    }

    #[test]
    fn the_running_block_can_be_ended_in_the_past() {
        let plan = planned("13:00", "end 14:10").unwrap();
        assert_eq!((plan.said.as_str(), shown(&plan.transitions).last().cloned()), ("End lunch at 14:10", Some(("14:10".to_string(), String::new()))), "ending the running block should add a stop");
    }

    #[test]
    fn deleting_and_renaming() {
        let deleted = planned("10:00", "delete").unwrap();
        assert_eq!(deleted.said, "Delete call · 10:00–11:00 becomes untracked", "the plan should say what goes");
        assert_eq!(&shown(&deleted.transitions)[..3], pairs(&[("09:00", "mail"), ("10:00", ""), ("12:00", "review")]), "a deleted block should merge into the gap beside it");
        let renamed = planned("09:00", "inbox zero #work").unwrap();
        assert_eq!((renamed.said.as_str(), shown(&renamed.transitions)[0].clone()), ("Rename mail to inbox zero #work", ("09:00".to_string(), "inbox zero #work".to_string())), "other text should rename a free line");
    }

    #[test]
    fn refuses_what_cannot_be() {
        for (block, text, expected) in [
            ("10:00", "start 08:30", "mail starts at 09:00; this block cannot start before that"),
            ("10:00", "start 11:00", "It ends at 11:00; the start has to be before that"),
            ("10:00", "start 10:00", "It already starts at 10:00"),
            ("12:00", "start 10:30", "The gap before it starts at 11:00; this block cannot start before that"),
            ("13:00", "start 16:00", "16:00 has not happened yet"),
            ("09:00", "end 08:00", "08:00 has not happened yet"),
            ("09:00", "end 11:00", "call ends at 11:00; this block cannot end after that"),
            ("09:00", "end 10:00", "It already ends at 10:00"),
            ("13:00", "end 12:30", "12:30 has not happened yet"),
        ] {
            assert_eq!(planned(block, text).err(), Some(expected.to_string()), "{text:?} on the {block} block should be refused");
        }
        let journal = journal(&[("09:00", item("tap"))]);
        let refusal = plan(&journal, at("09:00"), &Amend::Rename("x".into()), at(NOW), &[]).err().unwrap();
        assert!(refusal.starts_with("This time is on an item"), "renaming an item's block should point at the item");
        assert!(plan(&journal, at("08:00"), &Amend::Delete, at(NOW), &[]).is_err(), "a block that is gone should be refused");
    }
}
