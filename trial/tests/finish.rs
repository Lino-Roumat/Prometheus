//! A model finishes what it was asked to do: long jobs in a project without a folder, the list of steps, and what the
//! person hears when Prometheus ends an answer before the model was done.

mod common;
use common::*;
use prometheus_trial::sim::LookUp;
use serde_json::{json, Value};
use std::sync::Arc;

const PARTS: usize = 20;

fn page() -> String {
    (1..=PARTS).map(|n| format!("function part{n}() {{ return 'to do {n}' }}\n")).collect()
}

/// One change for each of these parts, one after the other.
fn changes(parts: impl Iterator<Item = usize>) -> String {
    uses(&parts.map(|n| ("change_project_file", json!({ "name": "game.html", "old_text": format!("'to do {n}'"), "new_text": format!("'done {n}'") }))).collect::<Vec<_>>())
}

fn uses(steps: &[(&str, Value)]) -> String {
    let all: Vec<String> = steps.iter().map(|(name, inputs)| format!("{name} {inputs}")).collect();
    all.join(" then ")
}

fn steps(m: &Value) -> usize {
    m["steps"].as_array().unwrap().len()
}

/// A project without a folder, with a page in it.
struct Shelf {
    t: Trial,
    project: String,
}

impl Shelf {
    async fn new() -> Shelf {
        let t = Trial::new(&["strata"]).await;
        let project = t.call("save_project", json!({ "name": "Game" })).await["id"].as_str().unwrap().to_string();
        for name in ["game.html", "notes.txt"] {
            let f = t.call("add_file", json!({ "name": name, "mime": "text/plain", "size": page().len(), "text": page() })).await;
            t.call("add_project_file", json!({ "id": project, "file": f["id"] })).await;
        }
        Shelf { t, project }
    }

    async fn ask(&self, words: &str) -> Value {
        let v = self.t.call("ask", json!({ "projectId": self.project, "text": words, "model": QWEN, "effort": "off" })).await;
        self.t.done(v["chat"]["id"].as_str().unwrap()).await
    }

    /// What the model was told by Prometheus while it wrote its last answer.
    fn told(&self, begins: &str) -> Vec<String> {
        let last = self.t.world.state.questions("strata").pop().unwrap();
        last["messages"].as_array().unwrap().iter().filter(|m| m["role"] == "user").filter_map(|m| m["content"].as_str()).filter(|t| t.starts_with(begins)).map(String::from).collect()
    }
}

#[tokio::test]
async fn a_long_job_without_a_folder_is_finished_in_one_answer() {
    let s = Shelf::new().await;
    let m = s.ask(&format!("Use: {}", changes(1..=PARTS))).await;
    assert_eq!((&m["state"], &m["problem"], steps(&m)), (&json!("done"), &Value::Null, PARTS), "{m}");
    let project = &s.t.call("projects", json!({})).await[0];
    let file = project["files"].as_array().unwrap().iter().find(|f| f["name"] == "game.html").unwrap().clone();
    let now = s.t.call("file_words", json!({ "id": file["id"] })).await;
    assert_eq!(now.as_str().unwrap().matches("'done ").count(), PARTS);
    // all of it is one version, so one click takes it back
    assert_eq!(file["versions"], 1);
}

#[tokio::test]
async fn a_list_is_there_without_a_folder_and_the_model_is_reminded_as_long_as_it_gets_on() {
    let s = Shelf::new().await;
    let list = |v: Value| ("to_do", v);
    let first = uses(&[list(json!({ "steps": ["Sprites", "Sounds", "Shop"] }))]);
    let m = s.ask(&format!("Use: {first} when told {}", uses(&[list(json!({ "done": [1] }))]))).await;
    // it was told, did one more, was told again, and then nothing changed any more
    assert_eq!((&m["state"], steps(&m)), (&json!("done"), 2), "{m}");
    let told = s.told("These steps of your list");
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told[0].contains("1. Sprites; 2. Sounds; 3. Shop.") && told[1].contains("still open: 2. Sounds; 3. Shop."), "{told:?}");

    // one that asks something waits for the answer
    s.ask(&format!("Is the shop first? Use: {first}")).await;
    let offered = s.t.world.state.questions("strata").pop().unwrap()["tools"].to_string();
    assert_eq!(offered.matches("\"to_do\"").count(), 1);
}

