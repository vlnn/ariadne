use crate::days::{self, Window};
use crate::edn::{self, keyword, string, Edn};
use crate::timewords;
use chrono::{Duration, NaiveDate};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const FILE_NAME: &str = "budgets.edn";
pub const HOW: &str = "budget [day|week|month] #area or ^project or words, then a length: budget week #lexer 10h · 0 removes it";
const NEEDS_LENGTH: &str = "end with a length: 10h, 45m, 1h30m · or 0 to remove the budget";
const NEEDS_WHAT: &str = "say what the time is for before the length: #area, ^project or words";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Period {
    Day,
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Budget {
    pub period: Period,
    pub what: String,
    pub target: Duration,
}

#[derive(Debug, PartialEq)]
pub struct Asked {
    pub period: Period,
    pub what: String,
    pub target: Option<Duration>,
}

impl Period {
    pub fn name(self) -> &'static str {
        match self {
            Period::Day => "day",
            Period::Week => "week",
            Period::Month => "month",
        }
    }

    pub fn window(self, day: NaiveDate, starts: Duration) -> Window {
        match self {
            Period::Day => days::day_holding(day, starts),
            Period::Week => days::week_holding(day, starts),
            Period::Month => days::month_holding(day, starts),
        }
    }
}

fn period_of(word: &str) -> Option<Period> {
    match word.to_lowercase().as_str() {
        "day" | "daily" | "today" => Some(Period::Day),
        "week" | "weekly" => Some(Period::Week),
        "month" | "monthly" => Some(Period::Month),
        _ => None,
    }
}

fn length(words: &[&str]) -> Option<Duration> {
    timewords::span(&format!("+{}", words.concat()), '+', false)
}

fn target_at_the_end<'a>(words: &'a [&'a str]) -> Option<(Option<Duration>, &'a [&'a str])> {
    let (last, before) = words.split_last()?;
    if matches!(last.to_lowercase().as_str(), "0" | "none") {
        return Some((None, before));
    }
    let two = before.split_last().filter(|(second, _)| length(&[second]).is_some()).and_then(|(second, rest)| length(&[second, last]).map(|found| (Some(found), rest)));
    two.or_else(|| length(&[last]).map(|found| (Some(found), before)))
}

pub fn is_asked(typed: &str) -> bool {
    matches!(typed.split_whitespace().next().map(str::to_lowercase).as_deref(), Some("budget" | "budgets"))
}

pub fn parse(typed: &str) -> Result<Asked, String> {
    let words: Vec<&str> = typed.split_whitespace().skip(1).collect();
    let (period, rest) = match words.first().and_then(|word| period_of(word)) {
        Some(period) => (period, &words[1..]),
        None => (Period::Week, &words[..]),
    };
    let (target, what) = target_at_the_end(rest).ok_or(NEEDS_LENGTH)?;
    if what.is_empty() {
        return Err(NEEDS_WHAT.to_string());
    }
    Ok(Asked { period, what: what.join(" "), target })
}

pub fn line_of(budget: &Budget) -> String {
    let (hours, minutes) = (budget.target.num_minutes() / 60, budget.target.num_minutes() % 60);
    let spelled = match (hours, minutes) {
        (0, minutes) => format!("{minutes}m"),
        (hours, 0) => format!("{hours}h"),
        (hours, minutes) => format!("{hours}h{minutes}m"),
    };
    format!("budget {} {} {spelled}", budget.period.name(), budget.what)
}

fn same(budget: &Budget, asked: &Asked) -> bool {
    budget.period == asked.period && budget.what.to_lowercase() == asked.what.to_lowercase()
}

pub fn existing<'a>(budgets: &'a [Budget], asked: &Asked) -> Option<&'a Budget> {
    budgets.iter().find(|budget| same(budget, asked))
}

pub fn set(budgets: &mut Vec<Budget>, asked: &Asked) -> Result<String, String> {
    let had = budgets.iter().position(|budget| same(budget, asked));
    let named = format!("{} a {}", asked.what, asked.period.name());
    match (asked.target, had) {
        (None, None) => Err(format!("There is no budget on {named}")),
        (None, Some(index)) => {
            budgets.remove(index);
            Ok(format!("Removed the budget on {named}"))
        }
        (Some(target), had) => {
            let budget = Budget { period: asked.period, what: asked.what.clone(), target };
            match had {
                Some(index) => budgets[index] = budget,
                None => budgets.push(budget),
            }
            Ok(format!("Budget on {named}: {}", crate::clock::hm(target)))
        }
    }
}

fn budget_form(budget: &Budget) -> Edn {
    Edn::Map(vec![(keyword("period"), keyword(budget.period.name())), (keyword("what"), string(&budget.what)), (keyword("minutes"), Edn::Int(budget.target.num_minutes()))])
}

fn budget_of(form: &Edn) -> Result<Budget, String> {
    let Edn::Map(entries) = form else {
        return Err(format!("expected a budget map, found {form}"));
    };
    let (mut period, mut what, mut minutes) = (None, None, None);
    for (key, value) in entries {
        match (key, value) {
            (Edn::Keyword(name), Edn::Keyword(word)) if name == "period" => period = period_of(word),
            (Edn::Keyword(name), Edn::Str(text)) if name == "what" => what = Some(text.clone()),
            (Edn::Keyword(name), Edn::Int(number)) if name == "minutes" => minutes = Some(*number),
            _ => {}
        }
    }
    match (period, what, minutes) {
        (Some(period), Some(what), Some(minutes)) => Ok(Budget { period, what, target: Duration::minutes(minutes) }),
        _ => Err(format!("a budget needs :period, :what and :minutes: {form}")),
    }
}

