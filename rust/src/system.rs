use std::process::{Command, Output, Stdio};

pub const SWITCH: &str = "ariadne_system";

pub fn is_off() -> bool {
    cfg!(test) || std::env::var(SWITCH).is_ok_and(|value| value == "off")
}

fn command(program: &str, args: &[&str]) -> Option<Command> {
    if is_off() {
        return None;
    }
    let mut command = Command::new(program);
    command.args(args);
    Some(command)
}

pub fn run(program: &str, args: &[&str]) -> Option<Output> {
    command(program, args)?.output().ok()
}

// in a process group of its own, so what ends the script that answered a keystroke does not end this too
pub fn detached(program: &str, args: &[&str]) {
    use std::os::unix::process::CommandExt;
    if let Some(mut command) = command(program, args) {
        command.process_group(0).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
    }
}

pub fn fed(program: &str, args: &[&str], input: &str) -> Option<Output> {
    use std::io::Write;
    let mut child = command(program, args)?.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().ok()?;
    child.stdin.take()?.write_all(input.as_bytes()).ok()?;
    child.wait_with_output().ok()
}

pub fn start(program: &str, args: &[&str]) {
    if let Some(mut command) = command(program, args) {
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_never_reach_the_system() {
        assert!(is_off(), "the system should be off under test");
        assert!(run("true", &[]).is_none(), "nothing should be run under test");
    }
}
