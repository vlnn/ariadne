mod capture;
mod edn;
mod filter;
mod item;
mod pdf;
mod render;
mod store;
mod ui;
mod view;

use chrono::NaiveDate;
use serde_json::Value;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use store::Store;
use view::{Query, Scope};

const USAGE: &str = "usage:
  areas add <text #area !idea|!project due:YYYY-MM-DD|+N|today|tomorrow !today>
  areas list [scope] [query]
  areas export <md|org|pdf> [scope] [query]
scopes: today, suggested, all, area:<name>";

struct Request<'a> {
    scope: Scope,
    query: &'a str,
    id: &'a str,
    today: NaiveDate,
}

fn today() -> NaiveDate {
    let pinned = env::var("AREAS_TODAY").ok().and_then(|text| item::parse_day(&text));
    pinned.unwrap_or_else(|| chrono::Local::now().date_naive())
}

fn arg(args: &[String], index: usize) -> &str {
    args.get(index).map_or("", String::as_str)
}

fn request(args: &[String]) -> Request<'_> {
    Request { scope: Scope::parse(arg(args, 0)), query: arg(args, 1), id: arg(args, 2), today: today() }
}

fn setting(name: &str) -> String {
    env::var(name).unwrap_or_default()
}

fn slug(text: &str) -> String {
    let dashed: String = text.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    dashed.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-")
}

fn export_path(store: &Store, request: &Request, format: &str) -> PathBuf {
    let name = slug(&format!("{} {} {}", request.scope.uid(), request.query, item::format_day(request.today)));
    store.dir.join("export").join(format!("{name}.{format}"))
}

fn write_text(path: &Path, text: String) -> Result<(), String> {
    fs::write(path, text).map_err(|error| format!("{}: {error}", path.display()))
}

fn export(store: &Store, request: &Request, format: &str) -> Result<PathBuf, String> {
    let query = Query::parse(request.query);
    let rows = view::rows(&store.items, &request.scope, &query, request.today);
    let title = render::title(&request.scope, request.query, request.today);
    let overview = render::overview(&rows, &request.scope, &query, title);
    let path = export_path(store, request, format);
    fs::create_dir_all(store.dir.join("export")).map_err(|error| format!("{}: {error}", path.display()))?;
    match format {
        "md" => write_text(&path, render::markdown(&overview))?,
        "org" => write_text(&path, render::org(&overview))?,
        "pdf" => pdf::write(&overview, pdf::page_named(&setting("pdf_page")), &pdf::font_path(&setting("pdf_font"))?, &path)?,
        other => return Err(format!("unknown export format {other:?}")),
    }
    Ok(path)
}

fn send(command: &str, path: &Path) -> Result<String, String> {
    let script = format!("{command} \"$1\"");
    let output = Command::new("/bin/sh").args(["-c", &script, "areas"]).arg(path).output();
    match output {
        Ok(output) if output.status.success() => Ok(format!("Sent {}", path.display())),
        Ok(output) => Err(format!("send command failed: {}", String::from_utf8_lossy(&output.stderr).trim())),
        Err(error) => Err(format!("send command failed: {error}")),
    }
}

fn selected<'a>(store: &'a mut Store, request: &Request) -> Result<&'a mut item::Item, String> {
    if request.id.is_empty() {
        return Err("Select an item first".into());
    }
    store.find_mut(request.id)
}

fn capture_item(store: &mut Store, line: &str, today: NaiveDate) -> Result<String, String> {
    let draft = capture::parse(line, today);
    if draft.text.is_empty() {
        return Err("Type some text to capture".into());
    }
    let item = store.add(draft, today);
    let areas = item.areas.iter().map(|area| format!("#{area}")).collect::<Vec<_>>().join(" ");
    let message = format!("Captured {} “{}” in {areas}", item.kind.name(), item.text);
    store.save().map(|_| message)
}

fn mutate(store: &mut Store, request: &Request, change: fn(&mut item::Item, NaiveDate)) -> Result<Value, String> {
    change(selected(store, request)?, request.today);
    store.save()?;
    Ok(ui::load(store, &request.scope, request.query, request.today))
}

