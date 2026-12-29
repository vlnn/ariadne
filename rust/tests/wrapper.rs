use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FAKE_CARGO: &str = r#"#!/bin/sh
echo build >>"$FAKE_LOG"
while [ "$1" != "--target-dir" ]; do shift; done
mkdir -p "$2/release"
printf '#!/bin/sh\necho "ran $*"\nexit ${FAKE_STATUS:-0}\n' >"$2/release/ariadne"
chmod +x "$2/release/ariadne"
exit ${FAKE_BUILD_STATUS:-0}
"#;

struct Bench {
    dir: PathBuf,
}

impl Bench {
    fn new(name: &str) -> Bench {
        let dir = std::env::temp_dir().join(format!("ariadne-wrapper-{name}-{}", std::process::id()));
        fs::remove_dir_all(&dir).ok();
        fs::create_dir_all(&dir).unwrap();
        let cargo = dir.join("cargo");
        fs::write(&cargo, FAKE_CARGO).unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        Bench { dir }
    }

    fn cache(&self) -> PathBuf {
        self.dir.join("cache")
    }

    fn run(&self, args: &[&str], settings: &[(&str, &str)]) -> Output {
        let wrapper = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ariadne.alfredui/scripts/ariadne");
        let mut command = Command::new(wrapper);
        command.args(args).env("alfred_workflow_cache", self.cache()).env("ariadne_cargo", self.dir.join("cargo")).env("FAKE_LOG", self.dir.join("log")).env("ariadne_shipped", self.shipped());
        command.envs(settings.iter().copied()).output().unwrap()
    }

    fn shipped(&self) -> PathBuf {
        self.dir.join("bin")
    }

