use crate::clock::{clock_time, hm};
use crate::days::Window;
use crate::journal::Journal;
use crate::timewords::span;
use chrono::{Duration, NaiveDateTime};

const FIRST_STEP_MINUTES: i64 = 15;

#[derive(Debug, PartialEq)]
pub struct Part {
    pub line: String,
    pub length: Option<Duration>,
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
