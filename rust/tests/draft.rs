use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Command;

const ITEMS: &str = r##"[{:id "tap" :kind :task :status :open :text "Fix the tap" :areas #{:home} :created "2026-11-01"}]"##;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-draft-cli-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("items.edn"), ITEMS).unwrap();
    dir
}

fn ui(dir: &PathBuf, args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_ariadne")).arg("ui").args(args).env("ariadne_dir", dir).env("ariadne_system", "off").env("alfred_workflow_cache", dir).output().unwrap();
    serde_json::from_slice(&output.stdout).expect("the helper should print one JSON action")
}

fn field_of(sheet: &Value) -> Value {
    sheet["sheet"]["root"]["components"].as_array().unwrap().iter().find(|part| part["type"] == "textfield").cloned().unwrap()
}

fn args_on(field: &Value, trigger: &str, typed: &str) -> Vec<String> {
    let event = field["events"].as_array().unwrap().iter().find(|event| event["triggers"] == trigger).unwrap();
    let filled = |arg: &Value| arg.as_str().unwrap().replace("{value:self.text}", typed).replace("{var:draft_back}", "tap");
    event["action"]["args"].as_array().unwrap().iter().skip(1).map(filled).collect()
}

fn pressed(dir: &PathBuf, field: &Value, trigger: &str, typed: &str) -> Value {
    let args = args_on(field, trigger, typed);
    ui(dir, &args.iter().map(String::as_str).collect::<Vec<_>>())
}

#[test]
fn command_e_then_typing_and_return_turns_a_task_into_an_idea() {
    let dir = scratch("idea");
    let sheet = ui(&dir, &["edit", "tap", "tap", "", ""]);
    let field = field_of(&sheet);
    assert_eq!((field["text"].as_str(), sheet["variables"].clone()), (Some("Fix the tap #home"), json!({ "draft_back": "tap" })), "⌘E should open the sheet with the item's line");
    assert!(sheet["update"]["ids"].get("hint").is_some(), "the panel's own hint should still follow the panel's own line");
    let preview = pressed(&dir, &field, "changed", "Fix the tap #home !idea");
    assert_eq!(preview, json!({ "update": { "ids": { "draft_note": { "text": "Save: Fix the tap  ·  idea in #home", "colour": "secondaryLabelColor" } } } }), "typing should change the sheet's note and nothing in the panel");
    let saved = pressed(&dir, &field, "actioned", "Fix the tap #home !idea");
    assert_eq!((saved["sheet"].clone(), saved["update"]["ids"]["notice"]["text"].as_str()), (json!({ "close": "draft" }), Some("Saved: Fix the tap")), "↩ should close the sheet and report in the panel");
    assert!(std::fs::read_to_string(dir.join("items.edn")).unwrap().contains(":kind :idea"), "↩ should save the item as an idea");
}

#[test]
fn return_on_a_line_without_text_changes_nothing_in_the_panel() {
    let dir = scratch("blank");
    let field = field_of(&ui(&dir, &["edit", "tap", "tap", "", ""]));
    let refused = pressed(&dir, &field, "actioned", "!idea");
    assert_eq!(refused["update"]["ids"], json!({ "draft_note": { "text": "The text is empty: nothing saved", "colour": "systemRedColor" } }), "a refused save should speak in the sheet only");
    assert_eq!(std::fs::read_to_string(dir.join("items.edn")).unwrap(), ITEMS, "a refused save should leave the file alone");
}
