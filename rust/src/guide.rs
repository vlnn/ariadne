pub struct View {
    pub name: &'static str,
    pub glyph: &'static str,
    pub title: &'static str,
    pub note: &'static str,
}

pub const VIEWS: [View; 6] = [
    View { name: "help", glyph: "questionmark.circle", title: "Help", note: "the keys, the filters and the views, as rows" },
    View { name: "stats", glyph: "chart.bar", title: "Stats", note: "bars in the side pane: by area, kind and due date, done per week, oldest open" },
    View { name: "board", glyph: "rectangle.split.3x1", title: "Board", note: "areas side by side, each with its open items" },
    View { name: "timeline", glyph: "calendar", title: "Timeline", note: "weeks across, areas down: what was done and what is due when" },
    View { name: "glance", glyph: "chart.bar.xaxis", title: "Glance", note: "the day at a glance: total, a timeline to the minute, bars by area, project and task · week: a lane per day · month: a calendar · ↩ lists its blocks to edit · ⌥↑ ⌥↓ step back and forward" },
    View { name: "time", glyph: "clock", title: "Time", note: "the blocks of today, with totals · inside: yesterday, week, lastweek, month, lastmonth or a date · ↩ on a block edits it" },
];

pub const LINES: [(&str, &str); 28] = [
    ("Type to find items", "every word must appear in the text · with nothing typed: today's picks, then suggestions"),
    ("#  ^  !  +", "type the bare symbol to see every area, project, kind or list as rows, with what they hold under them; ↩ on a row puts it in the line"),
    ("#area", "every area starting with that: #w is #work and #week · several mean any of them"),
    ("!idea  !project  !task", "only that kind"),
    ("^project", "on a new item or in Edit…: puts the task in that project, by any part of its name: ^shed · in the search: that project and its tasks"),
    ("+today  +all  +sug  +done", "today's list with finished ones · every open item · suggestions only · finished, newest first"),
    ("A line of plain words", "its last row captures it as a new item: text #area !idea due:+3 due:2026-12-24 !today"),
    ("↩ on an item", "a menu of what can be done with it: start the clock, today, done, drop, edit, copy"),
    ("⌘D  ⌘T  ⌘E", "on an item, in the list or in its menu, without going through the menu: done or reopen · on or off today's list · edit"),
    ("⇧↩ or ⌘⇧↩", "the same menu for everything listed, plus exports and the stats, board, timeline, glance and time of just those"),
    ("Edit…", "the item comes into the line as text #areas due:… and ↩ saves · for a list: #area adds, -#area removes, !kind, due:+3, due:none"),
    ("Start the clock", "first in an item's menu, so ↩ ↩ starts it and ends whatever was running · it also goes on today's list"),
    ("Words that are no item", "the last rows start the clock on them as a free line, or resume one logged before · #tags count as areas"),
    ("mail 14:30 · coffee -20m", "a time or a span at the end of the line starts the clock back then, so Start comes before any Capture · ↩ on the running row stops it"),
    ("⌘↩  ⌥↩", "in the list, whatever row is selected: ⌘↩ captures the line as a new item · ⌥↩ starts the clock on it"),
    ("lunch 30, chat 25, review", "with nothing running since a stop: fills that unclaimed time in order, and the last part keeps running · the Start rows also offer the whole gap, and the last time the display came on inside it"),
    ("+15m tea · 21:00 stand up", "a time first sets a reminder, shown in big letters when due: +15, +1h30m, +30s, 21:00, 9pm · a time already past means tomorrow"),
    ("daily 9:00 standup · every 45m water", "a repeat and a time repeats it: daily, weekdays, weekends, mon,thu 19:00 · every 45m, every 2h · until 18:00, until fri or until a date ends it"),
    ("reminders or rem", "every reminder waiting, next first; words after it narrow · ↩ on one: edit, cancel or skip the next, stop, show now · ⇧↩ stops all listed"),
    ("undo", "type it and ↩ takes back the last edit of a block or the last claim"),
    ("budget week #lexer 10h", "time you mean to give an area, a ^project or some words every day, week or month · budget alone lists them with what is logged so far · they are meters at the top of the glance · 0 as the length removes one"),
    ("⇧↩ in time", "retag every block listed: #area adds it to their free lines, -#area removes it · so time yesterday, ⇧↩, #work tags a day, and time month coffee, ⇧↩ a task · undo takes it back"),
    ("nudges", "type it: turn on or off a notification every few minutes saying what the clock thinks you are doing"),
    ("bar", "type it: install the SwiftBar plugin that shows the running task, or unclaimed time, in the menu bar"),
    ("⌥↑  ⌥↓  or  ⌃,  ⌃.", "in glance and time: one day, week or month earlier or later, whichever the line shows · also typed: yesterday, -3, 2026-11-27, lastweek, 2026-W47, lastmonth, 2026-10"),
    ("⌘W", "close the panel from anywhere"),
    ("⌃[", "one step back to the list from a menu, an edit, the help or a view · ⎋ always closes the panel"),
    ("stats, board, timeline, glance, time, help or ?", "type one and it is a row; ↩ opens it · words after it filter it: time yesterday · ? word or help word explains that word right in the list"),
];

