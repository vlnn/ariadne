use std::path::PathBuf;
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-leave-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn leave(dir: &PathBuf, view: &str, back: &str, typed: &str) -> serde_json::Value {
    stepped(dir, "leave", view, back, typed)
}

fn stepped(dir: &PathBuf, verb: &str, view: &str, back: &str, typed: &str) -> serde_json::Value {
    let output = Command::new(env!("CARGO_BIN_EXE_ariadne"))
        .args(["ui", verb, view, back, typed])
        .env("ariadne_dir", dir)
        .env("ariadne_system", "off")
        .env("alfred_workflow_cache", dir)
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout).expect("leave should print one JSON action")
}

#[test]
fn escape_in_a_menu_goes_back_and_its_echo_does_not_close_the_panel() {
    let dir = scratch("echo");
    let back = leave(&dir, "one:tap", "#home", "");
    assert_eq!(back["variables"], serde_json::json!({ "view": "", "back": "" }), "⎋ in a menu should return to the list");
    assert_eq!(back["update"]["ids"]["query"]["text"], "#home", "⎋ in a menu should restore the search");
    assert!(back.get("finish").is_none(), "⎋ in a menu should not close the panel");
    let echo = leave(&dir, "", "", "#home");
    assert_eq!(echo, serde_json::json!({}), "a second ⎋ arriving at once should be ignored");
    sleep(Duration::from_millis(450));
    let closing = leave(&dir, "", "", "#home");
    assert_eq!(closing, serde_json::json!({ "finish": {} }), "a later ⎋ in the list should close the panel");
}

#[test]
fn escape_in_a_view_keeps_its_filter() {
    let dir = scratch("view");
    let back = leave(&dir, "board", "", "#w");
    assert_eq!(back["update"]["ids"]["query"]["text"], "#w", "⎋ in a view should return to the list with the view's filter");
}

#[test]
fn escape_in_the_list_closes_when_nothing_was_left_just_before() {
    let dir = scratch("close");
    assert_eq!(leave(&dir, "", "", ""), serde_json::json!({ "finish": {} }), "⎋ in the list should close the panel");
}

#[test]
fn the_echo_of_a_step_back_from_a_projects_tasks_does_not_step_twice() {
    let dir = scratch("tasks-echo");
    std::fs::write(dir.join("items.edn"), r##"[{:id "shed" :kind :project :status :open :text "Rebuild shed" :areas #{:home} :created "2026-11-01"}]"##).unwrap();
    let menu = leave(&dir, "", "tasks:shed #home", "^rebuild-shed");
    assert_eq!(menu["variables"], serde_json::json!({ "view": "one:shed", "back": "#home" }), "⌃[ in a project's tasks should return to its menu");
    let echo = leave(&dir, "one:shed", "#home", "");
    assert_eq!(echo, serde_json::json!({}), "a second ⌃[ arriving at once should not leave the menu too");
}

#[test]
fn the_left_arrow_steps_back_but_never_closes_the_panel() {
    let dir = scratch("arrow");
    let back = stepped(&dir, "arrow-back", "one:tap", "#home", "");
    assert_eq!(back["update"]["ids"]["query"]["text"], "#home", "← in a menu should return to the list with its search");
    sleep(Duration::from_millis(450));
    let in_list = stepped(&dir, "arrow-back", "", "", "#home");
    assert_eq!(in_list, serde_json::json!({}), "← in the list should do nothing");
}
