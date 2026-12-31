use super::{draft_note, in_project, item_of, joined, returned, status, QUIET};
use crate::store::Store;
use crate::{capture, edit, project};
use chrono::NaiveDate;
use serde_json::{json, Value};

pub const SHEET: &str = "draft";
pub const BACK: &str = "draft_back";
const FIELD: &str = "draft_line";
const NOTE: &str = "draft_note";
const KEYS: &str = "↩ save  ·  ⎋ cancel  ·  ← → move in the line";
const REFUSED: &str = "systemRedColor";
const WIDTH: u32 = 640;

fn judged(store: &Store, line: &str, today: NaiveDate) -> Result<String, String> {
    let draft = capture::parse(line, today);
    if draft.text.is_empty() {
        return Err("Nothing to save yet  ·  the line needs some text".into());
    }
    match in_project(store, &draft) {
        Ok(project) => Ok(format!("Save: {}  ·  {}", draft.text, joined([Some(draft_note(&draft).replacen("new ", "", 1)), project]))),
        Err(problem) => Err(format!("That cannot be saved  ·  {problem}")),
    }
}

fn said(judgement: Result<String, String>) -> Value {
    match judgement {
        Ok(preview) => status(&preview, QUIET),
        Err(problem) => status(&problem, REFUSED),
    }
}

fn noted(note: Value) -> Value {
    json!({ "update": { "ids": { NOTE: note } } })
}

fn asking(verb: &str, more: &[&str]) -> Value {
    let args: Vec<&str> = ["ui", verb, "{value:self.text}"].into_iter().chain(more.iter().copied()).collect();
    json!({ "type": "script", "src": "scripts/ariadne", "args": args })
}

fn on(trigger: &str, action: Value) -> Value {
    json!({ "triggers": trigger, "action": action })
}

fn in_row(row: u32, mut part: Value) -> Value {
    part["constraints"]["grid"] = json!({ "row": row });
    part
}

fn caption(text: &str, colour: &str) -> Value {
    json!({ "type": "label", "text": text, "colour": colour })
}

fn note_label(mut said: Value) -> Value {
    said["type"] = json!("label");
    said["id"] = json!(NOTE);
    said
}

fn field(id: &str, line: &str) -> Value {
    let back = format!("{{var:{BACK}}}");
    let events = [on("changed", asking("draft", &[])), on("actioned", asking("draft-save", &[id, &back]))];
    json!({ "id": FIELD, "type": "textfield", "text": line, "focus": true, "focusring": false, "bordered": false, "font": { "size": 22, "weight": "light" }, "constraints": { "size": { "width": WIDTH } }, "events": events })
}

fn sheet(title: &str, id: &str, line: &str, note: Value) -> Value {
    let parts = [caption(title, QUIET), field(id, line), note_label(note), caption(KEYS, "tertiaryLabelColor")];
    let rows: Vec<Value> = (0..).zip(parts).map(|(row, part)| in_row(row, part)).collect();
    json!({ "id": SHEET, "root": { "type": "view", "layout": "flex", "cols": 1, "rows": rows.len(), "padding": 16, "spacing": 8, "components": rows } })
}

// a sheet has a view tree of its own: the panel's keys do not reach its field, so there ← and → move the cursor, ↩ saves and ⎋ cancels
pub fn opened(store: &Store, id: &str, back: &str, today: NaiveDate) -> Result<Value, String> {
    let item = item_of(store, id)?;
    let line = edit::line_of(item, &store.items, today);
    let note = said(judged(store, &line, today));
    Ok(json!({ "variables": { BACK: back }, "update": { "ids": { "notice": status("", QUIET) } }, "sheet": sheet(&format!("Edit: {}", item.text), id, &line, note) }))
}

// the sheet over a view that has to be drawn again as it opens
pub fn over(mut behind: Value, opened: Value) -> Value {
    behind["sheet"] = opened["sheet"].clone();
    behind["variables"] = opened["variables"].clone();
    behind
}

