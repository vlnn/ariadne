use crate::edn::{self, keyword, string, Edn};
use crate::nudge::{domain, launchctl, BUNDLE_ID};
use crate::repeats::{self, Repeat, Rule};
use crate::timewords;
use chrono::{Datelike, Duration, NaiveDateTime, Timelike};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "reminders.edn";
const MOMENT: &str = "%Y-%m-%dT%H:%M:%S";
const TRIGGER: &str = "remind";
const PREFIX: &str = "me.vlnn.ariadne.remind";
const SOON_MINUTES: i64 = 60;
pub const SHOW: &str = "show:";
pub const NEEDS_TEXT: &str = "Type what to remind you of after the time";

#[derive(Debug, Clone, PartialEq)]
pub struct Wanted {
    pub at: NaiveDateTime,
    pub text: String,
    pub problem: String,
    pub rule: Rule,
    pub until: Option<NaiveDateTime>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reminder {
    pub id: String,
    pub at: NaiveDateTime,
    pub text: String,
    pub rule: Rule,
    pub until: Option<NaiveDateTime>,
    pub typed: String,
    pub skip: bool,
}

#[derive(Debug, Default)]
pub struct Reminders {
    pub dir: PathBuf,
    pub pending: Vec<Reminder>,
    agents: Option<PathBuf>,
}

#[derive(Debug, PartialEq)]
pub struct Outcome {
    pub next: Option<NaiveDateTime>,
    pub shown: Option<String>,
}

fn from_now(words: &[&str], now: NaiveDateTime) -> Option<Repeat> {
    let (found, taken) = timewords::ahead(words, '+')?;
    Some(Repeat { rule: Rule::Once, first: repeats::landing(now, found), taken })
}

fn at_the_time(words: &[&str], now: NaiveDateTime) -> Option<Repeat> {
    let moment = repeats::wall(words.first()?)?;
    Some(Repeat { rule: Rule::Once, first: repeats::next_at(moment, now), taken: 1 })
}

fn timed(words: &[&str], now: NaiveDateTime) -> Option<Repeat> {
    repeats::parse(words, now).or_else(|| from_now(words, now)).or_else(|| at_the_time(words, now))
}

fn ends<'a>(words: &'a [&'a str], now: NaiveDateTime) -> Option<(NaiveDateTime, &'a [&'a str])> {
    let (last, before) = words.split_last().filter(|_| words.len() >= 3)?;
    let (word, text) = before.split_last()?;
    let until = repeats::ending(last, now).filter(|_| word.eq_ignore_ascii_case("until"))?;
    Some((until, text))
}

pub fn wanted(text: &str, now: NaiveDateTime) -> Option<Wanted> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let found = timed(&words, now)?;
    let rest = &words[found.taken..];
    let (until, rest) = ends(rest, now).filter(|_| found.rule.repeats()).map_or((None, rest), |(until, rest)| (Some(until), rest));
    let problem = if rest.is_empty() { NEEDS_TEXT } else { "" };
    Some(Wanted { at: found.first, text: rest.join(" "), problem: problem.to_string(), rule: found.rule, until })
}

fn format_moment(moment: NaiveDateTime) -> String {
    moment.format(MOMENT).to_string()
}

fn parse_moment(text: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(text, MOMENT).ok()
}

fn text_of(value: &Edn) -> Result<String, String> {
    match value {
        Edn::Str(text) => Ok(text.clone()),
        other => Err(format!("expected a string, found {other}")),
    }
}

fn moment_of(value: &Edn) -> Result<NaiveDateTime, String> {
    let text = text_of(value)?;
    parse_moment(&text).ok_or_else(|| format!("expected a YYYY-MM-DDTHH:MM:SS moment, found {text:?}"))
}

fn reminder_of(form: &Edn) -> Result<Reminder, String> {
    let Edn::Map(entries) = form else {
        return Err(format!("expected a reminder map, found {form}"));
    };
    let mut found = Reminder { id: String::new(), at: NaiveDateTime::MIN, text: String::new(), rule: Rule::Once, until: None, typed: String::new(), skip: false };
    for (key, value) in entries {
        match key {
            Edn::Keyword(name) if name == "id" => found.id = text_of(value)?,
            Edn::Keyword(name) if name == "at" => found.at = moment_of(value)?,
            Edn::Keyword(name) if name == "text" => found.text = text_of(value)?,
            Edn::Keyword(name) if name == "rule" => found.rule = repeats::decode(&text_of(value)?),
            Edn::Keyword(name) if name == "until" => found.until = Some(moment_of(value)?),
            Edn::Keyword(name) if name == "typed" => found.typed = text_of(value)?,
            Edn::Keyword(name) if name == "skip" => found.skip = *value == Edn::Bool(true),
            _ => {}
        }
    }
    let complete = !found.id.is_empty() && found.at != NaiveDateTime::MIN;
    complete.then_some(found).ok_or_else(|| format!("reminder without :id or :at: {form}"))
}

fn reminder_form(reminder: &Reminder) -> Edn {
    let mut entries = vec![(keyword("id"), string(&reminder.id)), (keyword("at"), string(&format_moment(reminder.at))), (keyword("text"), string(&reminder.text))];
    if reminder.rule.repeats() {
        entries.push((keyword("rule"), string(&repeats::encode(&reminder.rule))));
    }
    entries.extend(reminder.until.map(|until| (keyword("until"), string(&format_moment(until)))));
    entries.push((keyword("typed"), string(&reminder.typed)));
    if reminder.skip {
        entries.push((keyword("skip"), Edn::Bool(true)));
    }
    Edn::Map(entries)
}

pub fn parse_reminders(source: &str) -> Result<Vec<Reminder>, String> {
    match edn::parse(source)? {
        Edn::Vector(forms) => forms.iter().map(reminder_of).collect(),
        other => Err(format!("{FILE_NAME} should hold one vector of reminders, found {other}")),
    }
}

pub fn write_reminders(reminders: &[Reminder]) -> String {
    let forms: Vec<Edn> = reminders.iter().map(reminder_form).collect();
    edn::write_lines(&forms)
}

fn folded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

// the demo's reminders are only listed: launchd runs your own
fn agents_for(dir: &Path) -> Option<PathBuf> {
    (!crate::demo::is_on(dir)).then(|| crate::store::expand_home("~/Library/LaunchAgents"))
}

impl Reminders {
    #[cfg(test)]
    pub fn empty(dir: &Path) -> Reminders {
        Reminders { dir: dir.to_path_buf(), pending: Vec::new(), agents: None }
    }

