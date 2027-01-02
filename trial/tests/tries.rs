//! The coding agent tries its pages before it ends, keeps a list of steps, and is given more tools when it needs them.

mod common;
use common::*;
use prometheus_core::events::Event;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

struct Work {
    t: Trial,
    project: String,
    _folder: tempfile::TempDir,
    at: PathBuf,
    /// Pages the screen has already answered for.
    opened: AtomicUsize,
}

fn uses(steps: &[(&str, Value)]) -> String {
    let all: Vec<String> = steps.iter().map(|(name, inputs)| format!("{name} {inputs}")).collect();
    all.join(" then ")
}

fn page(name: &str, words: &str) -> (&'static str, Value) {
    ("write_file", json!({ "path": name, "text": words }))
}

/// What a screen says about a page that works.
fn fine() -> Value {
    json!({ "trouble": [], "blocked": [], "seen": "Score: 0", "moves": true })
}

fn broken(why: &str) -> Value {
    json!({ "trouble": [why], "blocked": [], "seen": "" })
}

fn steps(m: &Value) -> Vec<(&str, &str)> {
    m["steps"].as_array().unwrap().iter().map(|s| (s["tool"].as_str().unwrap(), s["state"].as_str().unwrap())).collect()
}

impl Work {
    async fn new() -> Work {
        let (t, folder) = (Trial::new(&["strata"]).await, tempfile::tempdir().unwrap());
        let at = folder.path().join("boat");
        fs::create_dir(&at).unwrap();
        let project = t.call("save_project", json!({ "name": "Boat" })).await["id"].as_str().unwrap().to_string();
        t.app.set_folder(&project, &at).unwrap();
        Work { t, project, _folder: folder, at, opened: 0.into() }
    }

    async fn say(&self, chat: Option<&str>, words: &str) -> String {
        let v = self.t.call("ask", json!({ "chatId": chat, "projectId": self.project, "text": words, "model": QWEN, "effort": "off" })).await;
        v["chat"]["id"].as_str().unwrap().into()
    }

    /// Answers for the screen, one after the other. Returns what it was asked to open.
    async fn screen(&self, answers: &[Value]) -> Vec<(String, Option<String>)> {
        let asked = || -> Vec<(String, String, Option<String>)> {
            let all = self.t.events.lock().unwrap();
            all.iter().filter_map(|e| if let Event::TryPage { ask, html, script, .. } = e { Some((ask.clone(), html.clone(), script.clone())) } else { None }).collect()
        };
        let from = self.opened.fetch_add(answers.len(), SeqCst);
        for (n, tried) in answers.iter().enumerate().map(|(n, tried)| (from + n, tried)) {
            wait_for("a page to try", async || asked().len() > n).await;
            let ask = asked()[n].0.clone();
            self.t.call("page_tried", json!({ "ask": ask })).await;
            self.t.call("page_tried", json!({ "ask": ask, "tried": tried })).await;
        }
        asked().into_iter().skip(from).map(|(_, html, script)| (html, script)).collect()
    }

    fn questions(&self) -> Vec<Value> {
        self.t.world.state.questions("strata").into_iter().filter(|q| q["tools"].is_array()).collect()
    }

    /// The names of the tools the model could choose from in its last question.
    fn offered(&self, question: &Value) -> Vec<String> {
        question["tools"].as_array().unwrap().iter().map(|t| t["function"]["name"].as_str().unwrap().into()).collect()
    }
}

#[tokio::test]
async fn a_page_is_tried_before_the_answer_ends_and_its_mistakes_go_back_to_the_model() {
    let w = Work::new().await;
    let id = w.say(None, &format!("/check Use: {} when told {}", uses(&[page("js/game.js", "let a"), page("index.html", "<script src=js/game.js></script>")]), uses(&[page("js/game.js", "let b")]))).await;
    let asked = w.screen(&[broken("a is not there (js/game.js, line 1)"), fine()]).await;
    let m = w.t.done(&id).await;
    assert_eq!(asked, [("<script src=js/game.js></script>".to_string(), None), ("<script src=js/game.js></script>".to_string(), None)]);
    assert_eq!(steps(&m), [("write_file", "done"), ("write_file", "done"), ("try_page", "failed"), ("write_file", "done"), ("try_page", "done")], "{m}");
    assert_eq!(m["steps"][2]["shown"]["trouble"], json!(["a is not there (js/game.js, line 1)"]));
    assert_eq!(m["state"], "done");
    let told = w.questions().last().unwrap()["messages"].to_string();
    assert!(told.contains("Not done yet.") && told.contains("a is not there (js/game.js, line 1)"), "{told}");
}

