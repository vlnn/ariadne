use crate::timewords;
use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};

const WEEK: [u32; 7] = [0, 1, 2, 3, 4, 5, 6];
const WEEKDAYS: [u32; 5] = [0, 1, 2, 3, 4];
const WEEKENDS: [u32; 2] = [5, 6];
const SHORT: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const LONG: [(&str, u32); 10] = [("monday", 0), ("tues", 1), ("tuesday", 1), ("wednesday", 2), ("thur", 3), ("thurs", 3), ("thursday", 3), ("friday", 4), ("saturday", 5), ("sunday", 6)];
const GROUPS: [(&str, &[u32]); 3] = [("daily", &WEEK), ("weekdays", &WEEKDAYS), ("weekends", &WEEKENDS)];

#[derive(Debug, Clone, PartialEq)]
pub enum Rule {
    Once,
    Daily,
    Days(Vec<u32>),
    Every(i64),
}

impl Rule {
    pub fn repeats(&self) -> bool {
        *self != Rule::Once
    }
}

pub struct Repeat {
    pub rule: Rule,
    pub first: NaiveDateTime,
    pub taken: usize,
}

pub fn encode(rule: &Rule) -> String {
    match rule {
        Rule::Once => String::new(),
        Rule::Daily => "daily".to_string(),
        Rule::Days(days) => format!("days:{}", days.iter().map(u32::to_string).collect::<Vec<_>>().join(",")),
        Rule::Every(seconds) => format!("every:{seconds}"),
    }
}

fn listed_days(text: &str) -> Option<Rule> {
    let days: Option<Vec<u32>> = text.split(',').map(|day| day.parse().ok().filter(|day| *day < 7)).collect();
    days.filter(|days| !days.is_empty()).map(Rule::Days)
}

pub fn decode(text: &str) -> Rule {
    let found = match text.split_once(':') {
        Some(("days", days)) => listed_days(days),
        Some(("every", seconds)) => seconds.parse().ok().filter(|seconds| *seconds > 0).map(Rule::Every),
        _ => (text == "daily").then_some(Rule::Daily),
    };
    found.unwrap_or(Rule::Once)
}

fn digits(text: &str, most: usize) -> Option<u32> {
    let plain = !text.is_empty() && text.len() <= most && text.chars().all(|letter| letter.is_ascii_digit());
    text.parse().ok().filter(|_| plain)
}

fn clock(word: &str) -> Option<NaiveTime> {
    let (hours, minutes) = word.split_once(':')?;
    NaiveTime::from_hms_opt(digits(hours, 2)?, digits(minutes, 2).filter(|_| minutes.len() == 2)?, 0)
}

fn meridiem(word: &str) -> Option<NaiveTime> {
    let lowered = word.to_lowercase();
    let (time, afternoon) = lowered.strip_suffix("pm").map(|time| (time, true)).or_else(|| lowered.strip_suffix("am").map(|time| (time, false)))?;
    let (hours, minutes) = time.split_once(':').map_or((time, None), |(hours, minutes)| (hours, Some(minutes)));
    let hour = digits(hours, 2).filter(|hour| (1..=12).contains(hour))? % 12 + if afternoon { 12 } else { 0 };
    let minute = minutes.map_or(Some(0), |minutes| digits(minutes, 2).filter(|_| minutes.len() == 2))?;
    NaiveTime::from_hms_opt(hour, minute, 0)
}

pub fn wall(word: &str) -> Option<NaiveTime> {
    clock(word).or_else(|| meridiem(word))
}

pub fn next_at(moment: NaiveTime, now: NaiveDateTime) -> NaiveDateTime {
    let today = now.date().and_time(moment);
    if today > now {
        today
    } else {
        today + Duration::days(1)
    }
}

fn day_number(name: &str) -> Option<u32> {
    let short = SHORT.iter().position(|short| *short == name).map(|number| number as u32);
    short.or_else(|| LONG.iter().find(|(long, _)| *long == name).map(|(_, number)| *number))
}

pub fn on_days(word: &str) -> Option<Vec<u32>> {
    let lowered = word.to_lowercase();
    if let Some((_, days)) = GROUPS.iter().find(|(name, _)| *name == lowered) {
        return Some(days.to_vec());
    }
    let named: Option<Vec<u32>> = lowered.split([',', '+']).filter(|part| !part.is_empty()).map(day_number).collect();
    let mut days = named.filter(|days| !days.is_empty())?;
    days.sort_unstable();
    days.dedup();
    Some(days)
}

