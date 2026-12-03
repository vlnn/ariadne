use crate::aliases::{self, Aliases};
use crate::clock::{areas_of, hm};
use crate::item::Item;
use crate::journal::Block;
use chrono::{Duration, NaiveDateTime};
use std::collections::BTreeSet;

pub const DEFAULT_AREAS: &str = "#work #w";

pub const STYLE: &str = "
.split { display: grid; grid-template-columns: auto minmax(80px, 1fr) auto; column-gap: 12px; row-gap: 7px; align-items: center; }
.split.lone { grid-template-columns: 1fr; }
.split.strip { margin-bottom: 12px; }
.split .when { white-space: nowrap; opacity: .7; }
.split .parts { display: flex; gap: 2px; height: 14px; border-radius: 4px; overflow: hidden; }
.split .parts i { display: block; min-width: 2px; }
.split .legend { display: flex; gap: 16px; white-space: nowrap; font-variant-numeric: tabular-nums; }
.split .legend span { display: flex; align-items: center; gap: 6px; }
.split .legend i { flex: none; width: 10px; height: 10px; border-radius: 3px; }
.split .legend small { font-size: inherit; opacity: .7; }
";

pub type Areas = BTreeSet<String>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    pub work: Duration,
    pub other: Duration,
}

#[derive(Debug, Clone, Copy)]
pub struct Colours<'a> {
    pub work: &'a str,
    pub other: &'a str,
}

fn area_named(word: &str) -> String {
    word.trim_start_matches('#').to_lowercase()
}

pub fn work_areas(setting: &str, aliases: &Aliases) -> Areas {
    let chosen = if setting.trim().is_empty() { DEFAULT_AREAS } else { setting };
    let names = chosen.split([' ', ',']).map(area_named).filter(|name| !name.is_empty());
    aliases::areas(names.collect(), aliases)
}

fn is_work(block: &Block, items: &[Item], work: &Areas) -> bool {
    !areas_of(&block.target, items).is_disjoint(work)
}

pub fn of(blocks: &[Block], now: NaiveDateTime, items: &[Item], work: &Areas) -> Split {
    let (mine, others): (Vec<&Block>, Vec<&Block>) = blocks.iter().partition(|block| is_work(block, items, work));
    let summed = |part: &[&Block]| part.iter().fold(Duration::zero(), |sum, block| sum + block.length(now));
    Split { work: summed(&mine), other: summed(&others) }
}

impl Split {
    fn total(&self) -> Duration {
        self.work + self.other
    }

    pub fn is_empty(&self) -> bool {
        self.total().is_zero()
    }

    pub fn work_percent(&self) -> i64 {
        let total = self.total().num_seconds();
        if total == 0 {
            return 0;
        }
        (self.work.num_seconds() * 200 + total) / (total * 2)
    }
}

fn part(time: Duration, colour: &str) -> String {
    if time.is_zero() {
        return String::new();
    }
    format!("<i style=\"flex:{} 0 0;background:{colour}\"></i>", time.num_seconds())
}

fn parts(split: &Split, colours: Colours) -> String {
    format!("<div class=\"parts\">{}{}</div>", part(split.work, colours.work), part(split.other, colours.other))
}

fn named(name: &str, time: Duration, percent: i64, colour: &str) -> String {
    format!("<span><i style=\"background:{colour}\"></i>{name} <b>{}</b> <small>{percent}%</small></span>", hm(time))
}

fn legend(split: &Split, colours: Colours) -> String {
    let percent = split.work_percent();
    format!("<div class=\"legend\">{}{}</div>", named("Work", split.work, percent, colours.work), named("Other", split.other, 100 - percent, colours.other))
}

pub fn drawn(split: &Split, colours: Colours) -> String {
    if split.is_empty() {
        return String::new();
    }
    format!("<div class=\"split lone\">{}{}</div>", parts(split, colours), legend(split, colours))
}

fn strip_row(when: &str, split: &Split, colours: Colours) -> String {
    format!("<span class=\"when\">{when}</span>{}{}", parts(split, colours), legend(split, colours))
}

