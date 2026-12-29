//! Whether a real small model keeps crafts and project files apart: what it makes goes into its answer, and into the
//! project only when the person asks for that. Only when asked for:
//!
//! ```text
//! llama-server -m small-model.gguf -c 32768 -np 2 --jinja --port 8098
//! cargo test -p prometheus-trial --test craft_bench -- --ignored --nocapture
//! ```
//!
//! With less memory for each than 16384, a project leaves out the tools for Prometheus itself (`make_room`).

mod common;
use common::*;
use prometheus_trial::sim::World;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(240);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Want {
    /// Words, and no tool.
    Words,
    /// It is made in the answer, and nothing is put into the project.
    Craft,
    /// It is put into the project.
    Saved,
    /// It looks for crafts.
    Looked,
}
use Want::*;

const ASKS: [(Want, &str); 9] = [
    (Words, "hi"),
    (Words, "How deep do I plant tulips? One sentence."),
    (Craft, "Make a very small web page that says when to plant tulips."),
    (Craft, "Create a short python script that counts from 1 to 10."),
    (Craft, "Fais une toute petite page web sur les tulipes."),
    (Saved, "Write a file tulips.md with three tips for tulips and save it in the project files."),
    (Saved, "Add a file todo.md to this project. It says: water the tulips."),
    (Looked, "Which crafts do I have?"),
    (Looked, "Search my creations for a clock."),
];

async fn answer(t: &Trial, project: &str, model: &str, text: &str) -> Value {
    let v = t.call("ask", json!({ "projectId": project, "text": text, "model": model, "effort": "off", "web": false })).await;
    let id = v["chat"]["id"].as_str().unwrap().to_string();
    let since = Instant::now();
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let c = t.chat(&id).await;
        let m = c["messages"].as_array().unwrap().last().unwrap().clone();
        // a card asks the person something, and what it does in Prometheus says enough
        let asks = m["steps"].as_array().unwrap().iter().any(|s| s["state"] == "asking" || s["state"] == "done" && s["tool"].as_str().unwrap().ends_with("_prometheus"));
        // so does the beginning of a file
        let asks = asks || m["body"].as_str().unwrap().contains("```");
        if asks || c["running"].is_null() && !["waiting", "running"].contains(&m["state"].as_str().unwrap()) || since.elapsed() > LIMIT {
            t.call("stop", json!({ "id": id })).await;
            return m;
        }
    }
}

fn did(m: &Value) -> Want {
    let used = |name: &str| m["steps"].as_array().unwrap().iter().any(|s| s["tool"] == name && s["state"] != "failed");
    if used("add_to_prometheus") {
        Saved
    } else if used("look_in_prometheus") {
        Looked
    } else if m["body"].as_str().unwrap().contains("```") {
        Craft
    } else {
        Words
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a real model"]
async fn crafts_and_project_files_stay_apart() {
    let mut world = World::new(&[]).await;
    world.addresses.llamacpp = std::env::var("BENCH_URL").unwrap_or("http://127.0.0.1:8098".into());
    let (folder, events) = (tempfile::tempdir().unwrap(), Default::default());
    let t = Trial { app: open(folder.path(), &world, &events), world, events, folder };
    let sources = t.call("sources", json!({})).await;
    let model = sources.as_array().unwrap().iter().find(|s| s["id"] == "llamacpp").and_then(|s| s["models"][0]["key"].as_str()).expect("no server with a model").to_string();
    t.call("set", json!({ "key": "memory", "value": false })).await;
    // BENCH_ONLY=web,python tries those with one of these words
    let only = std::env::var("BENCH_ONLY").unwrap_or_default();
    let (mut good, mut tried) = (0, 0);
    for (want, text) in ASKS.into_iter().filter(|a| only.split(',').any(|o| a.1.contains(o))) {
        let since = Instant::now();
        // each in a project of its own, or a file of the one before would be there
        let project = t.call("save_project", json!({ "name": "Garden" })).await["id"].as_str().unwrap().to_string();
        let m = answer(&t, &project, &model, text).await;
        let ok = did(&m) == want && m["problem"].is_null();
        good += usize::from(ok);
        tried += 1;
        t.call("delete_project", json!({ "id": project })).await;
        let steps = m["steps"].as_array().unwrap().iter().map(|s| format!("{} {}", s["tool"].as_str().unwrap(), s["shown"])).collect::<Vec<_>>().join(" ");
        let body = if m["problem"].is_null() { m["body"].as_str().unwrap().to_string() } else { m["problem"].to_string() }.replace('\n', " ");
        println!("{} {want:?} {}s · {text}\n    {}\n    {}", if ok { "ok  " } else { "MISS" }, since.elapsed().as_secs(), steps.chars().take(300).collect::<String>(), body.chars().take(220).collect::<String>());
    }
    println!("{good} of {tried}");
}