    pub fn open(dir: &Path) -> Result<Reminders, String> {
        let path = dir.join(FILE_NAME);
        let pending = match fs::read_to_string(&path) {
            Ok(source) => parse_reminders(&source).map_err(|error| format!("{}: {error}", path.display()))?,
            Err(error) if error.kind() == ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        Ok(Reminders { dir: dir.to_path_buf(), pending, agents: agents_for(dir) })
    }

    pub fn save(&self) -> Result<(), String> {
        let path = self.dir.join(FILE_NAME);
        let scratch = self.dir.join(format!(".{FILE_NAME}.tmp"));
        fs::create_dir_all(&self.dir)
            .and_then(|_| fs::write(&scratch, write_reminders(&self.pending)))
            .and_then(|_| fs::rename(&scratch, &path))
            .map_err(|error| format!("{}: {error}", path.display()))
    }

    pub fn find(&self, id: &str) -> Option<&Reminder> {
        self.pending.iter().find(|reminder| reminder.id == id)
    }

    fn next_first(&mut self) {
        self.pending.sort_by(|one, other| (one.at, &one.id).cmp(&(other.at, &other.id)));
    }

    pub fn add(&mut self, id: String, chosen: &Wanted, typed: &str) -> Reminder {
        let added = Reminder { id, at: chosen.at, text: chosen.text.clone(), rule: chosen.rule.clone(), until: chosen.until, typed: typed.trim().to_string(), skip: false };
        self.pending.push(added.clone());
        self.next_first();
        added
    }

    pub fn remove(&mut self, id: &str) -> Option<Reminder> {
        let index = self.pending.iter().position(|reminder| reminder.id == id)?;
        Some(self.pending.remove(index))
    }

    pub fn same_text(&self, text: &str) -> Vec<String> {
        self.pending.iter().filter(|reminder| folded(&reminder.text) == folded(text)).map(|reminder| reminder.id.clone()).collect()
    }

    pub fn matching(&self, words: &[String]) -> Vec<&Reminder> {
        let wanted = |reminder: &&Reminder| words.iter().all(|word| folded(&reminder.text).contains(&word.to_lowercase()));
        self.pending.iter().filter(wanted).collect()
    }

    pub fn soon(&self, now: NaiveDateTime) -> Vec<&Reminder> {
        self.pending.iter().filter(|reminder| !reminder.rule.repeats() || reminder.at - now <= Duration::minutes(SOON_MINUTES)).collect()
    }

    fn fresh_id(&self) -> String {
        let mut stamp = crate::store::millis_now();
        while self.find(&crate::store::to_base36(stamp)).is_some() {
            stamp += 1;
        }
        crate::store::to_base36(stamp)
    }
}

pub fn outcome(reminder: &Reminder, now: NaiveDateTime) -> Outcome {
    if reminder.until.is_some_and(|until| now >= until) {
        return Outcome { next: None, shown: None };
    }
    if !reminder.rule.repeats() {
        return Outcome { next: None, shown: Some(reminder.text.clone()) };
    }
    let coming = repeats::next_after(&reminder.rule, reminder.at, now);
    let next = Some(coming).filter(|coming| reminder.until.is_none_or(|until| *coming < until));
    Outcome { next, shown: (!reminder.skip).then(|| reminder.text.clone()) }
}

fn label(id: &str) -> String {
    format!("{PREFIX}.{id}")
}

fn number(key: &str, value: i64) -> String {
    format!("<key>{key}</key><integer>{value}</integer>")
}

fn on_the_day(at: NaiveDateTime) -> String {
    let parts = [("Month", at.month()), ("Day", at.day()), ("Hour", at.hour()), ("Minute", at.minute())];
    let fields: String = parts.iter().map(|(key, value)| number(key, i64::from(*value))).collect();
    format!("<key>StartCalendarInterval</key><dict>{fields}</dict>")
}

fn when_to_run(reminder: &Reminder, now: NaiveDateTime) -> String {
    if reminder.rule.repeats() {
        return repeats::launchd(&reminder.rule, reminder.at);
    }
    if reminder.at.second() != 0 {
        return number("StartInterval", (reminder.at - now).num_seconds().max(1));
    }
    on_the_day(reminder.at)
}

pub fn agent(reminder: &Reminder, now: NaiveDateTime) -> String {
    let script = format!("tell application id \"com.runningwithcrayons.Alfred\" to run trigger \"{TRIGGER}\" in workflow \"{BUNDLE_ID}\" with argument \"{}\"", reminder.id);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n<key>Label</key><string>{}</string>\n<key>ProgramArguments</key><array><string>/usr/bin/osascript</string><string>-e</string><string>{}</string></array>\n{}\n<key>ProcessType</key><string>Interactive</string>\n</dict>\n</plist>\n",
        label(&reminder.id),
        crate::html::escaped(&script),
        when_to_run(reminder, now)
    )
}

fn agent_file(id: &str) -> String {
    format!("{}.plist", label(id))
}

fn schedule(reminders: &Reminders, reminder: &Reminder, now: NaiveDateTime) -> Result<(), String> {
    let Some(folder) = &reminders.agents else {
        return Ok(());
    };
    let path = folder.join(agent_file(&reminder.id));
    fs::create_dir_all(folder).and_then(|_| fs::write(&path, agent(reminder, now))).map_err(|error| format!("{}: {error}", path.display()))?;
    launchctl(&["bootstrap", &domain(), &path.display().to_string()]);
    Ok(())
}

fn unschedule(reminders: &Reminders, id: &str) {
    let Some(folder) = &reminders.agents else {
        return;
    };
    launchctl(&["bootout", &format!("{}/{}", domain(), label(id))]);
    fs::remove_file(folder.join(agent_file(id))).ok();
}

pub fn until(at: NaiveDateTime, now: NaiveDateTime) -> String {
    let seconds = (at - now).num_seconds().max(0);
    let minutes = seconds / 60;
    match (seconds, minutes) {
        (..=59, _) => format!("in {seconds} s"),
        (_, ..=59) => format!("in {minutes} min"),
        _ => format!("in {}:{:02}", minutes / 60, minutes % 60),
    }
}

pub fn spoken(at: NaiveDateTime, now: NaiveDateTime) -> String {
    let clock = at.format(if at.second() == 0 { "%H:%M" } else { "%H:%M:%S" }).to_string();
    match (at.date() - now.date()).num_days() {
        0 => clock,
        1 => format!("tomorrow {clock}"),
        _ => format!("{} {clock}", at.format("%a %-d %b")),
    }
}

pub fn timing(rule: &Rule, at: NaiveDateTime, now: NaiveDateTime) -> String {
    match rule {
        Rule::Once => spoken(at, now),
        Rule::Every(_) => repeats::describe(rule),
        _ => format!("{} {}", repeats::describe(rule), at.format("%H:%M")),
    }
}

pub fn said(reminder: &Reminder, now: NaiveDateTime) -> String {
    format!("{}: {}", timing(&reminder.rule, reminder.at, now), reminder.text)
}

fn missing(id: &str) -> String {
    format!("No reminder {id:?} is waiting")
}

pub fn set(reminders: &mut Reminders, chosen: &Wanted, typed: &str, now: NaiveDateTime) -> Result<String, String> {
    if !chosen.problem.is_empty() {
        return Err(chosen.problem.clone());
    }
    let added = reminders.add(reminders.fresh_id(), chosen, typed);
    reminders.save()?;
    schedule(reminders, &added, now)?;
    Ok(format!("Reminder set for {}", said(&added, now)))
}

fn finish(reminders: &mut Reminders, id: &str) -> Result<Reminder, String> {
    let gone = reminders.remove(id).ok_or_else(|| missing(id))?;
    unschedule(reminders, id);
    reminders.save()?;
    Ok(gone)
}

pub fn fire(reminders: &mut Reminders, id: &str, now: NaiveDateTime) -> Result<String, String> {
    let Some(index) = reminders.pending.iter().position(|reminder| reminder.id == id) else {
        unschedule(reminders, id);
        return Ok(String::new());
    };
    let result = outcome(&reminders.pending[index], now);
    match result.next {
        Some(next) => {
            reminders.pending[index].at = next;
            reminders.pending[index].skip = false;
            reminders.next_first();
            reminders.save()?;
        }
        None => {
            finish(reminders, id)?;
        }
    }
    Ok(result.shown.unwrap_or_default())
}

pub fn cancel(reminders: &mut Reminders, id: &str, now: NaiveDateTime) -> Result<String, String> {
    let gone = finish(reminders, id)?;
    Ok(format!("Cancelled {}", said(&gone, now)))
}

fn skipping(reminders: &mut Reminders, id: &str, skip: bool, verb: &str, now: NaiveDateTime) -> Result<String, String> {
    let found = reminders.pending.iter_mut().find(|reminder| reminder.id == id).ok_or_else(|| missing(id))?;
    found.skip = skip;
    let told = format!("{verb} {}: {}", spoken(found.at, now), found.text);
    reminders.save()?;
    Ok(told)
}

pub fn skip_next(reminders: &mut Reminders, id: &str, now: NaiveDateTime) -> Result<String, String> {
    skipping(reminders, id, true, "Skipping", now)
}

pub fn keep_next(reminders: &mut Reminders, id: &str, now: NaiveDateTime) -> Result<String, String> {
    skipping(reminders, id, false, "Not skipping", now)
}

fn counted(number: usize) -> String {
    if number == 1 {
        "1 reminder".to_string()
    } else {
        format!("{number} reminders")
    }
}

pub fn stop_all(reminders: &mut Reminders, ids: &[String]) -> Result<String, String> {
    let stopped: Vec<Reminder> = ids.iter().filter_map(|id| finish(reminders, id).ok()).collect();
    let mut texts: Vec<&str> = stopped.iter().map(|reminder| reminder.text.as_str()).collect();
    texts.dedup();
    match texts.as_slice() {
        [] => Err("No reminder to stop".to_string()),
        [only] => Ok(format!("Stopped {}: {only}", counted(stopped.len()))),
        _ => Ok(format!("Stopped {}", counted(stopped.len()))),
    }
}

pub fn replace(reminders: &mut Reminders, id: &str, chosen: &Wanted, typed: &str, now: NaiveDateTime) -> Result<String, String> {
    if !chosen.problem.is_empty() {
        return Err(chosen.problem.clone());
    }
    finish(reminders, id)?;
    let added = reminders.add(reminders.fresh_id(), chosen, typed);
    reminders.save()?;
    schedule(reminders, &added, now)?;
    Ok(format!("Replaced with {}", said(&added, now)))
}

pub fn show_now(id: &str) {
    let script = format!("tell application id \"com.runningwithcrayons.Alfred\" to run trigger \"{TRIGGER}\" in workflow \"{BUNDLE_ID}\" with argument \"{SHOW}{id}\"");
    crate::system::start("osascript", &["-e", &script]);
}

#[cfg(test)]
pub mod fixtures {
    use super::*;

