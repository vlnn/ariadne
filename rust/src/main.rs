mod aliases;
mod amend;
mod ask;
mod bar;
mod board;
mod budget;
mod capture;
mod charts;
mod clock;
mod days;
mod demo;
mod edit;
mod edn;
mod export;
mod gaps;
mod glance;
mod guide;
mod html;
mod item;
mod line;
mod journal;
mod keys;
mod nudge;
mod panel;
mod pdf;
mod project;
mod recent;
mod remind;
mod render;
mod repeats;
mod resume;
mod retag;
mod search;
mod split;
mod store;
mod system;
mod timeline;
mod timewords;
mod undo;
mod view;

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use panel::Spot;
use render::Overview;
use serde_json::Value;
use std::env;
use std::process::ExitCode;
use store::Store;

const USAGE: &str = "usage:
  ariadne add <text #area !idea|!project due:YYYY-MM-DD|+N|today|tomorrow|fri|week, or !fri for short, !today>
  ariadne list [search]
  ariadne export <md|org|pdf> [search]
  ariadne clock                      what is running and how much is logged today
  ariadne clock start <line [14:30|-20m]>
  ariadne clock stop
  ariadne remind                     the reminders waiting, next first
  ariadne remind <+15m|21:00|daily 9:00|every 45m> <text> [until 18:00|fri|YYYY-MM-DD]
  ariadne remind fire <id>           what a reminder's agent runs: the text to show; a repeat moves on
  ariadne budget                     the budgets, as the lines that set them
  ariadne budget [day|week|month] <#area|^project|words> <10h|45m|0>
  ariadne undo                     take back the last edit of a block or the last claim
  ariadne import-tally <path/to/tally.db>
  ariadne nudge [on|off]           what a nudge would say now; or install or remove the launchd agent
  ariadne bar <plugin>|install     the SwiftBar menu; or write the plugin into SwiftBar's folder
  ariadne demo [on|off|anew]       which data is in use; or switch to made-up data that shows every feature, back, or make it afresh
search: words, #area, !idea, !project, !fri (due by), +today, +all, +sug, +done, +dropped; empty lists today's picks";

fn pinned_now() -> Option<NaiveDateTime> {
    let moment = env::var("ARIADNE_NOW").ok().and_then(|text| journal::parse_moment(&text));
    let noon = NaiveTime::from_hms_opt(12, 0, 0).unwrap_or(NaiveTime::MIN);
    let day = || env::var("ARIADNE_TODAY").ok().and_then(|text| item::parse_day(&text)).map(|day| day.and_time(noon));
    moment.or_else(day)
}

fn now() -> NaiveDateTime {
    pinned_now().unwrap_or_else(|| chrono::Local::now().naive_local())
}

fn chat_model() -> Option<ask::Chat> {
    let setting = |name: &str| env::var(name).unwrap_or_default();
    let folder = env::var_os("alfred_workflow_cache").map_or_else(env::temp_dir, std::path::PathBuf::from);
    ask::chat(&setting("chat_url"), &setting("chat_model"), &setting("chat_key"), folder)
}

fn opened() -> Result<Store, String> {
    let starts = days::offset(&env::var("day_starts").unwrap_or_default());
    let dir = store::data_dir();
    if let Some(message) = store::stranded(&dir) {
        return Err(message);
    }
    let mut store = Store::open(dir, now(), starts)?;
    store.aliases = aliases::parse(&env::var("tag_aliases").unwrap_or_default());
    store.work = split::work_areas(&env::var("work_areas").unwrap_or_default(), &store.aliases);
    store.chat = chat_model();
    Ok(store)
}

fn clock_command(store: &mut Store, args: &[String]) -> Result<String, String> {
    let line = args.get(1..).unwrap_or_default().join(" ");
    match arg(args, 0) {
        "" => Ok(clock::status(&store.journal, &store.items, store.today_window(), store.now)),
        "stop" => clock::stop(&mut store.journal, store.now, &store.items),
        "start" => {
            let typed = timewords::parse(&line, store.now);
            if !typed.problem.is_empty() || typed.line.is_empty() {
                return Err(if typed.problem.is_empty() { timewords::NEEDS_TEXT.to_string() } else { typed.problem });
            }
            let target = store.target(&typed.line);
            clock::start(&mut store.journal, target, typed.at, store.now, &store.items)
        }
        other => Err(format!("unknown clock command {other:?}")),
    }
}

