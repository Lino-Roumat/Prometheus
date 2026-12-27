//! A real small model with each skill that comes with Prometheus, and without it. Only when asked for:
//!
//! ```text
//! llama-server -m small-model.gguf -c 32768 -np 1 --jinja --port 8098
//! BENCH_OUT=/tmp/out BENCH_ONLY=humanizer,caveman cargo test -p prometheus-trial --test skill_bench -- --ignored --nocapture
//! ```
//!
//! `with_and_without` writes each answer into BENCH_OUT, with its files, and prints how many points it has. With
//! BENCH_WITH=1 it only tries them with the skill, which is enough after its words changed.
//! `which_starts_by_itself` prints which skill the model took for plain questions, and for those that fit one.
//! The office skills need Python with python-docx, openpyxl, python-pptx, pypdf and reportlab.
//! The points only tell where to look: read both answers before you say that one is better.

mod common;
use common::skill_cases::{Case, Seen, ALONE, CASES};
use common::*;
use prometheus_trial::sim::World;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(900);
const PDFS: &str = "from reportlab.pdfgen.canvas import Canvas\nfor name, pages in (('a.pdf', ['The boat', 'The sail', 'The mast']), ('b.pdf', ['Oars and paddles', 'Anchors'])):\n    c = Canvas(name)\n    for p in pages:\n        c.drawString(72, 720, p)\n        c.showPage()\n    c.save()\n";

/// The real core with the model of a llama.cpp server.
async fn open_real() -> (Trial, String) {
    let mut world = World::new(&[]).await;
    world.addresses.llamacpp = std::env::var("BENCH_URL").unwrap_or("http://127.0.0.1:8098".into());
    let (folder, events) = (tempfile::tempdir().unwrap(), Default::default());
    let t = Trial { app: open(folder.path(), &world, &events), world, events, folder };
    let sources = t.call("sources", json!({})).await;
    let model = sources.as_array().unwrap().iter().find(|s| s["id"] == "llamacpp").and_then(|s| s["models"][0]["key"].as_str()).expect("no server with a model").to_string();
    t.call("set", json!({ "key": "memory", "value": false })).await;
    (t, model)
}

/// The way somebody would click who has no wish of their own: what is suggested, or the first.
fn clicked(question: &Value) -> Value {
    if question["choices"].as_array().is_some_and(|o| !o.is_empty()) { json!({ "picked": [question["suggest"].as_u64().unwrap_or(0)] }) } else { json!({ "words": "You decide." }) }
}

/// Asks, says yes to every program and answers `rounds` rounds of questions.
async fn play(t: &Trial, model: &str, project: Option<&str>, text: &str, rounds: usize) -> Vec<Value> {
    let since = Instant::now();
    let v = t.call("ask", json!({ "projectId": project, "text": text, "model": model, "effort": "off", "web": false })).await;
    let id = v["chat"]["id"].as_str().unwrap().to_string();
    let mut answered = 0;
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let c = t.chat(&id).await;
        let all = c["messages"].as_array().unwrap().clone();
        let asks = all.iter().flat_map(|m| m["steps"].as_array().unwrap()).find(|s| s["state"] == "asking").cloned();
        if let Some(step) = asks {
            if step["tool"] != "ask_person" {
                t.app.call("reply", json!({ "id": step["id"], "yes": true, "words": "" })).await.ok();
                continue;
            }
            if answered == rounds {
                return all;
            }
            answered += 1;
            for (at, q) in step["shown"]["questions"].as_array().unwrap().iter().enumerate() {
                t.call("answer_card", json!({ "id": step["id"], "at": at, "given": clicked(q), "model": model, "effort": "off" })).await;
            }
        } else if c["running"].is_null() {
            return all;
        }
        if since.elapsed() > LIMIT {
            t.call("stop", json!({ "id": id })).await;
            println!("  (stopped after {} minutes)", LIMIT.as_secs() / 60);
            return t.chat(&id).await["messages"].as_array().unwrap().clone();
        }
    }
}