    fn ship(&self, name: &str) {
        fs::create_dir_all(self.shipped()).unwrap();
        let path = self.shipped().join(name);
        fs::write(&path, format!("#!/bin/sh\necho \"shipped {name} $*\"\nexit ${{FAKE_STATUS:-0}}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn window(&self) -> PathBuf {
        self.cache().join(format!("ariadne-timeline-{}", env!("CARGO_PKG_VERSION")))
    }

    fn builds(&self) -> usize {
        fs::read_to_string(self.dir.join("log")).map_or(0, |log| log.lines().count())
    }

    fn installed(&self) -> PathBuf {
        self.cache().join(format!("ariadne-{}", env!("CARGO_PKG_VERSION")))
    }

    fn leftovers(&self) -> Vec<String> {
        let names = fs::read_dir(self.cache()).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned());
        names.filter(|name| name.starts_with("ariadne-") && *name != format!("ariadne-{}", env!("CARGO_PKG_VERSION"))).collect()
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn notice(output: &Output) -> (String, String) {
    let action: serde_json::Value = serde_json::from_str(&stdout(output)).expect("the wrapper should print one JSON action");
    let ids = &action["update"]["ids"];
    (ids["items"]["placeholder"].as_str().unwrap().to_string(), ids["notice"]["text"].as_str().unwrap().to_string())
}

#[test]
fn builds_once_and_installs_under_the_crate_version() {
    let bench = Bench::new("once");
    let first = bench.run(&["ui", "start", ""], &[]);
    let second = bench.run(&["ui", "typed", "tap"], &[]);
    assert_eq!(stdout(&first), "ran ui start", "the first start should build, then run the helper with its arguments");
    assert_eq!(stdout(&second), "ran ui typed tap", "later calls should run the installed helper");
    assert_eq!(bench.builds(), 1, "the helper should be built only while it is missing");
    assert!(bench.installed().is_file(), "the helper should be installed as ariadne-<Cargo.toml version>");
    assert_eq!(bench.leftovers(), Vec::<String>::new(), "installing should leave no temporary copies behind");
}

#[test]
fn only_a_start_or_the_terminal_may_trigger_the_build() {
    let bench = Bench::new("waiting");
    let typing = bench.run(&["ui", "typed", "tap"], &[]);
    let (placeholder, _) = notice(&typing);
    assert!(placeholder.starts_with("Compiling the helper"), "typing before the helper exists should say it is compiling, got {placeholder:?}");
    assert_eq!(bench.builds(), 0, "typing should never start a build that would freeze Alfred");
    let terminal = bench.run(&["list"], &[]);
    assert_eq!((stdout(&terminal), bench.builds()), ("ran list".to_string(), 1), "a terminal call should build and run");
}

#[test]
fn reports_a_failed_build_in_the_panel_and_on_stderr() {
    let bench = Bench::new("broken");
    let failing = [("FAKE_BUILD_STATUS", "1")];
    let (placeholder, detail) = notice(&bench.run(&["ui", "start", ""], &failing));
    assert!(placeholder.starts_with("Could not build the Rust helper"), "a failed build should be explained in the list, got {placeholder:?}");
    assert!(detail.ends_with("build.log"), "a failed build should point at the build log, got {detail:?}");
    let terminal = bench.run(&["list"], &failing);
    assert_eq!(terminal.status.code(), Some(1), "a failed build should fail a terminal call");
    assert!(String::from_utf8_lossy(&terminal.stderr).contains("Could not build"), "a failed build should be explained on stderr");
}

#[test]
fn reinstalls_once_when_the_helper_cannot_run_then_reports_it() {
    let bench = Bench::new("killed");
    let (placeholder, detail) = notice(&bench.run(&["ui", "start", ""], &[("FAKE_STATUS", "137")]));
    assert_eq!(placeholder, "The helper stopped with status 137.", "a helper that keeps dying should be reported in the list");
    assert!(detail.contains("ui start"), "the report should say how to run the helper by hand, got {detail:?}");
    assert_eq!(bench.builds(), 2, "a killed helper should be rebuilt and reinstalled once");
    let healed = bench.run(&["ui", "start", ""], &[]);
    assert_eq!(stdout(&healed), "ran ui start", "a reinstalled helper should run normally again");
}

#[test]
fn passes_ordinary_failures_through_to_the_terminal() {
    let bench = Bench::new("usage");
    let output = bench.run(&["bogus"], &[("FAKE_STATUS", "1")]);
    assert_eq!((output.status.code(), bench.builds()), (Some(1), 1), "a usage error should keep its exit status and not trigger a rebuild");
}

#[test]
fn installs_the_binaries_a_release_ships_without_building() {
    let bench = Bench::new("shipped");
    bench.ship("ariadne");
    bench.ship("ariadne-timeline");
    let typing = bench.run(&["ui", "typed", "tap"], &[]);
    assert_eq!((stdout(&typing), bench.builds()), ("shipped ariadne ui typed tap".to_string(), 0), "a shipped helper should answer the first keystroke, with nothing compiled");
    assert!(bench.installed().is_file() && bench.window().is_file(), "the helper and the timeline's window should both be installed under the version");
    fs::remove_dir_all(bench.shipped()).unwrap();
    assert_eq!(stdout(&bench.run(&["list"], &[])), "shipped ariadne list", "once installed the helper should not need the shipped copy");
}

#[test]
fn a_release_without_the_window_still_installs_its_helper() {
    let bench = Bench::new("helper-only");
    bench.ship("ariadne");
    assert_eq!(stdout(&bench.run(&["list"], &[])), "shipped ariadne list", "the helper should be installed on its own");
    assert!(!bench.window().exists(), "no window should be installed when none is shipped");
}

#[test]
fn builds_the_helper_when_the_shipped_one_cannot_run() {
    let bench = Bench::new("shipped-killed");
    bench.ship("ariadne");
    let (placeholder, _) = notice(&bench.run(&["ui", "start", ""], &[("FAKE_STATUS", "137")]));
    assert_eq!((placeholder.as_str(), bench.builds()), ("The helper stopped with status 137.", 1), "a shipped helper that will not run should be replaced by one built here, once");
    assert_eq!(stdout(&bench.run(&["ui", "start", ""], &[])), "ran ui start", "the helper built here should then be the one that runs");
}

#[test]
fn clears_the_quarantine_mark_from_what_it_installs() {
    let bench = Bench::new("quarantine");
    bench.ship("ariadne");
    bench.ship("ariadne-timeline");
    let tools = bench.dir.join("tools");
    fs::create_dir_all(&tools).unwrap();
    fs::write(tools.join("xattr"), "#!/bin/sh\necho \"$*\" >> \"$FAKE_LOG.xattr\"\n").unwrap();
    fs::set_permissions(tools.join("xattr"), fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{}", tools.display(), std::env::var("PATH").unwrap());
    bench.run(&["list"], &[("PATH", &path)]);
    let cleared = fs::read_to_string(bench.dir.join("log.xattr")).unwrap();
    let expected = format!("-d com.apple.quarantine {}\n-d com.apple.quarantine {}\n", bench.installed().display(), bench.window().display());
    assert_eq!(cleared, expected, "the mark macOS puts on a download should be taken off both installed programs, and nothing else");
}
