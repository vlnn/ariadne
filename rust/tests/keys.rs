use std::path::{Path, PathBuf};
use std::process::Command;

const ITEMS: &str = r##"[{:id "tap" :kind :task :status :open :text "Fix the tap" :areas #{:home} :created "2026-11-05" :today "2026-11-28"}]"##;
const SET: [(&str, &str); 9] = [
    ("key_capture", "⌃⌥C"),
    ("key_start", "⌃⌥S"),
    ("key_all", "⌃⌥A"),
    ("key_done", "⌃⌥D"),
    ("key_today", "⌃⌥T"),
    ("key_edit", "⌃⌥E"),
    ("key_drop", "⌃⌥X"),
    ("key_back", "⌃⌥B"),
    ("key_close", "⌃⌥W"),
];
const DEFAULTS: [&str; 9] = ["⌘↩", "⌥↩", "⌘⇧↩", "⌘D", "⌘T", "⌘E", "⌘K", "⌘.", "⌘W"];

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-keys-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("items.edn"), ITEMS).unwrap();
    dir
}

fn helper(dir: &Path, args: &[&str], settings: &[(&str, &str)]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_ariadne"))
        .args(args)
        .env("ariadne_dir", dir)
        .env("ariadne_system", "off")
        .env("alfred_workflow_cache", dir)
        .env("ARIADNE_TODAY", "2026-11-29")
        .envs(settings.iter().copied())
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

fn everything_the_panel_says(dir: &Path, settings: &[(&str, &str)]) -> String {
    let spots: [&[&str]; 9] = [
        &["ui", "start", ""],
        &["ui", "typed", "+sug", "", "", ""],
        &["ui", "typed", "", "", "next", ""],
        &["ui", "typed", "", "", "stats", ""],
        &["ui", "typed", "", "", "help", ""],
        &["ui", "typed", "", "", "time", ""],
        &["ui", "enter", "", "tap", "", ""],
        &["ui", "done", "", "view:next", "", ""],
        &["ui", "all", "undo", "", "", ""],
    ];
    let articles: Vec<String> = (0..64).map(|number| helper(dir, &["ui", "enter", "", &format!("article:{number}"), "help", ""], settings)).collect();
    spots.iter().map(|args| helper(dir, args, settings)).chain(articles).collect()
}

#[test]
fn the_hints_and_the_help_name_the_keys_that_are_set() {
    let dir = scratch("set");
    let said = everything_the_panel_says(&dir, &SET);
    for (setting, key) in SET {
        assert!(said.contains(key), "the panel should name {key}, which {setting} sets");
    }
    for default in DEFAULTS {
        assert!(!said.contains(default), "the panel should not name {default} once another key is set for it");
    }
}

#[test]
fn the_defaults_are_named_when_nothing_is_set() {
    let dir = scratch("defaults");
    let said = everything_the_panel_says(&dir, &[]);
    for default in DEFAULTS {
        assert!(said.contains(default), "the panel should name {default} by default");
    }
    for (setting, _) in SET {
        let named = format!("{{{}}}", setting.trim_start_matches("key_"));
        assert!(!said.contains(&named), "{named} should be spelled as a key wherever the panel says it");
    }
}

fn sources(dir: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path());
    entries.flat_map(|path| if path.is_dir() { sources(&path) } else { vec![path] }).filter(|path| path.extension().is_some_and(|kind| kind == "rs")).collect()
}

#[test]
fn no_key_that_can_be_set_is_written_out_in_the_helper() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for path in sources(&src).into_iter().filter(|path| !path.ends_with("keys.rs")) {
        let text = std::fs::read_to_string(&path).unwrap();
        let shipped = text.split("#[cfg(test)]").next().unwrap();
        let written: Vec<&str> = shipped.lines().filter(|line| line.contains('⌘') || line.contains("⌥↩")).collect();
        assert!(written.is_empty(), "{} should name these keys as {{done}}, {{all}} and so on, so the settings decide them: {written:#?}", path.display());
    }
}
