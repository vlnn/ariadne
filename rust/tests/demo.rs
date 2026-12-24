use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const MINE: &str = r##"[{:id "mine" :kind :task :status :open :text "Mine alone" :areas #{:home} :created "2026-11-05"}]"##;
const THURSDAY: &str = "2026-11-26T15:00";

fn scratch(name: &str) -> PathBuf {
    let home = std::env::temp_dir().join(format!("ariadne-demo-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&home).ok();
    std::fs::create_dir_all(home.join("data")).unwrap();
    std::fs::write(home.join("data/items.edn"), MINE).unwrap();
    home
}

fn ariadne(home: &Path, now: &str, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ariadne"));
    command.args(args).env("ariadne_system", "off").env("HOME", home).env("ariadne_dir", home.join("data")).env("ARIADNE_NOW", now);
    command.env("alfred_workflow_cache", home).env_remove("ARIADNE_TODAY").env_remove("day_starts").env_remove("starts_in").env_remove("scope");
    command.output().unwrap()
}

fn said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn complained(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_string()
}

fn listed(home: &Path) -> String {
    said(&ariadne(home, THURSDAY, &["list", "+all"]))
}

fn panel(home: &Path, args: &[&str]) -> serde_json::Value {
    let output = ariadne(home, THURSDAY, &[&["ui"], args].concat());
    serde_json::from_slice(&output.stdout).expect("the panel should print one JSON action")
}

fn uids(action: &serde_json::Value) -> Vec<String> {
    let rows = action["update"]["ids"]["items"]["data"]["src"].as_array().cloned().unwrap_or_default();
    rows.iter().map(|row| row["uid"].as_str().unwrap_or_default().to_string()).collect()
}

#[test]
fn the_command_switches_to_made_up_data_and_back() {
    let home = scratch("switch");
    assert!(listed(&home).contains("Mine alone"), "before the demo the list should hold your own items");
    assert!(said(&ariadne(&home, THURSDAY, &["demo", "on"])).starts_with("Demo data"), "demo on should say that the data is the demo's");
    let shown = listed(&home);
    assert!(shown.contains("Fix the tap") && !shown.contains("Mine alone"), "in the demo the list should hold made-up items only, got {shown}");
    assert_eq!(std::fs::read_to_string(home.join("data/items.edn")).unwrap(), MINE, "your own items should not be touched by the demo");
    assert_eq!(said(&ariadne(&home, THURSDAY, &["demo", "off"])), "Back to your own data", "demo off should say where you are");
    assert!(listed(&home).contains("Mine alone"), "after the demo the list should hold your own items again");
    assert!(!home.join("data/demo").exists(), "leaving should take the demo's folder away");
}

#[test]
fn the_command_alone_says_which_data_is_in_use() {
    let home = scratch("state");
    assert!(said(&ariadne(&home, THURSDAY, &["demo"])).starts_with("Your own data"), "demo alone should name your own data");
    ariadne(&home, THURSDAY, &["demo", "on"]);
    assert!(said(&ariadne(&home, THURSDAY, &["demo"])).starts_with("Demo data"), "demo alone should name the demo while it is on");
}

#[test]
fn wrong_turns_are_refused_with_a_reason() {
    let home = scratch("refused");
    for (args, reason) in [(["demo", "off"], "not the demo"), (["demo", "anew"], "not the demo"), (["demo", "sideways"], "demo on")] {
        let output = ariadne(&home, THURSDAY, &args);
        assert!(!output.status.success() && complained(&output).contains(reason), "{args:?} on your own data should be refused with {reason:?}, got {:?}", complained(&output));
    }
    ariadne(&home, THURSDAY, &["demo", "on"]);
    let again = ariadne(&home, THURSDAY, &["demo", "on"]);
    assert!(!again.status.success() && complained(&again).contains("already"), "demo on inside the demo should be refused");
}

#[test]
fn a_folder_of_yours_named_demo_is_left_alone() {
    let home = scratch("inway");
    std::fs::create_dir_all(home.join("data/demo")).unwrap();
    std::fs::write(home.join("data/demo/notes.txt"), "mine").unwrap();
    let output = ariadne(&home, THURSDAY, &["demo", "on"]);
    assert!(!output.status.success() && complained(&output).contains("in the way"), "a folder already named demo should stop the switch");
    assert_eq!(std::fs::read_to_string(home.join("data/demo/notes.txt")).unwrap(), "mine", "what is in that folder should stay");
    assert!(listed(&home).contains("Mine alone"), "your own data should stay in use");
}

#[test]
fn the_panel_switches_and_shows_the_demo_at_once() {
    let home = scratch("panel");
    assert_eq!(uids(&panel(&home, &["typed", "demo"])), ["demo-on"], "typing demo on your own data should offer the switch");
    let entered = panel(&home, &["enter", "demo", "demo-on"]);
    assert!(entered["update"]["ids"]["notice"]["text"].as_str().unwrap().starts_with("Demo data"), "the bottom line should say that the demo is on");
    assert!(uids(&entered).contains(&"clock".to_string()), "the list behind the answer should be the demo's, with its running clock");
    assert_eq!(uids(&panel(&home, &["typed", "demo"])), ["demo-off", "demo-anew"], "typing demo inside it should offer the way back first");
    let home_list = panel(&home, &["typed", ""]);
    assert_eq!(uids(&home_list).last().map(String::as_str), Some("put:demo"), "with nothing typed the demo's list should end with the word that leaves it");
    assert!(home_list["update"]["ids"]["status"]["text"].as_str().unwrap().starts_with("Demo data"), "the bottom right should name the demo");
    let left = panel(&home, &["enter", "demo", "demo-off"]);
    assert_eq!((left["update"]["ids"]["notice"]["text"].as_str(), uids(&left).contains(&"clock".to_string())), (Some("Back to your own data"), false), "leaving should show your own list again");
}

#[test]
fn the_line_of_alfred_switches_too() {
    let home = scratch("line");
    assert_eq!(said(&ariadne(&home, THURSDAY, &["line-act", "demo-on\tdemo"])).split("  ·  ").next(), Some("Demo data"), "↩ on the row in Alfred's line should switch");
    assert_eq!(said(&ariadne(&home, THURSDAY, &["line-act", "demo-off\tdemo"])), "Back to your own data", "and ↩ on the way back should leave");
}

#[test]
fn making_it_anew_counts_from_the_new_day() {
    let home = scratch("anew");
    ariadne(&home, THURSDAY, &["demo", "on"]);
    ariadne(&home, THURSDAY, &["add", "Scribbled in the demo"]);
    let later = "2026-12-03T10:00";
    assert!(said(&ariadne(&home, later, &["demo", "anew"])).starts_with("Demo data"), "demo anew should answer as demo on does");
    let shown = said(&ariadne(&home, later, &["list", "+all"]));
    assert!(shown.contains("Fix the tap") && !shown.contains("Scribbled"), "the demo made anew should hold the made-up items and none of the changes");
    assert!(said(&ariadne(&home, later, &["clock"])).contains("0:25"), "its clock should run from the new now, got {:?}", said(&ariadne(&home, later, &["clock"])));
}

#[test]
fn it_can_be_made_at_any_hour_of_any_day() {
    for (name, now) in [("midnight", "2026-11-30T00:10"), ("late", "2026-11-29T23:50"), ("early", "2026-11-28T06:05"), ("noon", "2026-12-01T12:00"), ("newyear", "2027-01-01T09:20")] {
        let home = scratch(name);
        let made = ariadne(&home, now, &["demo", "on"]);
        assert!(made.status.success(), "the demo should be made at {now}, got {:?}", complained(&made));
        let clock = said(&ariadne(&home, now, &["clock"]));
        assert!(clock.starts_with("▶ Fix the parser error messages"), "at {now} the demo's clock should run on the parser, got {clock:?}");
    }
}

#[test]
fn your_reminders_keep_firing_while_the_demo_is_on() {
    let home = scratch("reminder");
    assert!(ariadne(&home, THURSDAY, &["remind", "21:00", "stand", "up"]).status.success(), "a reminder of your own should be set");
    let agent = std::fs::read_dir(home.join("Library/LaunchAgents")).unwrap().flatten().next().unwrap().path();
    let id = agent.file_stem().unwrap().to_string_lossy().rsplit('.').next().unwrap().to_string();
    ariadne(&home, THURSDAY, &["demo", "on"]);
    assert_eq!(std::fs::read_dir(home.join("Library/LaunchAgents")).unwrap().count(), 1, "the demo's reminders should get no agents of their own");
    assert!(!said(&ariadne(&home, THURSDAY, &["remind"])).contains("stand up"), "the demo should list its own reminders, not yours");
    assert_eq!(said(&ariadne(&home, "2026-11-26T21:00", &["remind", "fire", &id])), "stand up", "your reminder should still fire from your own data");
    ariadne(&home, THURSDAY, &["demo", "off"]);
    assert_eq!(said(&ariadne(&home, "2026-11-26T21:01", &["remind"])), "", "and once fired it should be gone from your own list");
}