#[tokio::test]
async fn a_model_that_changes_nothing_more_comes_to_its_end() {
    let w = Work::new().await;
    let id = w.say(None, &format!("/check Use: {}", uses(&[page("index.html", "<p>")]))).await;
    let asked = w.screen(&[broken("x is not defined")]).await;
    let m = w.t.done(&id).await;
    assert_eq!((asked.len(), steps(&m).len(), &m["state"]), (1, 2, &json!("done")), "{m}");
}

#[tokio::test]
async fn it_plays_a_page_itself_and_no_play_button_comes_for_one_that_breaks() {
    let w = Work::new().await;
    let show = ("show_app", json!({ "name": "Race", "page": "index.html" }));
    let play = ("try_page", json!({ "page": "index.html", "script": "return score" }));
    // it tries it, so nothing has to be tried for it afterwards
    let id = w.say(None, &format!("Use: {}", uses(&[page("index.html", "<p>"), play, show]))).await;
    let asked = w.screen(&[json!({ "returned": "3", "trouble": [], "blocked": [], "seen": "" })]).await;
    let m = w.t.done(&id).await;
    assert_eq!(asked[0].1.as_deref(), Some("return score"));
    assert_eq!(steps(&m), [("write_file", "done"), ("try_page", "done"), ("show_app", "done")], "{m}");
    assert!(m["body"].as_str().unwrap().contains("Your script returned: 3"), "{m}");

    let show = ("show_app", json!({ "name": "Race", "page": "two.html" }));
    // Asking again without a repair cannot turn a failed check into a pass.
    let id = w.say(None, &format!("Use: {}", uses(&[page("two.html", "<b>"), show.clone(), show]))).await;
    w.screen(&[broken("oh is not defined")]).await;
    let m = w.t.done(&id).await;
    assert_eq!(steps(&m), [("write_file", "done"), ("show_app", "failed"), ("show_app", "failed")], "{m}");
    assert!(m["body"].as_str().unwrap().contains("There is no Play button yet"), "{m}");
}

#[tokio::test]
async fn a_page_nobody_can_open_and_a_file_that_is_no_page_stop_nothing() {
    let w = Work::new().await;
    // no screen answers here
    let id = w.say(None, &format!("/check Use: {}", uses(&[page("index.html", "<p>"), page("notes.md", "hi"), ("try_page", json!({ "page": "notes.md" }))]))).await;
    let m = w.t.done(&id).await;
    assert_eq!(steps(&m), [("write_file", "done"), ("write_file", "done"), ("try_page", "failed"), ("try_page", "done")], "{m}");
    assert_eq!((&m["steps"][3]["shown"]["unopened"], &m["state"]), (&json!(true), &json!("done")));
    assert!(m["body"].as_str().unwrap().contains("notes.md is not a page of the project"), "{m}");
}

