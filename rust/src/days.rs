use chrono::{Datelike, Days, Duration, NaiveDate, NaiveDateTime, NaiveTime};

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

pub fn asked(word: &str, now: NaiveDateTime, starts: Duration) -> Option<(Window, String)> {
    let day = day_of(now, starts);
    let monday = week(now, starts).day;
    let named = |window: Window, label: &str| Some((window, label.to_string()));
    match word {
        "today" => named(today(now, starts), "today"),
        "yesterday" => named(spanning(day - Duration::days(1), 1, starts), "yesterday"),
        "week" => named(week(now, starts), "this week"),
        "lastweek" => named(spanning(monday - Duration::days(7), 7, starts), "last week"),
        "month" => named(between(month_start(day), month_after(day), starts), "this month"),
        "lastmonth" => named(between(month_before(day), month_start(day), starts), "last month"),
        date => NaiveDate::parse_from_str(date, "%Y-%m-%d").ok().map(|day| (spanning(day, 1, starts), day.format("%a %-d %b").to_string())),
    }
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
        assert!(asked("tap", now, Duration::zero()).is_none(), "an ordinary word should name no window");
        assert_eq!(asked("week", now, Duration::zero()).unwrap().0.each_day().len(), 7, "a week should split into seven days");
    }

    #[test]
    fn a_week_runs_monday_to_monday() {
        let window = week(at("2026-11-29T15:00"), Duration::zero());
        assert_eq!((window.since, window.until), (at("2026-11-23T00:00"), at("2026-11-30T00:00")), "week should hold the Monday before and end at the next one");
    }
}
