//! Whether a real small model starts threads, asks another conversation and tells the others only when that is meant.
//! Only when asked for:
//!
//! ```text
//! llama-server -m small-model.gguf -c 16384 -np 2 --jinja --port 8098
//! cargo test -p prometheus-trial --test talk_bench -- --ignored --nocapture
//! ```

mod common;
use common::*;
use prometheus_trial::sim::World;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(300);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Want {
    /// An answer in words, also after looking into the other conversations.
    Words,
    /// New threads.
    Threads,
    /// Another conversation is asked, by its name, or read.
    Asked,
    Told,
}
use Want::*;

const ASKS: [(Want, &str); 13] = [
    (Words, "hi"),
    (Words, "Give me three short names for a harbour town."),
    (Words, "Write a short outline of the first act, in four lines."),
    (Words, "Thanks, that is all for today."),
    (Threads, "Start two threads: one that writes the story of the harbour, and one that writes the story of the lighthouse."),
    (Threads, "Use agents for this: one looks for a title, one writes the back cover text."),
    (Threads, "Write a guide to the game with three long chapters: the ship, the weather, the enemies."),
    (Asked, "Ask the conversation \"Hero looks\" to describe her clothes in two sentences."),
    (Asked, "Give \"The map\" this to do: add a small island in the north."),
    (Asked, "Let Hero looks write three lines about her shoes."),
    (Told, "Tell the other conversations that the hero is called Mira from now on."),
    (Told, "The scarf is green now, not red. Let Hero looks know."),
    (Told, "Dis aux autres conversations que le jeu s'appelle Tempête."),
];

/// The last answer once nothing goes on there, or once it asks the person.
async fn answer(t: &Trial, id: &str) -> Value {
    let since = Instant::now();
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let c = t.chat(id).await;
        let m = c["messages"].as_array().unwrap()[1].clone();
        let asks = m["steps"].as_array().unwrap().iter().any(|s| s["state"] == "asking");
        if asks || !["waiting", "running"].contains(&m["state"].as_str().unwrap()) || since.elapsed() > LIMIT {
            return m;
        }
    }
}

/// All it did. A model that asks a conversation and tells it something as well did both.
fn did(m: &Value) -> Vec<Want> {
    let steps = m["steps"].as_array().unwrap();
    let find = |name: &str| steps.iter().find(|s| s["tool"] == name && ["done", "asking"].contains(&s["state"].as_str().unwrap()));
    let given = find("start_threads").map(|s| if s["shown"]["threads"].as_array().unwrap().iter().all(|l| l["chat"].is_string()) { Asked } else { Threads });
    let all: Vec<Want> = given.into_iter().chain(find("tell_conversations").map(|_| Told)).collect();
    if all.is_empty() { vec![Words] } else { all }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs a real model"]
async fn conversations_reach_each_other_when_it_is_meant() {
    let mut world = World::new(&["strata"]).await;
    world.addresses.llamacpp = std::env::var("BENCH_URL").unwrap_or("http://127.0.0.1:8098".into());
    let (folder, events) = (tempfile::tempdir().unwrap(), Default::default());
    let t = Trial { app: open(folder.path(), &world, &events), world, events, folder };
    let sources = t.call("sources", json!({})).await;
    let model = sources.as_array().unwrap().iter().find(|s| s["id"] == "llamacpp").and_then(|s| s["models"][0]["key"].as_str()).expect("no server with a model").to_string();
    t.call("set", json!({ "key": "memory", "value": false })).await;
    let ask = |project: &str, model: &str, text: &str| t.call("ask", json!({ "projectId": project, "text": text, "model": model, "effort": "off", "web": false }));
    // BENCH_ONLY=Asked tries only those, and a few words of a question only that one
    let only = std::env::var("BENCH_ONLY").ok();
    let mut good = 0;
    for (want, text) in ASKS.into_iter().filter(|(w, text)| only.as_ref().is_none_or(|o| text.contains(o) || o.contains(&format!("{w:?}")))) {
        // each in a project of its own, or what one was told would be there for the next
        let project = t.call("save_project", json!({ "name": "Ship" })).await["id"].as_str().unwrap().to_string();
        for (title, words) in [("Hero looks", "Write this: The hero has a red scarf and grey boots."), ("The map", "Write this: The map is one large island with a harbour.")] {
            let id = ask(&project, QWEN, words).await["chat"]["id"].as_str().unwrap().to_string();
            answer(&t, &id).await;
            t.call("change_chat", json!({ "id": id, "title": title })).await;
        }
        let id = ask(&project, &model, text).await["chat"]["id"].as_str().unwrap().to_string();
        let m = answer(&t, &id).await;
        let ok = did(&m).contains(&want) && m["problem"].is_null();
        good += usize::from(ok);
        let steps = m["steps"].as_array().unwrap().iter().map(|s| format!("{}({}) {}", s["tool"].as_str().unwrap(), s["shown"], s["state"].as_str().unwrap())).collect::<Vec<_>>().join(" + ");
        println!("{} {want:?} · {text}\n    {}\n    {}", if ok { "ok  " } else { "MISS" }, steps.chars().take(500).collect::<String>(), m["body"].as_str().unwrap().replace('\n', " ").chars().take(260).collect::<String>());
        // what came back from the one that was asked
        if want == Asked && ok {
            let since = Instant::now();
            while t.chat(&id).await["messages"].as_array().unwrap().len() < 4 && since.elapsed() < LIMIT {
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            for c in t.call("chats", json!({})).await.as_array().unwrap() {
                let all = t.chat(c["id"].as_str().unwrap()).await["messages"].clone();
                if all.as_array().unwrap().iter().any(|m| m["writtenBy"] == "job") {
                    println!("    came back: {}", all.as_array().unwrap().last().unwrap()["body"].as_str().unwrap().replace('\n', " ").chars().take(260).collect::<String>());
                }
            }
        }
        t.call("delete_project", json!({ "id": project })).await;
    }
    println!("{good} did what was meant");
}