pub fn strip(rows: &[(&str, Split)], colours: Colours) -> String {
    let shown: String = rows.iter().filter(|(_, split)| !split.is_empty()).map(|(when, split)| strip_row(when, split, colours)).collect();
    if shown.is_empty() {
        return String::new();
    }
    format!("<div class=\"split strip\">{shown}</div>")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::fixtures::task;
    use crate::journal::fixtures::{at, item, journal, line};
    use crate::journal::Target;

    const COLOURS: Colours = Colours { work: "blue", other: "grey" };

    fn areas(names: &[&str]) -> Areas {
        names.iter().map(|name| name.to_string()).collect()
    }

    fn split(work: i64, other: i64) -> Split {
        Split { work: Duration::minutes(work), other: Duration::minutes(other) }
    }

    #[test]
    fn reads_the_work_areas_from_the_setting() {
        let aliases = aliases::parse("w=work, c=client");
        for (setting, expected) in [
            ("", vec!["work"]),
            ("  ", vec!["work"]),
            ("#work", vec!["work"]),
            ("#Work, #c", vec!["client", "work"]),
            ("work client", vec!["client", "work"]),
            ("#deep", vec!["deep"]),
        ] {
            assert_eq!(work_areas(setting, &aliases), areas(&expected), "{setting:?} should name the work areas {expected:?}");
        }
        assert_eq!(work_areas("", &Aliases::new()), areas(&["w", "work"]), "without aliases the default should hold both #work and #w");
    }

    #[test]
    fn sums_work_apart_from_everything_else() {
        let items = [task("mail", &["work"], "2026-11-01"), task("roof", &["home", "work"], "2026-11-01"), task("tap", &["home"], "2026-11-01")];
        let entries = [("09:00", item("mail")), ("10:00", line("call mum")), ("10:30", item("roof")), ("11:00", item("tap")), ("11:15", line("standup #Work")), ("11:30", Target::Stop), ("14:00", line("review #work"))];
        let blocks = journal(&entries).blocks();
        for (work, now, expected) in [(areas(&["work"]), "15:00", split(165, 45)), (areas(&["home"]), "15:00", split(45, 165)), (areas(&["none"]), "15:00", split(0, 210)), (areas(&["work"]), "14:30", split(135, 45))] {
            assert_eq!(of(&blocks, at(now), &items, &work), expected, "at {now} the time in {work:?} should be split as {expected:?}");
        }
        assert_eq!(of(&[], at("15:00"), &items, &areas(&["work"])), split(0, 0), "no blocks should split nothing");
    }

    #[test]
    fn gives_work_as_a_whole_percent_of_the_total() {
        for (work, other, expected) in [(60, 60, 50), (60, 0, 100), (0, 60, 0), (0, 0, 0), (100, 200, 33), (200, 100, 67), (1, 999, 0)] {
            assert_eq!(split(work, other).work_percent(), expected, "{work} of {} minutes should be {expected}%", work + other);
        }
        assert!(split(0, 0).is_empty() && !split(0, 1).is_empty() && !split(1, 0).is_empty(), "only a split without any time should be empty");
    }

    #[test]
    fn draws_both_parts_in_proportion_with_their_numbers() {
        let page = drawn(&split(165, 45), COLOURS);
        assert!(page.contains("<div class=\"parts\"><i style=\"flex:9900 0 0;background:blue\"></i><i style=\"flex:2700 0 0;background:grey\"></i></div>"), "each part should be as wide as its time: {page}");
        assert!(page.contains("<span><i style=\"background:blue\"></i>Work <b>2:45</b> <small>79%</small></span>"), "work should be named with its time and share: {page}");
        assert!(page.contains("<span><i style=\"background:grey\"></i>Other <b>0:45</b> <small>21%</small></span>"), "the rest should be named with its time and share: {page}");
    }

    #[test]
    fn leaves_out_what_has_no_time() {
        for (shown, expected) in [(split(60, 0), "<div class=\"parts\"><i style=\"flex:3600 0 0;background:blue\"></i></div>"), (split(0, 60), "<div class=\"parts\"><i style=\"flex:3600 0 0;background:grey\"></i></div>")] {
            assert!(drawn(&shown, COLOURS).contains(expected), "a part without time should not be drawn for {shown:?}");
        }
        assert_eq!(drawn(&split(0, 0), COLOURS), "", "a split without any time should draw nothing");
    }

    #[test]
    fn a_strip_has_a_row_per_window_that_has_time() {
        let page = strip(&[("Today", split(60, 60)), ("This week", split(0, 0)), ("This month", split(30, 90))], COLOURS);
        assert_eq!(page.matches("class=\"when\"").count(), 2, "a strip should skip the windows without time: {page}");
        assert!(page.starts_with("<div class=\"split strip\"><span class=\"when\">Today</span><div class=\"parts\">") && page.contains("<span class=\"when\">This month</span>"), "a strip should lead each row with its window: {page}");
        assert_eq!(strip(&[("Today", split(0, 0))], COLOURS), "", "a strip without any time should draw nothing");
    }
}
