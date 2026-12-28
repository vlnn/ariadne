use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime, Weekday};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    pub day: NaiveDate,
    pub since: NaiveDateTime,
    pub until: NaiveDateTime,
}

fn clock(setting: &str) -> Option<(i64, i64)> {
    let (hours, minutes) = setting.trim().split_once(':')?;
    let (hours, minutes) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then_some((hours, minutes))
}

pub fn offset(setting: &str) -> Duration {
    clock(setting).map_or_else(Duration::zero, |(hours, minutes)| Duration::minutes(hours * 60 + minutes))
}

pub fn day_of(moment: NaiveDateTime, starts: Duration) -> NaiveDate {
    (moment - starts).date()
}

fn spanning(first: NaiveDate, days: u64, starts: Duration) -> Window {
    let since = first.and_time(NaiveTime::MIN) + starts;
    Window { day: first, since, until: since + Duration::days(days as i64) }
}

pub fn today(now: NaiveDateTime, starts: Duration) -> Window {
    spanning(day_of(now, starts), 1, starts)
}

impl Window {
    pub fn days(&self) -> i64 {
        (self.until - self.since).num_days()
    }

    pub fn each_day(&self) -> Vec<Window> {
        (0..self.days()).map(|number| Window { day: self.day + Duration::days(number), since: self.since + Duration::days(number), until: self.since + Duration::days(number + 1) }).collect()
    }
}

fn month_start(day: NaiveDate) -> NaiveDate {
    day.with_day(1).unwrap_or(day)
}

fn month_before(day: NaiveDate) -> NaiveDate {
    month_start(month_start(day) - Duration::days(1))
}

fn month_after(day: NaiveDate) -> NaiveDate {
    month_start(month_start(day) + Duration::days(32))
}

fn between(first: NaiveDate, next: NaiveDate, starts: Duration) -> Window {
    spanning(first, (next - first).num_days().max(1) as u64, starts)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Period {
    Day(NaiveDate),
    Week(NaiveDate),
    Month(NaiveDate),
}

fn monday_of(day: NaiveDate) -> NaiveDate {
    day - Duration::days(i64::from(day.weekday().num_days_from_monday()))
}

fn iso_week(word: &str) -> Option<NaiveDate> {
    let (year, week) = word.split_once(['W', 'w']).and_then(|(year, week)| Some((year.strip_suffix('-')?, week)))?;
    NaiveDate::from_isoywd_opt(year.parse().ok()?, week.parse().ok()?, Weekday::Mon)
}

fn year_month(word: &str) -> Option<NaiveDate> {
    let well_formed = word.len() == 7 && word.as_bytes()[4] == b'-';
    NaiveDate::parse_from_str(&format!("{word}-01"), "%Y-%m-%d").ok().filter(|_| well_formed)
}

fn days_back(word: &str, today: NaiveDate) -> Option<NaiveDate> {
    let back: u32 = word.strip_prefix('-')?.parse().ok()?;
    today.checked_sub_days(Days::new(u64::from(back)))
}

pub fn period(word: &str, today: NaiveDate) -> Option<Period> {
    match word {
        "today" => Some(Period::Day(today)),
        "yesterday" => Some(Period::Day(today - Duration::days(1))),
        "week" => Some(Period::Week(monday_of(today))),
        "lastweek" => Some(Period::Week(monday_of(today) - Duration::days(7))),
        "month" => Some(Period::Month(month_start(today))),
        "lastmonth" => Some(Period::Month(month_before(today))),
        other => {
            let day = || NaiveDate::parse_from_str(other, "%Y-%m-%d").ok().or_else(|| days_back(other, today)).map(Period::Day);
            iso_week(other).map(Period::Week).or_else(|| year_month(other).map(Period::Month)).or_else(day)
        }
    }
}

fn nearby<'a>(steps: i64, names: [&'a str; 2]) -> Option<&'a str> {
    usize::try_from(steps).ok().and_then(|steps| names.get(steps).copied())
}

