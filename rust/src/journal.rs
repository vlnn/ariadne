use crate::edn::{self, keyword, string, Edn};
use chrono::{Duration, NaiveDateTime, Timelike};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "journal.edn";
const MOMENT: &str = "%Y-%m-%dT%H:%M";

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    Stop,
    Item(String),
    Line(String),
}

pub fn tidy(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Target {
    pub fn is_stop(&self) -> bool {
        *self == Target::Stop
    }

    pub fn same(&self, other: &Target) -> bool {
        match (self, other) {
            (Target::Line(one), Target::Line(another)) => tidy(one).to_lowercase() == tidy(another).to_lowercase(),
            _ => self == other,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    pub at: NaiveDateTime,
    pub target: Target,
    pub logged: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub at: NaiveDateTime,
    pub start: NaiveDateTime,
    pub end: Option<NaiveDateTime>,
    pub target: Target,
}

impl Block {
    pub fn length(&self, now: NaiveDateTime) -> Duration {
        self.end.unwrap_or(now) - self.start
    }

    fn overlaps(&self, since: NaiveDateTime, until: NaiveDateTime, now: NaiveDateTime) -> bool {
        self.end.unwrap_or(now) > since && self.start < until
    }

    fn clipped(&self, since: NaiveDateTime, until: NaiveDateTime, now: NaiveDateTime) -> Block {
        let still_open = self.end.is_none() && now < until;
        let end = if still_open { None } else { Some(self.end.unwrap_or(now).min(until)) };
        Block { at: self.at, start: self.start.max(since), end, target: self.target.clone() }
    }
}

pub struct Journal {
    pub dir: PathBuf,
    pub transitions: Vec<Transition>,
}

pub fn to_the_minute(moment: NaiveDateTime) -> NaiveDateTime {
    moment.with_second(0).and_then(|moment| moment.with_nanosecond(0)).unwrap_or(moment)
}

pub fn parse_moment(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, MOMENT).ok()
}

pub fn format_moment(moment: NaiveDateTime) -> String {
    moment.format(MOMENT).to_string()
}

fn moment_of(value: &Edn) -> Result<NaiveDateTime, String> {
    match value {
        Edn::Str(text) => parse_moment(text).ok_or_else(|| format!("expected a YYYY-MM-DDTHH:MM moment, found {text:?}")),
        other => Err(format!("expected a moment string, found {other}")),
    }
}

fn text_of(value: &Edn) -> Result<String, String> {
    match value {
        Edn::Str(text) => Ok(text.clone()),
        other => Err(format!("expected a string, found {other}")),
    }
}

pub fn transition_of(form: &Edn) -> Result<Transition, String> {
    let Edn::Map(entries) = form else {
        return Err(format!("expected a transition map, found {form}"));
    };
    let mut found = (None, Target::Stop, None);
    for (key, value) in entries {
        match key {
            Edn::Keyword(name) if name == "at" => found.0 = Some(moment_of(value)?),
            Edn::Keyword(name) if name == "logged" => found.2 = Some(moment_of(value)?),
            Edn::Keyword(name) if name == "item" => found.1 = Target::Item(text_of(value)?),
            Edn::Keyword(name) if name == "line" => found.1 = Target::Line(text_of(value)?),
            _ => {}
        }
    }
    let at = found.0.ok_or_else(|| format!("transition without :at: {form}"))?;
    Ok(Transition { at, target: found.1, logged: found.2.unwrap_or(at) })
}

fn target_entry(target: &Target) -> (Edn, Edn) {
    match target {
        Target::Stop => (keyword("stop"), Edn::Bool(true)),
        Target::Item(id) => (keyword("item"), string(id)),
        Target::Line(line) => (keyword("line"), string(line)),
    }
}

pub fn transition_form(transition: &Transition) -> Edn {
    let at = (keyword("at"), string(&format_moment(transition.at)));
    let logged = (keyword("logged"), string(&format_moment(transition.logged)));
    Edn::Map(vec![at, target_entry(&transition.target), logged])
}

pub fn parse_transitions(source: &str) -> Result<Vec<Transition>, String> {
    match edn::parse(source)? {
        Edn::Vector(forms) => forms.iter().map(transition_of).collect(),
        other => Err(format!("{FILE_NAME} should hold one vector of transitions, found {other}")),
    }
}

pub fn write_transitions(transitions: &[Transition]) -> String {
    let forms: Vec<Edn> = transitions.iter().map(transition_form).collect();
    edn::write_lines(&forms)
}

fn last_of_each_minute(changes: Vec<Transition>) -> Vec<Transition> {
    let mut lasting: Vec<Transition> = Vec::new();
    for change in changes {
        if lasting.last().is_some_and(|before| before.at == change.at) {
            lasting.pop();
        }
        lasting.push(change);
    }
    lasting
}

fn without_repeats(changes: Vec<Transition>) -> Vec<Transition> {
    let mut kept: Vec<Transition> = Vec::new();
    for change in changes {
        let repeated = kept.last().is_some_and(|before| before.target.same(&change.target));
        if !repeated && !(kept.is_empty() && change.target.is_stop()) {
            kept.push(change);
        }
    }
    kept
}

pub fn tidied(mut changes: Vec<Transition>) -> Vec<Transition> {
    changes.sort_by_key(|change| change.at);
    without_repeats(last_of_each_minute(changes))
}

// a span of the past given to one target: what ran before it still ends at its start, and what ran at its end goes on from there
pub fn laid_over(transitions: &[Transition], start: NaiveDateTime, end: NaiveDateTime, target: Target, now: NaiveDateTime) -> Vec<Transition> {
    let (start, end) = (to_the_minute(start), to_the_minute(end));
    let after = transitions.iter().rev().find(|change| change.at <= end).map_or(Target::Stop, |change| change.target.clone());
    let mut changes: Vec<Transition> = transitions.iter().filter(|change| change.at < start || change.at >= end).cloned().collect();
    changes.push(Transition { at: start, target, logged: to_the_minute(now) });
    changes.push(Transition { at: end, target: after, logged: to_the_minute(now) });
    tidied(changes)
}

impl Journal {
    #[cfg(test)]
    pub fn empty(dir: &Path) -> Journal {
        Journal { dir: dir.to_path_buf(), transitions: Vec::new() }
    }

    pub fn open(dir: &Path) -> Result<Journal, String> {
        let path = dir.join(FILE_NAME);
        let transitions = match fs::read_to_string(&path) {
            Ok(source) => parse_transitions(&source).map_err(|error| format!("{}: {error}", path.display()))?,
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        Ok(Journal { dir: dir.to_path_buf(), transitions: tidied(transitions) })
    }

    pub fn save(&self) -> Result<(), String> {
        let path = self.dir.join(FILE_NAME);
        let scratch = self.dir.join(format!(".{FILE_NAME}.tmp"));
        fs::create_dir_all(&self.dir)
            .and_then(|_| fs::write(&scratch, write_transitions(&self.transitions)))
            .and_then(|_| fs::rename(&scratch, &path))
            .map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn record(&mut self, at: NaiveDateTime, target: Target, now: NaiveDateTime) {
        let mut changes = std::mem::take(&mut self.transitions);
        changes.push(Transition { at: to_the_minute(at), target, logged: to_the_minute(now) });
        self.transitions = tidied(changes);
    }

    fn last_before(&self, moment: NaiveDateTime) -> Option<&Transition> {
        self.transitions.iter().rev().find(|change| change.at <= moment)
    }

    pub fn blocks(&self) -> Vec<Block> {
        let ends = self.transitions.iter().skip(1).map(|after| Some(after.at)).chain([None]);
        let pairs = self.transitions.iter().zip(ends).filter(|(change, _)| !change.target.is_stop());
        pairs.map(|(change, end)| Block { at: change.at, start: change.at, end, target: change.target.clone() }).collect()
    }

    pub fn blocks_within(&self, since: NaiveDateTime, until: NaiveDateTime, now: NaiveDateTime) -> Vec<Block> {
        let overlapping = self.blocks().into_iter().filter(|block| block.overlaps(since, until, now));
        overlapping.map(|block| block.clipped(since, until, now)).collect()
    }

    pub fn running(&self, now: NaiveDateTime) -> Option<Block> {
        let last = self.last_before(now).filter(|last| !last.target.is_stop())?;
        Some(Block { at: last.at, start: last.at, end: None, target: last.target.clone() })
    }

    pub fn last_task(&self, now: NaiveDateTime) -> Option<&Transition> {
        self.transitions.iter().rev().find(|change| change.at <= now && !change.target.is_stop())
    }

    pub fn previous_task(&self, now: NaiveDateTime) -> Option<&Transition> {
        let last = self.last_task(now)?;
        let earlier = self.transitions.iter().rev().filter(|change| change.at <= now && !change.target.is_stop());
        earlier.skip_while(|change| change.target.same(&last.target)).next()
    }
}

pub fn spent(blocks: &[Block], now: NaiveDateTime) -> Duration {
    blocks.iter().fold(Duration::zero(), |total, block| total + block.length(now))
}

#[cfg(test)]
pub mod fixtures {
    use super::*;

    pub fn at(text: &str) -> NaiveDateTime {
        parse_moment(&format!("2026-11-29T{text}")).unwrap()
    }

    pub fn line(text: &str) -> Target {
        Target::Line(text.to_string())
    }

    pub fn item(id: &str) -> Target {
        Target::Item(id.to_string())
    }

    pub fn journal(entries: &[(&str, Target)]) -> Journal {
        let mut journal = Journal::empty(Path::new("/data"));
        for (time, target) in entries {
            journal.record(at(time), target.clone(), at(time));
        }
        journal
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::*;
    use super::*;

    fn shown(journal: &Journal) -> Vec<(String, Target)> {
        journal.transitions.iter().map(|change| (change.at.format("%H:%M").to_string(), change.target.clone())).collect()
    }

    fn times(entries: &[(&str, Target)]) -> Vec<(String, Target)> {
        entries.iter().map(|(time, target)| (time.to_string(), target.clone())).collect()
    }

    #[test]
    fn starting_something_ends_what_was_running() {
        let journal = journal(&[("09:00", line("mail")), ("09:30", item("tap"))]);
        let blocks = journal.blocks();
        assert_eq!((blocks[0].start, blocks[0].end), (at("09:00"), Some(at("09:30"))), "a new start should end the block before it");
        assert_eq!(journal.running(at("10:00")), Some(Block { at: at("09:30"), start: at("09:30"), end: None, target: item("tap") }), "the last start should be running");
    }

    #[test]
    fn drops_transitions_that_change_nothing() {
        for (entries, expected) in [
            (vec![("09:00", Target::Stop), ("09:10", line("mail"))], vec![("09:10", line("mail"))]),
            (vec![("09:00", line("mail")), ("09:30", line("Mail "))], vec![("09:00", line("mail"))]),
            (vec![("09:00", line("mail")), ("09:30", Target::Stop), ("09:40", Target::Stop)], vec![("09:00", line("mail")), ("09:30", Target::Stop)]),
            (vec![("09:00", line("mail")), ("09:00", item("tap"))], vec![("09:00", item("tap"))]),
            (vec![("09:30", item("tap")), ("09:00", item("tap"))], vec![("09:00", item("tap"))]),
        ] {
            assert_eq!(shown(&journal(&entries)), times(&expected), "recording {entries:?} should leave {expected:?}");
        }
    }

    #[test]
    fn a_span_laid_over_the_journal_takes_that_time_and_leaves_the_rest() {
        let day = [("09:00", line("mail")), ("10:00", item("tap")), ("11:00", Target::Stop), ("13:00", line("call"))];
        let cases = [
            ("inside one block", "09:20", "09:40", vec![("09:00", line("mail")), ("09:20", item("shed")), ("09:40", line("mail")), ("10:00", item("tap")), ("11:00", Target::Stop), ("13:00", line("call"))]),
            ("across two blocks", "09:30", "10:30", vec![("09:00", line("mail")), ("09:30", item("shed")), ("10:30", item("tap")), ("11:00", Target::Stop), ("13:00", line("call"))]),
            ("in untracked time", "11:30", "12:00", vec![("09:00", line("mail")), ("10:00", item("tap")), ("11:00", Target::Stop), ("11:30", item("shed")), ("12:00", Target::Stop), ("13:00", line("call"))]),
            ("exactly one block", "10:00", "11:00", vec![("09:00", line("mail")), ("10:00", item("shed")), ("11:00", Target::Stop), ("13:00", line("call"))]),
            ("before anything", "08:00", "08:30", vec![("08:00", item("shed")), ("08:30", Target::Stop), ("09:00", line("mail")), ("10:00", item("tap")), ("11:00", Target::Stop), ("13:00", line("call"))]),
            ("into what runs now", "13:30", "14:00", vec![("09:00", line("mail")), ("10:00", item("tap")), ("11:00", Target::Stop), ("13:00", line("call")), ("13:30", item("shed")), ("14:00", line("call"))]),
            ("up to a block's start", "12:00", "13:00", vec![("09:00", line("mail")), ("10:00", item("tap")), ("11:00", Target::Stop), ("12:00", item("shed")), ("13:00", line("call"))]),
        ];
        for (why, start, end, expected) in cases {
            let laid = laid_over(&journal(&day).transitions, at(start), at(end), item("shed"), at("15:00"));
            let shown: Vec<(String, Target)> = laid.iter().map(|change| (change.at.format("%H:%M").to_string(), change.target.clone())).collect();
            assert_eq!(shown, times(&expected), "a span {why} should take {start}–{end} and leave the rest as it was");
        }
    }

    #[test]
    fn a_span_laid_on_what_already_ran_there_changes_nothing() {
        let day = journal(&[("09:00", line("mail")), ("10:00", Target::Stop)]);
        let laid = laid_over(&day.transitions, at("09:10"), at("09:40"), line("mail"), at("15:00"));
        assert_eq!(laid, day.transitions, "the same target over its own time should leave the journal as it was");
    }

    #[test]
    fn a_backfill_slots_in_between_earlier_transitions() {
        let journal = journal(&[("09:00", line("mail")), ("11:00", item("tap")), ("10:00", line("call"))]);
        let expected = [("09:00", line("mail")), ("10:00", line("call")), ("11:00", item("tap"))];
        assert_eq!(shown(&journal), times(&expected), "a backfilled start should sort into place");
    }

    #[test]
    fn nothing_runs_after_a_stop_or_before_the_first_start() {
        let journal = journal(&[("09:00", line("mail")), ("09:30", Target::Stop)]);
        assert_eq!(journal.running(at("10:00")), None, "nothing should run after a stop");
        assert_eq!(journal.running(at("08:00")), None, "nothing should run before the first start");
        assert_eq!(journal.running(at("09:10")).map(|block| block.target), Some(line("mail")), "the task should run until the stop");
    }

    #[test]
    fn clips_blocks_to_a_window() {
        let journal = journal(&[("09:00", line("mail")), ("11:00", item("tap"))]);
        let within = journal.blocks_within(at("10:00"), at("12:00"), at("11:30"));
        let spans: Vec<(NaiveDateTime, Option<NaiveDateTime>)> = within.iter().map(|block| (block.start, block.end)).collect();
        assert_eq!(spans, [(at("10:00"), Some(at("11:00"))), (at("11:00"), None)], "blocks should be cut at the window and stay open while running inside it");
        assert_eq!(spent(&within, at("11:30")), Duration::minutes(90), "spent should add clipped lengths up to now");
        let earlier = journal.blocks_within(at("08:00"), at("10:30"), at("11:30"));
        assert_eq!(earlier.last().and_then(|block| block.end), Some(at("10:30")), "a block running past the window should end at its edge");
    }

    #[test]
    fn knows_the_task_before_the_current_one() {
        let journal = journal(&[("09:00", line("mail")), ("09:30", item("tap")), ("10:00", Target::Stop), ("10:10", item("tap"))]);
        assert_eq!(journal.previous_task(at("11:00")).map(|change| change.target.clone()), Some(line("mail")), "previous_task should skip stops and the current task");
        assert_eq!(journal.last_task(at("09:45")).map(|change| change.target.clone()), Some(item("tap")), "last_task should be the latest start");
    }

    #[test]
    fn round_trips_through_edn() {
        let journal = journal(&[("09:00", line("mail #work")), ("09:30", item("tap")), ("10:00", Target::Stop)]);
        let text = write_transitions(&journal.transitions);
        let expected = "[{:at \"2026-11-29T09:00\" :line \"mail #work\" :logged \"2026-11-29T09:00\"}\n {:at \"2026-11-29T09:30\" :item \"tap\" :logged \"2026-11-29T09:30\"}\n {:at \"2026-11-29T10:00\" :stop true :logged \"2026-11-29T10:00\"}]\n";
        assert_eq!(text, expected, "write_transitions should put one transition per line");
        assert_eq!(parse_transitions(&text).unwrap(), journal.transitions, "parse_transitions should read back what was written");
    }

    #[test]
    fn rejects_a_broken_journal() {
        for source in ["{}", "[{:line \"x\"}]", "[{:at \"soon\"}]", "[1]"] {
            assert!(parse_transitions(source).is_err(), "parse_transitions should reject {source}");
        }
    }
}
