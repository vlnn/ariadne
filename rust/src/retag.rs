use crate::aliases::{self, Aliases};
use crate::capture::area_name;
use crate::journal::{tidied, Block, Journal, Target, Transition};
use chrono::NaiveDateTime;
use std::collections::HashSet;

pub const HOW: &str = "#area adds it to the free lines of the blocks listed · -#area removes it";

#[derive(Debug, Default, PartialEq)]
pub struct Change {
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub said: String,
    pub note: String,
    pub transitions: Vec<Transition>,
}

fn named(word: &str, aliases: &Aliases) -> Option<String> {
    area_name(word).map(|area| aliases::area(&area, aliases))
}

pub fn parse(text: &str, aliases: &Aliases) -> Result<Change, String> {
    let mut change = Change::default();
    for word in text.split_whitespace() {
        match (word.strip_prefix('-').and_then(|tag| named(tag, aliases)), named(word, aliases)) {
            (Some(area), _) => change.remove.push(area),
            (None, Some(area)) => change.add.push(area),
            _ => return Err(format!("{word} is neither #area nor -#area")),
        }
    }
    if change == Change::default() {
        return Err(HOW.to_string());
    }
    Ok(change)
}

fn tagged(word: &str, areas: &[String]) -> bool {
    area_name(word).is_some_and(|area| areas.contains(&area))
}

pub fn retagged(line: &str, change: &Change) -> String {
    let kept: Vec<&str> = line.split_whitespace().filter(|word| !tagged(word, &change.remove)).collect();
    let missing = change.add.iter().filter(|area| !kept.iter().any(|word| tagged(word, std::slice::from_ref(area))));
    let added: Vec<String> = missing.map(|area| format!("#{area}")).collect();
    kept.into_iter().map(str::to_string).chain(added).collect::<Vec<_>>().join(" ")
}

fn hashed(areas: &[String], sign: &str) -> Vec<String> {
    areas.iter().map(|area| format!("{sign}#{area}")).collect()
}

fn counted(number: usize, what: &str) -> String {
    if number == 1 {
        format!("1 {what}")
    } else {
        format!("{number} {what}s")
    }
}

fn said(change: &Change, changed: usize) -> String {
    let moves = [hashed(&change.add, "+"), hashed(&change.remove, "-")].concat().join(" ");
    format!("Retag {}: {moves}", counted(changed, "block"))
}

fn note(unchanged: usize, on_items: usize) -> String {
    let same = (unchanged > 0).then(|| format!("{} already as asked", counted(unchanged, "block")));
    let items = (on_items > 0).then(|| format!("{} on items left alone: an item's areas change by editing the item", counted(on_items, "block")));
    same.into_iter().chain(items).collect::<Vec<_>>().join("  ·  ")
}

pub fn plan(journal: &Journal, blocks: &[Block], change: &Change) -> Result<Plan, String> {
    let chosen: HashSet<NaiveDateTime> = blocks.iter().map(|block| block.at).collect();
    let on_items = blocks.iter().filter(|block| matches!(block.target, Target::Item(_))).count();
    let mut all = journal.transitions.clone();
    let mut changed = 0;
    for transition in all.iter_mut().filter(|transition| chosen.contains(&transition.at)) {
        if let Target::Line(line) = &transition.target {
            let new = retagged(line, change);
            changed += usize::from(new != *line);
            transition.target = Target::Line(new);
        }
    }
    if changed == 0 {
        let why = if on_items == blocks.len() && on_items > 0 { "Every block listed is on an item: edit the items instead" } else { "Nothing would change" };
        return Err(why.to_string());
    }
    Ok(Plan { said: said(change, changed), note: note(blocks.len() - on_items - changed, on_items), transitions: tidied(all) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::fixtures::{item, journal, line};

    fn asked(text: &str) -> Change {
        parse(text, &aliases::parse("w=work")).unwrap()
    }

    #[test]
    fn reads_tags_to_add_and_to_remove() {
        assert_eq!(asked("#deep -#Home"), Change { add: vec!["deep".into()], remove: vec!["home".into()] }, "#area should add and -#area remove");
        assert_eq!(asked("#w"), Change { add: vec!["work".into()], remove: vec![] }, "a short tag should be spelled out by its alias");
        for text in ["", "deep", "#deep work", "-deep"] {
            assert!(parse(text, &Aliases::default()).is_err(), "{text:?} should not be read as a retagging");
        }
    }

    #[test]
    fn retags_a_line() {
        for (line, change, expected) in [("mail", "#work", "mail #work"), ("mail #work", "#work", "mail #work"), ("mail #Work #home", "-#work", "mail #home"), ("mail #home", "#work -#home", "mail #work"), ("#home mail", "-#home", "mail")] {
            assert_eq!(retagged(line, &asked(change)), expected, "{line:?} retagged with {change:?} should be {expected:?}");
        }
    }

    #[test]
    fn retags_the_free_lines_of_the_blocks_chosen_and_leaves_items_alone() {
        let journal = journal(&[("09:00", line("mail")), ("10:00", item("tap")), ("11:00", line("call #work")), ("12:00", line("lunch")), ("13:00", Target::Stop)]);
        let morning: Vec<Block> = journal.blocks().into_iter().take(3).collect();
        let planned = plan(&journal, &morning, &asked("#work")).unwrap();
        let lines: Vec<Target> = planned.transitions.iter().map(|transition| transition.target.clone()).collect();
        assert_eq!(lines, [line("mail #work"), item("tap"), line("call #work"), line("lunch"), Target::Stop], "only the chosen free lines should be retagged");
        assert_eq!((planned.said.as_str(), planned.note.as_str()), ("Retag 1 block: +#work", "1 block already as asked  ·  1 block on items left alone: an item's areas change by editing the item"), "the plan should count what changes and what does not");
        assert_eq!(plan(&journal, &morning[1..2], &asked("#work")), Err("Every block listed is on an item: edit the items instead".to_string()), "blocks on items should be refused with the way out");
        assert_eq!(plan(&journal, &morning[2..3], &asked("#work")), Err("Nothing would change".to_string()), "a retagging without effect should be refused");
    }
}
