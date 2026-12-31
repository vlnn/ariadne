use crate::journal::to_the_minute;
use chrono::{Duration, NaiveDateTime};
use serde_json::Value;
use std::fs;

pub const SETTING: &str = "daybook_program";
const GIVEN: &str = "ariadne_observed";
const MOMENT: &str = "%Y-%m-%dT%H:%M:%S";
const SHORTEST_PART_MINUTES: i64 = 5;
const AWAY: &str = "break";

#[derive(Debug, Clone, PartialEq)]
pub struct Stretch {
    pub start: NaiveDateTime,
    pub end: NaiveDateTime,
    pub what: String,
    pub name: String,
    pub away: bool,
}

impl Stretch {
    pub fn told(&self) -> String {
        let length = crate::clock::hm(self.end - self.start);
        format!("{}\nseen by daybook: {} – {} · {length}", self.what, self.start.format("%-d %b %H:%M"), self.end.format("%H:%M"))
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Seen {
    #[default]
    Unknown,
    Given(Vec<Stretch>),
    Daybook(String),
}

fn at_home(path: &str) -> String {
    match (path.strip_prefix("~/"), std::env::var("HOME")) {
        (Some(rest), Ok(home)) => format!("{home}/{rest}"),
        _ => path.to_string(),
    }
}

impl Seen {
    pub fn from_env() -> Seen {
        let set = |name: &str| std::env::var(name).ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty());
        match (set(GIVEN), set(SETTING)) {
            (Some(path), _) => Seen::Given(read(&fs::read_to_string(path).unwrap_or_default())),
            (None, Some(program)) => Seen::Daybook(at_home(&program)),
            (None, None) => Seen::Unknown,
        }
    }

    pub fn is_known(&self) -> bool {
        *self != Seen::Unknown
    }

    pub fn between(&self, since: NaiveDateTime, until: NaiveDateTime) -> Vec<Stretch> {
        let found = match self {
            Seen::Unknown => Vec::new(),
            Seen::Given(stretches) => stretches.clone(),
            Seen::Daybook(program) => asked(program, since, until),
        };
        within(&found, since, until)
    }
}

// daybook answers from its own database, so nothing it saw is kept here as well
fn asked(program: &str, since: NaiveDateTime, until: NaiveDateTime) -> Vec<Stretch> {
    let moment = |at: NaiveDateTime| at.format(MOMENT).to_string();
    let answer = crate::system::run(program, &["segments", "--from", &moment(since), "--to", &moment(until)]);
    answer.map_or_else(Vec::new, |output| read(&String::from_utf8_lossy(&output.stdout)))
}

// what cannot be in a part of a split: its commas, and the marks a line links by
fn plain(name: &str) -> String {
    let kept: String = name.chars().map(|letter| if letter.is_alphanumeric() || "._-".contains(letter) { letter } else { ' ' }).collect();
    crate::journal::tidy(&kept)
}

fn stretch(seen: &Value) -> Option<Stretch> {
    let text = |key: &str| seen[key].as_str().filter(|text| !text.is_empty());
    let moment = |key: &str| NaiveDateTime::parse_from_str(text(key)?, MOMENT).ok();
    let away = text("kind") == Some("away");
    let name = if away { AWAY.to_string() } else { plain(text("task").or(text("short"))?) };
    Some(Stretch { start: moment("start")?, end: moment("end")?, what: text("what").unwrap_or(&name).to_string(), name, away }).filter(|stretch| stretch.end > stretch.start && !stretch.name.is_empty())
}

pub fn read(answer: &str) -> Vec<Stretch> {
    let parsed: Value = serde_json::from_str(answer).unwrap_or_default();
    let mut found: Vec<Stretch> = parsed["segments"].as_array().map_or_else(Vec::new, |seen| seen.iter().filter_map(stretch).collect());
    found.sort_by_key(|stretch| stretch.start);
    found
}

pub fn within(stretches: &[Stretch], since: NaiveDateTime, until: NaiveDateTime) -> Vec<Stretch> {
    let clipped = |stretch: &Stretch| Stretch { start: stretch.start.max(since), end: stretch.end.min(until), ..stretch.clone() };
    stretches.iter().filter(|stretch| stretch.end > since && stretch.start < until).map(clipped).collect()
}

type Start = (NaiveDateTime, String);

// time nothing was seen in is time away from the computer
fn starts(stretches: &[Stretch], since: NaiveDateTime, now: NaiveDateTime) -> Vec<Start> {
    let mut found = Vec::new();
    let mut covered = since;
    let unseen_until = |found: &mut Vec<Start>, covered: NaiveDateTime, next: NaiveDateTime| {
        if to_the_minute(next) > to_the_minute(covered) {
            found.push((to_the_minute(covered), AWAY.to_string()));
        }
    };
    for stretch in stretches {
        unseen_until(&mut found, covered, stretch.start);
        found.push((to_the_minute(stretch.start), stretch.name.clone()));
        covered = covered.max(stretch.end);
    }
    unseen_until(&mut found, covered, now);
    found
}

fn merged(starts: Vec<Start>) -> Vec<Start> {
    let mut kept: Vec<Start> = Vec::new();
    for (at, name) in starts {
        match kept.last_mut() {
            Some(last) if last.0 == at => *last = (at, name),
            Some((_, last)) if last.to_lowercase() == name.to_lowercase() => {}
            _ => kept.push((at, name)),
        }
    }
    kept
}

// a part too short to be worth a line of its own goes to the part before it
fn without_short_parts(starts: Vec<Start>, now: NaiveDateTime) -> Vec<Start> {
    let ends: Vec<NaiveDateTime> = starts.iter().skip(1).map(|(at, _)| *at).chain([now]).collect();
    let long_enough = |index: usize| ends[index] - starts[index].0 >= Duration::minutes(SHORTEST_PART_MINUTES);
    let first = starts.first().map(|(at, _)| *at);
    let kept: Vec<Start> = starts.iter().enumerate().filter(|(index, _)| long_enough(*index)).map(|(_, start)| start.clone()).collect();
    kept.into_iter().enumerate().map(|(index, (at, name))| (if index == 0 { first.unwrap_or(at) } else { at }, name)).collect()
}

pub fn parts(stretches: &[Stretch], since: NaiveDateTime, now: NaiveDateTime) -> Vec<Start> {
    let seen = within(stretches, since, now);
    if seen.iter().all(|stretch| stretch.away) {
        return Vec::new();
    }
    merged(without_short_parts(merged(starts(&seen, since, now)), now))
}

// the line a split is typed as: every part but the last with its minutes, the last one keeps running
pub fn split_line(stretches: &[Stretch], since: NaiveDateTime, now: NaiveDateTime) -> Option<String> {
    let parts = parts(stretches, since, now);
    let ends = parts.iter().skip(1).map(|(at, _)| Some(*at)).chain([None]);
    let told: Vec<String> = parts.iter().zip(ends).map(|((at, name), end)| end.map_or_else(|| name.clone(), |end| format!("{name} {}", (end - *at).num_minutes()))).collect();
    Some(told.join(", ")).filter(|line| !line.is_empty())
}

#[cfg(test)]
pub mod fixtures {
    use super::*;