    pub fn moment(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, MOMENT).unwrap()
    }

    pub fn reminders(dir: &Path, lines: &[&str], now: NaiveDateTime) -> Reminders {
        let mut made = Reminders::empty(dir);
        for (number, line) in lines.iter().enumerate() {
            made.add(format!("r{}", number + 1), &wanted(line, now).unwrap(), line);
        }
        made
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{moment, reminders};
    use super::*;

    const NOW: &str = "2026-11-30T15:00:40";

    fn now() -> NaiveDateTime {
        moment(NOW)
    }

    fn asked(line: &str) -> Wanted {
        wanted(line, now()).unwrap()
    }

    fn held(lines: &[&str]) -> Reminders {
        reminders(Path::new("/data"), lines, now())
    }

    #[test]
    fn a_time_first_makes_a_reminder() {
        for (line, at, text) in [
            ("+15m stop the work", "2026-11-30T15:15:00", "stop the work"),
            ("+15 stop the work", "2026-11-30T15:15:00", "stop the work"),
            ("+15 min stop the work", "2026-11-30T15:15:00", "stop the work"),
            ("+1 hour 30 min call back", "2026-11-30T16:30:00", "call back"),
            ("+30s blink", "2026-11-30T15:01:10", "blink"),
            ("21:00 stand up", "2026-11-30T21:00:00", "stand up"),
            ("9PM go out", "2026-11-30T21:00:00", "go out"),
            ("9:00 standup", "2026-12-01T09:00:00", "standup"),
        ] {
            let found = asked(line);
            assert_eq!((found.at, found.text.as_str(), found.rule.clone(), found.problem.as_str()), (moment(at), text, Rule::Once, ""), "{line:?} should remind once at {at} of {text:?}");
        }
    }

    #[test]
    fn a_repeat_first_makes_a_repeating_reminder() {
        for (line, rule, text, until) in [
            ("daily 9:00 standup", Rule::Daily, "standup", None),
            ("mon,thu 19:00 gym", Rule::Days(vec![0, 3]), "gym", None),
            ("every 45m drink water", Rule::Every(2700), "drink water", None),
            ("every 45m drink water until 18:00", Rule::Every(2700), "drink water", Some("2026-11-30T18:00:00")),
            ("daily 9:00 standup until fri", Rule::Daily, "standup", Some("2026-12-05T00:00:00")),
            ("every 2h wait until dark", Rule::Every(7200), "wait until dark", None),
        ] {
            let found = asked(line);
            assert_eq!((found.rule.clone(), found.text.as_str(), found.until), (rule.clone(), text, until.map(moment)), "{line:?} should repeat as {rule:?} for {text:?} until {until:?}");
        }
    }

    #[test]
    fn lines_without_a_time_first_are_no_reminders() {
        for line in ["", "standup 9:30", "daily standup", "+today", "+all", "help sara with jokes", "ratio 16:9 rule", "#w", "-20 coffee", "every day counts", "2026 plan"] {
            assert_eq!(wanted(line, now()), None, "{line:?} should not be read as a reminder");
        }
    }

    #[test]
    fn a_time_alone_asks_for_the_text_and_once_ignores_until() {
        assert_eq!(asked("21:00").problem, NEEDS_TEXT, "a time alone should ask what to remind of");
        assert_eq!(asked("every 45m").problem, NEEDS_TEXT, "a repeat alone should ask what to remind of");
        assert_eq!(asked("21:00 wait until 22:00").text, "wait until 22:00", "a one-shot reminder should keep until in its text");
    }

    #[test]
    fn says_when_in_words() {
        for (at, expected) in [("2026-11-30T15:01:10", "in 30 s"), ("2026-11-30T15:15:00", "in 14 min"), ("2026-11-30T21:00:00", "in 5:59"), ("2026-11-30T14:00:00", "in 0 s")] {
            assert_eq!(until(moment(at), now()), expected, "until {at} should read {expected:?}");
        }
        for (at, expected) in [("2026-11-30T21:00:00", "21:00"), ("2026-11-30T15:01:10", "15:01:10"), ("2026-12-01T09:00:00", "tomorrow 09:00"), ("2026-12-04T09:00:00", "Fri 4 Dec 09:00")] {
            assert_eq!(spoken(moment(at), now()), expected, "{at} should be spoken as {expected:?}");
        }
    }

    #[test]
    fn describes_a_reminder_by_its_timing() {
        let all = held(&["21:00 stand up", "daily 9:00 standup", "mon,thu 19:00 gym", "every 45m drink water"]);
        let told: Vec<String> = ["r1", "r2", "r3", "r4"].iter().filter_map(|id| all.find(id)).map(|reminder| said(reminder, now())).collect();
        assert_eq!(told, ["21:00: stand up", "daily 09:00: standup", "mon, thu 19:00: gym", "every 45 min: drink water"], "said should lead with the time or the repeat");
    }

    #[test]
    fn keeps_reminders_next_first_and_finds_them() {
        let all = held(&["21:00 stand up", "+15 tea", "daily 9:00 standup", "every 45m Tea"]);
        let order: Vec<&str> = all.pending.iter().map(|reminder| reminder.text.as_str()).collect();
        assert_eq!(order, ["tea", "Tea", "stand up", "standup"], "pending reminders should be kept next first");
        assert_eq!(all.same_text("TEA"), ["r2", "r4"], "same_text should ignore case");
        assert_eq!(all.matching(&["stand".to_string()]).len(), 2, "matching should narrow by words in the text");
        let soon: Vec<&str> = all.soon(now()).iter().map(|reminder| reminder.id.as_str()).collect();
        assert_eq!(soon, ["r2", "r4", "r1"], "soon should hold one-shots and repeats due within the hour");
    }

    #[test]
    fn survives_the_file() {
        let mut all = held(&["21:00 stand up", "every 45m drink \"water\" until 18:00", "mon,thu 19:00 gym"]);
        all.pending[0].skip = true;
        let written = write_reminders(&all.pending);
        assert_eq!(parse_reminders(&written), Ok(all.pending.clone()), "reminders should read back as written");
        assert!(written.lines().count() >= 3 && written.contains(":rule \"every:2700\"") && written.contains(":skip true"), "the file should hold a reminder per line with its rule: {written}");
        assert!(parse_reminders("[{:text \"lost\"}]").is_err(), "a reminder without id or time should be refused");
    }

    fn one(line: &str) -> Reminder {
        held(&[line]).pending.remove(0)
    }

    #[test]
    fn firing_shows_the_text_and_moves_a_repeat_on() {
        let later = moment("2026-11-30T21:00:02");
        assert_eq!(outcome(&one("21:00 stand up"), later), Outcome { next: None, shown: Some("stand up".into()) }, "a one-shot should show and be finished");
        let water = one("every 45m drink water");
        assert_eq!(outcome(&water, moment("2026-11-30T15:45:01")), Outcome { next: Some(moment("2026-11-30T16:30:00")), shown: Some("drink water".into()) }, "a repeat should show and move on");
        let skipped = Reminder { skip: true, ..water.clone() };
        assert_eq!(outcome(&skipped, moment("2026-11-30T15:45:01")), Outcome { next: Some(moment("2026-11-30T16:30:00")), shown: None }, "a skipped firing should stay quiet and still move on");
    }

    #[test]
    fn a_repeat_ends_at_its_until() {
        let water = one("every 45m drink water until 17:00");
        assert_eq!(outcome(&water, moment("2026-11-30T15:45:01")).next, Some(moment("2026-11-30T16:30:00")), "a firing before the end should be followed by another");
        let last = Reminder { at: moment("2026-11-30T16:30:00"), ..water.clone() };
        assert_eq!(outcome(&last, moment("2026-11-30T16:30:01")), Outcome { next: None, shown: Some("drink water".into()) }, "the last firing before the end should show and finish");
        assert_eq!(outcome(&last, moment("2026-11-30T17:20:00")), Outcome { next: None, shown: None }, "a firing after the end should stay quiet and finish");
    }

    #[test]
    fn the_agent_asks_alfred_at_the_right_time() {
        let plain = agent(&one("21:00 stand up"), now());
        assert!(plain.contains("<key>Label</key><string>me.vlnn.ariadne.remind.r1</string>"), "the agent should be labelled by the reminder: {plain}");
        assert!(plain.contains("run trigger &quot;remind&quot; in workflow &quot;me.vlnn.ariadne&quot; with argument &quot;r1&quot;"), "the agent should ask Alfred to run the remind trigger with the id: {plain}");
        assert!(plain.contains("<key>StartCalendarInterval</key><dict><key>Month</key><integer>11</integer><key>Day</key><integer>30</integer><key>Hour</key><integer>21</integer><key>Minute</key><integer>0</integer></dict>"), "a one-shot should run at its calendar minute: {plain}");
        assert!(agent(&one("+30s blink"), now()).contains("<key>StartInterval</key><integer>30</integer>"), "a reminder with seconds should count down");
        assert!(agent(&one("every 45m drink water"), now()).contains("<key>StartInterval</key><integer>2700</integer>"), "an every reminder should run on its interval");
        assert!(agent(&one("daily 9:00 standup"), now()).contains("<key>StartCalendarInterval</key><dict><key>Hour</key><integer>9</integer>"), "a daily reminder should run at its time each day");
    }
}
