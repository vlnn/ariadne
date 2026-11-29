mod capture;
mod charts;
mod edit;
mod edn;
mod export;
mod guide;
mod html;
mod item;
mod panel;
mod pdf;
mod recent;
mod render;
mod search;
mod store;
mod view;

use chrono::NaiveDate;
use panel::Spot;
use render::Overview;
use serde_json::Value;
use std::env;
use std::process::ExitCode;
use store::Store;

const USAGE: &str = "usage:
  areas add <text #area !idea|!project due:YYYY-MM-DD|+N|today|tomorrow !today>
  areas list [search]
  areas export <md|org|pdf> [search]
search: words, #area, !idea, !project, +today, +all, +sug, +done; empty lists today and suggestions";

fn today() -> NaiveDate {
    let pinned = env::var("AREAS_TODAY").ok().and_then(|text| item::parse_day(&text));
    pinned.unwrap_or_else(|| chrono::Local::now().date_naive())
}

fn arg(args: &[String], index: usize) -> &str {
    args.get(index).map_or("", String::as_str)
}

fn overview<'a>(store: &'a Store, typed: &str, today: NaiveDate) -> Overview<'a> {
    let search = search::parse(typed);
    let found = search::found(&store.items, &search, today);
    let title = format!("{} · {}", search::describe(&search), item::format_day(today));
    render::overview(&found, &search.query, title)
}

fn left(store: &Store, args: &[String]) -> Value {
    let spot = Spot { view: arg(args, 0), back: arg(args, 1), typed: arg(args, 2), selected: "" };
    if spot.view.is_empty() && recent::is_echo(recent::now(), recent::last_back()) {
        return serde_json::json!({});
    }
    if !spot.view.is_empty() {
        recent::note_back();
    }
    panel::leave(store, &spot, today())
}

fn panel_action(verb: &str, args: &[String]) -> Result<Value, String> {
    let mut store = Store::open(store::data_dir())?;
    let spot = Spot { typed: arg(args, 0), selected: arg(args, 1), view: arg(args, 2), back: arg(args, 3) };
    match verb {
        "start" => Ok(panel::start(&store, spot.typed, today())),
        "typed" => panel::typed(&store, &spot, today()),
        "enter" => panel::enter(&mut store, &spot, today()),
        "all" => panel::all(&store, &spot, today()),
        "leave" => Ok(left(&store, args)),
        other => Err(format!("unknown ui action {other:?}")),
    }
}

fn cli(args: &[String]) -> Result<String, String> {
    let mut store = Store::open(store::data_dir())?;
    let rest = |from: usize| args.get(from..).unwrap_or_default().join(" ");
    match arg(args, 0) {
        "add" => capture::record(&mut store, &rest(1), today()),
        "list" => Ok(render::markdown(&overview(&store, &rest(1), today())).trim_end().to_string()),
        "export" => export::write(&store.dir, &overview(&store, &rest(2), today()), arg(args, 1)).map(|path| path.display().to_string()),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if arg(&args, 0) == "ui" {
        let action = panel_action(arg(&args, 1), args.get(2..).unwrap_or_default());
        println!("{}", action.unwrap_or_else(|message| panel::failure(&message)));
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