    pub fn moment(clock: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(&format!("2026-11-29T{clock}:00"), MOMENT).unwrap()
    }

    pub fn saw(from: &str, to: &str, name: &str) -> Stretch {
        Stretch { start: moment(from), end: moment(to), what: format!("{name} · window"), name: name.to_string(), away: name == AWAY }
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{moment, saw};
    use super::*;

    const ANSWER: &str = r#"{"segments": [
        {"start": "2026-11-29T13:40:00", "end": "2026-11-29T14:10:00", "kind": "work", "what": "Editor · shed@main · plan.md", "short": "Editor shed", "task": null, "area": null},
        {"start": "2026-11-29T13:00:00", "end": "2026-11-29T13:40:00", "kind": "away", "what": "away", "short": "away", "task": null, "area": null},
        {"start": "2026-11-29T14:10:00", "end": "2026-11-29T15:00:00", "kind": "work", "what": "Browser · example.org", "short": "Browser example.org", "task": "Fix the tap, at last", "area": "home"},
        {"start": "2026-11-29T15:00:00", "end": "2026-11-29T15:00:00", "kind": "work", "what": "nothing", "short": "nothing"},
        {"start": "soon", "end": "later", "kind": "work", "what": "broken", "short": "broken"}
    ]}"#;

    #[test]
    fn reads_what_daybook_saw_in_order_and_names_each_stretch() {
        let read = read(ANSWER);
        let shown: Vec<(String, &str, &str, bool)> = read.iter().map(|stretch| (stretch.start.format("%H:%M").to_string(), stretch.name.as_str(), stretch.what.as_str(), stretch.away)).collect();
        let expected = [("13:00".to_string(), "break", "away", true), ("13:40".to_string(), "Editor shed", "Editor · shed@main · plan.md", false), ("14:10".to_string(), "Fix the tap at last", "Browser · example.org", false)];
        assert_eq!(shown, expected, "stretches should come in order, named by their task or else shortly, with empty and unreadable ones left out");
        for answer in ["", "not json", "{}", r#"{"segments": 3}"#] {
            assert_eq!(read_len(answer), 0, "{answer:?} should read as nothing seen");
        }
    }

    fn read_len(answer: &str) -> usize {
        read(answer).len()
    }

