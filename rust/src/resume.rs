use crate::days;
use crate::edn::{self, keyword, string, Edn};
use crate::journal::{self, Journal, Target};
use chrono::{Datelike, Duration, IsoWeek, NaiveDateTime};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub const FILE_NAME: &str = "resume.edn";
pub const FRESH_DAYS: i64 = 7;
const REPEATS_WITHIN_DAYS: i64 = 30;
const REPEATS_IN_WEEKS: usize = 2;

// what the user decided about a free line: keep it offered, or drop it until it is clocked again
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Marks {
    kept: Vec<String>,
    dropped: Vec<(String, NaiveDateTime)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Why {
    Kept,
    Repeats,
    Fresh,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    pub text: String,
    pub why: Why,
}

pub fn same(one: &str, other: &str) -> bool {
    journal::tidy(one).to_lowercase() == journal::tidy(other).to_lowercase()
}

impl Marks {
    pub fn is_kept(&self, line: &str) -> bool {
        self.kept.iter().any(|kept| same(kept, line))
    }

    pub fn keep(&mut self, line: &str) {
        self.dropped.retain(|(dropped, _)| !same(dropped, line));
        if !self.is_kept(line) {
            self.kept.push(journal::tidy(line));
        }
    }

    pub fn release(&mut self, line: &str) {
        self.kept.retain(|kept| !same(kept, line));
    }

    pub fn drop(&mut self, line: &str, now: NaiveDateTime) {
        let still_matters = |at: NaiveDateTime| now - at <= Duration::days(REPEATS_WITHIN_DAYS);
        self.release(line);
        self.dropped.retain(|(dropped, at)| !same(dropped, line) && still_matters(*at));
        self.dropped.push((journal::tidy(line), journal::to_the_minute(now)));
    }

    pub fn hides(&self, line: &str, clocked: NaiveDateTime) -> bool {
        self.dropped.iter().any(|(dropped, at)| same(dropped, line) && clocked <= *at)
    }
}

struct Clocked {
    text: String,
    last: NaiveDateTime,
    weeks: Vec<IsoWeek>,
}

fn clocked(journal: &Journal, now: NaiveDateTime, starts: Duration) -> Vec<Clocked> {
    let since = now - Duration::days(REPEATS_WITHIN_DAYS);
    let mut found: Vec<Clocked> = Vec::new();
    for change in journal.transitions.iter().rev().filter(|change| change.at >= since && change.at <= now) {
        let Target::Line(text) = &change.target else {
            continue;
        };
        let week = days::day_of(change.at, starts).iso_week();
        match found.iter_mut().find(|known| same(&known.text, text)) {
            Some(known) if !known.weeks.contains(&week) => known.weeks.push(week),
            Some(_) => {}
            None => found.push(Clocked { text: text.clone(), last: change.at, weeks: vec![week] }),
        }
    }
    found
}

fn why(line: &Clocked, marks: &Marks, now: NaiveDateTime) -> Option<Why> {
    if marks.is_kept(&line.text) {
        Some(Why::Kept)
    } else if line.weeks.len() >= REPEATS_IN_WEEKS {
        Some(Why::Repeats)
    } else {
        (now - line.last <= Duration::days(FRESH_DAYS)).then_some(Why::Fresh)
    }
}

// the free lines worth offering again, newest first: clocked in the last 7 days, in two weeks of the last 30 days, or kept
pub fn offered(journal: &Journal, marks: &Marks, now: NaiveDateTime, starts: Duration) -> Vec<Offered> {
    let clocked = clocked(journal, now, starts);
    let shown = clocked.iter().filter(|line| !marks.hides(&line.text, line.last));
    let recent = shown.filter_map(|line| why(line, marks, now).map(|why| Offered { text: line.text.clone(), why }));
    let only_kept = marks.kept.iter().filter(|kept| !clocked.iter().any(|line| same(&line.text, kept)));
    recent.chain(only_kept.map(|kept| Offered { text: kept.clone(), why: Why::Kept })).collect()
}

fn mark_forms(marks: &Marks) -> Vec<Edn> {
    let line = |text: &str| (keyword("line"), string(text));
    let kept = marks.kept.iter().map(|text| Edn::Map(vec![line(text), (keyword("kept"), Edn::Bool(true))]));
    let dropped = marks.dropped.iter().map(|(text, at)| Edn::Map(vec![line(text), (keyword("dropped"), string(&journal::format_moment(*at)))]));
    kept.chain(dropped).collect()
}

fn marked(mut marks: Marks, form: &Edn) -> Result<Marks, String> {
    let Edn::Map(entries) = form else {
        return Err(format!("expected a map with :line, found {form}"));
    };
    let text = |name: &str| entries.iter().find_map(|(key, value)| match (key, value) {
        (Edn::Keyword(found), Edn::Str(text)) if found == name => Some(text.clone()),
        _ => None,
    });
    let line = text("line").ok_or_else(|| format!("a mark needs its :line: {form}"))?;
    match text("dropped").and_then(|at| journal::parse_moment(&at)) {
        Some(at) => marks.dropped.push((line, at)),
        None => marks.kept.push(line),
    }
    Ok(marks)
}

fn parse(source: &str) -> Result<Marks, String> {
    match edn::parse(source)? {
        Edn::Vector(forms) => forms.iter().try_fold(Marks::default(), marked),
        other => Err(format!("{FILE_NAME} should hold one vector of marks, found {other}")),
    }
}

pub fn load(dir: &Path) -> Result<Marks, String> {
    let path = dir.join(FILE_NAME);
    match fs::read_to_string(&path) {
        Ok(source) => parse(&source).map_err(|error| format!("{}: {error}", path.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Marks::default()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

pub fn save(dir: &Path, marks: &Marks) -> Result<(), String> {
    let path = dir.join(FILE_NAME);
    let scratch = dir.join(format!(".{FILE_NAME}.tmp"));
    let written = edn::write_lines(&mark_forms(marks));
    fs::create_dir_all(dir).and_then(|_| fs::write(&scratch, written)).and_then(|_| fs::rename(&scratch, &path)).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::fixtures::line;
    use crate::journal::{parse_moment, Journal, Target};
    use std::path::Path;

    fn moment(text: &str) -> NaiveDateTime {
        parse_moment(text).unwrap()
    }

    // a Sunday: its week began on Monday the 23rd
    fn now() -> NaiveDateTime {
        moment("2026-11-29T15:00")
    }

    fn journal(clocked: &[(&str, &str)]) -> Journal {
        let mut journal = Journal::empty(Path::new("/data"));
        for (at, text) in clocked {
            journal.record(moment(at), line(text), moment(at));
            journal.record(moment(at) + Duration::minutes(30), Target::Stop, moment(at));
        }
        journal
    }

    fn kept(lines: &[&str]) -> Marks {
        let mut marks = Marks::default();
        lines.iter().for_each(|line| marks.keep(line));
        marks
    }

    fn told(journal: &Journal, marks: &Marks) -> Vec<(String, Why)> {
        offered(journal, marks, now(), Duration::zero()).into_iter().map(|line| (line.text, line.why)).collect()
    }

    #[test]
    fn a_line_is_offered_for_a_week_and_longer_only_when_it_repeats_or_is_kept() {
        let nothing: &[&str] = &[];
        for (clocked, keeps, expected, why) in [
            (vec!["2026-11-27T09:00"], nothing, Some(Why::Fresh), "a line clocked two days ago should be offered"),
            (vec!["2026-11-22T15:00"], nothing, Some(Why::Fresh), "a line clocked exactly 7 days ago should still be offered"),
            (vec!["2026-11-22T14:00"], nothing, None, "a line last clocked more than 7 days ago should be cleaned away"),
            (vec!["2026-11-09T09:00", "2026-11-20T09:00"], nothing, Some(Why::Repeats), "a line clocked in two different weeks should stay"),
            (vec!["2026-11-20T09:00", "2026-11-27T09:00"], nothing, Some(Why::Repeats), "a fresh line that repeats should be told as repeating"),
            (vec!["2026-11-19T09:00", "2026-11-20T09:00"], nothing, None, "two days of one week should not make a line repeat"),
            (vec!["2026-10-20T09:00", "2026-11-20T09:00"], nothing, None, "a week more than 30 days back should not count towards repeating"),
            (vec!["2026-11-20T09:00"], &["mail"][..], Some(Why::Kept), "a kept line should stay past its week"),
            (vec!["2026-09-01T09:00"], &["mail"][..], Some(Why::Kept), "a kept line should stay however long ago it was clocked"),
            (vec!["2026-11-27T09:00"], &["MAIL"][..], Some(Why::Kept), "keeping should not mind the case of the line"),
        ] {
            let clocked: Vec<(&str, &str)> = clocked.into_iter().map(|at| (at, "mail")).collect();
            let expected: Vec<(String, Why)> = expected.into_iter().map(|why| ("mail".to_string(), why)).collect();
            assert_eq!(told(&journal(&clocked), &kept(keeps)), expected, "{why}");
        }
    }

    #[test]
    fn lines_that_differ_in_case_or_spaces_are_one_line() {
        let journal = journal(&[("2026-11-09T09:00", "Mail  #Work"), ("2026-11-20T09:00", "mail #work")]);
        assert_eq!(told(&journal, &Marks::default()), [("mail #work".to_string(), Why::Repeats)], "one line should be offered once, as it was last written");
    }

    #[test]
    fn a_week_begins_when_the_day_does() {
        let journal = journal(&[("2026-11-16T02:00", "mail"), ("2026-11-20T09:00", "mail")]);
        let with_days_from = |hours: i64| offered(&journal, &Marks::default(), now(), Duration::hours(hours)).len();
        assert_eq!((with_days_from(0), with_days_from(4)), (0, 1), "2 a.m. on Monday should belong to the week before only when the day starts later");
    }

    #[test]
    fn the_newest_line_leads_and_a_kept_line_never_clocked_ends_the_list() {
        let journal = journal(&[("2026-11-26T09:00", "tea"), ("2026-11-27T09:00", "mail"), ("2026-11-28T09:00", "tea")]);
        let expected = [("tea", Why::Fresh), ("mail", Why::Fresh), ("standup", Why::Kept)].map(|(text, why)| (text.to_string(), why));
        assert_eq!(told(&journal, &kept(&["standup"])), expected, "the lines should come newest first, then what is only kept");
    }

    #[test]
    fn a_dropped_line_stays_away_until_it_is_clocked_again() {
        let mut journal = journal(&[("2026-11-27T09:00", "mail"), ("2026-11-28T09:00", "tea")]);
        let mut marks = kept(&["mail"]);
        marks.drop("Mail", now());
        assert_eq!(told(&journal, &marks), [("tea".to_string(), Why::Fresh)], "a dropped line should not be offered");
        assert!(!marks.is_kept("mail"), "dropping should end the keeping");
        let later = now() + Duration::hours(1);
        journal.record(later, line("mail"), later);
        let again: Vec<String> = offered(&journal, &marks, later + Duration::hours(1), Duration::zero()).into_iter().map(|line| line.text).collect();
        assert_eq!(again, ["mail", "tea"], "clocking a dropped line again should bring it back");
    }

    #[test]
    fn keeping_brings_a_dropped_line_back_and_releasing_leaves_it_to_the_week() {
        let journal = journal(&[("2026-11-10T09:00", "mail")]);
        let mut marks = Marks::default();
        marks.drop("mail", now());
        marks.keep("mail");
        marks.keep("mail");
        assert_eq!(told(&journal, &marks), [("mail".to_string(), Why::Kept)], "keeping should offer the line again, once");
        marks.release("Mail");
        assert_eq!(told(&journal, &marks), [], "a released line that is old and does not repeat should be cleaned away");
    }

    #[test]
    fn old_drops_are_forgotten() {
        let mut marks = Marks::default();
        marks.drop("old", now() - Duration::days(31));
        marks.drop("new", now());
        let mut only_new = Marks::default();
        only_new.drop("new", now());
        assert_eq!(marks, only_new, "a drop older than the 30 days a line can repeat in should not be kept on file");
    }

    #[test]
    fn the_marks_are_one_record_a_line_in_their_file() {
        let dir = std::env::temp_dir().join(format!("ariadne-resume-file-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(load(&dir), Ok(Marks::default()), "no file should mean no marks");
        let mut marks = kept(&["standup #work"]);
        marks.drop("tea", now());
        save(&dir, &marks).unwrap();
        let written = std::fs::read_to_string(dir.join(FILE_NAME)).unwrap();
        assert_eq!(written, "[{:line \"standup #work\" :kept true}\n {:line \"tea\" :dropped \"2026-11-29T15:00\"}]\n", "the file should hold one mark a line");
        assert_eq!(load(&dir), Ok(marks), "what was saved should be read back");
        std::fs::write(dir.join(FILE_NAME), "{:line 1}").unwrap();
        assert!(load(&dir).is_err_and(|problem| problem.contains(FILE_NAME)), "a file that cannot be read should be named in the error");
    }
}