pub fn word_of(period: Period, today: NaiveDate) -> String {
    match period {
        Period::Day(day) => nearby((today - day).num_days(), ["today", "yesterday"]).map_or_else(|| day.format("%Y-%m-%d").to_string(), str::to_string),
        Period::Week(monday) => nearby((monday_of(today) - monday).num_days() / 7, ["week", "lastweek"]).filter(|_| monday <= today).map_or_else(|| monday.format("%G-W%V").to_string(), str::to_string),
        Period::Month(first) if first == month_start(today) => "month".to_string(),
        Period::Month(first) if first == month_before(today) => "lastmonth".to_string(),
        Period::Month(first) => first.format("%Y-%m").to_string(),
    }
}

fn label_of(period: Period, today: NaiveDate) -> String {
    match (word_of(period, today).as_str(), period) {
        ("today", _) => "today".to_string(),
        ("yesterday", _) => "yesterday".to_string(),
        ("week", _) => "this week".to_string(),
        ("lastweek", _) => "last week".to_string(),
        ("month", _) => "this month".to_string(),
        ("lastmonth", _) => "last month".to_string(),
        (_, Period::Day(day)) => day.format("%a %-d %b").to_string(),
        (_, Period::Week(monday)) => format!("week of {}", monday.format("%-d %b %Y")),
        (_, Period::Month(first)) => first.format("%B %Y").to_string(),
    }
}

fn window_of(period: Period, starts: Duration) -> Window {
    match period {
        Period::Day(day) => spanning(day, 1, starts),
        Period::Week(monday) => spanning(monday, 7, starts),
        Period::Month(first) => between(first, month_after(first), starts),
    }
}

pub fn asked(word: &str, now: NaiveDateTime, starts: Duration) -> Option<(Window, String)> {
    let today = day_of(now, starts);
    period(word, today).map(|found| (window_of(found, starts), label_of(found, today)))
}

pub fn day_holding(day: NaiveDate, starts: Duration) -> Window {
    spanning(day, 1, starts)
}

pub fn week_holding(day: NaiveDate, starts: Duration) -> Window {
    window_of(Period::Week(monday_of(day)), starts)
}

pub fn month_holding(day: NaiveDate, starts: Duration) -> Window {
    window_of(Period::Month(month_start(day)), starts)
}

fn moved(period: Period, by: i64) -> Period {
    match period {
        Period::Day(day) => Period::Day(day + Duration::days(by)),
        Period::Week(monday) => Period::Week(monday + Duration::days(7 * by)),
        Period::Month(first) if by < 0 => Period::Month(month_before(first)),
        Period::Month(first) => Period::Month(month_after(first)),
    }
}

fn first_day(period: Period) -> NaiveDate {
    match period {
        Period::Day(day) | Period::Week(day) | Period::Month(day) => day,
    }
}

pub fn stepped(word: &str, by: i64, now: NaiveDateTime, starts: Duration) -> String {
    let today = day_of(now, starts);
    let from = period(word, today).unwrap_or(Period::Day(today));
    let to = moved(from, by.signum());
    word_of(if first_day(to) > today { from } else { to }, today)
}

// the clock has nothing after today, so `stepped` stops there: the timeline plans ahead, steps on, and starts from this month
pub fn stepped_ahead(word: &str, by: i64, now: NaiveDateTime, starts: Duration) -> String {
    let today = day_of(now, starts);
    let from = period(word, today).unwrap_or(Period::Month(month_start(today)));
    word_of(moved(from, by.signum()), today)
}

