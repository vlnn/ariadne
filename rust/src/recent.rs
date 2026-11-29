use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const ECHO_MILLIS: u128 = 400;
const STAMP: &str = "ariadne-last-back";

pub fn is_echo(now: u128, last_back: Option<u128>) -> bool {
    last_back.is_some_and(|last| now.saturating_sub(last) < ECHO_MILLIS)
}

pub fn now() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis())
}

fn stamp_path() -> PathBuf {
    env::var_os("alfred_workflow_cache").map_or_else(env::temp_dir, PathBuf::from).join(STAMP)
}

pub fn note_back() {
    fs::write(stamp_path(), now().to_string()).ok();
}

pub fn last_back() -> Option<u128> {
    fs::read_to_string(stamp_path()).ok()?.trim().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_escape_right_after_going_back_is_an_echo() {
        for (now, last, expected) in [(1_000, Some(900), true), (1_000, Some(601), true), (1_000, Some(600), false), (1_000, None, false), (1_000, Some(2_000), true)] {
            assert_eq!(is_echo(now, last), expected, "is_echo({now}, {last:?}) should be {expected}");
        }
    }

    #[test]
    fn remembers_when_the_panel_last_went_back() {
        note_back();
        let noted = last_back().expect("note_back should leave a stamp");
        assert!(is_echo(now(), Some(noted)), "a stamp just written should count as an echo");
    }
}
