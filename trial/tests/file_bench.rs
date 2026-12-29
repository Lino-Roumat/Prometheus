//! Whether a real small model opens a file for the person only when they ask for that. Only when asked for:
//!
//! ```text
//! llama-server -m small-model.gguf -c 8192 -np 1 --jinja --port 8098
//! cargo test -p prometheus-trial --test file_bench -- --ignored --nocapture
//! ```
//!
//! It prints what the model did with each question, and in how many it did what was meant. First the files are short,
//! so all of their words come with the question. Then the log is too long for that, and the model has to look into it.

mod common;
use common::*;
use prometheus_trial::sim::World;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(600);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Want {
    /// An answer in words. No file is put in front of the person.
    Words,
    /// The file is opened for the person.
    Shown,
    /// It is changed, which shows it too.
    Changed,
}
use Want::*;

const ASKS: [(Want, &str); 18] = [
    (Words, "How many acts does the roadmap have?"),
    (Words, "What is missing in the roadmap? Give me three short ideas."),
    (Words, "Who is Ada?"),
    (Words, "What happened on day 43 in the log?"),
    (Words, "Check the log: on which day did the mast break?"),
    (Words, "Look at the characters and tell me who is the oldest."),
    (Words, "Does the story in the roadmap fit the characters?"),
    (Words, "Résume la feuille de route en une phrase."),
    (Words, "hi"),
    (Shown, "Show me the roadmap"),
    (Shown, "Open characters.md"),
    (Shown, "Can I see the log?"),
    (Shown, "I want to look at the roadmap"),
    (Shown, "Montre-moi la feuille de route"),
    (Shown, "Show me the characters and tell me who is the oldest."),
    (Changed, "Add an Act 4 to the roadmap: the island."),
    (Changed, "Ada is 41 now. Change that in the characters."),
    (Changed, "Remove Act 3 from the roadmap."),
];

const ROADMAP: &str = "<!doctype html>\n<html><head><title>Roadmap</title></head><body>\n<h1>Roadmap of the game</h1>\n<ul>\n  <li>Act 1: the harbour. The crew meets.</li>\n  <li>Act 2: the storm. The mast breaks.</li>\n  <li>Act 3: the lighthouse. Ada finds the map.</li>\n</ul>\n</body></html>\n";
const CHARACTERS: &str = "# Characters\n\n- Ada, 34, the captain. Brave, and afraid of birds.\n- Bo, 61, the cook. Knows every song.\n- Kai, 19, the lookout. Never sleeps.\n";

fn log(days: usize) -> String {
    let what = ["Calm sea, nothing to tell.", "Bo made fish soup again.", "Wind from the north, the sails are full.", "Kai saw a whale.", "Rain all day."];
    (1..=days).map(|n| format!("Day {n}: {}\n", match n { 43 => "We found a bottle with a letter in it.", 88 => "The mast broke in the storm.", _ => what[n % what.len()] })).collect()
}

async fn answer(t: &Trial, project: &str, model: &str, text: &str) -> Value {
    let v = t.call("ask", json!({ "projectId": project, "text": text, "model": model, "effort": "off", "web": false })).await;
    let id = v["chat"]["id"].as_str().unwrap().to_string();
    let since = Instant::now();
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let c = t.chat(&id).await;
        let m = c["messages"].as_array().unwrap().last().unwrap().clone();
        // a card asks the person something, which is an answer too
        let asks = m["steps"].as_array().unwrap().iter().any(|s| s["state"] == "asking");
        if asks || c["running"].is_null() && !["waiting", "running"].contains(&m["state"].as_str().unwrap()) || since.elapsed() > LIMIT {
            t.call("stop", json!({ "id": id })).await;
            return m;
        }
    }
}

fn did(m: &Value) -> Want {
    let steps = m["steps"].as_array().unwrap();
    let done = |names: &[&str]| steps.iter().any(|s| s["state"] == "done" && names.contains(&s["tool"].as_str().unwrap()));
    if done(&["change_project_file", "add_to_project_file"]) { Changed } else if done(&["show_project_file"]) { Shown } else { Words }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a real model"]
async fn a_file_is_shown_when_it_is_asked_for() {
    let mut world = World::new(&[]).await;
    world.addresses.llamacpp = std::env::var("BENCH_URL").unwrap_or("http://127.0.0.1:8098".into());
    let (folder, events) = (tempfile::tempdir().unwrap(), Default::default());
    let t = Trial { app: open(folder.path(), &world, &events), world, events, folder };
    let sources = t.call("sources", json!({})).await;
    let model = sources.as_array().unwrap().iter().find(|s| s["id"] == "llamacpp").and_then(|s| s["models"][0]["key"].as_str()).expect("no server with a model").to_string();
    t.call("set", json!({ "key": "memory", "value": false })).await;
    // BENCH_DAYS=100 tries only one of the two
    let only: Option<usize> = std::env::var("BENCH_DAYS").ok().and_then(|n| n.parse().ok());
    for days in [100, 420].into_iter().filter(|d| only.is_none_or(|o| o == *d)) {
        let mut good = 0;
        println!("A log of {days} days");
        for (want, text) in ASKS {
            // each in a project of its own, or a change would be there for the next one
            let project = t.call("save_project", json!({ "name": "Ship" })).await["id"].as_str().unwrap().to_string();
            for (name, words) in [("roadmap.html", ROADMAP.to_string()), ("characters.md", CHARACTERS.into()), ("log.txt", log(days))] {
                let f = t.call("add_file", json!({ "name": name, "mime": "text/plain", "size": words.len(), "text": words })).await;
                t.call("add_project_file", json!({ "id": project, "file": f["id"] })).await;
            }
            let m = answer(&t, &project, &model, text).await;
            let ok = did(&m) == want && m["problem"].is_null();
            good += usize::from(ok);
            let steps = m["steps"].as_array().unwrap().iter().map(|s| format!("{}({}){}", s["tool"].as_str().unwrap(), s["shown"]["name"].as_str().unwrap_or(""), if s["state"] == "done" { "" } else { "!" })).collect::<Vec<_>>().join(" ");
            let body = if m["problem"].is_null() { m["body"].as_str().unwrap().to_string() } else { m["problem"].to_string() }.replace('\n', " ");
            println!("{} {want:?} · {text}\n    {steps}\n    {}", if ok { "ok  " } else { "MISS" }, body.chars().take(220).collect::<String>());
            t.call("delete_project", json!({ "id": project })).await;
        }
        println!("{good} of {}", ASKS.len());
    }
}