#[tokio::test]
async fn the_model_controls_when_to_resume_open_steps() {
    let w = Work::new().await;
    let id = w.say(None, &format!("Use: {} then {}", uses(&[("to_do", json!({ "steps": ["Draw the sail", "Add the mast"] })), ("to_do", json!({ "done": [1] }))]), uses(&[("to_do", json!({ "done": [2] }))]))).await;
    let m = w.t.done(&id).await;
    assert_eq!(steps(&m), [("to_do", "done"); 3], "{m}");
    assert_eq!(m["steps"][2]["shown"]["parts"], json!([{ "name": "Draw the sail", "done": true }, { "name": "Add the mast", "done": true }]));
    let told = w.questions().last().unwrap()["messages"].to_string();
    assert!(!told.contains("These steps of your list are still open: 2. Add the mast."), "{told}");

    // told once, and the next answer can go on with what is left
    let id = w.say(None, &format!("Use: {}", uses(&[("to_do", json!({ "steps": ["Paint", "Dry"], "done": [1] }))]))).await;
    assert_eq!(steps(&w.t.done(&id).await).len(), 1);
    w.say(Some(&id), &format!("Use: {}", uses(&[("to_do", json!({ "done": ["dry"] }))]))).await;
    let m = w.t.done(&id).await;
    assert_eq!(m["steps"][0]["shown"]["parts"][1], json!({ "name": "Dry", "done": true }), "{m}");
}

#[tokio::test]
async fn many_wishes_do_not_force_a_list() {
    let w = Work::new().await;
    let asked = |w: &Work| w.questions().last().unwrap()["messages"].as_array().unwrap().last().unwrap()["content"].to_string();
    let id = w.say(None, "Hello, please:\n- draw a sail\n- add a mast\n- paint it red").await;
    w.t.done(&id).await;
    assert!(!asked(&w).contains("(These are 3 things. Write them down with to_do first, then begin.)"), "{}", asked(&w));
    // it is not a part of what the person wrote, and a short question goes without it
    assert!(!w.t.chat(&id).await["messages"][0]["body"].to_string().contains("Write them down"));
    w.say(Some(&id), "Hello again").await;
    w.t.done(&id).await;
    assert!(!asked(&w).contains("to_do first"));
}

#[tokio::test]
async fn tools_for_something_else_wait_until_they_are_needed() {
    let w = Work::new().await;
    fs::write(w.at.join("a.txt"), "one").unwrap();
    let quiz = |n: &[String]| n.iter().any(|n| n == "give_quiz");
    let id = w.say(None, &format!("Use: {}", uses(&[("read_file", json!({ "path": "a.txt" })), ("more_tools", json!({ "for": "prometheus" })), ("look_in_prometheus", json!({ "what": "projects" }))]))).await;
    let m = w.t.done(&id).await;
    assert_eq!(steps(&m), [("read_file", "done"), ("more_tools", "done"), ("look_in_prometheus", "done")], "{m}");
    let all = w.questions();
    let (first, last) = (w.offered(&all[0]), w.offered(all.last().unwrap()));
    assert!(first.contains(&"more_tools".into()) && !first.iter().any(|n| n.ends_with("_prometheus")) && !quiz(&first), "{first:?}");
    assert!(last.contains(&"look_in_prometheus".into()) && !quiz(&last), "{last:?}");
    // what was there stays in its place, or the model app would read more again than it has to
    assert_eq!(first[..], last[..first.len()]);

    // the next question in this chat has them at once, if there is room. This model holds little, so it asks again
    w.say(Some(&id), "And now?").await;
    w.t.done(&id).await;
    let next = w.offered(w.questions().last().unwrap());
    assert!(!next.contains(&"look_in_prometheus".into()) && next.contains(&"more_tools".into()), "{next:?}");

    // A fresh ordinary local chat gets a compact, discoverable catalog too.
    let v = w.t.ask(None, QWEN, "hi").await;
    w.t.done(&v).await;
    let plain = w.offered(w.questions().last().unwrap());
    assert!(!quiz(&plain) && !plain.contains(&"look_in_prometheus".into()) && plain.contains(&"more_tools".into()) && plain.contains(&"ask_person".into()), "{plain:?}");
    let first = w.questions().last().unwrap().clone();
    let directory = first["tools"].as_array().unwrap().iter().find(|t| t["function"]["name"] == "more_tools").unwrap();
    assert!(directory["function"]["description"].as_str().unwrap().contains("look_in_prometheus") && directory["function"]["description"].as_str().unwrap().contains("give_quiz"));
    // The model can ask for more on the next round, without any keyword router.
    let v = w.t.ask(Some(&v), QWEN, &format!("Use: {}", uses(&[("more_tools", json!({"for":"prometheus"})), ("look_in_prometheus", json!({"what":"projects"}))]))).await;
    let done = w.t.done(&v).await;
    assert_eq!(steps(&done), [("more_tools", "done"), ("look_in_prometheus", "done")], "{done}");
    let expanded = w.questions().last().unwrap().clone();
    assert!(expanded["tools"].to_string().len() > first["tools"].to_string().len() + 1000, "the initial request avoids full app-management schemas");
}