fn arg(args: &[String], index: usize) -> &str {
    args.get(index).map_or("", String::as_str)
}

fn nudge_command(store: &Store, word: &str) -> Result<String, String> {
    let chosen = nudge::from_env();
    match word {
        "on" => nudge::turn_on(&chosen),
        "off" => nudge::turn_off(),
        _ => Ok(nudge::message(&store.journal, &store.items, store.now, store.today(), &chosen, nudge::idle()).unwrap_or_default()),
    }
}

fn waiting(store: &Store) -> String {
    let told = |reminder: &remind::Reminder| format!("{}  ·  {}", remind::said(reminder, store.now), remind::until(reminder.at, store.now));
    store.reminders.pending.iter().map(told).collect::<Vec<_>>().join("\n")
}

// an agent of launchd fires a reminder of your own, whichever data is in use
fn fired(store: &Store, word: &str) -> Result<String, String> {
    if let Some(id) = word.strip_prefix(remind::SHOW) {
        return Ok(store.reminders.find(id).map(|reminder| reminder.text.clone()).unwrap_or_default());
    }
    let mut own = remind::Reminders::open(demo::own(&store.dir))?;
    remind::fire(&mut own, word, store.now)
}

fn demo_command(store: &mut Store, word: &str) -> Result<String, String> {
    match word {
        "" => Ok(demo::state(store)),
        "on" => demo::enter(store),
        "off" => demo::leave(store),
        "anew" => demo::renew(store),
        other => Err(format!("unknown demo command {other:?}: demo on, demo off or demo anew")),
    }
}

fn reminded(store: &mut Store, line: &str) -> Result<String, String> {
    let chosen = remind::wanted(line, store.now).ok_or("A reminder starts with a time or a repeat: +15m tea · 21:00 stand up · daily 9:00 standup · every 45m water")?;
    remind::set(&mut store.reminders, &chosen, line, store.now)
}

fn remind_command(store: &mut Store, args: &[String]) -> Result<String, String> {
    match arg(args, 0) {
        "" => Ok(waiting(store)),
        "fire" => fired(store, arg(args, 1)),
        _ => reminded(store, &args.join(" ")),
    }
}

fn added(store: &mut Store, line: &str, today: NaiveDate) -> Result<String, String> {
    if remind::wanted(line, store.now).is_some() {
        return reminded(store, line);
    }
    capture::record(store, line, today)
}

fn budget_command(store: &mut Store, args: &[String]) -> Result<String, String> {
    if args.is_empty() {
        return Ok(store.budgets.iter().map(budget::line_of).collect::<Vec<_>>().join("\n"));
    }
    let message = budget::set(&mut store.budgets, &budget::parse(&format!("budget {}", args.join(" ")))?)?;
    budget::save(&store.dir, &store.budgets)?;
    Ok(message)
}

fn bar_command(store: &Store, word: &str) -> Result<String, String> {
    if word == "install" {
        return bar::install();
    }
    let hours = nudge::from_env();
    let steps = bar::ladder(&env::var("unclaimed_ladder").unwrap_or_default());
    let gap = bar::gap(&store.journal, store.now, &hours);
    let sounds = !matches!(env::var("unclaimed_sounds").unwrap_or_default().trim().to_lowercase().as_str(), "0" | "no" | "off" | "false");
    bar::alert(gap, &steps, sounds, &hours);
    Ok(bar::menu(store, word, gap, &steps))
}

fn overview<'a>(store: &'a Store, typed: &str, today: NaiveDate) -> Overview<'a> {
    let search = search::parse(typed, &store.items);
    let found = search::found(&store.items, &search, today);
    let title = format!("{} · {}", search::describe(&search), item::format_day(today));
    render::overview(&found, &search.query, title)
}

fn left(store: &Store, args: &[String]) -> Value {
    let spot = Spot { view: arg(args, 0), back: arg(args, 1), typed: arg(args, 2), selected: "" };
    if recent::is_echo(recent::now(), recent::last_back()) {
        return serde_json::json!({});
    }
    let answer = panel::leave(store, &spot, store.today());
    if answer.get("finish").is_none() {
        recent::note_back();
    }
    answer
}

