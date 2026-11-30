use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-clock-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn ariadne(dir: &Path, now: &str, args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ariadne"));
    command.args(args).env("ariadne_system", "off").env("ariadne_dir", dir).env("ARIADNE_NOW", now).env_remove("ARIADNE_TODAY").env_remove("day_starts");
    command.output().unwrap()
}

fn said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn starts_switches_backfills_and_stops_from_the_terminal() {
    let dir = scratch("cli");
    assert_eq!(said(&ariadne(&dir, "2026-11-29T09:00", &["add", "Fix tap #home"])), "Captured task “Fix tap” in #home", "add should capture the item");
    assert_eq!(said(&ariadne(&dir, "2026-11-29T09:00", &["clock", "start", "mail", "#work"])), "mail #work from 09:00", "clock start should start a free line");
    assert_eq!(said(&ariadne(&dir, "2026-11-29T10:00", &["clock", "start", "fix", "tap", "09:30"])), "Fix tap from 09:30", "a line that is an item's text should start the item, backfilled");
    assert_eq!(said(&ariadne(&dir, "2026-11-29T10:10", &["clock"])), "▶ Fix tap · 0:40 since 09:30  ·  1:10 logged today", "clock should report what runs");
    assert_eq!(said(&ariadne(&dir, "2026-11-29T10:30", &["clock", "stop"])), "Stopped Fix tap · 1:00", "clock stop should report the block");
    let journal = std::fs::read_to_string(dir.join("journal.edn")).unwrap();
    assert_eq!(journal.lines().count(), 3, "the journal should hold the two starts and the stop, one per line");
    assert!(journal.contains(":line \"mail #work\"") && journal.contains(":item \"") && journal.contains(":stop true"), "the journal should record a line, an item and a stop:\n{journal}");
}

#[test]
fn refuses_what_cannot_be_clocked() {
    let dir = scratch("refuse");
    for (args, expected) in [
        (vec!["clock", "stop"], "Nothing is running"),
        (vec!["clock", "start", "mail", "18:00"], "18:00 has not happened yet · a time first makes a reminder"),
        (vec!["clock", "start", "14:30"], "Type what you were doing before the time"),
        (vec!["clock", "start"], "Type what you were doing before the time"),
    ] {
        let output = ariadne(&dir, "2026-11-29T15:00", &args);
        let refusal = String::from_utf8_lossy(&output.stderr).trim().to_string();
        assert_eq!((output.status.code(), refusal), (Some(1), expected.to_string()), "{args:?} should be refused");
    }
}

#[test]
fn the_day_start_setting_moves_the_small_hours_to_the_evening_before() {
    let dir = scratch("daystart");
    ariadne(&dir, "2026-11-28T23:00", &["clock", "start", "late", "work"]);
    let mut command = Command::new(env!("CARGO_BIN_EXE_ariadne"));
    command.args(["clock"]).env("ariadne_dir", &dir).env("ARIADNE_NOW", "2026-11-29T01:00").env("day_starts", "04:00");
    assert_eq!(said(&command.output().unwrap()), "▶ late work · 2:00 since 23:00  ·  2:00 logged today", "with the day starting at 04:00, one o'clock at night should still be the same day");
}

fn sqlite3_works() -> bool {
    Command::new("sqlite3").arg("-version").output().is_ok_and(|output| output.status.success())
}

#[test]
fn imports_a_tally_database_once_however_often_it_is_run() {
    if !sqlite3_works() {
        return;
    }
    let dir = scratch("import");
    let database = dir.join("tally.db");
    let schema = "create table transitions (id integer primary key, at text not null, line text not null default '', logged_at text not null);
        insert into transitions (at, line, logged_at) values
        ('2026-11-28T09:00', 'fix tap #home', '2026-11-28T09:00'),
        ('2026-11-28T10:00', 'mail #w', '2026-11-28T10:00'),
        ('2026-11-28T10:30', '', '2026-11-28T10:30');";
    assert!(Command::new("sqlite3").arg(&database).arg(schema).status().unwrap().success(), "the fixture database should be created");
    ariadne(&dir, "2026-11-29T09:00", &["add", "Fix tap #home"]);
    let first = ariadne(&dir, "2026-11-29T09:00", &["import-tally", database.to_str().unwrap()]);
    assert_eq!(said(&first), "Read 3 transitions from tally, 1 linked to items; the journal went from 0 to 3", "the import should report what it read and linked");
    let again = ariadne(&dir, "2026-11-29T09:00", &["import-tally", database.to_str().unwrap()]);
    assert_eq!(said(&again), "Read 3 transitions from tally, 1 linked to items; the journal went from 3 to 3", "importing twice should add nothing");
    let listed = ariadne(&dir, "2026-11-28T12:00", &["clock"]);
    assert_eq!(said(&listed), "Nothing running  ·  1:30 logged today", "imported time should count on its day");
    let missing = ariadne(&dir, "2026-11-29T09:00", &["import-tally", "/no/such/tally.db"]);
    assert_eq!(missing.status.code(), Some(1), "a missing database should be refused");
}