fn ui_capture(store: &mut Store, request: &Request) -> Result<Value, String> {
    let message = capture_item(store, request.query, request.today)?;
    let action = ui::load(store, &request.scope, "", request.today);
    Ok(ui::with_status(ui::with_cleared_query(action), &message))
}

fn ui_export(store: &Store, request: &Request, format: &str) -> Result<Value, String> {
    let path = export(store, request, format)?;
    let action = ui::items_only(store, &request.scope, request.query, request.today);
    let command = setting("pdf_command");
    if format == "pdf" && !command.trim().is_empty() {
        return send(command.trim(), &path).map(|message| ui::with_status(action, &message));
    }
    let shown = path.display().to_string();
    Ok(ui::with_open_file(ui::with_status(action, &format!("Wrote {shown}")), &shown))
}

fn ui_action(verb: &str, args: &[String]) -> Result<Value, String> {
    let request = request(args);
    let mut store = Store::open(store::data_dir())?;
    match verb {
        "start" => Ok(ui::start(&store, &request.scope, request.query, request.today)),
        "load" => Ok(ui::load(&store, &request.scope, request.query, request.today)),
        "items" => Ok(ui::items_only(&store, &request.scope, request.query, request.today)),
        "add" => ui_capture(&mut store, &request),
        "today" => mutate(&mut store, &request, item::Item::toggle_today),
        "done" => mutate(&mut store, &request, item::Item::toggle_done),
        "drop" => mutate(&mut store, &request, |item, _| item.drop_it()),
        "md" | "org" | "pdf" => ui_export(&store, &request, verb),
        other => Err(format!("unknown ui action {other:?}")),
    }
}

fn act_export(store: &Store, request: &Request, format: &str) -> Result<String, String> {
    let path = export(store, request, format)?;
    let command = setting("pdf_command");
    if format == "pdf" && !command.trim().is_empty() {
        return send(command.trim(), &path).map(|message| format!("notify\t{message}"));
    }
    Ok(format!("open\t{}", path.display()))
}

fn act_change(store: &mut Store, id: &str, change: fn(&mut item::Item, NaiveDate)) -> Result<String, String> {
    change(store.find_mut(id)?, today());
    store.save().map(|_| "reopen\t".to_string())
}

fn act(store: &mut Store, argument: &str) -> Result<String, String> {
    let scope = setting("scope");
    let request = Request { scope: Scope::parse(&scope), query: argument, id: "", today: today() };
    match setting("action").as_str() {
        "today" => act_change(store, argument, item::Item::toggle_today),
        "done" => act_change(store, argument, item::Item::toggle_done),
        "drop" => act_change(store, argument, |item, _| item.drop_it()),
        "add" => capture_item(store, argument, request.today).map(|message| format!("notify\t{message}")),
        format @ ("pdf" | "md" | "org") => act_export(store, &request, format),
        other => Err(format!("unknown action {other:?}")),
    }
}

fn filter_feedback(text: &str) -> Value {
    match Store::open(store::data_dir()) {
        Ok(store) => filter::feedback(&store, text, today()),
        Err(message) => filter::failure(&message),
    }
}

fn list(store: &Store, request: &Request) -> String {
    let query = Query::parse(request.query);
    let rows = view::rows(&store.items, &request.scope, &query, request.today);
    let title = render::title(&request.scope, request.query, request.today);
    render::markdown(&render::overview(&rows, &request.scope, &query, title))
}

fn cli(args: &[String]) -> Result<String, String> {
    let mut store = Store::open(store::data_dir())?;
    match arg(args, 0) {
        "add" => capture_item(&mut store, &args[1..].join(" "), today()),
        "act" => act(&mut store, arg(args, 1)),
        "list" => Ok(list(&store, &request(&args[1..])).trim_end().to_string()),
        "export" => export(&store, &request(&args[2..]), arg(args, 1)).map(|path| path.display().to_string()),
        _ => Err(USAGE.into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if arg(&args, 0) == "ui" {
        let action = ui_action(arg(&args, 1), args.get(2..).unwrap_or_default());
        println!("{}", action.unwrap_or_else(|message| ui::failure(&message)));
        return ExitCode::SUCCESS;
    }
    if arg(&args, 0) == "filter" {
        println!("{}", filter_feedback(arg(&args, 1)));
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
