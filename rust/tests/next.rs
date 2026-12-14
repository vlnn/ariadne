use std::path::PathBuf;
use std::process::Command;

const ITEMS: &str = r##"[{:id "tap" :kind :task :status :open :text "Fix the tap" :areas #{:home} :created "2026-11-05" :today "2026-11-28"}
 {:id "fern" :kind :task :status :open :text "Water the fern" :areas #{:garden} :created "2026-11-06"}]"##;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-next-view-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("items.edn"), ITEMS).unwrap();
    dir
}

fn panel(dir: &PathBuf, verb: &str, starts_in: &str) -> serde_json::Value {
    let output = Command::new(env!("CARGO_BIN_EXE_ariadne"))
        .args(["ui", verb, ""])
        .env("ariadne_dir", dir)
        .env("ariadne_system", "off")
        .env("alfred_workflow_cache", dir)
        .env("ARIADNE_TODAY", "2026-11-29")
        .env("starts_in", starts_in)
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout).expect("the panel should print one JSON action")
}

fn listed(action: &serde_json::Value) -> Vec<&str> {
    action["update"]["ids"]["items"]["data"]["src"].as_array().unwrap().iter().map(|row| row["uid"].as_str().unwrap()).collect()
}

#[test]
fn the_hotkey_that_sets_starts_in_opens_the_panel_in_next() {
    let dir = scratch("hotkey");
    for verb in ["start", "opened"] {
        let action = panel(&dir, verb, " next ");
        assert_eq!((action["variables"]["view"].as_str(), listed(&action)), (Some("next"), vec!["tap", "fern"]), "{verb} with starts_in=next should list what waits");
        assert_eq!(action["update"]["ids"]["hint"]["hidden"], false, "{verb} should show the hint of next in the empty line");
    }
}

#[test]
fn the_other_ways_in_open_the_list() {
    let dir = scratch("list");
    for verb in ["start", "opened"] {
        let action = panel(&dir, verb, "");
        assert_eq!((action["variables"]["view"].as_str(), listed(&action)), (Some(""), vec!["view:next"]), "{verb} without starts_in should open the list, with what waits as one row");
    }
}

#[test]
fn a_view_that_does_not_exist_is_reported_in_the_panel() {
    let dir = scratch("unknown");
    let action = panel(&dir, "start", "nowhere");
    assert_eq!(action["update"]["ids"]["notice"]["text"], "unknown view \"nowhere\"", "a wrong starts_in should say what is wrong");
}
