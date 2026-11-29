use crate::edn::{self, keyword, string, Edn};
use crate::journal::{tidied, transition_form, transition_of, Journal, Transition};
use std::fs;
use std::path::Path;

const FILE_NAME: &str = "undo.edn";
const KEPT: usize = 30;

#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub said: String,
    pub removed: Vec<Transition>,
    pub added: Vec<Transition>,
}

fn missing_from(these: &[Transition], those: &[Transition]) -> Vec<Transition> {
    these.iter().filter(|change| !those.contains(change)).cloned().collect()
}

pub fn batch(said: &str, before: &[Transition], after: &[Transition]) -> Batch {
    Batch { said: said.to_string(), removed: missing_from(before, after), added: missing_from(after, before) }
}

fn batch_form(batch: &Batch) -> Edn {
    let listed = |changes: &[Transition]| Edn::Vector(changes.iter().map(transition_form).collect());
    Edn::Map(vec![(keyword("said"), string(&batch.said)), (keyword("removed"), listed(&batch.removed)), (keyword("added"), listed(&batch.added))])
}

fn changes_of(value: &Edn) -> Result<Vec<Transition>, String> {
    match value {
        Edn::Vector(forms) => forms.iter().map(transition_of).collect(),
        other => Err(format!("expected a vector of transitions, found {other}")),
    }
}

fn batch_of(form: &Edn) -> Result<Batch, String> {
    let Edn::Map(entries) = form else {
        return Err(format!("expected an undo batch, found {form}"));
    };
    let mut batch = Batch { said: String::new(), removed: Vec::new(), added: Vec::new() };
    for (key, value) in entries {
        match (key, value) {
            (Edn::Keyword(name), Edn::Str(text)) if name == "said" => batch.said = text.clone(),
            (Edn::Keyword(name), _) if name == "removed" => batch.removed = changes_of(value)?,
            (Edn::Keyword(name), _) if name == "added" => batch.added = changes_of(value)?,
            _ => {}
        }
    }
    Ok(batch)
}

pub fn parse(source: &str) -> Result<Vec<Batch>, String> {
    match edn::parse(source)? {
        Edn::Vector(forms) => forms.iter().map(batch_of).collect(),
        other => Err(format!("{FILE_NAME} should hold one vector of batches, found {other}")),
    }
}

pub fn write(batches: &[Batch]) -> String {
    edn::write_lines(&batches.iter().map(batch_form).collect::<Vec<_>>())
}

pub fn load(dir: &Path) -> Vec<Batch> {
    fs::read_to_string(dir.join(FILE_NAME)).ok().and_then(|source| parse(&source).ok()).unwrap_or_default()
}

fn store(dir: &Path, batches: &[Batch]) -> Result<(), String> {
    let kept = &batches[batches.len().saturating_sub(KEPT)..];
    fs::create_dir_all(dir).and_then(|_| fs::write(dir.join(FILE_NAME), write(kept))).map_err(|error| format!("{}: {error}", dir.join(FILE_NAME).display()))
}

pub fn last(dir: &Path) -> Option<String> {
    load(dir).last().map(|batch| batch.said.clone())
}

pub fn apply(journal: &mut Journal, said: &str, transitions: Vec<Transition>) -> Result<(), String> {
    let mut batches = load(&journal.dir);
    batches.push(batch(said, &journal.transitions, &transitions));
    journal.transitions = transitions;
    journal.save()?;
    store(&journal.dir, &batches)
}

pub fn reverted(batch: &Batch, current: &[Transition]) -> Vec<Transition> {
    let mut kept = missing_from(current, &batch.added);
    kept.extend(batch.removed.iter().cloned());
    tidied(kept)
}

pub fn undo(journal: &mut Journal) -> Result<String, String> {
    let mut batches = load(&journal.dir);
    let batch = batches.pop().ok_or("Nothing to undo")?;
    journal.transitions = reverted(&batch, &journal.transitions);
    journal.save()?;
    store(&journal.dir, &batches).map(|_| format!("Undone: {}", batch.said))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::fixtures::{at, journal, line};
    use crate::journal::Target;

    fn scratch(name: &str) -> Journal {
        let dir = std::env::temp_dir().join(format!("ariadne-undo-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        let mut journal = journal(&[("09:00", line("mail")), ("10:00", line("call")), ("11:00", Target::Stop)]);
        journal.dir = dir;
        journal
    }

    fn without_call(journal: &Journal) -> Vec<Transition> {
        let mut changed = journal.transitions.clone();
        changed[1].target = Target::Stop;
        tidied(changed)
    }

    #[test]
    fn a_batch_holds_what_went_and_what_came() {
        let journal = scratch("batch");
        let batch = batch("Delete call", &journal.transitions, &without_call(&journal));
        let moments = |changes: &[Transition]| changes.iter().map(|change| change.at).collect::<Vec<_>>();
        assert_eq!((moments(&batch.removed), moments(&batch.added)), (vec![at("10:00"), at("11:00")], vec![at("10:00")]), "a batch should keep the transitions that changed and nothing else");
    }

    #[test]
    fn undo_puts_the_journal_back_newest_edit_first() {
        let mut journal = scratch("back");
        let original = journal.transitions.clone();
        let deleted = without_call(&journal);
        apply(&mut journal, "Delete call", deleted).unwrap();
        let once = journal.transitions.clone();
        let mut twice = once.clone();
        twice[0].at = at("08:30");
        apply(&mut journal, "Start mail at 08:30 instead of 09:00", twice).unwrap();
        assert_eq!(last(&journal.dir).as_deref(), Some("Start mail at 08:30 instead of 09:00"), "last should name the newest edit");
        assert_eq!(undo(&mut journal).as_deref(), Ok("Undone: Start mail at 08:30 instead of 09:00"), "undo should say what it took back");
        assert_eq!(journal.transitions, once, "the first undo should restore the state before the newest edit");
        undo(&mut journal).unwrap();
        assert_eq!(journal.transitions, original, "the second undo should restore the original journal");
        assert_eq!(undo(&mut journal), Err("Nothing to undo".to_string()), "a third undo should have nothing left");
        assert_eq!(Journal::open(&journal.dir).unwrap().transitions, original, "undo should write the journal");
    }

    #[test]
    fn batches_round_trip_through_edn() {
        let journal = scratch("edn");
        let batches = vec![batch("Delete call", &journal.transitions, &without_call(&journal))];
        assert_eq!(parse(&write(&batches)).unwrap(), batches, "parse should read back what write wrote");
    }

    #[test]
    fn keeps_only_the_newest_batches() {
        let mut journal = scratch("cap");
        for number in 0..KEPT + 5 {
            let mut changed = journal.transitions.clone();
            changed[0].at = at("08:00") + chrono::Duration::minutes(number as i64);
            apply(&mut journal, &format!("edit {number}"), changed).unwrap();
        }
        assert_eq!(load(&journal.dir).len(), KEPT, "the undo file should keep a bounded number of edits");
    }
}
