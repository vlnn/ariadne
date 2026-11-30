use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-remind-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(dir.join("data")).unwrap();
    dir
}

fn ariadne(home: &Path, now: &str, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ariadne"));
    command.args(args).env("ariadne_system", "off").env("HOME", home).env("ariadne_dir", home.join("data")).env("ARIADNE_NOW", now);
    command.env_remove("ARIADNE_TODAY").env_remove("day_starts").env_remove("swiftbar_plugins");
    command.output().unwrap()
}

fn said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn agents(home: &Path) -> Vec<PathBuf> {
    let found = std::fs::read_dir(home.join("Library/LaunchAgents")).map(|entries| entries.flatten().map(|entry| entry.path()).collect());
    found.unwrap_or_default()
}

fn id_of(agent: &Path) -> String {
    let name = agent.file_stem().unwrap().to_string_lossy().to_string();
    name.rsplit('.').next().unwrap().to_string()
}

const AFTERNOON: &str = "2026-11-30T15:00";

#[test]
fn a_one_shot_is_set_listed_fired_once_and_cleaned_up() {
    let home = scratch("once");
    assert_eq!(said(&ariadne(&home, AFTERNOON, &["remind", "21:00", "stand", "up"])), "Reminder set for 21:00: stand up", "remind should set the reminder");
    assert_eq!(said(&ariadne(&home, AFTERNOON, &["remind"])), "21:00: stand up  ·  in 6:00", "remind alone should list what waits");
    let agent = agents(&home).pop().expect("an agent should be written into LaunchAgents");
    let (id, plist) = (id_of(&agent), std::fs::read_to_string(&agent).unwrap());
    assert!(plist.contains(&format!("with argument &quot;{id}&quot;")) && plist.contains("<key>Hour</key><integer>21</integer>"), "the agent should fire the reminder at its time:\n{plist}");
    assert_eq!(said(&ariadne(&home, AFTERNOON, &["remind", "fire", &format!("show:{id}")])), "stand up", "a test showing should print the text");
    assert_eq!(agents(&home).len(), 1, "a test showing should leave the schedule alone");
    assert_eq!(said(&ariadne(&home, "2026-11-30T21:00", &["remind", "fire", &id])), "stand up", "firing should print the text for Large Type");
    assert!(agents(&home).is_empty(), "a fired one-shot should remove its agent");
    assert_eq!(said(&ariadne(&home, "2026-11-30T21:00", &["remind"])), "", "nothing should be waiting after it fired");
    assert_eq!(said(&ariadne(&home, "2026-11-30T21:01", &["remind", "fire", &id])), "", "a reminder that is gone should fire quietly");
}

#[test]
fn a_repeat_moves_on_and_ends_at_its_until() {
    let home = scratch("repeat");
    assert_eq!(said(&ariadne(&home, AFTERNOON, &["remind", "every", "45m", "drink", "water", "until", "17:00"])), "Reminder set for every 45 min: drink water", "a repeat should be set");
    let id = id_of(&agents(&home).pop().unwrap());
    assert_eq!(said(&ariadne(&home, "2026-11-30T15:45", &["remind", "fire", &id])), "drink water", "the first firing should show");
    assert_eq!(said(&ariadne(&home, "2026-11-30T15:46", &["remind"])), "every 45 min: drink water  ·  in 44 min", "the repeat should have moved on to its next firing");
    assert_eq!(said(&ariadne(&home, "2026-11-30T16:30", &["remind", "fire", &id])), "drink water", "the last firing before the end should show");
    assert!(agents(&home).is_empty() && said(&ariadne(&home, "2026-11-30T16:31", &["remind"])).is_empty(), "a repeat past its until should be finished and its agent removed");
}

#[test]
fn a_time_first_makes_a_reminder_wherever_a_line_is_added() {
    let home = scratch("add");
    assert_eq!(said(&ariadne(&home, AFTERNOON, &["add", "+15", "tea"])), "Reminder set for 15:15: tea", "add with a time first should set a reminder");
    assert_eq!(said(&ariadne(&home, AFTERNOON, &["add", "tea", "with", "sara"])), "Captured task “tea with sara” in #inbox", "add without a time first should still capture an item");
    let refused = ariadne(&home, AFTERNOON, &["remind", "tea"]);
    assert_eq!(refused.status.code(), Some(1), "remind without a time should be refused");
    let menu = said(&ariadne(&home, AFTERNOON, &["bar", "/plugins/ariadne.30s.sh"]));
    assert!(menu.contains("Reminders · 1\n--⏰ 15:15: tea | bash=\"/plugins/ariadne.30s.sh\" param1=\"open\" param2=\"reminders tea\""), "the menu bar should list the reminder in a submenu:\n{menu}");
}
