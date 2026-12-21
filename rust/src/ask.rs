use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub const MOST: usize = 3;
pub const PATIENCE: i64 = 90;
pub const PAUSE_MILLIS: u64 = 600;
const TIMEOUT: &str = "60";
const KEPT: &str = "help-answers.json";
const WANTED: &str = "help-question.json";
const SENT: &str = "help-asked.json";
const OPENAI_PREFIX: &str = "/v1";
const INSTRUCTIONS: &str = "Answer only from the evidence, as JSON matching the schema.";
const QUESTION: &str = "Which lines of this help answer the question? Name up to three ids, the best first, and none when no line answers it.";

#[derive(Clone, Debug, PartialEq)]
pub struct Chat {
    pub url: String,
    pub model: String,
    pub key: String,
    pub folder: PathBuf,
}

pub struct Line {
    pub key: String,
    pub text: String,
}

#[derive(Debug, PartialEq)]
pub enum Told {
    Lines(Vec<String>),
    Waiting,
    Failed(String),
}

pub fn chat(url: &str, model: &str, key: &str, folder: PathBuf) -> Option<Chat> {
    let url = url.trim().trim_end_matches('/');
    let url = url.strip_suffix(OPENAI_PREFIX).unwrap_or(url);
    (!url.is_empty()).then(|| Chat { url: url.to_string(), model: model.trim().to_string(), key: key.trim().to_string(), folder })
}

pub fn normal(typed: &str) -> String {
    let spaced = typed.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    spaced.trim_end_matches('?').trim().to_string()
}

fn shown(lines: &[Line]) -> String {
    lines.iter().map(|line| format!("{}: {}", line.key, line.text)).collect::<Vec<_>>().join("\n\n")
}

fn schema(lines: &[Line]) -> Value {
    let names: Vec<&str> = lines.iter().map(|line| line.key.as_str()).collect();
    json!({
        "type": "object",
        "properties": { "lines": { "type": "array", "items": { "type": "string", "enum": names }, "maxItems": MOST } },
        "required": ["lines"],
    })
}

pub fn payload(chat: &Chat, question: &str, lines: &[Line]) -> Value {
    // the help comes first and never changes, so the server reuses what it has already read of it
    let asked = format!("{QUESTION}\n\nEvidence:\n{}\n\nQuestion: {question}", shown(lines));
    let mut body = json!({
        "temperature": 0,
        "messages": [{ "role": "system", "content": INSTRUCTIONS }, { "role": "user", "content": asked }],
        "response_format": { "type": "json_schema", "json_schema": { "name": "answer", "schema": schema(lines) } },
    });
    if !chat.model.is_empty() {
        body["model"] = json!(chat.model);
    }
    body
}

fn content_of(reply: &Value) -> Result<Value, String> {
    let content = reply.pointer("/choices/0/message/content").and_then(Value::as_str).ok_or("the reply holds no answer")?;
    serde_json::from_str(content).map_err(|_| "the answer was not JSON".to_string())
}

fn picked(answer: &Value, lines: &[Line]) -> Vec<String> {
    let named = answer.get("lines").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let known = named.iter().filter_map(Value::as_str).filter(|name| lines.iter().any(|line| line.key == *name));
    let mut kept: Vec<String> = Vec::new();
    for name in known {
        if !kept.iter().any(|seen| seen == name) {
            kept.push(name.to_string());
        }
    }
    kept.truncate(MOST);
    kept
}

pub fn answered(reply: &Value, lines: &[Line]) -> Result<Vec<String>, String> {
    Ok(picked(&content_of(reply)?, lines))
}

// FNV-1a: the same on every build, so a new helper keeps the answers the old one stored
fn edition(lines: &[Line]) -> String {
    let hash = shown(lines).bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

fn read(path: &Path) -> Value {
    fs::read_to_string(path).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null)
}