fn calendar(words: &[&str]) -> Option<(Vec<u32>, NaiveTime, usize)> {
    let named: Vec<Vec<u32>> = words.iter().map_while(|word| on_days(word)).collect();
    let moment = words.get(named.len()).filter(|_| !named.is_empty()).and_then(|word| wall(word))?;
    let mut days: Vec<u32> = named.concat();
    days.sort_unstable();
    days.dedup();
    Some((days, moment, named.len() + 1))
}

fn calendar_rule(days: Vec<u32>) -> Rule {
    if days == WEEK {
        Rule::Daily
    } else {
        Rule::Days(days)
    }
}

fn weekday(moment: NaiveDateTime) -> u32 {
    moment.weekday().num_days_from_monday()
}

fn first_on(days: &[u32], moment: NaiveTime, now: NaiveDateTime) -> Option<NaiveDateTime> {
    (0..8).map(|ahead| (now.date() + Duration::days(ahead)).and_time(moment)).find(|candidate| *candidate > now && days.contains(&weekday(*candidate)))
}

fn on_the_second(moment: NaiveDateTime) -> NaiveDateTime {
    moment.with_nanosecond(0).unwrap_or(moment)
}

pub fn landing(now: NaiveDateTime, found: timewords::Stretch) -> NaiveDateTime {
    let at = on_the_second(now + found.length);
    if found.to_the_second {
        at
    } else {
        at.with_second(0).unwrap_or(at)
    }
}

fn interval(words: &[&str], now: NaiveDateTime) -> Option<Repeat> {
    let length = words.get(1).filter(|_| words[0].eq_ignore_ascii_case("every")).map(|word| format!("+{word}"))?;
    let phrase: Vec<&str> = std::iter::once(length.as_str()).chain(words[2..].iter().copied()).collect();
    let (found, taken) = timewords::ahead(&phrase, '+')?;
    Some(Repeat { rule: Rule::Every(found.length.num_seconds()), first: landing(now, found), taken: taken + 1 })
}

fn on_calendar(words: &[&str], now: NaiveDateTime) -> Option<Repeat> {
    let (days, moment, taken) = calendar(words)?;
    let first = first_on(&days, moment, now)?;
    Some(Repeat { rule: calendar_rule(days), first, taken })
}

pub fn parse(words: &[&str], now: NaiveDateTime) -> Option<Repeat> {
    interval(words, now).or_else(|| on_calendar(words, now))
}

fn days_of(rule: &Rule) -> &[u32] {
    match rule {
        Rule::Days(days) => days,
        _ => &WEEK,
    }
}

fn after_steps(at: NaiveDateTime, step: i64, now: NaiveDateTime) -> NaiveDateTime {
    let behind = (now - at).num_seconds().max(0);
    at + Duration::seconds(step * (behind / step + 1))
}

pub fn next_after(rule: &Rule, at: NaiveDateTime, now: NaiveDateTime) -> NaiveDateTime {
    match rule {
        Rule::Every(seconds) => after_steps(at, (*seconds).max(1), now),
        _ => first_on(days_of(rule), at.time(), at.max(now)).unwrap_or(at + Duration::days(7)),
    }
}

fn spoken_days(days: &[u32]) -> String {
    match GROUPS.iter().find(|(_, group)| *group == days) {
        Some((name, _)) => name.to_string(),
        None => days.iter().filter_map(|day| SHORT.get(*day as usize).copied()).collect::<Vec<_>>().join(", "),
    }
}

fn spoken_every(seconds: i64) -> String {
    let parts = [(seconds / 3600, "h"), (seconds % 3600 / 60, "min"), (seconds % 60, "s")];
    let said: Vec<String> = parts.iter().filter(|(amount, _)| *amount > 0).map(|(amount, unit)| format!("{amount} {unit}")).collect();
    format!("every {}", said.join(" "))
}

pub fn describe(rule: &Rule) -> String {
    match rule {
        Rule::Once => String::new(),
        Rule::Every(seconds) => spoken_every(*seconds),
        _ => spoken_days(days_of(rule)),
    }
}

fn number(key: &str, value: i64) -> String {
    format!("<key>{key}</key><integer>{value}</integer>")
}

