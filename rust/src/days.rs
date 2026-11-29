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
    fn a_week_runs_monday_to_monday() {
        let window = week(at("2026-11-29T15:00"), Duration::zero());
        assert_eq!((window.since, window.until), (at("2026-11-23T00:00"), at("2026-11-30T00:00")), "week should hold the Monday before and end at the next one");
    }
}
