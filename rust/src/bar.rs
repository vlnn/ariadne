use crate::clock::{clock_time, hm, logged, name};
use crate::journal::{Journal, Target};
use crate::nudge::{self, Settings};
use crate::resume;
use crate::store::Store;
use chrono::{Duration, NaiveDateTime};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub const PLUGIN: &str = "ariadne.30s.sh";
const IDLE: &str = ":stopwatch:";
const WIDTH: usize = 18;
const RECENT: usize = 6;
const DEFAULT_LADDER: [i64; 4] = [15, 30, 45, 60];
const COLOURS: [&str; 4] = ["#8E8E93", "#FFCC00", "#FF9500", "#FF3B30"];
const SOUNDED: usize = 2;
const TOLD: usize = 3;
const PASSED: [&str; 10] = ["alfred_workflow_cache", "ariadne_dir", "day_starts", "tag_aliases", "nudge_every", "nudge_hours", "nudge_weekends", "unclaimed_ladder", "unclaimed_sounds", "keyword"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub since: NaiveDateTime,
    pub length: Duration,
}

pub fn ladder(setting: &str) -> Vec<i64> {
    let steps: Vec<i64> = setting.split(',').filter_map(|step| step.trim().parse().ok()).filter(|step| *step > 0).collect();
    if steps.is_empty() { DEFAULT_LADDER.to_vec() } else { steps }
}

pub fn level(gap: Option<Gap>, steps: &[i64]) -> usize {
    let minutes = gap.map_or(0, |gap| gap.length.num_minutes());
    steps.iter().filter(|step| minutes >= **step).count()
}

pub fn gap(journal: &Journal, now: NaiveDateTime, hours: &Settings) -> Option<Gap> {
    let last = journal.transitions.iter().rev().find(|change| change.at <= now)?;
    let opened = now.date().and_time(hours.since);
    let unclaimed = last.target.is_stop() && last.at.date() == now.date() && nudge::in_hours(now, hours);
    let since = last.at.max(opened);
    unclaimed.then_some(Gap { since, length: now - since })
}

fn shorten(line: &str) -> String {
    if line.chars().count() <= WIDTH {
        return line.to_string();
    }
    let kept: String = line.chars().take(WIDTH - 1).collect();
    format!("{}…", kept.trim_end())
}

fn unclaimed(gap: Option<Gap>, steps: &[i64]) -> Option<String> {
    let reached = level(gap, steps);
    let gap = gap.filter(|_| reached > 0)?;
    Some(format!("{}m unclaimed | color={}", gap.length.num_minutes(), COLOURS[(reached - 1).min(COLOURS.len() - 1)]))
}

pub fn status(store: &Store, gap: Option<Gap>, steps: &[i64]) -> String {
    match store.journal.running(store.now) {
        Some(running) => format!("{} {}", shorten(&name(&running.target, &store.items)), hm(running.length(store.now))),
        None => unclaimed(gap, steps).unwrap_or_else(|| IDLE.to_string()),
    }
}

fn told(gap: Gap) -> String {
    format!("{} min unclaimed since {}", gap.length.num_minutes(), clock_time(gap.since))
}

fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn action(title: &str, plugin: &str, args: &[&str]) -> String {
    let params: String = args.iter().enumerate().map(|(number, arg)| format!(" param{}={}", number + 1, quoted(arg))).collect();
    format!("{} | bash={}{params} terminal=false refresh=true", title.replace('|', "¦"), quoted(plugin))
}

fn recent(store: &Store) -> Vec<String> {
    let running = store.journal.running(store.now).map(|block| block.target);
    let offered = resume::offered(&store.journal, &store.resume, store.now, store.starts);
    let resumable = |target: &Target| match target {
        Target::Line(line) => offered.iter().any(|offer| resume::same(&offer.text, line)),
        _ => true,
    };
    let mut seen: Vec<&Target> = Vec::new();
    for change in store.journal.transitions.iter().rev().filter(|change| change.at <= store.now && !change.target.is_stop() && resumable(&change.target)) {
        let known = seen.iter().any(|target| target.same(&change.target)) || running.as_ref().is_some_and(|running| running.same(&change.target));
        if !known {
            seen.push(&change.target);
        }
    }
    seen.into_iter().take(RECENT).map(|target| name(target, &store.items)).collect()
}

fn reminder_lines(store: &Store, plugin: &str) -> Vec<String> {
    let waiting = &store.reminders.pending;
    if waiting.is_empty() {
        return Vec::new();
    }
    let entry = |reminder: &crate::remind::Reminder| format!("--{}", action(&format!("⏰ {}", crate::remind::said(reminder, store.now)), plugin, &["open", &format!("reminders {}", reminder.text)]));
    ["---".to_string(), format!("Reminders · {}", waiting.len())].into_iter().chain(waiting.iter().map(entry)).collect()
}

