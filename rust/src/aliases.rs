use crate::capture::area_name;
use std::collections::{BTreeMap, BTreeSet};

pub type Aliases = BTreeMap<String, String>;

pub fn parse(setting: &str) -> Aliases {
    let pairs = setting.split(',').filter_map(|pair| pair.split_once('='));
    let named = pairs.map(|(short, long)| (short.trim().trim_start_matches('#').to_lowercase(), long.trim().trim_start_matches('#').to_lowercase()));
    named.filter(|(short, long)| !short.is_empty() && !long.is_empty()).collect()
}

pub fn area(name: &str, aliases: &Aliases) -> String {
    aliases.get(name).cloned().unwrap_or_else(|| name.to_string())
}

pub fn areas(names: BTreeSet<String>, aliases: &Aliases) -> BTreeSet<String> {
    names.iter().map(|name| area(name, aliases)).collect()
}

fn word(word: &str, aliases: &Aliases) -> String {
    match area_name(word).and_then(|name| aliases.get(&name)) {
        Some(long) => format!("#{long}"),
        None => word.to_string(),
    }
}

pub fn line(text: &str, aliases: &Aliases) -> String {
    text.split_whitespace().map(|each| word(each, aliases)).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_setting() {
        let aliases = parse("w=work, #L = Lexer, broken, =x, y=");
        let expected: Aliases = [("w", "work"), ("l", "lexer")].into_iter().map(|(short, long)| (short.to_string(), long.to_string())).collect();
        assert_eq!(aliases, expected, "parse should read short=long pairs and skip what is not one");
        assert!(parse("").is_empty(), "an empty setting should mean no aliases");
    }

    #[test]
    fn spells_out_short_tags_in_lines_and_area_sets() {
        let aliases = parse("w=work");
        assert_eq!(line("mail #W  #home w", &aliases), "mail #work #home w", "line should spell out aliased tags only");
        let spelled = areas(BTreeSet::from(["w".to_string(), "home".to_string()]), &aliases);
        assert_eq!(spelled.into_iter().collect::<Vec<_>>(), ["home", "work"], "areas should spell out aliased names");
    }
}
