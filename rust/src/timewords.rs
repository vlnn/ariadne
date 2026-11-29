use chrono::{Duration, NaiveDateTime, Timelike};

const MOST_WORDS: usize = 4;
pub const NEEDS_TEXT: &str = "Type what you were doing before the time";

#[derive(Debug, PartialEq)]
pub struct Typed {
    pub line: String,
    pub at: Option<NaiveDateTime>,
    pub problem: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stretch {
    pub length: Duration,
    pub to_the_second: bool,
}

fn unit_seconds(unit: &str) -> Option<i64> {
    match unit {
        "h" | "hr" | "hrs" | "hour" | "hours" => Some(3600),
        "m" | "min" | "mins" | "minute" | "minutes" => Some(60),
        "s" | "sec" | "secs" | "second" | "seconds" => Some(1),
        _ => None,
    }
}

fn split_number(text: &str) -> Option<(i64, &str)> {
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    let number = text[..digits].parse().ok()?;
    Some((number, &text[digits..]))
}

fn split_unit(text: &str) -> (&str, &str) {
    let letters = text.chars().take_while(char::is_ascii_alphabetic).count();
    text.split_at(letters)
}

fn seconds_of(mut text: &str, bare: bool) -> Option<Stretch> {
    let mut total = 0;
    let mut smallest = i64::MAX;
    while !text.is_empty() {
        let (number, after) = split_number(text)?;
        let (unit, rest) = split_unit(after);
        let size = if unit.is_empty() && rest.is_empty() && bare { Some(60) } else { unit_seconds(&unit.to_lowercase()) }?;
        if size >= smallest {
            return None;
        }
        smallest = size;
        total += number * size;
        text = rest;
    }
    (total > 0).then_some(Stretch { length: Duration::seconds(total), to_the_second: smallest == 1 })
}

pub fn stretch(phrase: &str, sign: char, bare: bool) -> Option<Stretch> {
    let packed: String = phrase.strip_prefix(sign)?.split_whitespace().collect();
    seconds_of(&packed, bare)
}

pub fn span(phrase: &str, sign: char, bare: bool) -> Option<Duration> {
    stretch(phrase, sign, bare).filter(|found| !found.to_the_second).map(|found| found.length)
}

pub fn ahead(words: &[&str], sign: char) -> Option<(Stretch, usize)> {
    let most = MOST_WORDS.min(words.len());
    (1..=most).rev().find_map(|taken| stretch(&words[..taken].join(" "), sign, true).map(|found| (found, taken)))
}

fn leading(words: &[&str], sign: char) -> Option<(Duration, usize)> {
    ahead(words, sign).filter(|(found, _)| !found.to_the_second).map(|(found, taken)| (found.length, taken))
}

fn trailing(words: &[&str], sign: char) -> Option<(Duration, usize)> {
    let most = MOST_WORDS.min(words.len().saturating_sub(1));
    (1..=most).rev().find_map(|taken| span(&words[words.len() - taken..].join(" "), sign, false).map(|length| (length, taken)))
}

pub fn clock(word: &str, now: NaiveDateTime) -> Option<NaiveDateTime> {
    let (hours, minutes) = word.split_once(':')?;
    let well_formed = (1..=2).contains(&hours.len()) && minutes.len() == 2;
    let (hours, minutes): (u32, u32) = (hours.parse().ok()?, minutes.parse().ok()?);
    now.date().and_hms_opt(hours, minutes, 0).filter(|_| well_formed)
}

fn started<'a>(words: &'a [&'a str], now: NaiveDateTime) -> Option<(NaiveDateTime, &'a [&'a str])> {
    if let Some((length, taken)) = leading(words, '-') {
        return Some((now - length, &words[taken..]));
    }
    if let Some(at) = words.last().filter(|_| words.len() > 1).and_then(|word| clock(word, now)) {
        return Some((at, &words[..words.len() - 1]));
    }
    trailing(words, '-').map(|(length, taken)| (now - length, &words[..words.len() - taken]))
}

fn to_the_minute(moment: NaiveDateTime) -> NaiveDateTime {
    moment.with_second(0).and_then(|moment| moment.with_nanosecond(0)).unwrap_or(moment)
}

fn plain(line: String) -> Typed {
    Typed { line, at: None, problem: String::new() }
}

pub fn parse(text: &str, now: NaiveDateTime) -> Typed {
    let words: Vec<&str> = text.split_whitespace().collect();
    let Some((at, rest)) = started(&words, now) else {
        let alone = words.len() == 1 && (clock(words[0], now).is_some() || span(words[0], '-', false).is_some());
        return if alone { Typed { line: String::new(), at: None, problem: NEEDS_TEXT.into() } } else { plain(words.join(" ")) };
    };
    let line = rest.join(" ");
    if line.is_empty() {
        return Typed { line, at: Some(at), problem: NEEDS_TEXT.into() };
    }
    if at > now {
        let problem = format!("{} has not happened yet · a time first makes a reminder", at.format("%H:%M"));
        return Typed { line, at: Some(at), problem };
    }
    Typed { line, at: Some(to_the_minute(at)), problem: String::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M").unwrap()
    }

    const NOW: &str = "2026-11-29T15:00";

    #[test]
    fn reads_spans() {
        for (phrase, bare, minutes) in [
            ("-15m", false, Some(15)),
            ("-15 min", false, Some(15)),
            ("-2h", false, Some(120)),
            ("-1h30m", false, Some(90)),
            ("-1 hour 30 min", false, Some(90)),
            ("-1h30", true, Some(90)),
            ("-15", true, Some(15)),
            ("-15", false, None),
            ("-0m", false, None),
            ("-m", false, None),
            ("-30m1h", false, None),
            ("+15m", false, None),
            ("-15x", false, None),
        ] {
            assert_eq!(span(phrase, '-', bare), minutes.map(Duration::minutes), "span({phrase:?}, bare {bare}) should be {minutes:?} minutes");
        }
    }

    #[test]
    fn reads_stretches_to_the_second_for_reminders() {
        for (phrase, seconds, exact) in [("+30s", Some(30), true), ("+1m30s", Some(90), true), ("+30 sec", Some(30), true), ("+15", Some(900), false), ("+2 hours", Some(7200), false), ("+1h30m", Some(5400), false), ("+s", None, false), ("+30s1m", None, false)] {
            let expected = seconds.map(|seconds| Stretch { length: Duration::seconds(seconds), to_the_second: exact });
            assert_eq!(stretch(phrase, '+', true), expected, "stretch({phrase:?}) should be {seconds:?} seconds, to the second {exact}");
        }
        assert_eq!(span("-30s", '-', false), None, "a backfill span should stay in whole minutes");
    }

    #[test]
    fn finds_the_longest_stretch_at_the_start() {
        for (words, seconds, taken) in [(vec!["+15", "tea"], 900, 1), (vec!["+1", "hour", "30", "min", "call"], 5400, 4), (vec!["+15", "min", "stop"], 900, 2)] {
            let found = ahead(&words, '+').map(|(found, taken)| (found.length.num_seconds(), taken));
            assert_eq!(found, Some((seconds, taken)), "ahead({words:?}) should take {taken} words for {seconds} seconds");
        }
        assert_eq!(ahead(&["tea", "+15"], '+'), None, "a stretch that is not first should not count");
    }

    #[test]
    fn takes_a_time_from_either_end_of_the_line() {
        for (text, line, start) in [
            ("mail 14:30", "mail", Some("2026-11-29T14:30")),
            ("coffee -20m", "coffee", Some("2026-11-29T14:40")),
            ("-20 coffee", "coffee", Some("2026-11-29T14:40")),
            ("-1 h 30 min long lunch", "long lunch", Some("2026-11-29T13:30")),
            ("fix tap #home 9:05", "fix tap #home", Some("2026-11-29T09:05")),
            ("review pr 212", "review pr 212", None),
            ("ratio 16:9 rule", "ratio 16:9 rule", None),
            ("meet at 25:00", "meet at 25:00", None),
            ("", "", None),
        ] {
            let typed = parse(text, at(NOW));
            assert_eq!((typed.line.as_str(), typed.at, typed.problem.as_str()), (line, start.map(at), ""), "parse({text:?}) should read line {line:?} and start {start:?}");
        }
    }

    #[test]
    fn refuses_a_time_without_text_or_in_the_future() {
        assert_eq!(parse("14:30", at(NOW)).problem, NEEDS_TEXT, "a time alone should ask for the text");
        assert_eq!(parse("-20m", at(NOW)).problem, NEEDS_TEXT, "a span alone should ask for the text");
        let future = parse("mail 18:00", at(NOW));
        assert_eq!((future.line.as_str(), future.problem.as_str()), ("mail", "18:00 has not happened yet · a time first makes a reminder"), "a start in the future should be refused");
    }
}
