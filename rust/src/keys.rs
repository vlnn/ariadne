use std::env;
use std::sync::OnceLock;

const SETTING: &str = "key_";
const DEFAULTS: [(&str, &str); 9] = [("capture", "⌘↩"), ("start", "⌥↩"), ("all", "⌘⇧↩"), ("done", "⌘D"), ("today", "⌘T"), ("edit", "⌘E"), ("drop", "⌘K"), ("back", "⌘."), ("close", "⌘W")];

struct Keys(Vec<(String, String)>);

fn chosen(set: Option<String>, default: &str) -> String {
    set.map(|key| key.trim().to_string()).filter(|key| !key.is_empty()).unwrap_or_else(|| default.to_string())
}

impl Keys {
    fn set_by(setting: impl Fn(&str) -> Option<String>) -> Keys {
        Keys(DEFAULTS.iter().map(|(name, default)| (format!("{{{name}}}"), chosen(setting(name), default))).collect())
    }

    fn spell(&self, text: &str) -> String {
        self.0.iter().fold(text.to_string(), |spelled, (named, key)| spelled.replace(named, key))
    }
}

fn from_the_configuration() -> Keys {
    Keys::set_by(|name| env::var(format!("{SETTING}{name}")).ok())
}

// hints and help name a key as {done} or {all}, and the workflow's configuration says which key that is
pub fn spell(text: &str) -> String {
    static KEYS: OnceLock<Keys> = OnceLock::new();
    KEYS.get_or_init(from_the_configuration).spell(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn set(settings: &[(&str, &str)]) -> Keys {
        let settings: BTreeMap<String, String> = settings.iter().map(|(name, key)| (name.to_string(), key.to_string())).collect();
        Keys::set_by(|name| settings.get(name).cloned())
    }

    #[test]
    fn spells_each_key_as_it_is_set_or_as_its_default() {
        let template = "{capture} {start} {all} {done} {today} {edit} {drop} {back} {close}";
        for (settings, expected, why) in [
            (vec![], "⌘↩ ⌥↩ ⌘⇧↩ ⌘D ⌘T ⌘E ⌘K ⌘. ⌘W", "nothing set should spell the defaults"),
            (vec![("done", "⌃⌥D"), ("drop", "⌃⌥X")], "⌘↩ ⌥↩ ⌘⇧↩ ⌃⌥D ⌘T ⌘E ⌃⌥X ⌘. ⌘W", "a key that is set should replace its default only"),
            (vec![("all", "  ⌃⇧↩ "), ("close", "⌃W")], "⌘↩ ⌥↩ ⌃⇧↩ ⌘D ⌘T ⌘E ⌘K ⌘. ⌃W", "spaces around a setting should not count"),
            (vec![("today", ""), ("edit", "   ")], "⌘↩ ⌥↩ ⌘⇧↩ ⌘D ⌘T ⌘E ⌘K ⌘. ⌘W", "an empty setting should fall back to the default"),
            (vec![("nothing", "⌃N")], "⌘↩ ⌥↩ ⌘⇧↩ ⌘D ⌘T ⌘E ⌘K ⌘. ⌘W", "a setting for no key should change nothing"),
        ] {
            assert_eq!(set(&settings).spell(template), expected, "{why}");
        }
    }

    #[test]
    fn leaves_everything_that_is_not_a_key_alone() {
        for text in ["", "↩ menu · ⌃[ back", "{label} and {} stay", "due:+3 #area {donee}", "{ done }"] {
            assert_eq!(set(&[("done", "⌃⌥D")]).spell(text), text, "{text:?} names no key, so it should stay as written");
        }
        assert_eq!(set(&[("done", "⌃⌥D")]).spell("{done} done · {done} again"), "⌃⌥D done · ⌃⌥D again", "a key named twice should be spelled twice");
    }

    #[test]
    fn the_panel_binds_the_same_defaults_the_hints_spell() {
        let ui: serde_json::Value = serde_json::from_str(include_str!("../../ariadne.alfredui/ui.json")).unwrap();
        let bound: BTreeMap<String, String> = ui["variablesconfig"].as_object().unwrap().iter().filter_map(|(variable, config)| Some((variable.strip_prefix(SETTING)?.to_string(), config["default"].as_str()?.to_string()))).collect();
        let spelled: BTreeMap<String, String> = DEFAULTS.iter().map(|(name, key)| (name.to_string(), key.to_string())).collect();
        assert_eq!(bound, spelled, "ui.json and the helper should agree on every key's name and default");
    }
}