fn written(path: &Path, told: &Value) {
    let scratch = path.with_extension(format!("{}.part", std::process::id()));
    fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).ok();
    if fs::write(&scratch, told.to_string()).is_ok() {
        fs::rename(&scratch, path).ok();
    }
}

fn answers(chat: &Chat, lines: &[Line]) -> Map<String, Value> {
    let kept = read(&chat.folder.join(KEPT));
    let current = kept["of"].as_str() == Some(edition(lines).as_str());
    kept["answers"].as_object().filter(|_| current).cloned().unwrap_or_default()
}

fn keep(chat: &Chat, lines: &[Line], question: &str, named: &[String]) {
    let mut kept = answers(chat, lines);
    kept.insert(question.to_string(), json!(named));
    written(&chat.folder.join(KEPT), &json!({ "of": edition(lines), "answers": kept }));
}

fn want(chat: &Chat, question: &str, now: i64, failed: &str) {
    written(&chat.folder.join(WANTED), &json!({ "question": question, "at": now, "failed": failed }));
}

fn wanted(chat: &Chat) -> Value {
    read(&chat.folder.join(WANTED))
}

fn is_fresh(state: &Value, question: &str, now: i64) -> bool {
    state["question"].as_str() == Some(question) && now - state["at"].as_i64().unwrap_or(0) < PATIENCE
}

fn start(question: &str) {
    if let Ok(helper) = std::env::current_exe() {
        crate::system::detached(&helper.to_string_lossy(), &["ask-help", question]);
    }
}

fn pending(chat: &Chat, question: &str, now: i64) -> Told {
    let state = wanted(chat);
    let fresh = is_fresh(&state, question, now);
    let failed = state["failed"].as_str().unwrap_or_default();
    if fresh && !failed.is_empty() {
        return Told::Failed(failed.to_string());
    }
    if !fresh {
        want(chat, question, now, "");
        start(question);
    }
    Told::Waiting
}

pub fn told(chat: &Chat, lines: &[Line], typed: &str, now: i64) -> Told {
    let question = normal(typed);
    match answers(chat, lines).get(&question).and_then(Value::as_array) {
        Some(named) => Told::Lines(named.iter().filter_map(Value::as_str).map(str::to_string).collect()),
        None => pending(chat, &question, now),
    }
}

fn sent(chat: &Chat, body: &Value) -> Result<Value, String> {
    let file = chat.folder.join(SENT);
    written(&file, body);
    let (url, data) = (format!("{}/v1/chat/completions", chat.url), format!("@{}", file.display()));
    let mut args = vec!["-sS", "--fail", "--max-time", TIMEOUT, "-H", "Content-Type: application/json", "--data-binary", &data];
    // the key goes in on stdin: an argument can be read by every process on the machine
    let secret = if chat.key.is_empty() { String::new() } else { format!("Authorization: Bearer {}\n", chat.key) };
    if !secret.is_empty() {
        args.extend(["-H", "@-"]);
    }
    args.push(&url);
    let output = crate::system::fed("curl", &args, &secret).ok_or("curl could not be run")?;
    fs::remove_file(&file).ok();
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().trim_start_matches("curl: ").to_string());
    }
    serde_json::from_slice(&output.stdout).map_err(|_| "the reply was not JSON".to_string())
}

fn is_due(chat: &Chat, lines: &[Line], question: &str) -> bool {
    wanted(chat)["question"].as_str() == Some(question) && !answers(chat, lines).contains_key(question)
}

pub(crate) fn asked_with(chat: &Chat, lines: &[Line], question: &str, now: i64, send: impl Fn(&Chat, &Value) -> Result<Value, String>) {
    if !is_due(chat, lines, question) {
        return;
    }
    match send(chat, &payload(chat, question, lines)).and_then(|reply| answered(&reply, lines)) {
        Ok(named) => keep(chat, lines, question, &named),
        Err(problem) => want(chat, question, now, &problem),
    }
}