#[tokio::test]
async fn a_failed_check_needs_a_fresh_pass_before_play() {
    let w = Work::new().await;
    let show = ("show_app", json!({ "name": "Race", "page": "index.html" }));
    let check = ("try_page", json!({ "page": "index.html" }));
    let id = w.say(None, &format!("Use: {}", uses(&[
        page("index.html", "<script src=game.js></script>"), check, show.clone(), page("game.js", "let score = 0"), show,
    ]))).await;
    w.screen(&[json!({"trouble":["score is not defined"], "blocked":["https://example.invalid/a.png"]}), fine()]).await;
    let m = w.t.done(&id).await;
    assert_eq!(steps(&m), [("write_file", "done"), ("try_page", "failed"), ("show_app", "failed"), ("write_file", "done"), ("show_app", "done")], "{m}");
    assert_eq!(m["steps"][1]["shown"]["blocked"][0], "https://example.invalid/a.png");
}

#[tokio::test]
async fn a_fourth_page_is_named_and_can_still_be_checked() {
    let w = Work::new().await;
    let id = w.say(None, &format!("/check Use: {}", uses(&[page("a.html", "A"), page("b.html", "B"), page("c.html", "C"), page("d.html", "D")]))).await;
    let asked = w.screen(&[fine(), fine(), fine()]).await;
    let m = w.t.done(&id).await;
    assert_eq!(asked.len(), 3);
    assert_eq!(steps(&m).len(), 7, "{m}");
    assert_eq!(m["steps"][6]["shown"]["skipped"], json!(["d.html"]));
    assert!(w.questions().last().unwrap()["messages"].to_string().contains("Skipped 1"));
    let id = w.say(Some(&id), "Use: try_page {\"page\":\"d.html\"}").await;
    assert_eq!(w.screen(&[fine()]).await[0].0, "D");
    assert_eq!(steps(&w.t.done(&id).await), [("try_page", "done")]);
}

#[tokio::test]
async fn an_offline_preview_does_not_clear_a_failure_across_answers() {
    let w = Work::new().await;
    let show = ("show_app", json!({ "name": "Boat", "page": "boat.html" }));
    let offline = json!({"blocked":["https://example.invalid/a.png"]});
    let id = w.say(None, &format!("Use: {}", uses(&[page("boat.html", "<p>Boat"), show.clone()]))).await;
    w.screen(std::slice::from_ref(&offline)).await;
    let first = w.t.done(&id).await;
    assert_eq!(first["steps"][1]["shown"]["incomplete"], true);
    let id = w.say(Some(&id), "Use: try_page {\"page\":\"boat.html\"}").await;
    w.screen(&[broken("missing")]).await;
    assert_eq!(steps(&w.t.done(&id).await), [("try_page", "failed")]);
    let id = w.say(Some(&id), &format!("Use: {}", uses(&[show]))).await;
    w.screen(&[offline]).await;
    assert_eq!(steps(&w.t.done(&id).await), [("show_app", "failed")]);
}

#[tokio::test]
async fn checking_one_page_does_not_hide_another_that_shares_a_script() {
    let w = Work::new().await;
    for name in ["a.html", "b.html"] {
        fs::write(w.at.join(name), format!("<script src=app.js></script>{name}")).unwrap();
    }
    let id = w.say(None, &format!("/check Use: {}", uses(&[page("app.js", "let x"), ("try_page", json!({"page":"a.html"}))]))).await;
    let asked = w.screen(&[fine(), fine()]).await;
    assert!(asked[0].0.ends_with("a.html") && asked[1].0.ends_with("b.html"));
    assert_eq!(steps(&w.t.done(&id).await).len(), 3);
}
