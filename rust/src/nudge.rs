use crate::clock::{clock_time, hm, name};
use crate::item::Item;
use crate::journal::Journal;
use crate::search;
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const BUNDLE_ID: &str = "me.vlnn.ariadne";
const LABEL: &str = "me.vlnn.ariadne.nudge";
const DEFAULT_EVERY: i64 = 15;
const OFFERED: usize = 3;
const PICKS: &str = "";
const SUGGESTED: &str = "+sug";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub every: Duration,
    pub since: NaiveTime,
    pub until: NaiveTime,
    pub weekends: bool,
}

fn time(text: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(text.trim(), "%H:%M").ok()
}

fn hours(text: &str) -> (NaiveTime, NaiveTime) {
    let fallback = (NaiveTime::from_hms_opt(9, 0, 0).unwrap_or(NaiveTime::MIN), NaiveTime::from_hms_opt(19, 0, 0).unwrap_or(NaiveTime::MIN));
    text.split_once('-').and_then(|(since, until)| Some((time(since)?, time(until)?))).unwrap_or(fallback)
}

fn is_on(text: &str) -> bool {
    matches!(text.trim().to_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

pub fn settings(every: &str, between: &str, weekends: &str) -> Settings {
    let minutes = if every.trim().is_empty() { DEFAULT_EVERY } else { every.trim().parse().unwrap_or(DEFAULT_EVERY).max(0) };
    let (since, until) = hours(between);
    Settings { every: Duration::minutes(minutes), since, until, weekends: is_on(weekends) }
}

pub fn from_env() -> Settings {
    let read = |name: &str| std::env::var(name).unwrap_or_default();
    settings(&read("nudge_every"), &read("nudge_hours"), &read("nudge_weekends"))
}

pub fn in_hours(now: NaiveDateTime, chosen: &Settings) -> bool {
    let weekend = matches!(now.weekday(), Weekday::Sat | Weekday::Sun);
    (chosen.weekends || !weekend) && chosen.since <= now.time() && now.time() < chosen.until
}

fn waiting(items: &[Item], today: NaiveDate) -> Vec<&str> {
    let listed = |words: &str| search::found(items, &search::parse(words, items), today);
    listed(PICKS).into_iter().chain(listed(SUGGESTED)).map(|row| row.item.text.as_str()).take(OFFERED).collect()
}

fn offer(items: &[Item], today: NaiveDate) -> Option<String> {
    let waiting = waiting(items, today);
    (!waiting.is_empty()).then(|| format!("Next: {}.", waiting.join(" · ")))
}

fn idle_wording(journal: &Journal, now: NaiveDateTime) -> (String, &'static str) {
    match journal.transitions.iter().rev().find(|change| change.at <= now) {
        Some(last) if last.at.date() == now.date() => (format!("Nothing running since {}.", clock_time(last.at)), "Ignore if you're away."),
        _ => ("Nothing logged today.".to_string(), "Open Ariadne to start."),
    }
}

fn wording(journal: &Journal, items: &[Item], now: NaiveDateTime, today: NaiveDate) -> String {
    if let Some(running) = journal.running(now) {
        return format!("Still on {} · {}? Ignore to keep it.", name(&running.target, items), hm(running.length(now)));
    }
    let (state, advice) = idle_wording(journal, now);
    [Some(state), offer(items, today), Some(advice.to_string())].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

fn just_logged(journal: &Journal, now: NaiveDateTime, chosen: &Settings) -> bool {
    journal.transitions.iter().rev().find(|change| change.at <= now).is_some_and(|last| now - last.at < chosen.every)
}

pub fn quiet_reason(journal: &Journal, now: NaiveDateTime, chosen: &Settings, idle: Duration) -> Option<String> {
    let every = chosen.every.num_minutes();
    if chosen.every.is_zero() {
        return Some("\"Nudge every\" is 0 in the configuration".to_string());
    }
    if !in_hours(now, chosen) {
        return Some(format!("it is outside {}", describe(chosen).split_once(", ").map_or("the nudge hours", |(_, hours)| hours)));
    }
    if idle >= chosen.every {
        return Some(format!("the Mac has been idle for {} min", idle.num_minutes()));
    }
    just_logged(journal, now, chosen).then(|| format!("the clock changed less than {every} min ago"))
}

pub fn message(journal: &Journal, items: &[Item], now: NaiveDateTime, today: NaiveDate, chosen: &Settings, idle: Duration) -> Option<String> {
    quiet_reason(journal, now, chosen, idle).is_none().then(|| wording(journal, items, now, today))
}

pub fn right_now(journal: &Journal, items: &[Item], now: NaiveDateTime, today: NaiveDate, chosen: &Settings, idle: Duration) -> String {
    match quiet_reason(journal, now, chosen, idle) {
        Some(reason) => format!("quiet right now: {reason}"),
        None => format!("right now it would say: {}", wording(journal, items, now, today)),
    }
}

pub fn describe(chosen: &Settings) -> String {
    let days = if chosen.weekends { "every day" } else { "weekdays" };
    format!("every {} min, {}–{} {days}", chosen.every.num_minutes(), chosen.since.format("%H:%M"), chosen.until.format("%H:%M"))
}

pub fn agent(chosen: &Settings) -> String {
    let script = format!("tell application id \"com.runningwithcrayons.Alfred\" to run trigger \"nudge\" in workflow \"{BUNDLE_ID}\"");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n\t<key>Label</key>\n\t<string>{LABEL}</string>\n\t<key>ProgramArguments</key>\n\t<array>\n\t\t<string>/usr/bin/osascript</string>\n\t\t<string>-e</string>\n\t\t<string>{script}</string>\n\t</array>\n\t<key>StartInterval</key>\n\t<integer>{}</integer>\n\t<key>RunAtLoad</key>\n\t<false/>\n\t<key>ProcessType</key>\n\t<string>Background</string>\n</dict>\n</plist>\n",
        chosen.every.num_seconds()
    )
}

pub fn idle_from(ioreg: &str) -> Duration {
    let after = ioreg.split("\"HIDIdleTime\" = ").nth(1).unwrap_or_default();
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    Duration::nanoseconds(digits.parse().unwrap_or(0))
}

pub fn idle() -> Duration {
    let read = Command::new("ioreg").args(["-c", "IOHIDSystem"]).output();
    read.map_or_else(|_| Duration::zero(), |output| idle_from(&String::from_utf8_lossy(&output.stdout)))
}

fn agent_path() -> PathBuf {
    crate::store::expand_home("~/Library/LaunchAgents").join(format!("{LABEL}.plist"))
}

pub fn launchctl(args: &[&str]) {
    crate::system::run("launchctl", args);
}

pub fn domain() -> String {
    let uid = Command::new("id").arg("-u").output().map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string()).unwrap_or_default();
    format!("gui/{uid}")
}

pub fn installed() -> bool {
    !crate::system::is_off() && agent_path().exists()
}

pub fn turn_on(chosen: &Settings) -> Result<String, String> {
    if chosen.every.is_zero() {
        return Err("Nudge every is 0 in the configuration, which means off".into());
    }
    let path = agent_path();
    let folder = path.parent().map(PathBuf::from).unwrap_or_default();
    launchctl(&["bootout", &format!("{}/{LABEL}", domain())]);
    fs::create_dir_all(&folder).and_then(|_| fs::write(&path, agent(chosen))).map_err(|error| format!("{}: {error}", path.display()))?;
    launchctl(&["bootstrap", &domain(), &path.display().to_string()]);
    Ok(format!("Nudges on: {}", describe(chosen)))
}

pub fn turn_off() -> Result<String, String> {
    launchctl(&["bootout", &format!("{}/{LABEL}", domain())]);
    fs::remove_file(agent_path()).ok();
    Ok("Nudges off".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::task;
    use crate::item::Status;
    use crate::journal::fixtures::{at, journal, line};
    use crate::journal::Target;

    fn weekday(time: &str) -> NaiveDateTime {
        at(time) + Duration::days(1)
    }

    #[test]
    fn says_why_it_is_quiet_or_what_it_would_say() {
        let running = journal(&[("09:00", line("parser"))]);
        let fresh = journal(&[("10:35", line("parser"))]);
        let minutes = Duration::minutes;
        for (journal, now, idle, expected) in [
            (&running, weekday("10:40"), 0, "right now it would say: Still on parser · 1:40? Ignore to keep it."),
            (&running, weekday("20:00"), 0, "quiet right now: it is outside 09:00–19:00 weekdays"),
            (&running, at("10:40"), 0, "quiet right now: it is outside 09:00–19:00 weekdays"),
            (&running, weekday("10:40"), 20, "quiet right now: the Mac has been idle for 20 min"),
            (&fresh, weekday("10:40"), 0, "quiet right now: the clock changed less than 15 min ago"),
        ] {
            let moved = |change: &crate::journal::Transition| crate::journal::Transition { at: change.at + (now.date() - change.at.date()), ..change.clone() };
            let shifted = Journal { dir: PathBuf::new(), transitions: journal.transitions.iter().map(moved).collect() };
            assert_eq!(right_now(&shifted, &[], now, now.date(), &defaults(), minutes(idle)), expected, "at {now} idle {idle} min it should read {expected:?}");
        }
    }

    fn defaults() -> Settings {
        settings("", "", "")
    }

    #[test]
    fn reads_the_settings_with_tallys_defaults() {
        assert_eq!(describe(&defaults()), "every 15 min, 09:00–19:00 weekdays", "empty settings should give the defaults");
        assert_eq!(describe(&settings("30", "08:30-17:00", "yes")), "every 30 min, 08:30–17:00 every day", "settings should be read as typed");
        assert_eq!(describe(&settings("soon", "late", "")), "every 15 min, 09:00–19:00 weekdays", "nonsense should fall back to the defaults");
        assert!(settings("0", "", "").every.is_zero(), "0 should mean off");
    }

    #[test]
    fn nudges_only_inside_the_hours_and_not_on_weekends_unless_asked() {
        for (now, weekends, expected) in [(weekday("10:00"), "", true), (weekday("08:59"), "", false), (weekday("19:00"), "", false), (at("10:00"), "", false), (at("10:00"), "yes", true)] {
            assert_eq!(in_hours(now, &settings("", "", weekends)), expected, "in_hours at {now} with weekends {weekends:?} should be {expected}");
        }
    }

    fn shifted(entries: &[(&str, Target)]) -> Journal {
        let mut shifted = journal(entries);
        for change in &mut shifted.transitions {
            change.at += Duration::days(1);
        }
        shifted
    }

    #[test]
    fn says_what_it_thinks_you_are_doing() {
        let running = shifted(&[("09:00", line("parser"))]);
        let stopped = shifted(&[("09:00", line("parser")), ("09:30", Target::Stop)]);
        let said = |journal: &Journal, now: &str, idle: i64| message(journal, &[], weekday(now), weekday(now).date(), &defaults(), Duration::minutes(idle));
        assert_eq!(said(&running, "09:42", 0).as_deref(), Some("Still on parser · 0:42? Ignore to keep it."), "a running task should be asked about");
        assert_eq!(said(&stopped, "10:10", 0).as_deref(), Some("Nothing running since 09:30. Ignore if you're away."), "a gap should be pointed out");
        assert_eq!(said(&shifted(&[]), "10:10", 0).as_deref(), Some("Nothing logged today. Open Ariadne to start."), "an empty day should say so");
        assert_eq!(said(&running, "09:10", 0), None, "a switch less than an interval ago should stay quiet");
        assert_eq!(said(&running, "09:42", 20), None, "nobody at the keyboard should stay quiet");
        assert_eq!(said(&running, "20:00", 0), None, "outside the hours should stay quiet");
    }

    fn waiting_items(today: NaiveDate) -> Vec<Item> {
        let on = |id: &str, area: &str, picked: Option<NaiveDate>| Item { today: picked, ..task(id, &[area], "2026-11-01") };
        let finished = Item { status: Status::Done, ..on("finished", "work", Some(today)) };
        let overdue = Item { due: Some(today - Duration::days(3)), ..on("overdue", "admin", None) };
        vec![on("fern", "garden", None), overdue, on("carried", "home", Some(today - Duration::days(1))), finished, on("picked", "work", Some(today))]
    }

    #[test]
    fn an_idle_nudge_suggests_what_to_take_up() {
        let now = weekday("10:10");
        let all = waiting_items(now.date());
        let one = &all[..1];
        let stopped = shifted(&[("09:00", line("parser")), ("09:30", Target::Stop)]);
        let running = shifted(&[("09:00", line("parser"))]);
        let unlogged = shifted(&[]);
        for (journal, items, expected, why) in [
            (&stopped, &all[..], "Nothing running since 09:30. Next: task picked · task carried · task overdue. Ignore if you're away.", "a gap should offer today's picks, then what waits, three at most"),
            (&unlogged, &all[..], "Nothing logged today. Next: task picked · task carried · task overdue. Open Ariadne to start.", "an empty day should offer the same"),
            (&stopped, one, "Nothing running since 09:30. Next: task fern. Ignore if you're away.", "a single waiting item should be offered alone"),
            (&stopped, &all[3..4], "Nothing running since 09:30. Ignore if you're away.", "a finished pick should not be offered"),
            (&running, &all[..], "Still on parser · 1:10? Ignore to keep it.", "a running task should not be interrupted with suggestions"),
        ] {
            assert_eq!(message(journal, items, now, now.date(), &defaults(), Duration::zero()).as_deref(), Some(expected), "{why}");
        }
    }

    #[test]
    fn the_nudges_row_previews_the_suggestions() {
        let now = weekday("10:10");
        let stopped = shifted(&[("09:00", line("parser")), ("09:30", Target::Stop)]);
        let said = right_now(&stopped, &waiting_items(now.date())[..1], now, now.date(), &defaults(), Duration::zero());
        assert_eq!(said, "right now it would say: Nothing running since 09:30. Next: task fern. Ignore if you're away.", "right_now should preview the suggestions a nudge would carry");
    }

    #[test]
    fn the_agent_asks_alfred_on_the_interval() {
        let plist = agent(&defaults());
        assert!(plist.contains("<key>StartInterval</key>\n\t<integer>900</integer>"), "the agent should run every nudge interval");
        assert!(plist.contains("run trigger \"nudge\" in workflow \"me.vlnn.ariadne\""), "the agent should ask Alfred to run the nudge trigger");
    }

    #[test]
    fn reads_idle_time_from_ioreg() {
        assert_eq!(idle_from("    |   \"HIDIdleTime\" = 912345678901\n"), Duration::nanoseconds(912_345_678_901), "idle_from should read the nanoseconds ioreg reports");
        assert_eq!(idle_from("nothing here"), Duration::zero(), "no reading should mean not idle");
    }
}