pub fn typed(store: &Store, line: &str, today: NaiveDate) -> Value {
    noted(said(judged(store, line, today)))
}

fn rewritten(store: &mut Store, id: &str, line: &str, today: NaiveDate) -> Result<String, String> {
    let link = project::resolve(&store.items, capture::parse(line, today).project.as_deref())?;
    let aliases = store.aliases.clone();
    let item = store.find_mut(id)?;
    edit::rewrite(item, line, link, today)?;
    item.areas = crate::aliases::areas(std::mem::take(&mut item.areas), &aliases);
    let message = format!("Saved: {}", item.text);
    store.save()?;
    Ok(message)
}

fn refused(problem: &str) -> Value {
    let mut answer = noted(status(problem, REFUSED));
    answer["sound"] = json!({ "src": "Basso" });
    answer
}

fn closed(mut answer: Value) -> Value {
    answer["sheet"] = json!({ "close": SHEET });
    answer
}

pub fn saved(store: &mut Store, id: &str, line: &str, back: &str, today: NaiveDate) -> Value {
    match rewritten(store, id, line, today) {
        Ok(message) => closed(returned(store, back, today, Some(&message))),
        Err(problem) => refused(&problem),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::{day, task};
    use crate::item::{Item, Kind};
    use chrono::Duration;

    const TODAY: &str = "2026-11-29";

    fn shed() -> Item {
        let mut shed = task("shed", &["home"], "2026-11-01");
        shed.text = "Rebuild shed".into();
        shed.kind = Kind::Project;
        shed
    }

    fn store(name: &str) -> Store {
        let dir = std::env::temp_dir().join(format!("ariadne-draft-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let mut tap = task("tap", &["home"], "2026-11-05");
        tap.project = Some("shed".into());
        let journal = crate::journal::Journal::empty(&dir);
        let reminders = crate::remind::Reminders::empty(&dir);
        Store { dir, items: vec![shed(), tap], journal, now: day(TODAY).and_hms_opt(15, 0, 0).unwrap(), starts: Duration::zero(), aliases: Default::default(), reminders, power: Default::default(), seen: Default::default(), budgets: Vec::new(), resume: Default::default(), scope: String::new(), work: crate::split::work_areas("", &Default::default()), chat: None }
    }

    fn today() -> NaiveDate {
        day(TODAY)
    }

    fn parts(answer: &Value) -> Vec<Value> {
        answer["sheet"]["root"]["components"].as_array().cloned().unwrap_or_default()
    }

    fn part(answer: &Value, id: &str) -> Value {
        parts(answer).into_iter().find(|part| part["id"] == id).unwrap_or(Value::Null)
    }

    fn action_on(field: &Value, trigger: &str) -> Value {
        field["events"].as_array().unwrap().iter().find(|event| event["triggers"] == trigger).map(|event| event["action"].clone()).unwrap_or(Value::Null)
    }

    fn note(answer: &Value) -> (&str, &str) {
        let note = &answer["update"]["ids"][NOTE];
        (note["text"].as_str().unwrap_or_default(), note["colour"].as_str().unwrap_or_default())
    }

    #[test]
    fn edit_opens_a_sheet_with_the_item_in_a_field_of_its_own() {
        let opened = opened(&store("opens"), "tap", "task", today()).unwrap();
        let field = part(&opened, FIELD);
        assert_eq!((field["type"].as_str(), field["text"].as_str(), field["focus"].as_bool()), (Some("textfield"), Some("task tap #home ^rebuild-shed"), Some(true)), "the sheet should hold the item as a line in a focused text field");
        assert_eq!(part(&opened, NOTE)["text"], "Save: task tap  ·  task in #home  ·  in ^Rebuild shed", "the sheet should say what ↩ will save");
        assert_eq!((opened["sheet"]["id"].as_str(), opened["sheet"].get("closeonescape")), (Some(SHEET), None), "the sheet should be named and left to close on ⎋");
        assert!(opened["sheet"]["root"].get("shortcuts").is_none(), "the sheet should bind no keys, so the arrows stay with the field");
        assert_eq!(opened["variables"], json!({ BACK: "task" }), "opening should remember where a save returns to and leave the view where it is");
        assert_eq!(opened["update"]["ids"]["notice"]["text"], "", "opening should take the working notice off");
    }

    #[test]
    fn the_field_tells_the_helper_what_is_typed_and_when_return_is_pressed() {
        let field = part(&opened(&store("wired"), "tap", "task", today()).unwrap(), FIELD);
        for (trigger, args, why) in [
            ("changed", json!(["ui", "draft", "{value:self.text}"]), "each keystroke should ask for the preview"),
            ("actioned", json!(["ui", "draft-save", "{value:self.text}", "tap", "{var:draft_back}"]), "↩ should save the line to the item and say where to return"),
        ] {
            let action = action_on(&field, trigger);
            assert_eq!((action["type"].as_str(), action["src"].as_str(), &action["args"]), (Some("script"), Some("scripts/ariadne"), &args), "{why}");
        }
    }

    #[test]
    fn opening_refuses_an_item_that_is_gone() {
        assert!(opened(&store("gone"), "nobody", "", today()).is_err(), "an unknown item should not open a sheet");
    }

    #[test]
    fn typing_previews_what_will_be_saved_or_says_why_not() {
        let store = store("typed");
        for (line, text, colour, why) in [
            ("Fix the tap #home #plumbing !idea", "Save: Fix the tap  ·  idea in #home #plumbing", QUIET, "a full line should be previewed with its kind and areas"),
            ("!idea #home", "Nothing to save yet  ·  the line needs some text", REFUSED, "a line without text should say what is missing"),
            ("task tap ^yacht", "That cannot be saved  ·  No project matches ^yacht: make one first with !project", REFUSED, "an unknown project should be refused before ↩"),
        ] {
            let answer = typed(&store, line, today());
            assert_eq!(note(&answer), (text, colour), "{why}");
            assert_eq!(answer["update"]["ids"].as_object().unwrap().len(), 1, "typing should touch nothing but the note");
        }
    }

    #[test]
    fn return_saves_the_item_closes_the_sheet_and_returns_to_where_it_was_opened() {
        let mut store = store("saves");
        let saved = saved(&mut store, "tap", "Fix the tap #home !idea", "task", today());
        let item = &store.items[1];
        assert_eq!((item.text.as_str(), item.kind, item.project.as_deref()), ("Fix the tap", Kind::Idea, None), "saving should rewrite the item from the line");
        assert_eq!(saved["sheet"], json!({ "close": SHEET }), "saving should close the sheet");
        let ids = &saved["update"]["ids"];
        assert_eq!((ids["notice"]["text"].as_str(), ids["query"]["text"].as_str()), (Some("Saved: Fix the tap"), Some("task")), "saving should report and return to the search");
        assert_eq!(Store::open(store.dir.clone(), store.now, store.starts).unwrap().items, store.items, "saving should write the file");
    }

    #[test]
    fn a_line_that_cannot_be_saved_keeps_the_sheet_open_and_says_why() {
        let mut store = store("refuses");
        for (line, text) in [("#home !idea", "The text is empty: nothing saved"), ("task tap ^yacht", "No project matches ^yacht: make one first with !project")] {
            let refused = saved(&mut store, "tap", line, "task", today());
            assert_eq!((note(&refused), refused.get("sheet"), refused["sound"]["src"].as_str()), ((text, REFUSED), None, Some("Basso")), "↩ on {line:?} should say why in the sheet and leave it open");
        }
        assert_eq!(store.items[1].text, "task tap", "a refused save should leave the item alone");
    }
}
