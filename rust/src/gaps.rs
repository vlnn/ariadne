use crate::clock::{clock_time, hm};
use crate::days::Window;
use crate::journal::Journal;
use crate::timewords::span;
use chrono::{Duration, NaiveDateTime};
use std::fs;
use std::path::{Path, PathBuf};

const FIRST_STEP_MINUTES: i64 = 15;
const FRESH_SECONDS: u64 = 60;
const DISPLAY_ON: &str = "Display is turned on";
const REFRESH: &str = "pmset -g log | grep 'Display is turned on' | tail -n 50 > \"$1.$$\" && mv -f \"$1.$$\" \"$1\"";

#[derive(Debug, PartialEq)]
pub struct Part {
    pub line: String,
    pub length: Option<Duration>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Power {
    #[default]
    Unknown,
    Lines(Vec<String>),
    System,
}

impl Power {
    pub fn from_env() -> Power {
        match std::env::var("ariadne_power_log").ok().filter(|path| !path.is_empty()) {
            Some(path) => Power::Lines(fs::read_to_string(path).unwrap_or_default().lines().map(str::to_string).collect()),
            None => Power::System,
        }
    }
}

fn turned_on(line: &str) -> Option<NaiveDateTime> {
    let stamp = line.get(..19).filter(|_| line.contains(DISPLAY_ON))?;
    NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d %H:%M:%S").ok().map(crate::journal::to_the_minute)
}

pub fn display_on(lines: &[String], since: NaiveDateTime, now: NaiveDateTime) -> Option<NaiveDateTime> {
    lines.iter().filter_map(|line| turned_on(line)).filter(|moment| since < *moment && *moment < now).last()
}

fn kept_log() -> PathBuf {
    std::env::var_os("alfred_workflow_cache").map_or_else(std::env::temp_dir, PathBuf::from).join("ariadne-display-on")
}

fn is_fresh(path: &Path) -> bool {
    let age = fs::metadata(path).and_then(|kept| kept.modified()).ok().and_then(|written| written.elapsed().ok());
    age.is_some_and(|age| age.as_secs() < FRESH_SECONDS)
}

fn kept_lines(kept: &Path) -> Vec<String> {
    fs::read_to_string(kept).unwrap_or_default().lines().map(str::to_string).collect()
}

// rewriting the kept lines makes them fresh, so the keystrokes typed while pmset runs do not start it again
fn claims_refresh(kept: &Path) -> bool {
    !is_fresh(kept) && fs::write(kept, kept_lines(kept).join("\n")).is_ok()
}

// pmset reads the whole power log, which takes seconds: nothing waits for it, the next reading finds what it wrote
fn refresh_behind(kept: &Path) {
    if claims_refresh(kept) {
        crate::system::start("/bin/sh", &["-c", REFRESH, "ariadne", &kept.to_string_lossy()]);
    }
}

fn system_lines() -> Vec<String> {
    let kept = kept_log();
    refresh_behind(&kept);
    kept_lines(&kept)
}

pub fn warm(power: &Power) {
    if *power == Power::System {
        refresh_behind(&kept_log());
    }
}

pub fn woke(power: &Power, since: NaiveDateTime, now: NaiveDateTime) -> Option<NaiveDateTime> {
    match power {
        Power::Unknown => None,
        Power::Lines(lines) => display_on(lines, since, now),
        Power::System => display_on(&system_lines(), since, now),
    }
}

pub fn since(journal: &Journal, today: Window, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let last = journal.transitions.iter().rev().find(|change| change.at <= now)?;
    let long_enough = now - last.at >= Duration::minutes(FIRST_STEP_MINUTES);
    (last.target.is_stop() && last.at >= today.since && long_enough).then_some(last.at)
}

fn part(text: &str, is_last: bool) -> Option<Part> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let length = words.last().filter(|_| !is_last && words.len() > 1).and_then(|word| span(&format!("-{word}"), '-', true));
    let named = if length.is_some() { &words[..words.len() - 1] } else { &words[..] };
    (!named.is_empty() && (is_last || length.is_some())).then(|| Part { line: named.join(" "), length })
}

pub fn split(text: &str) -> Option<Vec<Part>> {
    let pieces: Vec<&str> = text.split(',').collect();
    if pieces.len() < 2 {
        return None;
    }
    pieces.iter().enumerate().map(|(index, piece)| part(piece, index + 1 == pieces.len())).collect()
}

pub fn claim(parts: &[Part], since: NaiveDateTime, now: NaiveDateTime) -> Result<Vec<(NaiveDateTime, String)>, String> {
    let wanted = parts.iter().filter_map(|part| part.length).fold(Duration::zero(), |total, length| total + length);
    if wanted > now - since {
        return Err(format!("{} of parts is more than the {} gap", hm(wanted), hm(now - since)));
    }
    let mut at = since;
    let mut starts = Vec::new();
    for part in parts {
        starts.push((at, part.line.clone()));
        at += part.length.unwrap_or_else(Duration::zero);
    }
    Ok(starts)
}