    #[test]
    fn a_stretch_tells_what_was_seen_and_for_how_long() {
        assert_eq!(saw("13:20", "14:10", "mail").told(), "mail · window\nseen by daybook: 29 Nov 13:20 – 14:10 · 0:50", "a stretch should tell its window, its times and its length");
    }

    #[test]
    fn a_name_keeps_nothing_a_split_or_a_link_would_trip_over() {
        for (name, expected) in [("Fix: the tap, at last", "Fix the tap at last"), ("#home ^shed @work", "home shed work"), ("docs.rs  v0.38-rc_1", "docs.rs v0.38-rc_1"), (", ,", "")] {
            assert_eq!(plain(name), expected, "{name:?} should be typed as {expected:?}");
        }
    }

    #[test]
    fn only_what_falls_in_the_window_is_kept_and_clipped_to_it() {
        let seen = [saw("09:00", "10:00", "mail"), saw("10:00", "11:00", "editor"), saw("11:00", "12:00", "browser")];
        let kept: Vec<(String, String)> = within(&seen, moment("09:30"), moment("11:00")).iter().map(|stretch| (stretch.start.format("%H:%M").to_string(), stretch.end.format("%H:%M").to_string())).collect();
        assert_eq!(kept, [("09:30".to_string(), "10:00".to_string()), ("10:00".to_string(), "11:00".to_string())], "a stretch should be cut at the window's ends and dropped when it only touches them");
    }

    #[test]
    fn a_source_gives_what_it_holds_and_an_unknown_one_nothing() {
        let given = Seen::Given(vec![saw("13:00", "14:00", "mail")]);
        assert_eq!(given.between(moment("13:30"), moment("15:00")).len(), 1, "given stretches should be read like daybook's");
        assert_eq!(Seen::Unknown.between(moment("13:00"), moment("15:00")), Vec::new(), "without a source nothing was seen");
        assert_eq!(Seen::Daybook("daybook".into()).between(moment("13:00"), moment("15:00")), Vec::new(), "under test no program is asked");
        assert!(given.is_known() && !Seen::Unknown.is_known(), "only a set source is known");
    }

    #[test]
    fn the_gap_is_laid_out_as_a_split_line() {
        let cases: [(&[Stretch], &str, Option<&str>); 11] = [
            (&[saw("13:00", "13:40", "mail"), saw("13:40", "14:20", "editor")], "time since the last thing seen should be a break that keeps running", Some("mail 40, editor 40, break")),
            (&[saw("13:00", "14:00", "mail"), saw("14:00", "14:58", "editor")], "a moment since the last thing seen should not be a part", Some("mail 60, editor")),
            (&[saw("13:00", "13:20", "mail"), saw("13:20", "14:30", "editor shed"), saw("14:30", "15:00", "browser")], "a part for each thing seen, the last without a length", Some("mail 20, editor shed 70, browser")),
            (&[saw("13:00", "13:20", "mail"), saw("13:20", "13:22", "chat"), saw("13:22", "14:00", "Mail"), saw("14:00", "15:00", "editor")], "a glance elsewhere should not cut a part in two", Some("mail 60, editor")),
            (&[saw("13:00", "13:45", "break"), saw("13:45", "15:00", "editor")], "time away should be a break", Some("break 45, editor")),
            (&[saw("13:30", "14:00", "mail"), saw("14:20", "15:00", "editor")], "time nothing was seen in should be a break", Some("break 30, mail 30, break 20, editor")),
            (&[saw("13:00", "13:03", "chat"), saw("13:03", "15:00", "editor")], "a short first part should go to the next one", Some("editor")),
            (&[saw("12:00", "14:00", "mail"), saw("14:00", "16:00", "editor")], "only the gap should be laid out", Some("mail 60, editor")),
            (&[saw("13:00", "15:00", "editor")], "one thing seen should be a plain line", Some("editor")),
            (&[saw("13:00", "15:00", "break")], "a gap spent away should offer nothing", None),
            (&[], "nothing seen should offer nothing", None),
        ];
        for (seen, why, expected) in cases {
            assert_eq!(split_line(seen, moment("13:00"), moment("15:00")).as_deref(), expected, "{why}");
        }
    }

    #[test]
    fn the_line_laid_out_is_one_the_split_reads_back() {
        let seen = [saw("13:00", "13:20", "mail"), saw("13:20", "14:30", "editor shed 2"), saw("14:30", "15:00", "browser")];
        let line = split_line(&seen, moment("13:00"), moment("15:00")).unwrap();
        let read = crate::gaps::split(&line).unwrap();
        let shown: Vec<(&str, Option<i64>)> = read.iter().map(|part| (part.line.as_str(), part.length.map(|length| length.num_minutes()))).collect();
        assert_eq!(shown, [("mail", Some(20)), ("editor shed 2", Some(70)), ("browser", None)], "the split should read the parts and lengths the line was laid out from");
    }
}