fn minute_of(at: NaiveDateTime) -> String {
    format!("{}{}", number("Hour", i64::from(at.hour())), number("Minute", i64::from(at.minute())))
}

fn sunday_first(day: u32) -> i64 {
    i64::from((day + 1) % 7)
}

pub fn launchd(rule: &Rule, at: NaiveDateTime) -> String {
    match rule {
        Rule::Every(seconds) => number("StartInterval", *seconds),
        Rule::Days(days) => {
            let each: String = days.iter().map(|day| format!("<dict>{}{}</dict>", number("Weekday", sunday_first(*day)), minute_of(at))).collect();
            format!("<key>StartCalendarInterval</key><array>{each}</array>")
        }
        _ => format!("<key>StartCalendarInterval</key><dict>{}</dict>", minute_of(at)),
    }
}

fn end_of(day: NaiveDate) -> Option<NaiveDateTime> {
    day.checked_add_days(Days::new(1)).map(|next| next.and_time(NaiveTime::MIN))
}

fn coming(day: u32, now: NaiveDateTime) -> NaiveDate {
    now.date() + Duration::days(i64::from((day + 7 - weekday(now)) % 7))
}

pub fn ending(word: &str, now: NaiveDateTime) -> Option<NaiveDateTime> {
    if let Some(moment) = wall(word) {
        return Some(next_at(moment, now));
    }
    if let Ok(day) = NaiveDate::parse_from_str(word, "%Y-%m-%d") {
        return end_of(day);
    }
    let days = on_days(word).filter(|days| days.len() == 1)?;
    end_of(coming(days[0], now))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S").unwrap()
    }

    const MONDAY_AFTERNOON: &str = "2026-11-30T15:00:40";

    fn read(line: &str) -> Option<(Rule, NaiveDateTime, usize)> {
        let words: Vec<&str> = line.split_whitespace().collect();
        parse(&words, at(MONDAY_AFTERNOON)).map(|repeat| (repeat.rule, repeat.first, repeat.taken))
    }

    #[test]
    fn reads_a_time_of_day() {
        for (word, expected) in [("21:00", Some((21, 0))), ("9:05", Some((9, 5))), ("9pm", Some((21, 0))), ("9:30PM", Some((21, 30))), ("12am", Some((0, 0))), ("12pm", Some((12, 0))), ("25:00", None), ("9:5", None), ("13pm", None), ("pm", None), ("16:9x", None), ("soon", None)] {
            let time = expected.and_then(|(hour, minute)| NaiveTime::from_hms_opt(hour, minute, 0));
            assert_eq!(wall(word), time, "wall({word:?}) should be {expected:?}");
        }
    }

    #[test]
    fn a_time_of_day_is_todays_or_tomorrows_when_already_past() {
        let now = at(MONDAY_AFTERNOON);
        assert_eq!(next_at(NaiveTime::from_hms_opt(21, 0, 0).unwrap(), now), at("2026-11-30T21:00:00"), "a time still ahead should be today's");
        assert_eq!(next_at(NaiveTime::from_hms_opt(9, 0, 0).unwrap(), now), at("2026-12-01T09:00:00"), "a time already past should be tomorrow's");
    }

    #[test]
    fn reads_day_words() {
        for (word, expected) in [("daily", Some(vec![0, 1, 2, 3, 4, 5, 6])), ("weekdays", Some(vec![0, 1, 2, 3, 4])), ("weekends", Some(vec![5, 6])), ("mon,thu", Some(vec![0, 3])), ("thu+mon", Some(vec![0, 3])), ("Monday", Some(vec![0])), ("wed", Some(vec![2])), ("mon,xyz", None), ("standup", None), (",", None)] {
            assert_eq!(on_days(word), expected, "on_days({word:?}) should be {expected:?}");
        }
    }

    #[test]
    fn reads_a_repeat_from_the_first_words() {
        for (line, rule, first, taken) in [
            ("daily 9:00 standup", Rule::Daily, "2026-12-01T09:00:00", 2),
            ("daily 18:30 stop", Rule::Daily, "2026-11-30T18:30:00", 2),
            ("weekdays 18:30 stop the work", Rule::Days(vec![0, 1, 2, 3, 4]), "2026-11-30T18:30:00", 2),
            ("weekends 10:00 call mum", Rule::Days(vec![5, 6]), "2026-12-05T10:00:00", 2),
            ("mon,thu 19:00 gym", Rule::Days(vec![0, 3]), "2026-11-30T19:00:00", 2),
            ("mon thu 9:00 gym", Rule::Days(vec![0, 3]), "2026-12-03T09:00:00", 3),
            ("every 45m drink water", Rule::Every(2700), "2026-11-30T15:45:00", 2),
            ("every 2 hours stretch", Rule::Every(7200), "2026-11-30T17:00:00", 3),
            ("every 90 look away", Rule::Every(5400), "2026-11-30T16:30:00", 2),
            ("every 30s blink", Rule::Every(30), "2026-11-30T15:01:10", 2),
        ] {
            assert_eq!(read(line), Some((rule.clone(), at(first), taken)), "{line:?} should repeat as {rule:?}, first at {first}, taking {taken} words");
        }
    }

    #[test]
    fn a_repeat_word_without_a_time_is_no_repeat() {
        for line in ["daily standup", "monday meeting notes", "every day", "every", "weekdays", "9:00 standup"] {
            assert!(read(line).is_none(), "{line:?} should not be read as a repeat");
        }
    }

    #[test]
    fn moves_on_to_the_firing_after_now() {
        let fired = at("2026-11-30T15:45:00");
        for (rule, now, expected) in [
            (Rule::Every(2700), "2026-11-30T15:45:02", "2026-11-30T16:30:00"),
            (Rule::Every(2700), "2026-11-30T18:10:00", "2026-11-30T18:45:00"),
            (Rule::Daily, "2026-11-30T15:45:02", "2026-12-01T15:45:00"),
            (Rule::Daily, "2026-12-03T08:00:00", "2026-12-03T15:45:00"),
            (Rule::Days(vec![0, 3]), "2026-11-30T15:45:02", "2026-12-03T15:45:00"),
            (Rule::Days(vec![4]), "2026-11-30T15:44:00", "2026-12-04T15:45:00"),
        ] {
            assert_eq!(next_after(&rule, fired, at(now)), at(expected), "{rule:?} fired at 15:45 should come next at {expected} when it is {now}");
        }
    }

    #[test]
    fn describes_and_stores_a_rule() {
        for (rule, said, stored) in [
            (Rule::Once, "", ""),
            (Rule::Daily, "daily", "daily"),
            (Rule::Days(vec![0, 1, 2, 3, 4]), "weekdays", "days:0,1,2,3,4"),
            (Rule::Days(vec![0, 3]), "mon, thu", "days:0,3"),
            (Rule::Every(2700), "every 45 min", "every:2700"),
            (Rule::Every(5430), "every 1 h 30 min 30 s", "every:5430"),
        ] {
            assert_eq!(describe(&rule), said, "{rule:?} should be described as {said:?}");
            assert_eq!(encode(&rule), stored, "{rule:?} should be stored as {stored:?}");
            assert_eq!(decode(stored), rule, "{stored:?} should be read back as {rule:?}");
        }
        assert_eq!(decode("days:9"), Rule::Once, "a rule that cannot be read should mean once");
    }

    #[test]
    fn tells_launchd_when_to_run() {
        let nine = at("2026-12-01T09:05:00");
        assert_eq!(launchd(&Rule::Every(2700), nine), "<key>StartInterval</key><integer>2700</integer>", "every should run on an interval");
        assert_eq!(launchd(&Rule::Daily, nine), "<key>StartCalendarInterval</key><dict><key>Hour</key><integer>9</integer><key>Minute</key><integer>5</integer></dict>", "daily should run at its minute every day");
        let weekly = launchd(&Rule::Days(vec![0, 6]), nine);
        assert!(weekly.contains("<array><dict><key>Weekday</key><integer>1</integer>") && weekly.contains("<dict><key>Weekday</key><integer>0</integer>"), "days should run on launchd's weekdays, where Sunday is 0: {weekly}");
    }

    #[test]
    fn until_means_the_nearest_coming_one() {
        for (word, expected) in [("18:00", Some("2026-11-30T18:00:00")), ("9:00", Some("2026-12-01T09:00:00")), ("fri", Some("2026-12-05T00:00:00")), ("mon", Some("2026-12-01T00:00:00")), ("2026-12-24", Some("2026-12-25T00:00:00")), ("2026-13-40", None), ("mon,thu", None), ("someday", None)] {
            assert_eq!(ending(word, at(MONDAY_AFTERNOON)), expected.map(at), "until {word} should end at {expected:?}");
        }
    }
}