#[tokio::test]
async fn a_list_is_asked_for_when_there_is_work_and_not_for_a_plain_question() {
    let s = Shelf::new().await;
    for (words, wanted) in [("Change the page:\n- a red title\n- a shop\n- a score", true), ("For the game:\n- a shop\n- a score\n- music", true), ("What do you think of these names?\n- Ada\n- Bram\n- Cleo", false)] {
        s.ask(words).await;
        let last = s.t.world.state.questions("strata").pop().unwrap();
        assert!(last["tools"].to_string().contains("\"to_do\""));
        assert_eq!(last["messages"].to_string().contains("(These are 3 things."), wanted, "{words}");
    }
}

#[tokio::test]
async fn a_chat_without_files_goes_without_the_list() {
    let t = Trial::new(&["strata"]).await;
    let project = t.call("save_project", json!({ "name": "Game" })).await;
    let v = t.call("ask", json!({ "projectId": project["id"], "text": "Please:\n- one\n- two\n- three", "model": QWEN, "effort": "off" })).await;
    t.done(v["chat"]["id"].as_str().unwrap()).await;
    assert!(!t.world.state.questions("strata").pop().unwrap().to_string().contains("to_do"));
}

#[tokio::test]
async fn the_person_hears_of_a_limit_and_can_let_the_model_go_on() {
    // a chat outside of projects takes eight steps
    let t = Trial::with(&["strata"], vec![Arc::new(LookUp::default())]).await;
    let words = (1..=10).map(|n| format!(r#"look_up {{"word":"w{n}"}}"#)).collect::<Vec<_>>().join(" then ");
    let id = t.ask(None, QWEN, &format!("Use: {words}")).await;
    let m = t.done(&id).await;
    assert_eq!((&m["state"], &m["problem"]["code"], steps(&m)), (&json!("done"), &json!("step_limit"), 8), "{m}");

    // the task comes along with the question to go on, even when older messages go
    t.ask(Some(&id), QWEN, "Go on").await;
    t.done(&id).await;
    let last = t.world.state.questions("strata").pop().unwrap();
    let question = last["messages"].as_array().unwrap().iter().filter_map(|m| m["content"].as_str()).find(|t| t.starts_with("Go on")).unwrap().to_string();
    assert!(question.starts_with("Go on\n\nContinuing task") && question.contains(r#"look_up {"word":"w1"}"#), "{question}");
}

#[tokio::test]
async fn a_model_that_gets_nowhere_is_stopped_long_before_the_limit() {
    let s = Shelf::new().await;
    // each time in other words, and never one that is in the file
    let m = s.ask(&format!("Use: {}", changes(100..130))).await;
    assert_eq!((&m["problem"]["code"], steps(&m)), (&json!("in_circles"), 8), "{m}");
    assert_eq!(s.told("These calls keep failing").len(), 1);

    // one that works in between is a way forward
    let mixed = (1..=10).map(|n| changes([100 + n, 200 + n, n].into_iter())).collect::<Vec<_>>().join(" then ");
    let m = s.ask(&format!("Use: {mixed}")).await;
    assert_eq!((&m["problem"], steps(&m)), (&Value::Null, 30), "{m}");

    // opening two files in turn finds nothing new
    let both = r#"show_project_file {"name":"game.html"} then show_project_file {"name":"notes.txt"}"#;
    let m = s.ask(&format!("Use: {}", [both; 10].join(" then "))).await;
    assert_eq!((&m["problem"]["code"], steps(&m)), (&json!("in_circles"), 6), "{m}");
}

#[tokio::test]
async fn waiting_for_another_chat_is_not_work() {
    let t = Trial::new(&["strata"]).await;
    let first = t.ask(None, QWEN, "write slowly").await;
    t.until(&first, |m, _| m["body"].as_str().unwrap().contains("word5")).await;
    let second = t.ask(None, QWEN, "hi").await;
    let (first, second) = (t.done(&first).await, t.done(&second).await);
    // the first writes sixty words with a pause after each, and the second waits for nearly all of them
    let (first, second) = (first["totalMs"].as_i64().unwrap(), second["totalMs"].as_i64().unwrap());
    assert!(second < first / 2, "{second} of {first}");
}

#[tokio::test]
async fn a_small_build_does_not_inherit_the_project_list() {
    let s = Shelf::new().await;
    s.ask("Make me an app. Points: A blue clock\nWrite this: Done.").await;
    let last = s.t.world.state.questions("strata").pop().unwrap();
    assert!(last["messages"].to_string().contains("This is the plan"));
    assert!(!last["tools"].to_string().contains("\"to_do\""));
}