// each keystroke of a question starts a worker; only the one whose question is still in the line asks
pub fn work(chat: &Chat, lines: &[Line], typed: &str, now: i64) {
    std::thread::sleep(std::time::Duration::from_millis(PAUSE_MILLIS));
    asked_with(chat, lines, &normal(typed), now, sent);
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUESTION: &str = "how do i add an idea";

    fn talking(name: &str) -> Chat {
        let folder = std::env::temp_dir().join(format!("ariadne-ask-{name}-{}", std::process::id()));
        fs::remove_dir_all(&folder).ok();
        chat("http://localhost:8080/v1/", " oracle ", "", folder).unwrap()
    }

    fn lines() -> Vec<Line> {
        [("article:0", "Type to find items. every word must appear"), ("article:3", "A line of plain words. ↩ adds it as a new item"), ("view:board", "Board. areas side by side")]
            .map(|(key, text)| Line { key: key.to_string(), text: text.to_string() })
            .into()
    }

    fn reply(content: &str) -> Value {
        json!({ "choices": [{ "message": { "content": content } }] })
    }

    fn answering(content: &'static str) -> impl Fn(&Chat, &Value) -> Result<Value, String> {
        move |_, _| Ok(reply(content))
    }

    fn never(_: &Chat, _: &Value) -> Result<Value, String> {
        panic!("the model should not be asked")
    }

    #[test]
    fn a_server_is_known_by_its_address() {
        let known = talking("address");
        assert_eq!((known.url.as_str(), known.model.as_str()), ("http://localhost:8080", "oracle"), "the address should lose its /v1 and the model its spaces");
        assert_eq!(chat("  ", "oracle", "", PathBuf::new()), None, "no address should mean no chat model");
    }

    #[test]
    fn a_question_is_the_same_however_it_is_spaced_and_cased() {
        for (typed, kept) in [("How do I  add an idea?", QUESTION), ("  remove the tag ", "remove the tag"), ("ЯК додати ідею??", "як додати ідею")] {
            assert_eq!(normal(typed), kept, "{typed:?} should be kept as {kept:?}");
        }
    }

    #[test]
    fn the_model_is_shown_every_line_and_may_only_name_those() {
        let body = payload(&talking("payload"), QUESTION, &lines());
        let asked = body["messages"][1]["content"].as_str().unwrap();
        assert!(asked.contains("Question: how do i add an idea"), "the question should be asked as it is kept");
        assert!(asked.contains("article:3: A line of plain words. ↩ adds it as a new item"), "each line should go with its id");
        assert_eq!(body["response_format"]["json_schema"]["schema"]["properties"]["lines"]["items"]["enum"], json!(["article:0", "article:3", "view:board"]), "the answer should only be able to name lines that exist");
        assert_eq!((&body["model"], &body["temperature"]), (&json!("oracle"), &json!(0)), "the chosen model should answer the same way each time");
    }

    #[test]
    fn a_server_with_one_model_is_asked_without_naming_it() {
        let unnamed = chat("http://localhost:8080", "", "", PathBuf::new()).unwrap();
        assert!(payload(&unnamed, QUESTION, &lines()).get("model").is_none(), "no model set should leave the choice to the server");
    }

    #[test]
    fn only_lines_of_the_help_are_kept_the_best_three_at_most() {
        let more: Vec<Line> = (0..5).map(|number| Line { key: format!("article:{number}"), text: String::new() }).collect();
        for (content, kept) in [
            (r#"{"lines": ["article:3", "article:0"]}"#, vec!["article:3", "article:0"]),
            (r#"{"lines": ["article:3", "article:0", "article:3"]}"#, vec!["article:3", "article:0"]),
            (r#"{"lines": ["article:99", "article:3"]}"#, vec!["article:3"]),
            (r#"{"lines": ["article:0", "article:1", "article:2", "article:3"]}"#, vec!["article:0", "article:1", "article:2"]),
            (r#"{"lines": [7, null, "article:3"]}"#, vec!["article:3"]),
            (r#"{"lines": "article:3"}"#, vec![]),
            (r#"{"oops": 1}"#, vec![]),
        ] {
            assert_eq!(answered(&reply(content), &more).unwrap(), kept, "{content} should leave {kept:?}");
        }
    }

    #[test]
    fn a_reply_that_cannot_be_read_is_a_failure() {
        for (broken, why) in [(json!({ "choices": [] }), "the reply holds no answer"), (reply("lines: none"), "the answer was not JSON")] {
            assert_eq!(answered(&broken, &lines()), Err(why.to_string()), "{broken} should fail with a reason");
        }
    }

    #[test]
    fn a_new_question_waits_and_is_asked_once() {
        let chat = talking("new");
        assert_eq!(told(&chat, &lines(), QUESTION, 1000), Told::Waiting, "a question nobody answered yet should wait");
        assert_eq!(told(&chat, &lines(), "How do I add an idea?", 1050), Told::Waiting, "the same question should still wait");
        assert_eq!(wanted(&chat)["at"], 1000, "a tick while waiting should not ask a second time");
    }

    #[test]
    fn a_question_left_unanswered_too_long_is_asked_again() {
        let chat = talking("stale");
        told(&chat, &lines(), QUESTION, 1000);
        told(&chat, &lines(), QUESTION, 1000 + PATIENCE);
        assert_eq!(wanted(&chat)["at"], 1000 + PATIENCE, "a worker that died should not leave the question waiting for ever");
    }

    #[test]
    fn the_answer_is_kept_for_the_next_time() {
        let chat = talking("kept");
        told(&chat, &lines(), QUESTION, 1000);
        asked_with(&chat, &lines(), QUESTION, 1001, answering(r#"{"lines": ["article:3", "view:board"]}"#));
        assert_eq!(told(&chat, &lines(), "HOW do I add an idea", 5000), Told::Lines(vec!["article:3".into(), "view:board".into()]), "the lines the model named should be the answer, in its order");
        asked_with(&chat, &lines(), QUESTION, 5001, never);
    }

    #[test]
    fn no_line_named_is_an_answer_too() {
        let chat = talking("none");
        told(&chat, &lines(), QUESTION, 1000);
        asked_with(&chat, &lines(), QUESTION, 1001, answering(r#"{"lines": []}"#));
        assert_eq!(told(&chat, &lines(), QUESTION, 1002), Told::Lines(vec![]), "the model may say that nothing in the help answers");
    }

    #[test]
    fn answers_are_forgotten_when_the_help_changes() {
        let chat = talking("edition");
        told(&chat, &lines(), QUESTION, 1000);
        asked_with(&chat, &lines(), QUESTION, 1001, answering(r#"{"lines": ["article:3"]}"#));
        let mut rewritten = lines();
        rewritten[0].text = "Type to find items, rewritten".into();
        assert_eq!(told(&chat, &rewritten, QUESTION, 1002), Told::Waiting, "an answer names lines of the help it was given");
    }

    #[test]
    fn a_question_typed_over_is_not_sent() {
        let chat = talking("over");
        told(&chat, &lines(), QUESTION, 1000);
        told(&chat, &lines(), "how do i add an idea to a project", 1001);
        asked_with(&chat, &lines(), QUESTION, 1002, never);
    }

    #[test]
    fn a_model_that_fails_says_so_and_is_asked_again_later() {
        let chat = talking("failed");
        told(&chat, &lines(), QUESTION, 1000);
        asked_with(&chat, &lines(), QUESTION, 1001, |_, _| Err("(7) Failed to connect".to_string()));
        assert_eq!(told(&chat, &lines(), QUESTION, 1002), Told::Failed("(7) Failed to connect".into()), "the reason should reach the list");
        assert!(answers(&chat, &lines()).is_empty(), "a failure is not an answer to keep");
        assert_eq!(told(&chat, &lines(), QUESTION, 1001 + PATIENCE), Told::Waiting, "after a while the question should be asked again");
    }
}