pub fn described(starts: &[(NaiveDateTime, String)]) -> String {
    let ends = starts.iter().skip(1).map(|(at, _)| Some(*at)).chain([None]);
    let parts = starts.iter().zip(ends).map(|((at, line), end)| match end {
        Some(end) => format!("{line} {}–{}", clock_time(*at), clock_time(end)),
        None => format!("{line} from {}", clock_time(*at)),
    });
    parts.collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_last_time_the_display_came_on_inside_the_gap() {
        let log: Vec<String> = [
            "2026-11-29 09:58:10 +0100 Notification        \tDisplay is turned on",
            "2026-11-29 10:41:59 +0100 Notification        \tDisplay is turned off",
            "2026-11-29 10:42:37 +0100 Notification        \tDisplay is turned on",
            "2026-11-29 11:05:00 +0100 Notification        \tDisplay is turned on",
            "not a log line Display is turned on",
        ].iter().map(|line| line.to_string()).collect();
        let moment = |text: &str| NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M").unwrap();
        for (since, now, expected) in [("2026-11-29T10:30", "2026-11-29T11:00", Some("2026-11-29T10:42")), ("2026-11-29T10:45", "2026-11-29T11:00", None), ("2026-11-29T09:00", "2026-11-29T12:00", Some("2026-11-29T11:05")), ("2026-11-29T10:42", "2026-11-29T11:00", None)] {
            assert_eq!(display_on(&log, moment(since), moment(now)), expected.map(moment), "a gap from {since} to {now} should find the display on at {expected:?}");
        }
        assert_eq!(woke(&Power::Unknown, moment("2026-11-29T10:30"), moment("2026-11-29T11:00")), None, "without a power log nothing should be claimed");
        assert_eq!(woke(&Power::Lines(log), moment("2026-11-29T10:30"), moment("2026-11-29T11:00")), Some(moment("2026-11-29T10:42")), "given lines should be read like the system's");
    }
    fn kept_since(name: &str, age: u64) -> PathBuf {
        let kept = std::env::temp_dir().join(format!("ariadne-test-kept-{name}-{}", crate::store::millis_now()));
        fs::write(&kept, "2026-11-29 10:42:37 +0100 Notification        \tDisplay is turned on\n").unwrap();
        let written = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
        fs::File::options().write(true).open(&kept).and_then(|file| file.set_modified(written)).unwrap();
        kept
    }

    #[test]
    fn stale_lines_are_still_read() {
        let kept = kept_since("read", 600);
        assert_eq!(kept_lines(&kept).len(), 1, "lines kept ten minutes ago should be read without waiting for new ones");
    }

    #[test]
    fn only_stale_lines_are_refreshed_and_only_once() {
        for (age, expected) in [(5, false), (600, true)] {
            let kept = kept_since(&format!("claim-{age}"), age);
            assert_eq!(claims_refresh(&kept), expected, "lines kept {age}s ago should be refreshed: {expected}");
            assert!(!claims_refresh(&kept), "a refresh under way should not be started again");
            assert_eq!(kept_lines(&kept).len(), 1, "claiming a refresh should keep the lines there are");
        }
    }

    use crate::days;
    use crate::journal::fixtures::{at, journal, line};
    use crate::journal::Target;

    fn today() -> Window {
        days::today(at("12:00"), Duration::zero())
    }

    #[test]
    fn a_gap_is_time_since_todays_last_stop_once_it_is_long_enough() {
        let stopped = journal(&[("09:00", line("mail")), ("10:30", Target::Stop)]);
        for (now, expected) in [("10:40", None), ("10:45", Some(at("10:30"))), ("12:00", Some(at("10:30")))] {
            assert_eq!(since(&stopped, today(), at(now)), expected, "at {now} the gap should be {expected:?}");
        }
        let running = journal(&[("09:00", line("mail"))]);
        assert_eq!(since(&running, today(), at("12:00")), None, "a running task leaves no gap");
        assert_eq!(since(&journal(&[]), today(), at("12:00")), None, "an empty journal has no gap");
        let tomorrow = days::today(at("12:00") + Duration::days(1), Duration::zero());
        assert_eq!(since(&stopped, tomorrow, at("12:00") + Duration::days(1)), None, "a gap does not carry over to the next day");
    }

    #[test]
    fn splits_a_line_at_commas_with_a_length_on_all_but_the_last() {
        let parts = split("lunch 30, hallway chat 1h, review pr 212").unwrap();
        let expected = [("lunch", Some(30)), ("hallway chat", Some(60)), ("review pr 212", None)];
        let shown: Vec<(&str, Option<i64>)> = parts.iter().map(|part| (part.line.as_str(), part.length.map(|length| length.num_minutes()))).collect();
        assert_eq!(shown, expected, "split should read a length off every part but the last");
        for text in ["no commas here", "lunch, review", "30, review", "lunch 30,"] {
            assert_eq!(split(text), None, "{text:?} should not be a split");
        }
    }

    #[test]
    fn claims_fill_the_gap_in_order_and_the_last_part_keeps_running() {
        let parts = split("lunch 30, chat 25, review").unwrap();
        let starts = claim(&parts, at("12:45"), at("13:50")).unwrap();
        assert_eq!(described(&starts), "lunch 12:45–13:15, chat 13:15–13:40, review from 13:40", "the claim should lay the parts end to end");
        let too_long = claim(&split("standup 1h, design").unwrap(), at("10:30"), at("11:10"));
        assert_eq!(too_long, Err("1:00 of parts is more than the 0:40 gap".to_string()), "parts longer than the gap should be refused");
    }
}