async fn attempt(t: &Trial, model: &str, case: &Case, with: bool, out: &Path) -> (usize, usize) {
    let folder: PathBuf = out.join(format!("{}-{}", case.skill, if with { "with" } else { "without" }));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, text) in case.files.unwrap_or_default() {
        std::fs::write(folder.join(name), text).unwrap();
    }
    if case.skill == "pdf" {
        assert!(Command::new("python3").args(["-I", "-c", PDFS]).current_dir(&folder).status().unwrap().success());
    }
    let mut project = None;
    if case.files.is_some() {
        let id = t.call("save_project", json!({ "name": case.skill })).await["id"].as_str().unwrap().to_string();
        t.app.set_folder(&id, &folder).unwrap();
        project = Some(id);
    }
    let text = if with { format!("/{} {}", case.skill, case.ask) } else { case.plain.unwrap_or(case.ask).into() };
    let since = Instant::now();
    let all = play(t, model, project.as_deref(), &text, case.rounds).await;
    let answers = || all.iter().filter(|m| m["role"] == "assistant");
    let seen = Seen {
        body: answers().filter_map(|m| m["body"].as_str()).collect::<Vec<_>>().join("\n\n"),
        steps: answers().flat_map(|m| m["steps"].as_array().unwrap().clone()).collect(),
        folder: folder.clone(),
    };
    let good = (case.good)(&seen);
    let points = good.iter().filter(|(_, ok)| *ok).count();
    println!("{:<32}{:<9}{points} of {}  {:>4} s  missing: {}", case.skill, if with { "with" } else { "without" }, good.len(), since.elapsed().as_secs(), good.iter().filter(|(_, ok)| !ok).map(|(what, _)| *what).collect::<Vec<_>>().join(", "));
    std::fs::write(out.join(format!("{}-{}.md", case.skill, if with { "with" } else { "without" })), &seen.body).unwrap();
    std::fs::write(out.join(format!("{}-{}.json", case.skill, if with { "with" } else { "without" })), serde_json::to_string_pretty(&all).unwrap()).unwrap();
    (points, good.len())
}

fn only() -> Vec<String> {
    std::env::var("BENCH_ONLY").unwrap_or_default().split(',').filter(|s| !s.is_empty()).map(String::from).collect()
}

#[tokio::test]
#[ignore = "needs a real model"]
async fn with_and_without() {
    let out = PathBuf::from(std::env::var("BENCH_OUT").expect("BENCH_OUT says where the answers go"));
    std::fs::create_dir_all(&out).unwrap();
    let (t, model) = open_real().await;
    // nothing starts by itself, so that "without" is without
    for s in t.call("skills", json!({})).await.as_array().unwrap() {
        t.call("change_skill", json!({ "id": s["id"], "alone": false })).await;
    }
    let wanted = only();
    for case in CASES.iter().filter(|c| wanted.is_empty() || wanted.iter().any(|w| w == c.skill)) {
        let without = if std::env::var("BENCH_WITH").is_ok() { None } else { Some(attempt(&t, &model, case, false, &out).await.0) };
        let (with, of) = attempt(&t, &model, case, true, &out).await;
        println!("{:<32}{} -> {with} of {of}", case.skill, without.map_or("?".into(), |n| n.to_string()));
    }
    t.app.close().await;
}

#[tokio::test]
#[ignore = "needs a real model"]
async fn which_starts_by_itself() {
    let (t, model) = open_real().await;
    let mut right = 0;
    for (text, wanted) in ALONE {
        let all = play(&t, &model, None, text, 0).await;
        let last = all.last().unwrap();
        let took: Vec<&str> = last["steps"].as_array().unwrap().iter().filter(|s| s["tool"] == "use_skill").filter_map(|s| s["shown"]["skill"].as_str()).collect();
        let ok = took.first().copied().unwrap_or_default() == wanted;
        right += usize::from(ok);
        println!("{} {text:<70} wanted {wanted:?}, took {took:?}: {}", if ok { "ok   " } else { "WRONG" }, last["body"].as_str().unwrap_or_default().chars().take(90).collect::<String>().replace('\n', " "));
    }
    println!("{right} of {}", ALONE.len());
    t.app.close().await;
}