fn typed_line(args: &[String]) -> Option<&str> {
    match arg(args, 1) {
        "tick" | "moved" | "draft" | "draft-save" => None,
        "leave" | "arrow-back" => args.get(4).map(String::as_str),
        _ => args.get(2).map(String::as_str),
    }
}

// set by the hotkey that opens the panel in a view of its own
fn first_view() -> Option<String> {
    env::var("starts_in").ok().map(|view| view.trim().to_string()).filter(|view| !view.is_empty())
}

fn first_shown(store: &Store, verb: &str, typed: &str, today: NaiveDate) -> Result<Value, String> {
    match (first_view(), verb) {
        (Some(view), "start") => panel::start_in(store, &view, today),
        (Some(view), _) => panel::opened_in(store, &view, today),
        (None, "start") => Ok(panel::start(store, typed, today)),
        (None, _) => Ok(panel::opened(store, typed, today)),
    }
}

fn panel_action(verb: &str, args: &[String]) -> Result<Value, String> {
    let mut store = opened()?;
    store.scope = env::var("scope").unwrap_or_default().trim().to_string();
    let today = store.today();
    let spot = Spot { typed: arg(args, 0), selected: arg(args, 1), view: arg(args, 2), back: arg(args, 3) };
    match verb {
        "start" => {
            gaps::warm(&store.power);
            first_shown(&store, verb, spot.typed, today)
        }
        "opened" => first_shown(&store, verb, spot.typed, today),
        "typed" => panel::edited(&mut store, &spot, today),
        "enter" => panel::enter(&mut store, &spot, today),
        "tab" => panel::tab(&store, &spot, today),
        "draft" => Ok(panel::draft::typed(&store, arg(args, 0), today)),
        "draft-save" => Ok(panel::draft::saved(&mut store, arg(args, 1), arg(args, 0), arg(args, 2), today)),
        key if panel::is_key(key) => panel::shortcut(&mut store, key, &spot, today),
        "all" => panel::all(&store, &spot, today),
        "leave" => Ok(left(&store, args)),
        "arrow-back" if arg(args, 0).is_empty() => Ok(serde_json::json!({})),
        "arrow-back" => Ok(left(&store, args)),
        "moved" => panel::moved(&mut store, arg(args, 0), &Spot { typed: arg(args, 1), selected: "", view: arg(args, 2), back: "" }, arg(args, 3), today),
        "tick" => Ok(panel::tick(&store, arg(args, 0), arg(args, 1), arg(args, 2), arg(args, 3))),
        "earlier" => panel::step(&store, &spot, -1, today),
        "later" => panel::step(&store, &spot, 1, today),
        other => Err(format!("unknown ui action {other:?}")),
    }
}

fn cli(args: &[String]) -> Result<String, String> {
    let mut store = opened()?;
    let today = store.today();
    let rest = |from: usize| args.get(from..).unwrap_or_default().join(" ");
    match arg(args, 0) {
        "ask-help" => {
            panel::ask_help(&store, &rest(1));
            Ok(String::new())
        }
        "add" => added(&mut store, &rest(1), today),
        "remind" => remind_command(&mut store, &args[1..]),
        "line" => Ok(line::listed(&store, &rest(1), today).to_string()),
        "line-act" => line::acted(&mut store, arg(args, 1), today),
        "budget" => budget_command(&mut store, &args[1..]),
        "clock" => clock_command(&mut store, &args[1..]),
        "undo" => undo::undo(&mut store.journal),
        "import-tally" => clock::import_tally(&mut store.journal, std::path::Path::new(arg(args, 1)), &store.items, &store.aliases),
        "nudge" => nudge_command(&store, arg(args, 1)),
        "bar" => bar_command(&store, arg(args, 1)),
        "demo" => demo_command(&mut store, arg(args, 1)),
        "list" => Ok(render::markdown(&overview(&store, &rest(1), today)).trim_end().to_string()),
        "export" => export::write(&store.dir, &overview(&store, &rest(2), today), arg(args, 1)).map(|path| path.display().to_string()),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if arg(&args, 0) == "ui" {
        let action = panel_action(arg(&args, 1), args.get(2..).unwrap_or_default());
        let answer = action.unwrap_or_else(|message| panel::failure(&message));
        let answer = if chat_model().is_some() { panel::with_pulse(answer, typed_line(&args)) } else { answer };
        println!("{}", panel::with_hint(answer, typed_line(&args)));
        return ExitCode::SUCCESS;
    }
    match cli(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