pub fn view_named(name: &str) -> Option<&'static View> {
    VIEWS.iter().find(|view| view.name == name)
}

fn asked(typed: &str) -> String {
    let word = typed.trim().to_lowercase();
    match word.as_str() {
        "?" => "help".to_string(),
        "ribbon" => "glance".to_string(),
        _ => word,
    }
}

pub fn exact(typed: &str) -> Option<&'static View> {
    view_named(&asked(typed))
}

// "help word" explains the word in the list instead, so help takes no filter here
pub fn with_filter(typed: &str) -> Option<(&'static View, &str)> {
    let (first, rest) = typed.trim().split_once(char::is_whitespace)?;
    let view = exact(first).filter(|view| view.name != "help")?;
    Some((view, rest.trim_start()))
}

pub fn rough(typed: &str) -> Vec<&'static View> {
    let word = asked(typed);
    let begins = |view: &&View| word.chars().count() >= 2 && view.name.starts_with(&word) && view.name != word;
    VIEWS.iter().filter(begins).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(views: Vec<&View>) -> Vec<&str> {
        views.into_iter().map(|view| view.name).collect()
    }

    #[test]
    fn finds_a_view_by_its_whole_name() {
        for (typed, expected) in [("stats", Some("stats")), (" Board ", Some("board")), ("?", Some("help")), ("help", Some("help")), ("sta", None), ("stats now", None), ("time", Some("time")), ("ribbon", Some("glance"))] {
            assert_eq!(exact(typed).map(|view| view.name), expected, "exact({typed:?}) should be {expected:?}");
        }
    }

    #[test]
    fn reads_a_view_and_its_filter_from_one_line() {
        for (typed, expected) in [
            ("time yesterday", Some(("time", "yesterday"))),
            (" Glance  week #work ", Some(("glance", "week #work"))),
            ("ribbon lastweek", Some(("glance", "lastweek"))),
            ("stats now", Some(("stats", "now"))),
            ("board #w", Some(("board", "#w"))),
            ("time", None),
            ("time ", None),
            ("timer yesterday", None),
            ("sta now", None),
            ("help clock", None),
            ("? clock", None),
            ("", None),
        ] {
            assert_eq!(with_filter(typed).map(|(view, filter)| (view.name, filter)), expected, "with_filter({typed:?}) should be {expected:?}");
        }
    }

    #[test]
    fn offers_views_from_two_letters_on() {
        for (typed, expected) in [("st", vec!["stats"]), ("ti", vec!["timeline", "time"]), ("gl", vec!["glance"]), ("s", vec![]), ("stats", vec![]), ("he", vec!["help"]), ("xyz", vec![])] {
            assert_eq!(names(rough(typed)), expected, "rough({typed:?}) should offer {expected:?}");
        }
    }
}