pub fn parse_budgets(source: &str) -> Result<Vec<Budget>, String> {
    match edn::parse(source)? {
        Edn::Vector(forms) => forms.iter().map(budget_of).collect(),
        other => Err(format!("{FILE_NAME} should hold one vector of budgets, found {other}")),
    }
}

pub fn write_budgets(budgets: &[Budget]) -> String {
    let forms: Vec<Edn> = budgets.iter().map(budget_form).collect();
    edn::write_lines(&forms)
}

pub fn load(dir: &Path) -> Result<Vec<Budget>, String> {
    let path = dir.join(FILE_NAME);
    match fs::read_to_string(&path) {
        Ok(source) => parse_budgets(&source).map_err(|error| format!("{}: {error}", path.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

pub fn save(dir: &Path, budgets: &[Budget]) -> Result<(), String> {
    let path = dir.join(FILE_NAME);
    let scratch = dir.join(format!(".{FILE_NAME}.tmp"));
    fs::create_dir_all(dir).and_then(|_| fs::write(&scratch, write_budgets(budgets))).and_then(|_| fs::rename(&scratch, &path)).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hours(number: i64) -> Duration {
        Duration::hours(number)
    }

    #[test]
    fn reads_a_budget_from_the_line() {
        for (typed, period, what, target) in [
            ("budget week #lexer 10h", Period::Week, "#lexer", Some(Duration::hours(10))),
            ("budget #lexer 10h", Period::Week, "#lexer", Some(Duration::hours(10))),
            ("budget day ^shed 45m", Period::Day, "^shed", Some(Duration::minutes(45))),
            ("budget monthly deep work 1h 30m", Period::Month, "deep work", Some(Duration::minutes(90))),
            ("budget month review pr 212 2h", Period::Month, "review pr 212", Some(Duration::hours(2))),
            ("budget week #lexer 0", Period::Week, "#lexer", None),
            ("budgets day reading none", Period::Day, "reading", None),
        ] {
            assert_eq!(parse(typed), Ok(Asked { period, what: what.to_string(), target }), "{typed:?} should budget {target:?} a {period:?} on {what:?}");
        }
    }

    #[test]
    fn says_what_is_missing() {
        for (typed, problem) in [("budget week #lexer", NEEDS_LENGTH), ("budget", NEEDS_LENGTH), ("budget week 10h", NEEDS_WHAT), ("budget review pr 212", NEEDS_LENGTH)] {
            assert_eq!(parse(typed), Err(problem.to_string()), "{typed:?} should be refused with what is missing");
        }
        assert!(is_asked("Budget week") && is_asked("budgets") && !is_asked("budgeting course"), "only the word budget first should ask for budgets");
    }

    #[test]
    fn sets_replaces_and_removes() {
        let mut budgets = Vec::new();
        let said: Vec<Result<String, String>> = ["budget week #lexer 10h", "budget week #LEXER 8h", "budget day #lexer 1h", "budget week #lexer 0", "budget week #lexer 0"].iter().map(|typed| set(&mut budgets, &parse(typed).unwrap())).collect();
        let expected = [Ok("Budget on #lexer a week: 10:00"), Ok("Budget on #LEXER a week: 8:00"), Ok("Budget on #lexer a day: 1:00"), Ok("Removed the budget on #lexer a week"), Err("There is no budget on #lexer a week")];
        assert_eq!(said, expected.map(|result| result.map(str::to_string).map_err(str::to_string)), "set should add, replace the same period and target, and remove");
        assert_eq!(budgets, [Budget { period: Period::Day, what: "#lexer".into(), target: hours(1) }], "only the day budget should be left");
    }

    #[test]
    fn a_budget_comes_back_as_the_line_that_sets_it_and_survives_the_file() {
        let budgets = vec![Budget { period: Period::Week, what: "#lexer".into(), target: hours(10) }, Budget { period: Period::Day, what: "deep \"work\"".into(), target: Duration::minutes(90) }, Budget { period: Period::Month, what: "^shed".into(), target: Duration::minutes(45) }];
        let lines: Vec<String> = budgets.iter().map(line_of).collect();
        assert_eq!(lines, ["budget week #lexer 10h", "budget day deep \"work\" 1h30m", "budget month ^shed 45m"], "line_of should spell the budget as it is typed");
        assert_eq!(parse_budgets(&write_budgets(&budgets)), Ok(budgets), "budgets should read back as written");
        assert!(parse_budgets("[{:what \"x\"}]").is_err(), "a budget without period or minutes should be refused");
    }

    #[test]
    fn a_period_is_the_day_week_or_month_holding_a_day() {
        let day = NaiveDate::from_ymd_opt(2026, 11, 26).unwrap();
        let spans: Vec<(String, i64)> = [Period::Day, Period::Week, Period::Month].iter().map(|period| period.window(day, Duration::zero())).map(|window| (window.day.to_string(), window.days())).collect();
        assert_eq!(spans, [("2026-11-26".to_string(), 1), ("2026-11-23".to_string(), 7), ("2026-11-01".to_string(), 30)], "a period should span the day, its week from Monday, or its month");
    }
}