pub fn menu(store: &Store, plugin: &str, gap: Option<Gap>, steps: &[i64]) -> String {
    let mut lines = vec![status(store, gap, steps), "---".to_string()];
    if let Some(gap) = gap.filter(|_| unclaimed(gap, steps).is_some() && store.journal.running(store.now).is_none()) {
        lines.extend([action(&format!("Claim {}", told(gap)), plugin, &["open", ""]), "---".to_string()]);
    }
    if let Some(running) = store.journal.running(store.now) {
        let title = format!("Stop {} · {}", name(&running.target, &store.items), hm(running.length(store.now)));
        lines.extend([action(&title, plugin, &["stop"]), "---".to_string()]);
    }
    lines.extend(recent(store).iter().map(|task| action(&format!("Resume {task}"), plugin, &["start", task])));
    lines.extend(reminder_lines(store, plugin));
    let today = hm(logged(&store.journal, store.today_window(), store.now));
    lines.extend(["---".to_string(), action(&format!("Today · {today} logged"), plugin, &["open", "time"]), action("Open Ariadne", plugin, &["open", ""])]);
    lines.join("\n")
}

pub fn climbed(remembered: Option<(String, usize)>, gap: Option<Gap>, reached: usize) -> (bool, Option<(String, usize)>) {
    let Some(gap) = gap else {
        return (false, None);
    };
    let start = clock_time(gap.since);
    let before = remembered.filter(|(known, _)| *known == start).map_or(0, |(_, level)| level);
    (reached > before, Some((start, reached.max(before))))
}

pub fn script(exports: &[(String, String)], wrapper: &str) -> String {
    let exported: String = exports.iter().map(|(name, value)| format!("export {name}={}\n", quoted(value))).collect();
    format!(
        "#!/bin/bash\n# <swiftbar.hideAbout>true</swiftbar.hideAbout>\n# <swiftbar.hideRunInTerminal>true</swiftbar.hideRunInTerminal>\n# <swiftbar.hideLastUpdated>true</swiftbar.hideLastUpdated>\n# <swiftbar.hideDisablePlugin>true</swiftbar.hideDisablePlugin>\n{exported}ARIADNE={}\ncase \"$1\" in\n  start) shift; \"$ARIADNE\" clock start \"$*\" >/dev/null ;;\n  stop) \"$ARIADNE\" clock stop >/dev/null ;;\n  open) /usr/bin/osascript -e \"tell application id \\\"com.runningwithcrayons.Alfred\\\" to search \\\"${{keyword:-ari}} $2\\\"\" ;;\n  *) \"$ARIADNE\" bar \"$0\" ;;\nesac\n",
        quoted(wrapper)
    )
}

fn encoded(text: &str) -> String {
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { (byte as char).to_string() } else { format!("%{byte:02X}") }).collect()
}

pub fn notification(body: &str, href: &str) -> String {
    format!("swiftbar://notify?plugin=ariadne&title=Ariadne&body={}&href={}", encoded(body), encoded(href))
}

fn state_path() -> PathBuf {
    std::env::var_os("alfred_workflow_cache").map_or_else(std::env::temp_dir, PathBuf::from).join("ariadne-ladder")
}

fn remembered() -> Option<(String, usize)> {
    let text = fs::read_to_string(state_path()).ok()?;
    let (start, level) = text.trim().split_once(' ')?;
    Some((start.to_string(), level.parse().ok()?))
}

fn remember(state: &Option<(String, usize)>) {
    match state {
        Some((start, level)) => fs::write(state_path(), format!("{start} {level}")).ok(),
        None => fs::remove_file(state_path()).ok(),
    };
}

pub fn alert(gap: Option<Gap>, steps: &[i64], sounds: bool, hours: &Settings) {
    let reached = level(gap, steps);
    let (rose, state) = climbed(remembered(), gap, reached);
    remember(&state);
    let Some(gap) = gap.filter(|_| rose && reached >= SOUNDED && nudge::idle() < hours.every) else {
        return;
    };
    if reached >= TOLD {
        crate::system::run("open", &["-g", &notification(&told(gap), &format!("alfred://runtrigger/{}/open/?argument=", nudge::BUNDLE_ID))]);
    } else if sounds {
        crate::system::start("afplay", &["/System/Library/Sounds/Tink.aiff"]);
    }
}