pub fn week(now: NaiveDateTime, starts: Duration) -> Window {
    let day = day_of(now, starts);
    let monday = day.checked_sub_days(Days::new(u64::from(day.weekday().num_days_from_monday()))).unwrap_or(day);
    spanning(monday, 7, starts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M").unwrap()
    }

    #[test]
    fn reads_when_the_day_starts() {
        for (setting, minutes) in [("04:00", 240), ("0:30", 30), ("", 0), ("25:00", 0), ("noon", 0), (" 23:59 ", 1439)] {
            assert_eq!(offset(setting), Duration::minutes(minutes), "offset({setting:?}) should be {minutes} minutes");
        }
    }

    #[test]
    fn the_small_hours_belong_to_the_evening_before() {
        let starts = offset("04:00");
        assert_eq!(day_of(at("2026-11-29T01:30"), starts), at("2026-11-28T00:00").date(), "01:30 should count as the day before when the day starts at 04:00");
        let window = today(at("2026-11-29T01:30"), starts);
        assert_eq!((window.since, window.until), (at("2026-11-28T04:00"), at("2026-11-29T04:00")), "today should run from day start to day start");
    }

    #[test]
    fn names_the_windows_a_word_asks_for() {
        let now = at("2026-11-29T15:00");
        for (word, since, until, label) in [
            ("today", "2026-11-29T00:00", "2026-11-30T00:00", "today"),
            ("yesterday", "2026-11-28T00:00", "2026-11-29T00:00", "yesterday"),
            ("week", "2026-11-23T00:00", "2026-11-30T00:00", "this week"),
            ("lastweek", "2026-11-16T00:00", "2026-11-23T00:00", "last week"),
            ("month", "2026-11-01T00:00", "2026-12-01T00:00", "this month"),
            ("lastmonth", "2026-10-01T00:00", "2026-11-01T00:00", "last month"),
            ("2026-11-03", "2026-11-03T00:00", "2026-11-04T00:00", "Tue 3 Nov"),
        ] {
            let (window, named) = asked(word, now, Duration::zero()).unwrap();
            assert_eq!((window.since, window.until, named.as_str()), (at(since), at(until), label), "asked({word:?}) should be {label}");
        }
        for (word, since, until, label) in [
            ("2026-10", "2026-10-01T00:00", "2026-11-01T00:00", "last month"),
            ("2026-02", "2026-02-01T00:00", "2026-03-01T00:00", "February 2026"),
            ("2026-W47", "2026-11-16T00:00", "2026-11-23T00:00", "last week"),
            ("2026-w45", "2026-11-02T00:00", "2026-11-09T00:00", "week of 2 Nov 2026"),
            ("-3", "2026-11-26T00:00", "2026-11-27T00:00", "Thu 26 Nov"),
            ("-0", "2026-11-29T00:00", "2026-11-30T00:00", "today"),
        ] {
            let (window, named) = asked(word, now, Duration::zero()).unwrap();
            assert_eq!((window.since, window.until, named.as_str()), (at(since), at(until), label), "asked({word:?}) should be {label}");
        }
        for word in ["tap", "2026", "2026-13", "2026-W60", "-x", "w47", "#work"] {
            assert!(asked(word, now, Duration::zero()).is_none(), "{word:?} should name no window");
        }
        assert_eq!(asked("week", now, Duration::zero()).unwrap().0.each_day().len(), 7, "a week should split into seven days");
    }

    #[test]
    fn steps_one_period_back_or_forward_and_never_past_now() {
        let now = at("2026-11-29T15:00");
        for (word, by, expected) in [
            ("today", -1, "yesterday"),
            ("yesterday", -1, "2026-11-27"),
            ("2026-11-27", 1, "yesterday"),
            ("yesterday", 1, "today"),
            ("today", 1, "today"),
            ("", -1, "yesterday"),
            ("#work", -1, "yesterday"),
            ("week", -1, "lastweek"),
            ("lastweek", -1, "2026-W46"),
            ("2026-W46", 1, "lastweek"),
            ("week", 1, "week"),
            ("month", -1, "lastmonth"),
            ("lastmonth", -1, "2026-09"),
            ("2026-01", -1, "2025-12"),
            ("2026-09", 1, "lastmonth"),
            ("month", 1, "month"),
        ] {
            assert_eq!(stepped(word, by, now, Duration::zero()), expected, "stepping {word:?} by {by} should give {expected:?}");
        }
    }

    #[test]
    fn the_timeline_steps_past_now_and_starts_from_this_month() {
        let now = NaiveDate::from_ymd_opt(2026, 11, 29).unwrap().and_hms_opt(12, 0, 0).unwrap();
        for (word, by, expected) in [("", 1, "2026-12"), ("", -1, "lastmonth"), ("month", 1, "2026-12"), ("week", 1, "2026-W49"), ("today", 1, "2026-11-30"), ("2026-12", 1, "2027-01"), ("2026-W49", -1, "week"), ("lastweek", 1, "week")] {
            assert_eq!(stepped_ahead(word, by, now, Duration::zero()), expected, "stepping {word:?} by {by} on the timeline should give {expected:?}");
        }
    }

    #[test]
    fn a_week_runs_monday_to_monday() {
        let window = week(at("2026-11-29T15:00"), Duration::zero());
        assert_eq!((window.since, window.until), (at("2026-11-23T00:00"), at("2026-11-30T00:00")), "week should hold the Monday before and end at the next one");
    }
}
