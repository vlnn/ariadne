use std::path::PathBuf;
use std::process::Command;

const ITEMS: &str = r##"[{:id "shed" :kind :project :status :open :text "Rebuild shed" :areas #{:home} :created "2026-11-01" :note "kept"}
 {:id "tap" :kind :task :status :open :text "Fix the tap" :areas #{:home} :created "2026-11-05"}
 {:id "fern" :kind :idea :status :open :text "Water the fern" :areas #{:garden} :created "2026-11-06"}]"##;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-board-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("items.edn"), ITEMS).unwrap();
    dir
}

fn moved(dir: &PathBuf, url: &str, last: &str) -> serde_json::Value {
    let output = Command::new(env!("CARGO_BIN_EXE_ariadne"))
        .args(["ui", "moved", url, "", "board", last])
        .env("ariadne_dir", dir)
        .env("ariadne_system", "off")
        .env("alfred_workflow_cache", dir)
        .env("ARIADNE_TODAY", "2026-11-29")
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout).expect("the panel should print one JSON action")
}

fn line_of(dir: &PathBuf, id: &str) -> String {
    let file = std::fs::read_to_string(dir.join("items.edn")).unwrap();
    file.lines().find(|line| line.contains(&format!(":id \"{id}\""))).unwrap_or_default().trim_matches(['[', ']', ' ']).to_string()
}

#[test]
fn the_canvas_reports_a_drop_and_the_file_holds_it() {
    let dir = scratch("drop");
    let answer = moved(&dir, "about:blank?ariadne-drop=1&at=0&item=fern&from=garden&under=&to=home&into=shed&before=", "");
    assert_eq!(answer["update"]["ids"]["notice"]["text"], "Moved to #home, into ^rebuild-shed: Water the fern", "the drop should be answered with what it did");
    assert_eq!(line_of(&dir, "fern"), r##"{:id "fern" :kind :idea :status :open :text "Water the fern" :areas #{:home} :created "2026-11-06" :project "shed" :rank 1}"##, "the item should be saved in its new area, in the project, with its place");
    assert_eq!(line_of(&dir, "shed"), r##"{:id "shed" :kind :project :status :open :text "Rebuild shed" :areas #{:home} :created "2026-11-01" :note "kept"}"##, "an item the drop does not place should be written as it was");
    assert!(answer["update"]["ids"].get("hint").is_none(), "a drop should leave the line and its hint alone");
}

#[test]
fn a_drop_on_a_kind_is_saved() {
    let dir = scratch("kind");
    let answer = moved(&dir, "about:blank?ariadne-drop=2&item=fern&kind=task", "1");
    assert_eq!((answer["update"]["ids"]["notice"]["text"].as_str(), line_of(&dir, "fern").contains(":kind :task")), (Some("Now a task: Water the fern"), true), "a card dropped on a kind should take it");
}

#[test]
fn a_page_that_is_no_drop_gets_an_empty_answer() {
    let dir = scratch("quiet");
    let before = std::fs::read_to_string(dir.join("items.edn")).unwrap();
    for (url, last) in [("about:blank", ""), ("", ""), ("about:blank?ariadne-drop=3&item=fern&kind=task", "3")] {
        assert_eq!(moved(&dir, url, last), serde_json::json!({}), "{url:?} after drop {last:?} should do nothing");
    }
    assert_eq!(std::fs::read_to_string(dir.join("items.edn")).unwrap(), before, "and the file should be untouched");
}