fn swiftbar_folder() -> Option<PathBuf> {
    let chosen = std::env::var("swiftbar_plugins").unwrap_or_default();
    if !chosen.trim().is_empty() {
        return Some(crate::store::expand_home(chosen.trim()));
    }
    let read = crate::system::run("defaults", &["read", "com.ameba.SwiftBar", "PluginDirectory"])?;
    let found = String::from_utf8_lossy(&read.stdout).trim().to_string();
    (read.status.success() && !found.is_empty()).then(|| crate::store::expand_home(&found))
}

fn wrapper_path() -> Result<String, String> {
    let read = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let (preferences, uid) = (read("alfred_preferences"), read("alfred_workflow_uid"));
    match (preferences, uid) {
        (Some(preferences), Some(uid)) => Ok(format!("{preferences}/workflows/{uid}/ariadne.alfredui/scripts/ariadne")),
        _ => Err("Install the menu bar plugin from the panel: type bar there, so Alfred can say where the workflow lives".to_string()),
    }
}

pub fn install() -> Result<String, String> {
    let folder = swiftbar_folder().ok_or("SwiftBar's plugin folder was not found: install SwiftBar and choose a plugin folder, or set it in the configuration")?;
    let exports: Vec<(String, String)> = PASSED.iter().filter_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()).map(|value| (name.to_string(), value))).collect();
    let path = folder.join(PLUGIN);
    let text = script(&exports, &wrapper_path()?);
    fs::create_dir_all(&folder).and_then(|_| fs::write(&path, text)).map_err(|error| format!("{}: {error}", path.display()))?;
    Command::new("chmod").arg("755").arg(&path).output().ok();
    crate::system::run("open", &["-g", "swiftbar://refreshplugin?name=ariadne"]);
    Ok(format!("Menu bar plugin installed · {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::task;
    use crate::journal::fixtures::{at, item, journal, line};
    use crate::nudge::settings;

    fn every_day() -> Settings {
        settings("", "", "yes")
    }

    fn store(entries: &[(&str, Target)], now: &str) -> Store {
        let mut tap = task("tap", &["home"], "2026-11-05");
        tap.text = "Fix the leaking kitchen tap".into();
        Store { dir: PathBuf::from("/data"), items: vec![tap], journal: journal(entries), now: at(now), starts: Duration::zero(), aliases: Default::default(), reminders: Default::default(), power: Default::default(), seen: Default::default(), budgets: Vec::new(), resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
    }

    #[test]
    fn reads_the_ladder_and_finds_the_level() {
        assert_eq!(ladder("10, 20,x,0"), [10, 20], "ladder should read the steps and skip what is not one");
        assert_eq!(ladder(""), DEFAULT_LADDER, "an empty setting should give the default ladder");
        let of = |minutes: i64| level(Some(Gap { since: at("10:00"), length: Duration::minutes(minutes) }), &DEFAULT_LADDER);
        assert_eq!([of(14), of(15), of(44), of(45), of(300)], [0, 1, 2, 3, 4], "level should count the steps a gap has reached");
        assert_eq!(level(None, &DEFAULT_LADDER), 0, "no gap is level 0");
    }

    #[test]
    fn unclaimed_time_starts_at_the_last_stop_or_when_the_hours_open() {
        let stopped = journal(&[("09:30", line("mail")), ("10:30", Target::Stop)]);
        assert_eq!(gap(&stopped, at("11:15"), &every_day()), Some(Gap { since: at("10:30"), length: Duration::minutes(45) }), "the gap should run from the last stop");
        let early = journal(&[("07:00", line("run")), ("07:30", Target::Stop)]);
        assert_eq!(gap(&early, at("09:20"), &every_day()).map(|gap| gap.since), Some(at("09:00")), "a stop before the hours should count from when they open");
        assert_eq!(gap(&stopped, at("19:30"), &every_day()), None, "outside the hours nothing is unclaimed");
        assert_eq!(gap(&stopped, at("11:15"), &settings("", "", "")), None, "a weekend is unclaimed only when weekends count");
        assert_eq!(gap(&journal(&[("09:30", line("mail"))]), at("11:15"), &every_day()), None, "a running task leaves nothing unclaimed");
    }

    #[test]
    fn the_status_shows_the_running_task_or_the_counter() {
        let running = store(&[("10:00", item("tap"))], "10:40");
        assert_eq!(status(&running, None, &DEFAULT_LADDER), "Fix the leaking k… 0:40", "a running task should be shortened with its time");
        let stopped = store(&[("09:00", line("mail")), ("10:00", Target::Stop)], "10:50");
        let unclaimed = gap(&stopped.journal, stopped.now, &every_day());
        assert_eq!(status(&stopped, unclaimed, &DEFAULT_LADDER), "50m unclaimed | color=#FF9500", "a gap should show the counter in its ladder colour");
        let fresh = store(&[("09:00", line("mail")), ("10:00", Target::Stop)], "10:10");
        assert_eq!(status(&fresh, gap(&fresh.journal, fresh.now, &every_day()), &DEFAULT_LADDER), IDLE, "below the first step the bar should be idle");
    }

    #[test]
    fn the_menu_resumes_only_the_lines_the_panel_offers() {
        let mut store = store(&[("09:00", line("mail #work")), ("09:30", line("tea")), ("10:00", item("tap"))], "10:40");
        let long_ago = at("09:00") - Duration::days(8);
        store.journal.record(long_ago, line("retro #work"), long_ago);
        store.journal.record(long_ago + Duration::minutes(30), line("standup"), long_ago);
        store.resume.keep("standup");
        store.resume.drop("tea", store.now);
        let menu = menu(&store, "/p", None, &DEFAULT_LADDER);
        let resumed: Vec<&str> = menu.lines().filter_map(|line| line.strip_prefix("Resume ")).map(|line| line.split(" | ").next().unwrap()).collect();
        assert_eq!(resumed, ["mail #work", "standup"], "the menu should leave out a dropped line and a one-off of more than a week ago, and keep a kept one");
    }

    #[test]
    fn the_menu_offers_to_stop_resume_and_open() {
        let running = store(&[("09:00", line("mail #work")), ("10:00", item("tap"))], "10:40");
        let menu = menu(&running, "/p/ariadne.30s.sh", None, &DEFAULT_LADDER);
        let lines: Vec<&str> = menu.lines().collect();
        assert_eq!(lines[2], "Stop Fix the leaking kitchen tap · 0:40 | bash=\"/p/ariadne.30s.sh\" param1=\"stop\" terminal=false refresh=true", "the menu should offer to stop the running task");
        assert_eq!(lines[4], "Resume mail #work | bash=\"/p/ariadne.30s.sh\" param1=\"start\" param2=\"mail #work\" terminal=false refresh=true", "the menu should offer the earlier tasks");
        assert!(lines[6].starts_with("Today · 1:40 logged") && lines[7].starts_with("Open Ariadne"), "the menu should end with today and a way in");
        let stopped = store(&[("09:00", line("mail")), ("10:00", Target::Stop)], "10:50");
        let menu = super::menu(&stopped, "/p", gap(&stopped.journal, stopped.now, &every_day()), &DEFAULT_LADDER);
        assert!(menu.lines().nth(2).unwrap().starts_with("Claim 50 min unclaimed since 10:00"), "a gap should be offered for claiming");
    }

    #[test]
    fn each_step_of_the_ladder_rings_once_per_gap() {
        let gap = Some(Gap { since: at("10:00"), length: Duration::minutes(31) });
        let (first, state) = climbed(None, gap, 2);
        let (again, state) = climbed(state, gap, 2);
        let (higher, state) = climbed(state, gap, 3);
        assert_eq!((first, again, higher), (true, false, true), "a step should ring when first reached and not again");
        let other = Some(Gap { since: at("12:00"), length: Duration::minutes(16) });
        assert_eq!(climbed(state.clone(), other, 1).0, true, "a new gap should start the ladder again");
        assert_eq!(climbed(state, None, 0), (false, None), "no gap should forget the ladder");
    }

    #[test]
    fn the_plugin_script_carries_the_settings_and_calls_the_wrapper() {
        let text = script(&[("ariadne_dir".to_string(), "/Users/me/my \"areas\"".to_string())], "/wf/ariadne.alfredui/scripts/ariadne");
        assert!(text.starts_with("#!/bin/bash\n"), "the plugin should be a bash script");
        assert!(text.contains("export ariadne_dir=\"/Users/me/my \\\"areas\\\"\"\n"), "settings should be exported, quoted");
        assert!(text.contains("ARIADNE=\"/wf/ariadne.alfredui/scripts/ariadne\"") && text.contains("*) \"$ARIADNE\" bar \"$0\" ;;"), "the plugin should call the workflow's wrapper");
    }

    #[test]
    fn notifications_are_swiftbar_links() {
        assert_eq!(notification("45 min unclaimed since 10:30", "alfred://x/?a="), "swiftbar://notify?plugin=ariadne&title=Ariadne&body=45%20min%20unclaimed%20since%2010%3A30&href=alfred%3A%2F%2Fx%2F%3Fa%3D", "a notification should be a percent-encoded SwiftBar link");
    }
}
