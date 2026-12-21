use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::JoinHandle;

const QUESTION: &str = "? how do I add an idea";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ariadne-ask-help-{name}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn helper(dir: &Path, url: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ariadne"));
    command.env("ariadne_dir", dir).env("alfred_workflow_cache", dir).env("ARIADNE_NOW", "2026-11-29T15:00:00").env("chat_url", url).env("chat_model", "oracle").env("chat_key", "s3cret").env("NO_PROXY", "127.0.0.1");
    command
}

fn panel(dir: &Path, url: &str, args: &[&str]) -> serde_json::Value {
    let output = helper(dir, url).arg("ui").args(args).env("ariadne_system", "off").output().unwrap();
    serde_json::from_slice(&output.stdout).expect("the panel should print one JSON action")
}

fn first_row(action: &serde_json::Value) -> &str {
    action["update"]["ids"]["items"]["data"]["src"][0]["uid"].as_str().unwrap_or_default()
}

fn request(stream: &mut BufReader<std::net::TcpStream>) -> (String, String) {
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        stream.read_line(&mut head).unwrap();
    }
    let length = head.lines().find_map(|line| line.to_lowercase().strip_prefix("content-length:").map(|value| value.trim().parse::<usize>().unwrap())).unwrap();
    let mut body = vec![0; length];
    stream.read_exact(&mut body).unwrap();
    (head, String::from_utf8(body).unwrap())
}

// one request is answered with the first two ids the schema allows, as a llama-server would
fn chat_server() -> (String, JoinHandle<(String, serde_json::Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let served = std::thread::spawn(move || {
        let mut stream = BufReader::new(listener.accept().unwrap().0);
        let (head, body) = request(&mut stream);
        let sent: serde_json::Value = serde_json::from_str(&body).unwrap();
        let allowed = &sent["response_format"]["json_schema"]["schema"]["properties"]["lines"]["items"]["enum"];
        let content = serde_json::json!({ "lines": [allowed[3], allowed[0]] }).to_string();
        let reply = serde_json::json!({ "choices": [{ "message": { "content": content } }] }).to_string();
        write!(stream.get_mut(), "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
        (head, sent)
    });
    (url, served)
}

#[test]
fn a_question_is_asked_of_the_chat_server_and_answered_on_a_tick() {
    let dir = scratch("asked");
    let (url, served) = chat_server();
    let waiting = panel(&dir, &url, &["typed", QUESTION, "", "", ""]);
    assert_eq!((first_row(&waiting), &waiting["pulse"]["interval"], &waiting["variables"]["asked"]), ("none:asking", &serde_json::json!(1), &serde_json::json!(QUESTION)), "the list should wait for the model, looking again every second");

    let worked = helper(&dir, &url).args(["ask-help", "how do I add an idea"]).output().unwrap();
    assert!(worked.status.success(), "the worker should end well: {}", String::from_utf8_lossy(&worked.stderr));
    let (head, sent) = served.join().unwrap();
    assert!(head.starts_with("POST /v1/chat/completions "), "the question should go to the chat completions of the server:\n{head}");
    assert!(head.contains("Authorization: Bearer s3cret"), "with the key from the settings:\n{head}");
    assert_eq!(sent["model"], "oracle", "to the model from the settings");
    assert!(sent["messages"][1]["content"].as_str().unwrap().ends_with("Question: how do i add an idea"), "the question should come last, after the help");

    let arrived = panel(&dir, &url, &["tick", "", "", "", QUESTION]);
    assert_eq!((first_row(&arrived), &arrived["pulse"]["interval"], &arrived["variables"]["asked"]), ("article:3", &serde_json::json!(30), &serde_json::json!("")), "the next tick should list what the model named, and slow down again");
    assert_eq!(arrived["update"]["ids"]["items"]["data"]["src"][1]["uid"], "article:0", "in the order the model gave");
    assert!(!dir.join("help-asked.json").exists(), "what was sent should not be left on the disk");
}

#[test]
fn a_server_that_is_not_there_is_reported_in_the_list() {
    let dir = scratch("absent");
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let url = format!("http://127.0.0.1:{port}");
    panel(&dir, &url, &["typed", QUESTION, "", "", ""]);
    helper(&dir, &url).args(["ask-help", "how do I add an idea"]).output().unwrap();
    let failed = panel(&dir, &url, &["tick", "", "", "", QUESTION]);
    let row = &failed["update"]["ids"]["items"]["data"]["src"][0];
    assert_eq!((row["uid"].as_str(), row["title.text"].as_str()), (Some("none:unanswered"), Some("The chat model did not answer")), "the list should say that no answer came");
    assert!(row["meta.text"].as_str().unwrap().contains("connect"), "and why: {}", row["meta.text"]);
}

#[test]
fn without_a_chat_server_the_panel_answers_as_it_did() {
    let dir = scratch("unset");
    let action = panel(&dir, "", &["typed", QUESTION, "", "", ""]);
    assert_eq!((first_row(&action), &action["pulse"], &action["variables"]["asked"]), ("capture", &serde_json::Value::Null, &serde_json::Value::Null), "no chat model should mean no waiting row, no pulse and no variable");
}
